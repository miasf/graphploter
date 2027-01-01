//! 文を調べる芯（文書 31 の LF1・LF2）: ∀・∃・∃! の入った、座標の無い行が、真か偽かを答える。
//!
//! 1. [`build`]: 論理式を、多項式の条件と量化の木にする（$\lvert\ \rvert$・分数・根号は正確に、$\sin$ などは成り立つ不等式で囲む）
//! 2. [`eval`]・[`algebra`]: 量化を内側から、式の計算だけで消す。強めた条件が真なら真、弱めた条件が偽なら偽
//! 3. それで決まらなければ、量化の変数に数を入れてみる（∀ が 1 つでも崩れれば偽、∃ が 1 つでも当たれば真）。数を入れた文も 1・2 で正確に調べる
//!
//! どれでも決まらなければ「決められない」と答える。見本の点だけで「真」とは言わない。

pub(crate) mod algebra;
pub(crate) mod bounds;
mod binomials;
mod build;
mod canon;
pub(crate) mod closed;
mod each;
pub(crate) mod arithmetic;
mod eval;
pub(crate) mod induction;
mod implied;
mod integral;
mod bezout;
mod listed_sums;
pub(crate) mod literal;
pub(crate) mod many;
pub(crate) mod matrices;
pub(crate) mod matrix_entries;
pub(crate) mod periodic;
pub(crate) mod real_zeros;
mod wide;
mod angles;
mod convexity;
mod dense;
mod numbered_letters;
pub(crate) mod unfolds;
pub(crate) mod regions;
mod residue_grid;
pub(crate) mod residues;
mod calculus;
mod common_logs;
mod compact;
mod constants;
mod convex;
pub(crate) mod climbing;
pub(crate) mod creative;
mod crossing;
mod divisors;
pub(crate) mod formulas;
mod fractions;
mod general_terms;
pub(crate) mod holes;
mod logarithms;
mod monotone;
mod presburger;
pub(crate) mod peaks;
mod log_laws;
mod pierced;
mod powers;
mod primes;
mod prime_powers;
mod small_cases;
mod whole_rules;
mod index_grids;
mod strong_divisibility;
mod quadrant;
mod pulled;
mod orbits;
mod orthant;
mod recurring;
mod multiples;
mod open_cells;
mod curves;
mod power_sums;
mod quadratic_balls;
mod near;
mod sandwich;
mod sequences;
mod solution_sets;
mod two_points;
mod stirling;

pub(crate) mod families;
mod chained;
mod half_lines;
pub(crate) mod kinks;
mod moving_ends;
mod arguments;
mod exponents;
mod larger;
mod rolle;
mod scaled;
mod total;
mod endless_swap;
mod field_basis;
mod given_form;
mod growth_bounds;
mod identities;
mod pell;
pub(crate) mod settling;
mod simplify;
mod subgroups;
mod tails;
mod triangles;
mod turns;
mod two_sums;
mod instances;
mod signs;
mod unique;
mod ladder;
mod same_degree;
mod unsaid_index;
pub(crate) mod unsaid;
mod values;
mod periodic_sums;
mod waves;
mod weighted;
mod zero_powers;
pub(crate) mod words;
pub(crate) mod whole;
mod limit_forms;
mod letter_limits;
mod letter_series;
mod linear_forms;
mod memberships;
mod linear_systems;
mod linear_unknowns;
pub(crate) mod whole_points;

pub(crate) use build::{put_set, POWER_SET};

use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::num::{Int, Rat};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use algebra::{Cond, Sample};
use build::{Builder, Kind, No, F};

/// 1 回の計算の仕事の量（原子の項の数）
const WORK: i64 = 700_000;
/// 軽い調べ方（絞った不等式・端の整数だけ）の仕事の量
const QUICK_WORK: i64 = 150_000;
/// 数を入れて調べるときの、1 回と全部の仕事の量
const TRY_WORK: i64 = 60_000;
const TRY_TOTAL: i64 = 1_200_000;

/// 答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Answer {
    /// 真か偽か（正確）と、例・反例（名前と値）
    Known(bool, Vec<(String, String)>),
    /// 決められない。`tried` は、数を入れて確かめた個数（全部成り立った ∀ の文だけ）
    Open { tried: usize },
}

/// ⇔ を長く並べた文か（1 つ開くごとに 2 倍になるので、文としては調べない。図の道が「複雑すぎる」と言う）
pub(crate) fn endless_iffs(source: &str) -> bool {
    source.matches('⇔').count() > 12
}

/// ∀・∃ の行（座標を使わないもの）の答え。受けない行は None（今までの道で）
pub(crate) fn statement_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if endless_iffs(source) {
        return None;
    }
    // 「∃δ > 0 (|x| < δ ⇒ …)」の x の、省いた ∀
    if let Some((full, note)) = implied::read(source, params) {
        let out = statement_row(&full, params);
        if matches!(out, Some(Ok(_))) {
            crate::expand::add_note(&note);
        }
        return out;
    }
    // 底によらない常用対数の文は、自然対数の文で
    if let Some(full) = common_logs::natural(source) {
        return statement_row(&full, params);
    }
    // 番号だけに ∀ を付けた、決めていない数列の和の等式
    if let Some((t, at)) = crate::expand::isolated(|| crate::discrete::any_sequence::quantified(source, params)) {
        crate::expand::add_note(&if t { "数列は、どの数列でもと読みました（同じ項に掛かる係数を番号の大小の場合ごとに比べた）".to_string() } else { format!("反例: {at}") });
        return report(Answer::Known(t, Vec::new()), &[], params);
    }
    // 条件を前に書いた、文字の極限・級数の文
    if let Some(full) = letter_series::generalized(source, params) {
        let before = crate::expand::kind_label();
        let out = statement_row(&full, params);
        if matches!(out, Some(Ok(_))) && crate::expand::kind_label().is_some_and(|k| k.contains("（真）") || k.contains("（偽）")) {
            crate::expand::add_note("条件の文字は、どの値でもと読みました");
            return out;
        }
        match before {
            Some(k) => crate::expand::set_kind(k),
            None => crate::expand::clear_kind(),
        }
    }
    // 関数どうしの計算 (f+g)(x) は、点ごとの値 f(x)+g(x)
    if let Some(full) = arguments::pointwise(source) {
        return statement_row(&full, params);
    }
    // ∀x, y, z ∇·E = 0 の、省いた引数
    if let Some(full) = arguments::filled(source) {
        let before = crate::expand::kind_label();
        let out = statement_row(&full, params);
        if matches!(out, Some(Ok(_))) && crate::expand::kind_label().is_some_and(|k| k.contains("（真）") || k.contains("（偽）")) {
            return out;
        }
        match before {
            Some(k) => crate::expand::set_kind(k),
            None => crate::expand::clear_kind(),
        }
    }
    // ∀n ∈ ℕ (xⁿ)′ = n xⁿ⁻¹ の x は、どの値でも（導関数の公式は、x の関数どうしの等式）
    if let Some(full) = derivative_rule(source, params) {
        let out = apart(|| statement(&full, params, false));
        if matches!(out, Some(Ok(_))) && crate::expand::kind_label().is_some_and(|k| k.contains("（真）") || k.contains("（偽）")) {
            crate::expand::add_note("x は、両辺に値のあるどの値でもと読みました");
            return out;
        }
    }
    // 文字の残る周回積分・留数・級数の等式は、文字を残した式で
    if let Some(out) = apart(|| crate::complex_rows::analytic::row(source, params)) {
        return Some(out);
    }
    // 命題変数を動く文 ∀p, q ¬(p ∧ q) ⇔ ¬p ∨ ¬q は、真理値を全部入れて
    if let Some((truth, shown)) = crate::logic::quantified_propositional(source, &crate::expand::names(), &crate::expand::set_def) {
        let shown = shown.iter().map(|(n, v)| (n.clone(), if *v { "⊤" } else { "⊥" }.to_string())).collect();
        return report(Answer::Known(truth, shown), &[], params);
    }
    // 名前を付けた文 `P(3)`（文書 31 の LF4）は、∀・∃ が無くても真偽を答える
    let stated = crate::generic::stated();
    if source.starts_with("@forall(") {
        if let Some(p) = apart(|| crate::views::block_powers::row(source, params).map(|r| r.map(|()| Plot::Multi(Vec::new())))) {
            return Some(p);
        }
    }
    // 行列のべきの成分・母関数の係数の等式は、番号の文字のまま
    if let Some(a) = sequences::row(source, params) {
        let mut used = Vec::new();
        if let Ok(f) = crate::parser::parse_formula(source, &crate::expand::names()) {
            used = crate::expand::reached_by(&f, params);
        }
        return report(a, &used, params);
    }
    // ∀・∃ の中の、大きさを書かない I・O を並べたブロック行列
    if let Some(p) = apart(|| crate::views::block_quantified::row(source, params)) {
        return Some(p);
    }
    // 行列を動く ∀A ∈ ℝ^(n×n) は、成分の文に直してから（文書 35 の DT2）
    if let Some(p) = apart(|| matrices::row(source, params, true)) {
        return Some(p);
    }
    // 複素数を動く ∀z・∃z は、実部と虚部の文に直してから（文書 34 の NS4）
    if let Some(p) = apart(|| crate::views::complex_sets::statement::row(source, params)) {
        return Some(p);
    }
    if let Some(p) = crate::complex_rows::analytic::undecided(source, params) {
        return Some(p);
    }
    // S ≠ ∅ も、∃ の文（文書 33 の TI2）
    if !stated && !["@exists", "@forall", "@unique", "∅"].iter().any(|q| source.contains(q)) {
        return apart(|| matrices::row(source, params, false));
    }
    // 動くベクトルの、根号のある文 √det(…) = √Σ(…)² は、値を入れて探す前に、成分の式の計算で
    let early = !stated && matrices::lengths(source);
    if early {
        if let Some(p @ Ok(_)) = apart(|| matrices::row(source, params, false)) {
            return Some(p);
        }
    }
    let out = apart(|| statement(source, params, stated));
    let kind = crate::expand::kind_label();
    // 初項の無い漸化式の項は値が決まらず、飛ばされている
    if kind.as_ref().is_some_and(|k| k.contains("決められません")) {
        if let Some(e) = crate::expand::missing_start(source, params) {
            return Some(Err(e));
        }
    }
    if out.is_none() || kind.as_ref().is_some_and(|k| k.contains("決められません")) {
        // とびとびの成分の集合が空か（点を並べずに数えて決める）
        if let Some(v) = crate::views::product_sets::emptiness(source, params) {
            crate::expand::set_kind(if v { "成り立つ（真）" } else { "成り立たない（偽）" }.into());
            return Some(Ok(Plot::Multi(Vec::new())));
        }
        // 行列の演算の入った文は、行列としても調べる
        if let Some(p) = if early { None } else { apart(|| matrices::row(source, params, false)) } {
            return Some(p);
        }
        if let Some(k) = kind {
            crate::expand::set_kind(k);
        }
    } else if !early && matches!(out, Some(Err(_))) {
        // 動くベクトルの番号つきの成分 u_i のように、成分に直さないと読めない文
        if let Some(p @ Ok(_)) = apart(|| matrices::row(source, params, false)) {
            return Some(p);
        }
    }
    // 決めていない定数の残る文
    if out.is_none() {
        if let Some(p) = apart(|| constants::row(source, params)) {
            return Some(p);
        }
    }
    out
}

/// `@forall(n∈ℕ) @diff(x) x^(n)=…` のように、x で微分した式の等式を ∀ の中に書き、x を動かす範囲を書いていない文に、∀x を補ったもの
fn derivative_rule(source: &str, params: &Params) -> Option<String> {
    if !source.trim_start().starts_with("@forall(") || !source.contains("@diff(x") && !source.contains(")'") || params.contains_key("x") {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    // (xⁿ)′ と書いたときも、x の微分があるときだけ
    let derived = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        derived.set(derived.get() || matches!(e, Expr::Binder { op, var, .. } if op == "diff" && var == "x"));
        None
    });
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if !derived.get() || free.iter().any(|v| v == "y" || v == "z") || !free.iter().any(|v| v == "x") {
        return None;
    }
    Some(format!("@forall(x) {source}"))
}

/// ほかの道で試したときの注（積分の近似など）を、この道の答えには付けずに調べる。受けなければ、注を戻す
fn apart(run: impl FnOnce() -> Option<Result<Plot, String>>) -> Option<Result<Plot, String>> {
    let before = crate::expand::notes();
    crate::expand::clear_notes();
    let out = run();
    if out.is_none() {
        crate::expand::clear_notes();
        before.iter().for_each(|n| crate::expand::add_note(n));
    }
    out
}

/// 倍精度で書けない桁の数 $1.00000000000000001$ があるか（式にすると丸まる）
fn long_literal(source: &str) -> bool {
    source.split(|c: char| !c.is_ascii_digit() && c != '.').any(|n| n.bytes().filter(u8::is_ascii_digit).count() > 15)
}

/// $\forall x\in\dots\ (l=r)$ の等式が、式のまま 0 と示せるか（$J_0'=-J_1$ など。$\Rightarrow$ の右の等式が、条件なしで成り立つときも）
fn exact_identity(f: &Formula, params: &Params) -> bool {
    use crate::exact::vanish::{self, Zero};
    let (mut f, mut names) = (f, Vec::new());
    while let Formula::Quant { exists: false, var, body, .. } = f {
        names.push(var.clone());
        f = body;
    }
    while let Formula::Implies(_, b) = f {
        f = b;
    }
    let Formula::Chain(c) = f else { return false };
    !names.is_empty() && c.rels.iter().all(|r| *r == crate::parser::Rel::Eq) && c.exprs.windows(2).all(|w| {
        let gap = crate::diff::sub(w[0].clone(), w[1].clone());
        let opened = crate::expand::isolated(|| {
            let (v, near) = crate::expand::expand_exactly(&gap, params);
            v.ok().filter(|_| !near)
        });
        opened.and_then(|e| vanish::expr_with(&e, params, &names).ok()).is_some_and(|(t, a)| matches!(vanish::decide(&t, &a, &[], params), Zero::Always(_)))
    })
}

fn statement(source: &str, params: &Params, stated: bool) -> Option<Result<Plot, String>> {
    let f = written(source, params, stated)?;
    // 底の文字が正と限らない ∀a ∈ ℝ の log_a x には、値の無い点がある（ほかの道で調べると、決まらないと分かるまで長い）
    if logarithms::loose_base(&f) {
        if let Some((at, side)) = crate::expand::isolated(|| holes::decide(&f, params)) {
            crate::expand::add_note(&format!("この値では、{} つ目の辺に値がありません", side + 1));
            return report(Answer::Known(false, at.into_iter().map(|(v, x)| (v, told(&Given::Exact(x)))).collect()), &crate::expand::reached_by(&f, params), params);
        }
    }
    let first = decide(&f, params);
    // 決まらなければ、∇f(x,y)=(2x,2y)・f_x f_y=4xy の辺を開いた文でも
    let again = if matches!(first, Some((Answer::Known(..), _))) { None } else { crate::logic::vectors::opened(&f, params).and_then(|g| decide(&g, params)).filter(|(a, _)| matches!(a, Answer::Known(..))) };
    let (answer, used) = again.or(first)?;
    // 辺に値の無い点のある ∀ の文（行列の文を成分に直したものは、逆行列のある所の公式として読むので、ここだけで）
    let answer = match answer {
        Answer::Open { .. } => match crate::expand::isolated(|| holes::decide(&f, params)) {
            Some((at, side)) => {
                crate::expand::add_note(&format!("この値では、{} つ目の辺に値がありません", side + 1));
                return report(Answer::Known(false, at.into_iter().map(|(v, x)| (v, told(&Given::Exact(x)))).collect()), &used, params);
            }
            // 特殊関数・微分のある等式は、式のまま簡約して 0 になるか
            None if !long_literal(source) && exact_identity(&f, params) => Answer::Known(true, Vec::new()),
            None => answer,
        },
        known => known,
    };
    // 動くベクトルの一部だけの例・反例（v が要るのに u だけ）は、成分に直して、全部そろった組を探す
    if let Answer::Known(_, w) = &answer {
        if !w.is_empty() && w.len() < matrices::moving_points(&f) {
            if let Some(p @ Ok(_)) = apart(|| matrices::row(source, params, false)) {
                return Some(p);
            }
        }
    }
    report(answer, &used, params)
}

/// 行の文を、真偽を答える文として読んだもの（証拠の絵 `views/evidence.rs` も同じ読み）。答えない行は None
pub(crate) fn written(source: &str, params: &Params, stated: bool) -> Option<Formula> {
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    if !stated && !quantified(&f) {
        return None;
    }
    // ∀a_1, a_2 の中の Σ a_i b_i
    let f = numbered_letters::opened(&f).unwrap_or(f);
    let f = unfolds::partials(&f, params);
    let f = components(&literal::restored(source, &f), params).rewrite_exprs(&|e| numbered_function(e, params));
    // det DF(x,y)・H_f(x,y) は、成分の式の行列に
    let tables = std::cell::Cell::new(false);
    let f = f.rewrite_exprs(&|e| {
        let new = derivative_table(e, params);
        tables.set(tables.get() || new.is_some());
        new
    });
    let f = if tables.get() { crate::logic::vectors::split(&f, params).unwrap_or(f) } else { f };
    if wedged(&f, &mut Vec::new()) {
        return None;
    }
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    // 転置 A^T の T は文字でない（ほかの所の T は、式を読むときに断る）
    // Σ_{d∣n} の d は、和が束縛する文字
    // （∀・∃ の無い、名前を付けた文 Perfect(12) は、左右の値を書く今までの道で）
    let summed = if quantified(&f) { sum_letters(&f) } else { Vec::new() };
    free.retain(|v| !summed.contains(v));
    if free.iter().any(|v| !params.contains_key(v) && !settled(v, params) && !matches!(v.as_str(), "T" | "†" | "∗")) {
        return None;
    }
    Some(f)
}

/// 決めた写像・関数の、ヤコビ行列 $J_F(p)$・ヘッセ行列 $H_f(p)$ と、その行列式・跡の、成分を計算した式
pub(crate) fn derivative_table(e: &Expr, params: &Params) -> Option<Expr> {
    let table = |e: &Expr| matches!(e, Expr::Op { op, args } if matches!(op.as_str(), "jacobian" | "hessian") && args.len() > 1);
    match e {
        Expr::Op { op, args } if matches!(op.as_str(), "det" | "tr") && args.len() == 1 && table(&args[0]) => crate::logic::vectors::exactly(e, params),
        e if table(e) => match crate::logic::vectors::exactly(e, params)? {
            m @ Expr::Matrix { .. } => Some(m),
            _ => None,
        },
        _ => None,
    }
}

/// 番号つきの関数の値 $f_n(x)$（$f_n(x)=x^n$）を、番号の文字を残したまま、式に開く
fn numbered_function(e: &Expr, params: &Params) -> Option<Expr> {
    if !matches!(e, Expr::Op { op, .. } if op == crate::parser::INDEXED) {
        return None;
    }
    let defs = crate::expand::current_defs();
    match crate::views::claimed_value(&mut crate::expand::Expander::new(&defs, params), e) {
        Ok(Some(crate::expand::Val::S(v))) if v != *e => Some(v),
        _ => None,
    }
}

/// 集合の上の Σ・Π `@sumset(d; d∣n)` が束縛する文字の全部
fn sum_letters(f: &Formula) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = f.rewrite_exprs(&|e| {
        if let Expr::Op { op, args } = e {
            if let ("sumset" | "prodset", Some(index)) = (op.as_str(), args.first()) {
                index.collect_vars(&mut found.borrow_mut());
            }
        }
        None
    });
    found.into_inner()
}

/// 漸化式の項・行列のべきの、終わりの無い和と極限の値の行（[`sequences::endless`]）。決められなければ None
pub(crate) fn endless_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    let (t, why) = crate::expand::isolated(|| sequences::endless(source, params))?;
    let used = crate::parser::parse_formula(source, &crate::expand::names()).map(|f| crate::expand::reached_by(&f, params)).unwrap_or_default();
    crate::expand::add_note(why);
    report(Answer::Known(t, Vec::new()), &used, params)
}

/// 分数の係数の多項式として読んだ式（文字は `names`）
pub(crate) fn polynomial_of(e: &Expr, names: &[String]) -> Option<crate::exact::mpoly::MPoly> {
    let f = weighted::fraction(&crate::expand::expand(e, &Params::new()).ok()?, names)?;
    let c = f.den.as_constant().filter(|c| !c.is_zero())?;
    Some(f.num.scale(&(Rat::ONE / c)))
}

/// 中の関数が積分で決まる値どうしの等式（[`values`]）。ほかの道が決められなかった行だけに使う。決められなければ None
pub(crate) fn value_row(source: &str, params: &Params, early: bool) -> Option<Result<Plot, String>> {
    values::row(source, params, early)
}

/// 座標を使わない文を ∧・∨・¬・⇒ などでつないだ行 $\sum\frac1{k^2}=\frac{\pi^2}6\land\sqrt2\notin\mathbb Q$ の答え。決められなければ None
pub(crate) fn joined_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !["∧", "∨", "¬", "⇒", "⇔", "⊕", "⊼", "⊽", "⇐", "≠"].iter().any(|c| source.contains(c)) {
        return None;
    }
    apart(|| {
        let f = written(source, params, true)?;
        if quantified(&f) {
            return None;
        }
        // 値がベクトルの等式は、成分ごとに（v ≠ 0 の 0 は零ベクトル）
        let split = crate::logic::vectors::split(&f, params);
        if split.is_none() && !closed::joined(&f) {
            return None;
        }
        let f = split.unwrap_or(f);
        let known = match decide(&f, params) {
            Some((Answer::Known(t, _), used)) => Some((t, used)),
            _ => None,
        };
        // 1 つずつの所属・大小は、式の形から決まることがある（√2 ∈ ℚ）
        let (t, used) = known.or_else(|| {
            let mut used = Vec::new();
            f.collect_vars(&mut used);
            used.retain(|v| params.contains_key(v));
            Some((crate::belongs::holds(&f, params)?, used))
        })?;
        // 行列・関数の定義の中のスライダーも
        let mut used = used;
        crate::expand::reached_by(&f, params).into_iter().for_each(|n| if !used.contains(&n) { used.push(n) });
        report(Answer::Known(t, Vec::new()), &used, params)
    })
}

/// 数の空間 $\mathbb R^n$ を動くベクトルの $u\wedge v$（外積）があるか。値の ∧ は 0・1 の成分ごとの「かつ」なので、数を入れて計算すると違う答えになる
fn wedged(f: &Formula, vectors: &mut Vec<String>) -> bool {
    match f {
        Formula::Quant { var, range, body, .. } => {
            let own = dims(range.as_deref()) > 1;
            if own {
                vectors.push(var.clone());
            }
            let found = wedged(body, vectors);
            if own {
                vectors.pop();
            }
            found
        }
        Formula::Not(a) => wedged(a, vectors),
        Formula::And(v) | Formula::Or(v) => v.iter().any(|f| wedged(f, vectors)),
        Formula::Implies(a, b) | Formula::Iff(a, b) => wedged(a, vectors) || wedged(b, vectors),
        f => {
            let found = std::cell::Cell::new(false);
            let _ = f.rewrite_exprs(&|e| {
                found.set(found.get() || matches!(e, Expr::Call(crate::functions::Func::BAnd, v) if v.iter().any(|a| matches!(a, Expr::Var(n) if vectors.contains(n)))));
                None
            });
            found.get()
        }
    }
}

/// 点を動く変数 $v\in\mathbb R^2$ の成分 $v_1$（字句では名前 `v1`）を、番号の添字 $v_{(1)}$ に。同じ名前のスライダー・定義があれば、そちら
fn components(f: &Formula, params: &Params) -> Formula {
    let g = |f: &Formula| components(f, params);
    let bx = |f: &Formula| Box::new(components(f, params));
    match f {
        Formula::Quant { exists, var, range, body } => {
            let n = dims(range.as_deref());
            let part = |e: &Expr| match e {
                Expr::Var(v) if !params.contains_key(v) && !crate::expand::is_defined(v) => {
                    let k = v.strip_prefix(var.as_str())?.trim_start_matches('_').parse::<usize>().ok().filter(|k| (1..=n).contains(k))?;
                    Some(Expr::Index { name: var.clone(), index: Box::new(Expr::Num(k as f64)) })
                }
                _ => None,
            };
            // 成分の番号を動かす和 $\sum_{i=1}^nv_iw_i$・最大 $\max_{1\le i\le n}\lvert v_i\rvert$ は、項に開く
            let own = [(var.clone(), Vec::new())];
            let sums = |e: &Expr| match e {
                Expr::Binder { op, .. } if op == "sum" || op == "prod" => Some(crate::views::point_letters::unrolled(e, &own)).filter(|open| open != e),
                Expr::Op { .. } => matrix_entries::extreme(e),
                _ => None,
            };
            let body = if n > 1 { body.rewrite_exprs(&sums).rewrite_exprs(&part) } else { (**body).clone() };
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(&body) }
        }
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(g).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(g).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        f => f.clone(),
    }
}

/// 変数に値を入れた文。点なら、番号の添字で書いた成分 $v_{(1)}$ にも
pub(crate) fn fill(f: &Formula, var: &str, value: &Expr) -> Formula {
    let Expr::Tuple(parts) = value else { return crate::logic::substitute(f, &|v| (v == var).then(|| value.clone())) };
    let f = f.rewrite_exprs(&|e| match e {
        Expr::Index { name, index } if name == var => match &**index {
            Expr::Num(k) if *k >= 1.0 && k.fract() == 0.0 => parts.get(*k as usize - 1).cloned(),
            _ => None,
        },
        _ => None,
    });
    crate::logic::substitute(&f, &|v| (v == var).then(|| value.clone()))
}

/// 上限・下限・最大・最小の値の等式 `@supof(S)=c`。$\sup S=c$ は「どの $s\in S$ も $s\le c$、$b<c$ ならどれかの $s\in S$ が $b<s$」、
/// $\max S=c$ は「$c\in S$ で、どの $s\in S$ も $s\le c$」。決められなければ None（数で比べる道へ）
pub(crate) fn extreme_row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains('=') || !crate::parser::ORDER_VALUES.iter().any(|n| source.contains(n)) && !source.contains("max") && !source.contains("min") {
        return None;
    }
    // 行列の位数 min{k ∈ ℕ ∣ A^k = I} = 4
    if let Some(t) = crate::expand::isolated(|| sequences::least(source, params)) {
        return report(Answer::Known(t, Vec::new()), &[], params);
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [c] = &chains[..] else { return None };
    let ([l, r], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return None };
    // M = max S は、名前の定義
    if matches!(l, Expr::Var(_) | Expr::Apply { .. } | Expr::Index { .. }) {
        return None;
    }
    let read = |e: &Expr| match e {
        Expr::Op { op, args } if crate::parser::ORDER_VALUES.contains(&op.as_str()) => match &args[..] {
            [Expr::Cond(f)] => if let Formula::Set(s) = &**f { Some((op.clone(), s.clone())) } else { None },
            _ => None,
        },
        _ => None,
    };
    let ((op, set), value) = match (read(l), read(r)) {
        (Some(a), None) => (a, r.clone()),
        (None, Some(a)) => (a, l.clone()),
        _ => return None,
    };
    // ペル方程式の最小の解
    if op == "minof" {
        if let Some(t) = crate::expand::isolated(|| pell::least(&set, &value, params)) {
            crate::expand::add_note(pell::WHY);
            return report(Answer::Known(t, Vec::new()), &crate::expand::reached_by(&Formula::Set(set), params), params);
        }
    }
    if crate::logic::arity(&set, &crate::expand::set_def) != Ok(1) {
        return None;
    }
    // max_{|v|=1} |Av| の v はベクトル。数として調べると、|Av| が行列式になる
    if crate::relation::optimum::ball::moves_vectors(&set, params) {
        return None;
    }
    // べきの和の条件の下の、べきの和・単項式の最大
    if let Some(t) = crate::expand::isolated(|| power_sums::best(&set, &value, matches!(op.as_str(), "supof" | "maxof"), matches!(op.as_str(), "maxof" | "minof"), params)) {
        crate::expand::add_note(power_sums::WHY);
        return report(Answer::Known(t, Vec::new()), &crate::expand::reached_by(&Formula::Set(set), params), params);
    }
    let f = literal::restored(source, &extreme(&op, &set, &value));
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    if free.iter().any(|n| !params.contains_key(n) && !settled(n, params)) {
        return None;
    }
    let (Answer::Known(t, _), used) = decide(&f, params)? else { return None };
    report(Answer::Known(t, Vec::new()), &used, params)
}

/// $\sup S=c$ の定義の文（[`extreme_row`]）
fn extreme(op: &str, set: &SetE, value: &Expr) -> Formula {
    let (s, b) = ("s′", "b′");
    let v = |n: &str| Expr::Var(n.into());
    let up = matches!(op, "supof" | "maxof");
    let below = |a: Expr, z: Expr, rel: Rel| {
        let exprs = if up { vec![a, z] } else { vec![z, a] };
        Formula::Chain(crate::parser::Chain { pos: vec![0; 2], exprs, rels: vec![rel] })
    };
    let quant = |exists: bool, var: &str, range: Option<SetE>, body: Formula| Formula::Quant { exists, var: var.into(), range: range.map(Box::new), body: Box::new(body) };
    let bound = quant(false, s, Some(set.clone()), below(v(s), value.clone(), Rel::Le));
    let near = if matches!(op, "maxof" | "minof") {
        Formula::In(value.clone(), set.clone())
    } else {
        let some = quant(true, s, Some(set.clone()), below(v(b), v(s), Rel::Lt));
        quant(false, b, None, Formula::Implies(Box::new(below(v(b), value.clone(), Rel::Lt)), Box::new(some)))
    };
    Formula::And(vec![bound, near])
}

/// 文の答えを、行の説明に
pub(crate) fn report(answer: Answer, used: &[String], params: &Params) -> Option<Result<Plot, String>> {
    // 値が変わったら調べ直すように（左辺が読めずに右辺を見なかった文でも）
    crate::expand::note_params(used);
    let mut when: Vec<String> = used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), v.re))).collect();
    when.dedup();
    let when = if when.is_empty() { String::new() } else { format!("（{} のとき）", when.join("、")) };
    // S ≠ ∅ を ∃ に直したときの文字 t′ は、利用者の書いていない名前なので、値だけを見せる
    let own = |n: &str, v: &str| if n == "t′" { v.trim_start_matches(['=', ' ']).to_string() } else { format!("{} {v}", crate::expand::screen_name(n)) };
    let list = |w: &[(String, String)]| w.iter().map(|(n, v)| own(n, v)).collect::<Vec<_>>().join("、");
    crate::expand::set_kind(match answer {
        Answer::Known(true, w) if w.is_empty() => format!("成り立つ（真）{when}"),
        Answer::Known(true, w) => format!("成り立つ（真）{when}。例: {}", list(&w)),
        Answer::Known(false, w) if w.is_empty() => format!("成り立たない（偽）{when}"),
        Answer::Known(false, w) => format!("成り立たない（偽）{when}。反例: {}", list(&w)),
        Answer::Open { tried: 0 } => format!("真か偽か、この方法では決められません{when}"),
        Answer::Open { tried } => format!("調べた {tried} 個の値では成り立つ（すべてで成り立つかは決められません）{when}"),
    });
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 座標の入らない定義の名前（行列 A・ベクトル b）か。決まった値として、式の中で開く（文書 33 の TI11）
pub(crate) fn settled(name: &str, params: &Params) -> bool {
    crate::expand::is_defined(name)
        && crate::expand::expand(&crate::parser::Expr::Var(name.into()), params).is_ok_and(|e| {
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            vars.iter().all(|n| params.contains_key(n))
        })
}

/// 実数の文字だけの文の真偽（四元数の文を成分に直したものなど）
pub(crate) fn real_truth(f: &Formula, params: &Params) -> Option<bool> {
    let by_entries = matrices::truth(f, params).map(|t| t.0);
    by_entries.or_else(|| match crate::expand::isolated(|| decide(f, params)) {
        Some((Answer::Known(t, _), _)) => Some(t),
        _ => None,
    })
}

/// 式が、文字 `name` について 1 次の同次式か
pub(crate) fn linear_in(e: &crate::parser::Expr, name: &str) -> bool {
    linear_unknowns::linear(e, name)
}

/// 論理の記号だけをたどって、∀・∃ があるか
pub(crate) fn quantified(f: &Formula) -> bool {
    match f {
        Formula::Quant { .. } => true,
        Formula::Not(a) => quantified(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(quantified),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => quantified(a) || quantified(b),
        _ => false,
    }
}

/// 文の答えと、使ったスライダー。受けない文は None
pub(crate) fn decide(f: &Formula, params: &Params) -> Option<(Answer, Vec<String>)> {
    // 剰余の類を動く文で、組の多いもの（多項式の恒等式か、余りのままの計算で）
    if let Some((t, shown)) = residue_grid::decide(f, params) {
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // 文字の法・素数の法の累乗と整除
    if let Some((t, shown)) = crate::expand::isolated(|| prime_powers::decide(f, params)) {
        if t {
            crate::expand::add_note(prime_powers::WHY);
        }
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // 動く文字の名前だけ違う、有限の和・積の等式
    {
        let mut g = f;
        while let Formula::Quant { exists: false, body, .. } = g {
            g = body;
        }
        let moving = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            let _ = e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Binder { op, args, .. } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2));
                None
            });
            hit.get()
        };
        if matches!(g, Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) && c.exprs.iter().all(moving) && c.exprs.windows(2).all(|w| crate::textbook::number_names::alike(&w[0], &w[1]))) {
            return Some((Answer::Known(true, Vec::new()), crate::expand::reached_by(f, params)));
        }
    }
    if let Some(g) = crate::expand::isolated(|| whole_rules::euler_product(f, params)) {
        if let Some((a @ Answer::Known(..), used)) = crate::expand::isolated(|| decide(&g, params)) {
            crate::expand::add_note("∏_{p∣n}(1 − 1/p) = φ(n)/n（オイラーの積の式。p は n の素因数）を使いました");
            return Some((a, used));
        }
    }
    if crate::expand::isolated(|| whole_rules::same_terms(f, params)) {
        return Some((Answer::Known(true, Vec::new()), crate::expand::reached_by(f, params)));
    }
    // 中国剰余定理・素数べきでの値・床関数の規則
    if let Some(g) = crate::expand::isolated(|| whole_rules::remainders(f, params)) {
        if let Some((a @ Answer::Known(..), used)) = decide(&g, params) {
            crate::expand::add_note(whole_rules::REMAINDERS);
            return Some((a, used));
        }
    }
    if let Some(g) = crate::expand::isolated(|| bezout::opened(f, params)) {
        if let Some((a @ Answer::Known(..), used)) = decide(&g, params) {
            crate::expand::add_note(bezout::WHY);
            return Some((a, used));
        }
    }
    if let Some(g) = whole_rules::totient_powers(f) {
        if let Some((Answer::Known(true, _), used)) = crate::expand::isolated(|| decide(&g, params)) {
            crate::expand::add_note("オイラーの関数の性質（1 ≤ φ(n) ≤ n、n ≥ 3 なら φ(n) は偶数、φ(nᵏ) = nᵏ⁻¹φ(n)）を使いました");
            return Some((Answer::Known(true, Vec::new()), used));
        }
    }
    if let Some(g) = crate::expand::isolated(|| whole_rules::at_primes(f, params)) {
        if crate::expand::isolated(|| whole_rules::same_powers(&g, params)) {
            crate::expand::add_note(whole_rules::AT_PRIMES);
            return Some((Answer::Known(true, Vec::new()), crate::expand::reached_by(f, params)));
        }
        if let Some((Answer::Known(true, _), used)) = crate::expand::isolated(|| decide(&g, params)) {
            crate::expand::add_note(whole_rules::AT_PRIMES);
            return Some((Answer::Known(true, Vec::new()), used));
        }
        if let Some(at) = prime_powers::refuted(f, params) {
            return Some((Answer::Known(false, at), crate::expand::reached_by(f, params)));
        }
    }
    if let Some((t, shown)) = crate::expand::isolated(|| whole_rules::floors(f, params)) {
        if t {
            crate::expand::add_note(whole_rules::FLOORS);
        }
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // 番号つきの項の最大公約数・整除
    if let Some((t, shown)) = crate::expand::isolated(|| strong_divisibility::decide(f, params)) {
        if t {
            crate::expand::add_note(strong_divisibility::WHY);
        }
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // 番号の文字が 2 つ以上の、漸化式の数列の等式
    if let Some((t, shown)) = crate::expand::isolated(|| index_grids::decide(f, params)) {
        if t {
            crate::expand::add_note(index_grids::WHY);
        }
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // u = Re f(x + iy) の偏微分 u_x は、値の形に
    let g = unfolds::partials(f, params);
    if g != *f {
        return decide(&g, params);
    }
    // 文字を残した最大・最小の値は、定義の文で。点を並べた近似の値の違いだけでは、偽と言わない
    if let Some(g) = unfolds::extremes(f, params) {
        let known = decide(&g, params).filter(|a| matches!(a.0, Answer::Known(..)));
        return known.or_else(|| {
            let found = decided(f, params)?;
            let rough = matches!(found.0, Answer::Known(false, _)) && crate::expand::noted(&|n| n == crate::expand::SAMPLED_EXTREMUM);
            (!rough).then_some(found)
        });
    }
    // 外の文字の入った像の形の集合 {x + n ∣ n ∈ ℤ} への所属は、∃ の文で
    if let Some(g) = memberships::drawn(f) {
        return decide(&g, params);
    }
    // φ(15)・C(5, 2) のような数は、先に値にする（指数の a^φ(15) が、数の指数になる）
    if let Some(g) = identities::numbers(f, params) {
        if let Some((a @ Answer::Known(..), _)) = decided(&g, params) {
            return Some((a, crate::expand::reached_by(f, params)));
        }
    }
    // 差が整数という条件は、三角・指数関数の周期の文では先に
    if calculus::transcendental(f) {
        if let Some((a @ Answer::Known(..), _)) = unfolds::shifted(f, params).and_then(|g| decided(&g, params)) {
            crate::expand::add_note(unfolds::SHIFTED);
            return Some((a, crate::expand::reached_by(f, params)));
        }
    }
    if let Some((t, shown)) = crate::expand::isolated(|| two_points::decide(f, params)) {
        crate::expand::add_note(two_points::WHY);
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    let before = crate::expand::notes();
    let first = decided(f, params);
    if matches!(first, Some((Answer::Known(..), _))) {
        return first;
    }
    // 直した文で決まったら、決まらなかった道の注（近似の点の数など）は残さない
    let tried = crate::expand::notes();
    let put = |v: &[String]| {
        crate::expand::clear_notes();
        v.iter().for_each(|n| crate::expand::add_note(n));
    };
    // 同じ真偽の、もっと簡単な文に直してから（多項式の恒等式 → 係数の等式・根号の入った ℚ の等式 → 根号ごとの係数）
    let sure = !rounded_numbers(f) && literal::faithful_formula(f);
    let mut own = Vec::new();
    names_in(f, &mut own);
    for (how, why, exact) in SIMPLER {
        // 倍精度に収まらない桁のある文は、形だけを比べる書き直しに渡さない
        if exact && !sure {
            continue;
        }
        let Some(g) = crate::expand::isolated(|| how(f, params)) else { continue };
        put(&before);
        let known = decided(&g, params).map(|a| a.0).filter(|a| matches!(a, Answer::Known(..)));
        let whole = || crate::expand::isolated(|| identities::whole_system(&g, params)).map(|(t, shown)| (Answer::Known(t, shown), identities::WHOLE));
        if let Some((a, more)) = known.map(|a| (a, "")).or_else(whole) {
            [why, more].iter().filter(|w| !w.is_empty()).for_each(|w| crate::expand::add_note(w));
            // 書き直しで足した文字（u = 2^x、r = p/q）の値は、利用者の式の反例ではない
            let a = match a {
                Answer::Known(t, shown) if shown.iter().any(|(n, _)| !own.contains(n)) => Answer::Known(t, Vec::new()),
                a => a,
            };
            return Some((a, crate::expand::reached_by(f, params)));
        }
    }
    put(&tried);
    if sure && crate::expand::isolated(|| total::equal(f, params)) {
        crate::expand::add_note(total::WHY);
        return Some((Answer::Known(true, Vec::new()), crate::expand::reached_by(f, params)));
    }
    if sure && crate::expand::isolated(|| rolle::shown(f, params)) {
        crate::expand::add_note(rolle::WHY);
        return Some((Answer::Known(true, Vec::new()), crate::expand::reached_by(f, params)));
    }
    // 方程式と、その解を並べた文
    if let Some((t, shown)) = crate::expand::isolated(|| solution_sets::decide(f, params)) {
        crate::expand::add_note(solution_sets::WHY);
        return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
    }
    // 積分の中の |x − y| は、x の符号で分けて
    if let Some(parts) = unfolds::signs(f) {
        let each: Vec<Option<(bool, Vec<(String, String)>)>> = parts.iter().map(|g| crate::expand::isolated(|| if quantified(g) { known(g, params) } else { crate::belongs::holds(g, params).map(|t| (t, Vec::new())) })).collect();
        let truth = if let Some(Some((_, shown))) = each.iter().find(|r| matches!(r, Some((false, _)))) { Some((false, shown.clone())) } else { each.iter().all(Option::is_some).then(|| (true, Vec::new())) };
        if let Some((t, shown)) = truth {
            crate::expand::add_note("文字が正・0・負のときに分けて調べました");
            return Some((Answer::Known(t, shown), crate::expand::reached_by(f, params)));
        }
    }
    if let Some(t) = crate::expand::isolated(|| dense::decide(f, params)) {
        crate::expand::add_note("有理数・無理数は、どちらも数直線にある（稠密な）ことを使いました");
        return Some((Answer::Known(t, Vec::new()), crate::expand::reached_by(f, params)));
    }
    // 鎖・端で接する不等式・階乗の不等式（ladder.rs）
    if let Some((a, why)) = crate::expand::isolated(|| ladder::decide(f, params)) {
        put(&before);
        crate::expand::add_note(why);
        return Some((a, crate::expand::reached_by(f, params)));
    }
    first
}

/// $\cot u$・$\sec u$・$\csc u$ を $\frac{\cos u}{\sin u}$・$\frac1{\cos u}$・$\frac1{\sin u}$ に直した文（値の無い点も同じ）
fn reciprocals(f: &Formula, _: &Params) -> Option<Formula> {
    let hit = std::cell::Cell::new(false);
    fn open(e: &Expr, hit: &std::cell::Cell<bool>) -> Expr {
        e.rewrite(&|x| {
            let Expr::Call(g @ (crate::functions::Func::Cot | crate::functions::Func::Sec | crate::functions::Func::Csc), v) = x else { return None };
            let [u] = v.as_slice() else { return None };
            hit.set(true);
            let u = open(u, hit);
            let call = |g: crate::functions::Func| Expr::Call(g, vec![u.clone()]);
            let (a, b) = match g {
                crate::functions::Func::Cot => (call(crate::functions::Func::Cos), call(crate::functions::Func::Sin)),
                crate::functions::Func::Sec => (Expr::Num(1.0), call(crate::functions::Func::Cos)),
                _ => (Expr::Num(1.0), call(crate::functions::Func::Sin)),
            };
            Some(Expr::Bin(BinOp::Div, Box::new(a), Box::new(b)))
        })
    }
    let g = f.rewrite_exprs(&|e| Some(open(e, &hit)));
    hit.get().then_some(g)
}

/// $\operatorname{arsinh}u=\ln(u+\sqrt{u^2+1})$・$\operatorname{arcosh}u=\ln(u+\sqrt{u^2-1})$・$\operatorname{artanh}u=\frac12\ln\frac{1+u}{1-u}$ に直した文。
/// もう対数のある文だけ（$\sinh(\operatorname{arsinh}x)=x$ は、書いたままのほうが早い）
fn inverse_hyperbolic(f: &Formula, _: &Params) -> Option<Formula> {
    use crate::functions::Func;
    let (hit, logs) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    fn open(e: &Expr, hit: &std::cell::Cell<bool>, logs: &std::cell::Cell<bool>) -> Expr {
        e.rewrite(&|x| {
            if matches!(x, Expr::Call(Func::Ln, _)) {
                logs.set(true);
            }
            let Expr::Call(g @ (Func::Asinh | Func::Acosh | Func::Atanh), v) = x else { return None };
            let [u] = v.as_slice() else { return None };
            hit.set(true);
            let u = open(u, hit, logs);
            let one = || Expr::Num(1.0);
            let ln = |e: Expr| Expr::Call(Func::Ln, vec![e]);
            Some(match g {
                Func::Atanh => crate::diff::div(ln(crate::diff::div(crate::diff::add(one(), u.clone()), crate::diff::sub(one(), u))), Expr::Num(2.0)),
                g => {
                    let square = crate::diff::pow(u.clone(), Expr::Num(2.0));
                    let under = if *g == Func::Asinh { crate::diff::add(square, one()) } else { crate::diff::sub(square, one()) };
                    ln(crate::diff::add(u, Expr::Call(Func::Sqrt, vec![under])))
                }
            })
        })
    }
    let g = f.rewrite_exprs(&|e| Some(open(e, &hit, &logs)));
    (hit.get() && logs.get()).then_some(g)
}

/// 元の文のままの答え
fn decided(f: &Formula, params: &Params) -> Option<(Answer, Vec<String>)> {
    // 関数の定義の中だけにあるスライダーも、答えの「（a = 2 のとき）」に書く
    let reached = || crate::expand::reached_by(f, params);
    // 中身の跳ぶ積分の導関数は、跳ぶ点で値が無い
    if let Some(at) = crate::expand::isolated(|| moving_ends::broken(f, params)) {
        let Some(at) = at else { return Some((Answer::Open { tried: 0 }, reached())) };
        crate::expand::add_note("積分の中身が跳ぶ点では、その積分は微分できません");
        return Some((Answer::Known(false, vec![at]), reached()));
    }
    if let Some(at) = crate::expand::isolated(|| kinks::broken(f, params)) {
        crate::expand::add_note("折れ目の左右で導関数が違うので、その点では微分できません");
        return Some((Answer::Known(false, vec![at]), reached()));
    }
    // 和・階乗のある番号の不等式（ladder.rs）
    if ladder::first(f) {
        if let Some((a, why)) = crate::expand::isolated(|| ladder::decide(f, params)) {
            crate::expand::add_note(why);
            return Some((a, reached()));
        }
    }
    // 同次の不等式 0 < a < b ⇒ … は、b = at の 1 変数の文で（same_degree.rs）
    if let Some(a) = crate::expand::isolated(|| same_degree::decide(f, params)) {
        crate::expand::add_note("どの辺も同次なので、b/a だけの不等式にして確かめました");
        return Some((a, reached()));
    }
    // 幅が 1 の範囲の整数・代入で消える文字
    if let Some(g) = unique::simpler(f, params) {
        if g == Formula::True {
            return Some((Answer::Known(true, Vec::new()), reached()));
        }
        // 書き直した文で決まらなければ、元の文のまま
        if let Some((Answer::Known(t, shown), _)) = decide(&g, params) {
            // 分けた文が偽なら、元の文の反例を探す
            if !t && shown.is_empty() {
                if let found @ Some((Answer::Known(false, _), _)) = as_written(f, params) {
                    return found;
                }
            }
            return Some((Answer::Known(t, shown), reached()));
        }
    }
    // 三角形の角の文は、三角関数の無い条件で
    if let Some((t, shown, why)) = crate::expand::isolated(|| angles::decide(f, params)) {
        crate::expand::add_note(why);
        return Some((Answer::Known(t, shown), reached()));
    }
    if let Some((t, shown, why)) = crate::expand::isolated(|| real_zeros::follows(f, params)) {
        crate::expand::add_note(why);
        return Some((Answer::Known(t, shown), reached()));
    }
    // 「ある T で、どの x でも等しい」は、片方の文字に数を入れて
    if calculus::transcendental(f) {
        if let Some(found) = crate::expand::isolated(|| instances::decide(f, params)) {
            crate::expand::add_note(&found.why);
            return Some((Answer::Known(found.truth, found.shown), reached()));
        }
    }
    as_written(f, params)
}

/// 対数の中に、指数関数があるか
fn logs_of_powers(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Call(crate::functions::Func::Ln, v) = x {
            v.iter().for_each(|a| {
                a.rewrite(&|y| {
                    hit.set(hit.get() || matches!(y, Expr::Call(crate::functions::Func::Exp, _)) || matches!(y, Expr::Bin(BinOp::Pow, b, _) if matches!(**b, Expr::Const(_))));
                    None
                });
            });
        }
        None
    });
    hit.get()
}

/// $\exists N\in\mathbb N\ \forall n\ge N\ P(n)$ の、小さい N の例（指数の入った文は、N を文字のまま決める道が無い）
fn from_some_point(f: &Formula, params: &Params) -> Option<(String, i64)> {
    let Formula::Quant { exists: true, var, range, body } = f else { return None };
    if !matches!(range.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ'))) || !matches!(&**body, Formula::Quant { exists: false, .. }) {
        return None;
    }
    [1, 2, 3, 4, 5, 6, 8, 12, 20, 50].into_iter().find(|k| matches!(decide(&fill(body, var, &Expr::Num(*k as f64)), params), Some((Answer::Known(true, _), _)))).map(|k| (var.clone(), k))
}

/// 文 1 つを、同じ真偽のもっと簡単な文に。直す所が無ければ None
type Simpler = fn(&Formula, &Params) -> Option<Formula>;

/// 文に出る文字（動く文字も）
fn names_in(f: &Formula, out: &mut Vec<String>) {
    match f {
        Formula::Quant { var, body, .. } => {
            out.push(var.clone());
            names_in(body, out);
        }
        Formula::Not(a) => names_in(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|f| names_in(f, out)),
        Formula::Implies(a, b) | Formula::Iff(a, b) => {
            names_in(a, out);
            names_in(b, out);
        }
        f => f.collect_vars(out),
    }
}

/// 書き直しと、それで決まったときの注、倍精度に収まらない桁のある文を受けないか
const SIMPLER: [(Simpler, &str, bool); 28] = [
    (reciprocals, "cot・sec・csc を、cos と sin の比に直して比べました", false),
    (inverse_hyperbolic, "arsinh・arcosh・artanh を、対数の式に直して比べました", false),
    (bezout::opened, bezout::WHY, true),
    (listed_sums::opened, listed_sums::WHY, true),
    (moving_ends::opened, moving_ends::WHY, true),
    (kinks::split, kinks::WHY, true),
    (kinks::parted, kinks::WHY, true),
    (half_lines::split, half_lines::WHY, true),
    (letter_series::premise, "", true),
    (letter_limits::orders, letter_limits::ORDERS, true),
    (letter_limits::tails, letter_limits::TAILS, true),
    (zero_powers::split, zero_powers::WHY, true),
    (periodic_sums::read, periodic_sums::WHY, true),
    (exponents::logarithm, exponents::LOGS, true),
    (scaled::ratio, scaled::WHY, true),
    (larger::split, larger::WHY, true),
    (exponents::substituted, exponents::WHY, true),
    (field_basis::rational, field_basis::WHY, false),
    (identities::coefficients, identities::WHY, false),
    (unfolds::lattice, "", true),
    (unfolds::apart, unfolds::APART, true),
    (memberships::plain, "", true),
    (unfolds::sides, unfolds::SIDES, true),
    (unfolds::conclusions, "", true),
    (unfolds::functions, unfolds::FUNCTIONS, true),
    (unfolds::shifted, unfolds::SHIFTED, true),
    (dense::widened, dense::WHY, true),
    (weighted::eliminated, "条件の等式を 1 つの文字について解いて、代入した文で確かめました", true),
];

/// [`triangles::shown`] で示したときの注
const THREE_LENGTHS: &str = "3 つの絶対値のうち 1 つは、残り 2 つの和なので、その 3 通りの、0 以上の数の不等式を確かめました";

/// 範囲を書いていない等式の、文字ごとの範囲を補って示せるか: 無限級数は $\lvert z\rvert<1$（z は項の比）、ほかの実数の文字は、実数全体か正の数。
/// 示せた範囲の文を返す
pub(crate) fn within_ranges(sides: &[Expr], free: &[String], whole: &[String], params: &Params) -> Option<String> {
    let sides: &[Expr] = &sides.iter().map(letter_series::from_conditions).collect::<Vec<_>>();
    let equal = Formula::Chain(crate::parser::Chain { exprs: sides.to_vec(), rels: vec![Rel::Eq; sides.len() - 1], pos: vec![0; sides.len()] });
    let ray = |lo: f64, open: bool| SetE::Interval { lo: Expr::Num(lo), hi: Expr::Num(f64::INFINITY), lo_open: open, hi_open: true };
    // 級数の項の比 z = c x^m の |z| < 1 から、|x| < r
    let radius = |x: &str| -> Option<Expr> {
        let found = std::cell::RefCell::new(None);
        for e in sides {
            let _ = e.rewrite(&|b| {
                if let Expr::Binder { op, var, args, body } = b {
                    if op == "sum" && args.len() == 2 && args[1].infinity_sign() == Some(1) && found.borrow().is_none() {
                        *found.borrow_mut() = letter_series::growth(var, &args[0], body).filter(|(z, _)| z.uses_var(x)).and_then(|(z, _)| letter_series::reach(&z, x));
                    }
                }
                None
            });
        }
        found.into_inner()
    };
    let mut ways: Vec<Vec<(Option<SetE>, String)>> = Vec::new();
    for x in free {
        let name = crate::expand::screen_name(x);
        ways.push(if whole.contains(x) {
            let from = |k: f64| (Some(SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(ray(k, false)))), format!("整数 {name} ≧ {k}"));
            vec![from(0.0), from(1.0)]
        } else if let Some(r) = radius(x) {
            let shown = crate::discrete::shown(rational(&r).map(|r| r.to_f64().value())?);
            vec![(Some(SetE::Interval { lo: Expr::Neg(Box::new(r.clone())), hi: r, lo_open: true, hi_open: true }), format!("|{name}| < {shown}"))]
        } else {
            vec![(Some(SetE::Numbers('ℝ')), format!("実数 {name}")), (Some(ray(0.0, true)), format!("{name} > 0"))]
        });
    }
    let total: usize = ways.iter().map(Vec::len).product();
    if total > 16 {
        return None;
    }
    (0..total).find_map(|k| {
        let mut rest = k;
        let picked: Vec<&(Option<SetE>, String)> = ways.iter().map(|w| {
            let one = &w[rest % w.len()];
            rest /= w.len();
            one
        }).collect();
        let f = free.iter().zip(&picked).rev().fold(equal.clone(), |f, (x, w)| Formula::Quant { exists: false, var: x.clone(), range: w.0.clone().map(Box::new), body: Box::new(f) });
        matches!(formulas::decide(&f, params), Some(Answer::Known(true, _))).then(|| picked.iter().map(|w| w.1.clone()).collect::<Vec<_>>().join("、"))
    })
}

/// ∀ と条件の下が等式 1 つの文か
fn equation(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists: false, body, .. } => equation(body),
        Formula::Implies(_, b) => equation(b),
        Formula::Chain(c) => c.rels.iter().all(|r| *r == Rel::Eq),
        _ => false,
    }
}

/// 書き直さない文の真偽
fn as_written(f: &Formula, params: &Params) -> Option<(Answer, Vec<String>)> {
    let reached = || crate::expand::reached_by(f, params);
    // 係数が 0 以上の漸化式の数列と、等比の数列の比べ（公比は無理数でもよい）
    if let Some((t, at)) = crate::expand::isolated(|| growth_bounds::decide(f, params)) {
        crate::expand::add_note(if t { growth_bounds::WHY } else { "項と等比の数列の値を、番号の順に比べました" });
        return Some((Answer::Known(t, at.into_iter().map(|(v, k)| (v, format!("= {k}"))).collect()), reached()));
    }
    // 漸化式の数列が、書いた式と同じこと
    if crate::expand::isolated(|| given_form::shown(f, params)) {
        crate::expand::add_note(given_form::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| endless_swap::shown(f, params)) {
        crate::expand::add_note(endless_swap::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 根の値を 2 つ比べる単調の文は、先に導関数の符号で（文書 36 の RG9）
    if let Some(t) = monotone::decide(f, params) {
        return Some((Answer::Known(t, Vec::new()), reached()));
    }
    // 減衰する振動 e^{αt}(b cos ωt + c sin ωt) の符号は、振幅と平均を比べて
    if let Some(t) = crate::expand::isolated(|| waves::decide(f, params)) {
        return Some((Answer::Known(t, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| signs::constant(f, params)) {
        crate::expand::add_note(signs::LEVEL);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| chained::proved(f, params)) {
        crate::expand::add_note(chained::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    let sure = !rounded_numbers(f);
    if sure && crate::expand::isolated(|| powers::shown(f, params)) {
        crate::expand::add_note("両辺を底の累乗の積に直すと、底ごとの指数が等しくなることを確かめました");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if sure && crate::expand::isolated(|| log_laws::shown(f, params)) {
        crate::expand::add_note(log_laws::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if sure && crate::expand::isolated(|| binomials::shown(f, params)) {
        crate::expand::add_note("二項係数を階乗に直した式が同じで、条件の下でどの二項係数も 0 ≤ 下の数 ≤ 上の数であることを確かめました");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 円周を等分した点の和は 0
    if let Some((t, shown)) = crate::expand::isolated(|| known(&turns::closed(f, params).filter(|_| sure)?, params)) {
        crate::expand::add_note("公比が 1 でない等比の和で、ちょうど 1 周の整数倍を回るので、和は 0");
        return Some((Answer::Known(t, shown), reached()));
    }
    // 対数の和と差だけの不等式は、対数の無い文で
    if let Some((t, shown)) = crate::expand::isolated(|| known(&logarithms::cleared(f, params).filter(|_| sure)?, params)) {
        crate::expand::add_note("対数の中がどれも正なので、対数の和を積の対数に直して比べました");
        return Some((Answer::Known(t, shown), reached()));
    }
    if let Some(found) = crate::expand::isolated(|| pierced::decide(f, params)) {
        crate::expand::add_note("抜いた点の両側の区間に分けて確かめました");
        return Some((found, reached()));
    }
    if crate::expand::isolated(|| orthant::shown(f, params)) {
        crate::expand::add_note("文字の大小の順ごとに、差を 0 以上の文字で書き直すと、どの項の係数も 0 以上になることを確かめました");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // べきの和の条件の下のべきの和（上限の値がちょうど分かる）
    if crate::expand::isolated(|| power_sums::decide(f, params)) == Some(true) {
        crate::expand::add_note(power_sums::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 相加相乗平均・ヘルダー・ミンコフスキーの形は、指数の文字を残したまま
    if let Some(why) = crate::expand::isolated(|| weighted::shown(f, params)) {
        crate::expand::add_note(why);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 指数の文字などで長くなる文は、簡単な点の反例を先に
    if weighted::read(f).is_some_and(|p| p.letters.len() >= 5) && calculus::transcendental(f) {
        if let Some(at) = crate::expand::isolated(|| triangles::missed(f, params)) {
            return Some((Answer::Known(false, at), reached()));
        }
    }
    if crate::expand::isolated(|| weighted::out_of_reach(f, params)) {
        crate::expand::add_note("相加相乗平均の不等式から、その値には届きません");
        return Some((Answer::Known(false, Vec::new()), reached()));
    }
    // 0 以上の 2 つの数の、指数・対数・逆正接の不等式は、縁と導関数で
    if crate::expand::isolated(|| quadrant::shown(f, params)) {
        crate::expand::add_note("片方が 0 の所での値と、導関数の符号から確かめました");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| crate::limits_state::each_letter::shown(f, params)) {
        crate::expand::add_note("積分を、文字を残した式で計算しました");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if multiples::shown(f, params) {
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 約数の和と乗法的関数の等式は、素数べきでの値で（番号を 1 つずつ入れる道は長い）
    if arithmetic::holds(f, &|need| holds(&with_core(f, &need), params) == Some(true), params) {
        crate::expand::add_note(PRIME_POWERS);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if let Some(why) = arithmetic::power_one(f, params) {
        crate::expand::add_note(why);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 飛び飛びの番号の数列の文（帰納法が読めない F_{2n}）は、番号を 1 つずつ入れる長い道より先に
    if recurring::skips(f) {
        if let Some((t, at, why)) = crate::expand::isolated(|| recurring::decide(f, params)) {
            crate::expand::add_note(why);
            return Some((Answer::Known(t, at.into_iter().map(|(v, k)| (v, format!("= {k}"))).collect()), reached()));
        }
    }
    // 前の項だけで決まる数列の限り・単調（√(2 + a_n) < 2。値を追うと、丸めで 2 になる）
    if crate::expand::isolated(|| orbits::holds(f, params)) {
        crate::expand::add_note(orbits::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| open_cells::decide(f, params)) == Some(true) {
        crate::expand::add_note(open_cells::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    if crate::expand::isolated(|| curves::decide(f, params)) == Some(true) {
        crate::expand::add_note(curves::WHY);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 項の全部が、限りの片側の区間に入る
    if crate::expand::isolated(|| settling::beside(f, params)) {
        crate::expand::add_note("漸化式の右辺が中へ写す区間に、項が全部入ることから");
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    // 同じ形の数列の有界
    if let Some((t, why)) = crate::expand::isolated(|| settling::bounded(f, params)) {
        crate::expand::add_note(&why);
        return Some((Answer::Known(t, Vec::new()), reached()));
    }
    // 範囲つきの恒等式も、反例を探す前に
    let ahead = formulas::decide(f, params);
    if let Some(Answer::Known(true, shown)) = ahead {
        return Some((Answer::Known(true, shown), reached()));
    }
    if let (Some(Answer::Known(false, _)), Some(at)) = (&ahead, formulas::missed(f, params)) {
        return Some((Answer::Known(false, at), reached()));
    }
    // 指数・三角関数を含む、関数の性質の文は、代数の道（決められないと分かるまで長い）より先に、微積分の定理で。
    // 偽は、反例を見せられる今までの道を先に
    let transcendental = calculus::transcendental(f);
    if transcendental || limit_forms::powers(f) {
        // 極限の定義の文は、極限の正確な値で
        if let Some(known) = limit_forms::decide(f, params) {
            return Some((known, reached()));
        }
        // 文字を残した定義の文は、文字を残した極限で
        if let Some(known @ Answer::Known(..)) = letter_limits::tails(f, params).and_then(|g| formulas::decide(&g, params)) {
            crate::expand::add_note(letter_limits::TAILS);
            return Some((known, reached()));
        }
    }
    if transcendental {
        if let Some(r) = crossing::single(f, params) {
            crate::expand::add_note(&r.why);
            return Some((Answer::Known(r.truth, r.shown.into_iter().map(|(v, at)| (v, told(&at))).collect()), reached()));
        }
        let shown = crate::expand::isolated(|| calculus::decide(f, params)).filter(|r| r.truth || !r.shown.is_empty());
        if let Some(r) = shown {
            crate::expand::add_note(r.why);
            return Some((Answer::Known(r.truth, r.shown), reached()));
        }
    }
    // 指数の対数の入った 1 文字の等式 ln(e^x)/ln 2 = x は、代数の道が長いので、簡単な点の反例を先に
    if transcendental && matches!(f, Formula::Quant { exists: false, body, .. } if matches!(&**body, Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs.iter().any(|e| crate::expand::isolated(|| crate::expand::expand(e, params)).is_ok_and(|e| logs_of_powers(&e))))) {
        if let Some(at) = crate::expand::isolated(|| triangles::missed(f, params)) {
            return Some((Answer::Known(false, at), reached()));
        }
    }
    // 並べた整数だけを動く文の中の Σ・Π は、値を入れて展開してから（検算 qa9）
    let linear = || {
        let known = crate::expand::isolated(|| presburger::decide(f, params))?;
        crate::expand::add_note("1 次式と整数の条件（床・余りも）だけの文なので、変数を 1 つずつ消して決めました");
        Some(known)
    };
    // 指数・三角関数や絶対値のある 2 文字以上の文は、下の一般の道が長いので、簡単な点の反例と、絶対値の和の場合分けを先に
    if calculus::transcendental(f) && matches!(f, Formula::Quant { exists: false, body, .. } if matches!(**body, Formula::Quant { exists: false, .. })) {
        if let Some(at) = crate::expand::isolated(|| triangles::missed(f, params)) {
            return Some((Answer::Known(false, at), reached()));
        }
        if crate::expand::isolated(|| triangles::shown(f, params)) {
            crate::expand::add_note(THREE_LENGTHS);
            return Some((Answer::Known(true, Vec::new()), reached()));
        }
    }
    if triangles::quotient(f) && crate::expand::isolated(|| triangles::shown(f, params)) {
        crate::expand::add_note(THREE_LENGTHS);
        return Some((Answer::Known(true, Vec::new()), reached()));
    }
    let Some(found) = remembered(f, params) else {
        let (t, shown) = linear().or_else(|| whole_points::listed(f, params)).or_else(|| crate::expand::isolated(|| each::listed(f, params)))?;
        return Some((Answer::Known(t, shown), reached()));
    };
    let settled = matches!(found.answer, Answer::Known(..));
    // 整数の文の最大公約数・余りは、互除法と周期で（文書 36 の RG9）
    let answer = match found.answer {
        Answer::Open { .. } => match residues::decide(f, params).or_else(linear) {
            Some((t, shown)) => Answer::Known(t, shown),
            None => match periodic::decide(f, params).or_else(|| subgroups::decide(f, params)).or_else(|| nowhere(f, params)).or_else(|| convex::decide(f, params)) {
                Some(t) => Answer::Known(t, Vec::new()),
                // 最後に、書き並べた集合の元を 1 つずつ入れて、厳密値の道で
                None => multiples::decide(f, params)
                    // 2 次形式の符号・関数の一次独立
                    .or_else(|| crate::expand::isolated(|| linear_forms::decide(f, params)).map(|t| Answer::Known(t, Vec::new())))
                    .or_else(|| crate::expand::isolated(|| each::decide(f, params)).map(|(t, shown)| Answer::Known(t, shown)))
                    .or_else(|| crate::expand::isolated(|| each::listed(f, params)).map(|(t, shown)| Answer::Known(t, shown)))
                    // 平方でない d のペル方程式
                    .or_else(|| {
                        let (t, shown) = crate::expand::isolated(|| pell::decide(f, params))?;
                        crate::expand::add_note(pell::WHY);
                        Some(Answer::Known(t, shown))
                    })
                    // 番号を動く文字のある、べきの恒等式
                    .or_else(|| formulas::counted(f, params).then(|| Answer::Known(true, Vec::new())))
                    // 1 変数の不等式は、差の下限を臨界点と端で
                    .or_else(|| {
                        crate::expand::isolated(|| peaks::shown(f, params)).then(|| {
                            crate::expand::add_note("両辺の差の下限を、導関数の零点と端での値から求めました");
                            Answer::Known(true, Vec::new())
                        })
                    })
                    .or_else(|| {
                        let (var, at) = crate::expand::isolated(|| peaks::touched(f, params))?;
                        crate::expand::add_note("その点で両辺がちょうど等しくなります（差の下限を、導関数の零点と端での値から求めました）");
                        Some(Answer::Known(false, vec![(var, told(&Given::Exact(at)))]))
                    })
                    // 素数を動く文は、余りの類で
                    .or_else(|| {
                        let t = crate::expand::isolated(|| primes::decide(f, params))?;
                        crate::expand::add_note("小さい素数は 1 つずつ、大きい素数は余りの類（法と互いに素な余り）ごとに確かめました");
                        Some(Answer::Known(t, Vec::new()))
                    })
                    // 漸化式で決まる数列の等式は、はじめの何項かで（検算 q10）
                    .or_else(|| {
                        let (t, at, why) = crate::expand::isolated(|| recurring::decide(f, params))?;
                        crate::expand::add_note(why);
                        Some(Answer::Known(t, at.into_iter().map(|(v, k)| (v, format!("= {k}"))).collect()))
                    })
                    // 線形の漸化式の数列の不等式は、一般項のいちばん大きい項で
                    .or_else(|| {
                        let (t, at) = crate::expand::isolated(|| general_terms::decide(f, params))?;
                        crate::expand::add_note(general_terms::WHY);
                        Some(Answer::Known(t, at.into_iter().map(|(v, k)| (v, format!("= {k}"))).collect()))
                    })
                    // 三角不等式の形は、絶対値を 2 つの和に分けて。根号のある式の反例は、簡単な点で
                    .or_else(|| {
                        crate::expand::isolated(|| triangles::shown(f, params)).then(|| {
                            crate::expand::add_note(THREE_LENGTHS);
                            Answer::Known(true, Vec::new())
                        })
                    })
                    .or_else(|| crate::expand::isolated(|| triangles::missed(f, params)).map(|at| Answer::Known(false, at)))
                    // 限られた区間の不等式は、区間を分けて
                    .or_else(|| {
                        crate::expand::isolated(|| compact::holds(f, params)).then(|| {
                            crate::expand::add_note("区間を小さく分けて、丸めを入れた計算で、どこでも符号が決まることを確かめました");
                            Answer::Known(true, Vec::new())
                        })
                    })
                    // 単調・単射・凸・連続・全射・周期を定義のまま書いた文は、微積分の定理で
                    .or_else(|| {
                        let found = crate::expand::isolated(|| calculus::decide(f, params))?;
                        crate::expand::add_note(found.why);
                        Some(Answer::Known(found.truth, found.shown))
                    })
                    // 1 変数の不等式は、差の零点を漏れなく出して、間の符号で
                    .or_else(|| {
                        let (var, (truth, at), why) = crate::expand::isolated(|| signs::decide(f, params))?;
                        crate::expand::add_note(why);
                        Some(Answer::Known(truth, at.map(|x| (var, told(&Given::Near(x)))).into_iter().collect()))
                    })
                    // 解を式で書けない方程式は、中間値の定理で
                    .or_else(|| {
                        let found = crossing::decide(f, params)?;
                        crate::expand::add_note(&found.why);
                        Some(Answer::Known(found.truth, found.shown.into_iter().map(|(v, at)| (v, told(&at))).collect()))
                    })
                    .or_else(|| {
                        if calculus::transcendental(f) {
                            return None;
                        }
                        let found = crate::expand::isolated(|| instances::decide(f, params))?;
                        crate::expand::add_note(&found.why);
                        Some(Answer::Known(found.truth, found.shown))
                    })
                    // 商・位数の定義のままの文（E ∈ ℤ・1 次式の整数倍の和）
                    .or_else(|| crate::expand::isolated(|| whole::decide(f, params)))
                    // 範囲が有限と言える整数の文は、点を全部調べて（検算 qa9）
                    .or_else(|| crate::expand::isolated(|| whole_points::decide(f)).map(|(t, shown)| Answer::Known(t, shown)))
                    .or_else(|| crate::expand::isolated(|| whole_points::near_zero(f, params)).map(|(t, shown)| Answer::Known(t, shown)))
                    .or_else(|| whole_points::pieces(f, params).map(|t| Answer::Known(t, Vec::new())))
                    // 十分先の番号での文の (−1)ⁿ は、偶数と奇数に分けて
                    .or_else(|| crate::expand::isolated(|| tails::decide(f, params)))
                    // 極限の定義の文は、極限の正確な値で
                    .or_else(|| limit_forms::decide(f, params))
                    // 十分先の番号で成り立つ文は、小さい初めの番号を入れて
                    .or_else(|| {
                        let (var, k) = crate::expand::isolated(|| from_some_point(f, params))?;
                        Some(Answer::Known(true, vec![(var, format!("= {k}"))]))
                    })
                    // 反例の見つからなかった、べきの和・曲線の上の不等式と、楕円体の上の 2 次形式
                    .or_else(|| {
                        let t = crate::expand::isolated(|| power_sums::decide(f, params).or_else(|| curves::decide(f, params)))?;
                        Some(Answer::Known(t, Vec::new()))
                    })
                    .or_else(|| {
                        let t = crate::expand::isolated(|| quadratic_balls::decide(f, params))?;
                        crate::expand::add_note(quadratic_balls::WHY);
                        Some(Answer::Known(t, Vec::new()))
                    })
                    // 条件で書いた関係 (x,y)∈R は、条件に開いてから
                    .or_else(|| {
                        let open = memberships::unfolded(f)?;
                        decide(&open, params).map(|a| a.0).filter(|a| matches!(a, Answer::Known(..)))
                    })
                    .or(ahead)
                    .unwrap_or(found.answer),
            },
        },
        known => known,
    };
    let used = if settled || !matches!(answer, Answer::Known(..)) { found.used } else { reached() };
    Some((answer, used))
}

/// 値の範囲だけで空と決まる集合（$\{(x,y)\mid(x^2+y^2-1)^2=-0.1\}$）の上の量化: ∃ は偽、∀ は真
fn nowhere(f: &Formula, params: &Params) -> Option<bool> {
    match f {
        Formula::Not(a) => nowhere(a, params).map(|t| !t),
        Formula::Quant { exists, var, range: Some(s), body } => {
            if crate::claim::vacant(s, params) {
                return Some(!exists);
            }
            // 「S の元がある」だけの文は、成分が 0・±1 の点を入れてみる
            let bare = matches!(&**body, Formula::In(Expr::Var(v), t) if v == var && *t == **s);
            (*exists && bare && simple_point(s, params)).then_some(true)
        }
        _ => None,
    }
}

/// 成分が 0・±1 の点のどれかが、正確な計算で集合に入るか
fn simple_point(s: &SetE, params: &Params) -> bool {
    let lookup = crate::expand::set_def;
    let Ok(dim @ 1..=3) = crate::logic::arity(s, &lookup) else { return false };
    let number = |k: usize| match k {
        0 => Expr::Num(0.0),
        1 => Expr::Num(1.0),
        _ => Expr::Neg(Box::new(Expr::Num(1.0))),
    };
    (0..3usize.pow(dim as u32)).any(|n| {
        let mut p: Vec<Expr> = (0..dim).map(|k| number(n / 3usize.pow(k as u32) % 3)).collect();
        let at = if dim == 1 { p.remove(0) } else { Expr::Tuple(p) };
        crate::logic::member(&at, s, &lookup).is_ok_and(|f| holds(&f, params) == Some(true))
    })
}

/// 証拠の値（文書 33 の TS2）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Given {
    /// 正確に書ける値（点なら組）
    Exact(Expr),
    /// 近い値（無理数の根）
    Near(f64),
    /// 部分集合を動く変数の値
    Set(SetE),
}

/// 量化 1 つと、入れる値
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Step {
    pub exists: bool,
    pub var: String,
    pub range: Option<SetE>,
    /// 向きが答えと逆の量化（偽の文の ∃）から内側は、選ぶ値が無い
    pub value: Option<Given>,
}

/// 文の答えと、外側から順の量化に入れる値
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Evidence {
    pub truth: bool,
    pub steps: Vec<Step>,
    /// 値を全部入れた後の中身。値の無い量化は残る
    pub body: Formula,
}

/// 文の答えと、その証拠の値（真の ∃・偽の ∀）。`fixed` は利用者が決めた値で、残りの量化は答えの側が選ぶ:
/// 偽の $\forall\varepsilon\exists\delta\forall x$ に $\varepsilon=1,\ \delta=\frac1{10}$ を入れれば、外れる $x$ が返る。
/// 決められない文・範囲の外の値は None
pub(crate) fn explain(f: &Formula, params: &Params, fixed: &[(String, f64)]) -> Option<Evidence> {
    let fixed: Vec<(String, Expr)> = fixed.iter().map(|(n, v)| (n.clone(), Expr::Num(*v))).collect();
    explain_at(f, params, &fixed)
}

/// 決めた値が式（$\frac52$・点の組）の [`explain`]
pub(crate) fn explain_at(f: &Formula, params: &Params, fixed: &[(String, Expr)]) -> Option<Evidence> {
    let placed = closed::values(&place(f, params, fixed)?, params).0;
    let known = remembered(&placed, params)?;
    let Answer::Known(truth, _) = known.answer else { return None };
    let (found, body) = walk(&placed, truth, params, &known.given);
    let mut found = found.into_iter();
    let mut steps = Vec::new();
    let mut g = match f {
        Formula::And(v) if truth && v.len() == 2 => &v[0],
        f => f,
    };
    while let Formula::Quant { exists, var, range, body } = g {
        let value = match fixed.iter().find(|(n, _)| n == var) {
            Some((_, v)) => Some(Given::Exact(v.clone())),
            None => found.next().map(|(_, v)| v),
        };
        steps.push(Step { exists: *exists, var: var.clone(), range: range.as_deref().cloned(), value });
        g = body;
    }
    Some(Evidence { truth, steps, body })
}

/// 決めた値を、その名前の量化に入れた文。範囲に入らない値なら None
fn place(f: &Formula, params: &Params, fixed: &[(String, Expr)]) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return Some(f.clone()) };
    let Some((_, v)) = fixed.iter().find(|(n, _)| n == var) else {
        return Some(Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(place(body, params, fixed)?) });
    };
    if let Some(s) = range {
        if attempt(&Formula::In(v.clone(), (**s).clone()), params, TRY_WORK, &[true, false])?.truth != Some(true) {
            return None;
        }
    }
    place(&fill(body, var, v), params, fixed)
}

/// 答え 1 つと、そのとき分かったもの
#[derive(Clone)]
struct Settled {
    answer: Answer,
    used: Vec<String>,
    /// 数を入れて決まったときの、外側の量化の値
    given: Vec<(String, Given)>,
    /// 足した注と、使った定義・スライダー（覚えた答えを出すときも同じにする）
    notes: Vec<String>,
    defs: Vec<String>,
    sliders: Vec<String>,
}

/// 覚えておく答えの数
const KEPT: usize = 16;

thread_local! {
    /// 絵と答えで同じ文を 2 回調べない（鍵は、文・スライダーの値・定義）
    static SETTLED: std::cell::RefCell<Vec<(String, Option<Settled>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 同じ文の答えを覚えている [`resolve`]
fn remembered(f: &Formula, params: &Params) -> Option<Settled> {
    let reached = crate::expand::reached_by(f, params);
    let (exact, slid) = closed::values(f, params);
    let f = &exact;
    // 式で書いたスライダーは、小数の値が同じでも、式が違えば別の数
    let mut names = Vec::new();
    f.collect_vars(&mut names);
    let written: Vec<Option<Expr>> = names.iter().filter(|n| params.contains_key(*n)).map(|n| closed::slider(n, params)).collect();
    let key = crate::timing::digest(&[&"judge", &algebra::cap(), f, params, &written, &slid, &crate::expand::current_defs()]);
    let old = SETTLED.with(|m| m.borrow().iter().find(|(k, _)| *k == key).map(|(_, s)| s.clone()));
    if let Some(old) = old {
        if let Some(s) = &old {
            s.notes.iter().for_each(|n| crate::expand::add_note(n));
            s.defs.iter().for_each(|n| crate::expand::note_used(n));
            crate::expand::note_params(&s.sliders);
        }
        return old;
    }
    let before = crate::expand::notes();
    let out = resolve(f, params).map(|mut s| {
        slid.into_iter().chain(reached).for_each(|n| if !s.used.contains(&n) { s.used.push(n) });
        s
    });
    let out = out.map(|s| Settled {
        notes: crate::expand::notes().into_iter().filter(|n| !before.contains(n)).collect(),
        defs: crate::expand::used(),
        sliders: crate::expand::used_params(),
        ..s
    });
    SETTLED.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= KEPT {
            m.remove(0);
        }
        m.push((key, out.clone()));
    });
    out
}

const FOLDED: &str = "和を部分分数に分け、隣どうしで消した形で確かめた";

/// [`arithmetic::same`] で示したときの注
pub(crate) const PRIME_POWERS: &str = "両辺とも乗法的関数（互いに素な m, n で f(mn) = f(m)f(n)）の和なので、素数べき pᵃ での値を比べて確かめた";

/// [`creative::proved`] で示したときの注
pub(crate) const CLIMBED: &str = "番号を 1 増やしたときの、和の漸化式を見つけて確かめた（初めの番号で等しく、次の番号でも等しい）";
/// [`creative::same`] で示したときの注
const FACTORIALS: &str = "共通の階乗でくくると、残りが多項式の恒等式になることで確かめた";

/// 整数だけの範囲か
fn integers_only(s: &SetE) -> bool {
    match s {
        SetE::Numbers(c) => matches!(c, 'ℕ' | 'ℤ'),
        SetE::Inter(a, b) => integers_only(a) || integers_only(b),
        SetE::Diff(a, _) => integers_only(a),
        _ => false,
    }
}

/// 書いた値そのものと言えない数（倍精度に収まらない整数など）が入っているか。式の形だけを比べる道は、この文を受けない
fn rounded_numbers(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Num(v) if !v.is_infinite() && crate::expand::clipped_number(*v)));
        None
    });
    found.get()
}

/// ∀ と条件の下の、いちばん中の文を `new` に替える
fn with_core(f: &Formula, new: &Formula) -> Formula {
    match f {
        Formula::Quant { exists: false, var, range, body } => Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(with_core(body, new)) },
        Formula::Implies(a, b) => Formula::Implies(a.clone(), Box::new(with_core(b, new))),
        _ => new.clone(),
    }
}

/// 和の記号があるか
fn sums_in(f: &Formula) -> bool {
    let hit = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        hit.set(hit.get() || matches!(e, Expr::Binder { op, .. } if op == "sum"));
        None
    });
    hit.get()
}

/// $\forall n\in\mathbb N\ \sum_{k=0}^n\binom nk=2^n$: 番号と実数を動く ∀ の中の、和の等式
fn summed(f: &Formula, params: &Params) -> bool {
    let (mut free, mut whole) = (Vec::new(), Vec::new());
    // 番号の範囲の、下の端
    let mut first = f64::NEG_INFINITY;
    let mut now = f;
    loop {
        match now {
            Formula::Quant { exists: false, var, range, body } => {
                match range.as_deref() {
                    None | Some(SetE::Numbers('ℝ') | SetE::Interval { .. }) => {}
                    Some(r) if integers_only(r) => {
                        whole.push(var.clone());
                        first = match r {
                            SetE::Numbers('ℕ') => 1.0,
                            SetE::Inter(_, b) => if let SetE::Interval { lo: Expr::Num(v), .. } = &**b { *v } else { f64::NEG_INFINITY },
                            _ => f64::NEG_INFINITY,
                        };
                    }
                    _ => return false,
                }
                if free.contains(var) || crate::expand::is_defined(var) {
                    return false;
                }
                free.push(var.clone());
                now = body;
            }
            Formula::Implies(_, b) => now = b,
            Formula::Chain(c) if c.exprs.len() >= 2 && c.rels.iter().all(|r| *r == Rel::Eq) => {
                let sides: Vec<Expr> = c.exprs.iter().map(induction::opened).collect();
                let sure = |need: Formula| holds(&with_core(f, &need), params) == Some(true);
                return sides.windows(2).all(|p| {
                    creative::same(&p[0], &p[1], &free, &whole, &sure, params)
                        || stirling::same(&p[0], &p[1], &whole, &sure, params)
                        || climbing::proved(&p[0], &p[1], &free, &whole, &sure, params)
                        || creative::proved(&p[0], &p[1], &free, &whole, true, &sure, params).is_some_and(|p| p.needs.is_empty())
                        || two_sums::proved(&p[0], &p[1], &free, &whole, first, &sure, params)
                        || past_the_end(f, &p[0], &p[1], &free, &whole, params)
                        || term_by_term(f, &p[0], &p[1], &free, &whole, params)
                });
            }
            _ => return false,
        }
    }
}

/// 番号の範囲が同じ和どうしの等式 $\sum_{k=0}^n(-1)^k\binom nk(n-k)!=n!\sum_{k=0}^n\frac{(-1)^k}{k!}$: 外の因子を中に入れて、項ごとに同じか。
/// 二項係数は、番号の範囲で $0\le k\le n$ なら階乗の比に
fn term_by_term(f: &Formula, a: &Expr, b: &Expr, free: &[String], whole: &[String], params: &Params) -> bool {
    // 因子を掛けた和 1 つだけの辺
    fn lone(e: &Expr) -> Option<(String, Vec<Expr>, Expr)> {
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let with = |(v, args, body): (String, Vec<Expr>, Expr), c: &Expr, f: &dyn Fn(Expr) -> Expr| (!c.uses_var(&v)).then(|| (v, args, f(body)));
        match e {
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && args[1].infinity_sign().is_none() => Some((var.clone(), args.clone(), (**body).clone())),
            Expr::Neg(a) => lone(a).map(|(v, args, b)| (v, args, Expr::Neg(Box::new(b)))),
            Expr::Bin(BinOp::Mul, a, b) => match (lone(a), lone(b)) {
                (Some(s), None) => with(s, b, &|t| bin(BinOp::Mul, t, (**b).clone())),
                (None, Some(s)) => with(s, a, &|t| bin(BinOp::Mul, (**a).clone(), t)),
                _ => None,
            },
            Expr::Bin(BinOp::Div, a, b) => with(lone(a)?, b, &|t| bin(BinOp::Div, t, (**b).clone())),
            _ => None,
        }
    }
    let (Some((k, ends, p)), Some((j, others, q))) = (lone(a), lone(b)) else { return false };
    if ends != others || free.contains(&k) || crate::expand::is_defined(&k) {
        return false;
    }
    let q = q.substitute(&|v| (v == j).then(|| Expr::Var(k.clone())));
    let range = SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: ends[0].clone(), hi: ends[1].clone(), lo_open: false, hi_open: false }));
    let sure = |low: Expr, high: Expr| {
        let need = Formula::Chain(crate::parser::Chain { exprs: vec![low, high], rels: vec![Rel::Le], pos: vec![0; 2] });
        holds(&with_core(f, &Formula::Quant { exists: false, var: k.clone(), range: Some(Box::new(range.clone())), body: Box::new(need) }), params) == Some(true)
    };
    let factorial = |e: Expr| Expr::Call(crate::functions::Func::Gamma, vec![Expr::Bin(BinOp::Add, Box::new(e), Box::new(Expr::Num(1.0)))]);
    let open = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Call(crate::functions::Func::NCr, v) if v[0].uses_var(&k) || v[1].uses_var(&k) => (sure(Expr::Num(0.0), v[1].clone()) && sure(v[1].clone(), v[0].clone())).then(|| {
                let rest = factorial(Expr::Bin(BinOp::Sub, Box::new(v[0].clone()), Box::new(v[1].clone())));
                Expr::Bin(BinOp::Div, Box::new(factorial(v[0].clone())), Box::new(Expr::Bin(BinOp::Mul, Box::new(factorial(v[1].clone())), Box::new(rest))))
            }),
            _ => None,
        })
    };
    let with = |v: &[String]| v.iter().cloned().chain([k.clone()]).collect::<Vec<_>>();
    crate::discrete::letters::proved(&open(&p), &open(&q), &with(free), &with(whole), params)
}

/// 下の端が上の端を越えることのある和の等式 $\sum_{k=r}^n\binom kr=\binom{n+1}{r+1}$: 端の順のとおりの番号と、和が空の番号に分けて
fn past_the_end(f: &Formula, a: &Expr, b: &Expr, free: &[String], whole: &[String], params: &Params) -> bool {
    let Some(sum) = creative::only_sum(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())), whole) else { return false };
    let Expr::Binder { args, .. } = &sum else { return false };
    let order = |rel| Formula::Chain(crate::parser::Chain { exprs: vec![args[0].clone(), args[1].clone()], rels: vec![rel], pos: vec![0; 2] });
    let under = |given: Formula| move |need: Formula| holds(&with_core(f, &Formula::Implies(Box::new(given.clone()), Box::new(need))), params) == Some(true);
    let (inside, outside) = (under(order(Rel::Le)), under(order(Rel::Gt)));
    if !creative::proved(a, b, free, whole, true, &inside, params).is_some_and(|p| p.needs.is_empty()) {
        return false;
    }
    // 空の和は 0。C(n, k) は、0 ≤ n < k なら 0
    let empty = |e: &Expr| {
        e.rewrite(&|x| match x {
            x if *x == sum => Some(Expr::Num(0.0)),
            Expr::Call(crate::functions::Func::NCr, v) => {
                let below = |a: &Expr, rel, b: &Expr| outside(Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![rel], pos: vec![0; 2] }));
                (below(&v[0], Rel::Lt, &v[1]) && below(&Expr::Num(0.0), Rel::Le, &v[0])).then_some(Expr::Num(0.0))
            }
            _ => None,
        })
    };
    crate::discrete::letters::proved(&empty(a), &empty(b), free, whole, params)
}

fn resolve(f: &Formula, params: &Params) -> Option<Settled> {
    // 軽い調べ方 → 数を入れる → 全部の不等式を使う調べ方
    let first = attempt(f, params, QUICK_WORK, &[true])?;
    // 数を入れて決めたときも、文の中のスライダーを書く
    let mut used = first.used;
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.into_iter().filter(|v| params.contains_key(v)).for_each(|v| if !used.contains(&v) { used.push(v) });
    let sums = if first.truth.is_none() { closed::sums(f, false, params) } else { None };
    // たたみ込めない和は、比べる和ではさむ。閉じた形になる和は、下の道で
    if first.truth.is_none() && sums.is_none() {
        if let Some(s) = sandwich::decide(f, params) {
            // 帰納法で決まる文は、その説明で
            crate::expand::add_note(&s.note);
            let given: Vec<(String, Given)> = s.at.map(|m| (s.var, Given::Exact(Expr::Num(m as f64)))).into_iter().collect();
            let shown = given.iter().map(|(n, v)| (n.clone(), told(v))).collect();
            return Some(Settled { answer: Answer::Known(s.truth, shown), used, given, notes: Vec::new(), defs: Vec::new(), sliders: Vec::new() });
        }
    }
    let mut search = Search { params, left: TRY_TOTAL, tried: 0, holds: 0 };
    let truth = first
        .truth
        .map(|t| (t, Vec::new()))
        // 番号の入った和・漸化式の項は、帰納法で（文書 33 の TI16）
        .or_else(|| {
            let g = induction::by_induction(f, params)?;
            let sure = attempt(&g, params, WORK, &[true, false])?.truth == Some(true);
            sure.then(|| {
                crate::expand::add_note("帰納法で確かめた: 初めの番号で成り立ち、n で成り立てば n + 1 でも成り立つ");
                (true, Vec::new())
            })
        })
        // 端が番号の和を、たたみ込んだ閉じた形で。偽なら、まず小さい反例を探す
        .or_else(|| {
            let sure = attempt(sums.as_ref()?, params, QUICK_WORK, &[true])?.truth == Some(true);
            sure.then(|| {
                crate::expand::add_note(FOLDED);
                (true, Vec::new())
            })
        })
        .or_else(|| search.look(f))
        // 和の 2 乗や積は、多項式の和も閉じた形にしてから
        .or_else(|| {
            let sure = attempt(&closed::sums(f, true, params)?, params, WORK, &[true, false])?.truth == Some(true);
            sure.then(|| {
                crate::expand::add_note("和を、端の番号の式に直して確かめた");
                (true, Vec::new())
            })
        })
        // 二項係数の和などの等式は、番号の漸化式で。階乗だけの等式は、共通の階乗でくくって
        .or_else(|| {
            summed(f, params).then(|| {
                crate::expand::add_note(if sums_in(f) { CLIMBED } else { FACTORIALS });
                (true, Vec::new())
            })
        })
        .or_else(|| {
            // 初めの軽い調べ方と同じ計算にしかならないなら、もう一度はしない
            if let Some(cost) = first.same {
                cost.again();
                return None;
            }
            attempt(f, params, WORK, &[false])?.truth.map(|t| (t, Vec::new()))
        });
    if truth.is_none() {
        let settled = sums.and_then(|g| resolve(&g, params)).filter(|s| matches!(s.answer, Answer::Known(..)));
        if let Some(s) = settled {
            crate::expand::add_note(FOLDED);
            return Some(s);
        }
    }
    let (answer, given) = match truth {
        Some((t, given)) => {
            let given = if given.is_empty() { walk(f, t, params, &[]).0 } else { given };
            (Answer::Known(t, given.iter().map(|(n, v)| (n.clone(), told(v))).collect()), given)
        }
        None => {
            let all = search.tried > 0 && search.tried == search.holds && only_all(f);
            (Answer::Open { tried: if all { search.tried } else { 0 } }, Vec::new())
        }
    };
    Some(Settled { answer, used, given, notes: Vec::new(), defs: Vec::new(), sliders: Vec::new() })
}

/// 条件が d ∣ N（N は 0 でない数）を含むときの、N の約数の全部（正と負。文書 33 の TI13）
pub(crate) fn divisors(cond: &Formula, d: &str, params: &Params) -> Option<Vec<f64>> {
    Builder::new(params).divisors(true, d, cond)?.into_iter().map(|e| if let Expr::Num(v) = e { Some(v) } else { None }).collect()
}

/// 集合の上限・下限・最大・最小（`op` は `supof` など）が、ちょうど `value` か。決められなければ None
pub(crate) fn is_extreme(op: &str, set: &SetE, value: &Expr, params: &Params) -> Option<bool> {
    match decide(&extreme(op, set, value), params)?.0 {
        Answer::Known(t, _) => Some(t),
        Answer::Open { .. } => None,
    }
}

/// [`is_extreme`] を、1 回の仕事を [`TRY_WORK`] までにして
pub(crate) fn extreme_tried(op: &str, set: &SetE, value: &Expr, params: &Params) -> Option<bool> {
    algebra::capped(TRY_WORK, || is_extreme(op, set, value, params))
}

/// 数の式の値（分数に決まるとき）
pub(crate) fn rational(e: &Expr) -> Option<Rat> {
    algebra::within(QUICK_WORK, || Ok(Builder::new(&Params::default()).rational(e))).ok().flatten()
}

/// 行の文字 `text` を読んだ式 `e` の、f64 に収まらない数を、書いてある桁に戻す。どの桁か分からなければ None
pub(crate) fn with_digits(text: &str, e: &Expr) -> Option<Expr> {
    literal::restored_expr(text, e)
}

/// 文の真偽だけを、軽い調べ方で。決められなければ None
pub(crate) fn holds(f: &Formula, params: &Params) -> Option<bool> {
    attempt(f, params, QUICK_WORK, &[true])?.truth
}

/// 文の真偽（数を入れる調べ方も使う）。決められなければ None
pub(crate) fn truth(f: &Formula, params: &Params) -> Option<bool> {
    // 0 でない数を割り切る整数だけを調べればよい文は、点を全部調べるのが速い
    if whole_points::divides(f) {
        if let Some((t, _)) = crate::expand::isolated(|| whole_points::decide(f)) {
            return Some(t);
        }
    }
    match decide(f, params)?.0 {
        Answer::Known(t, _) => Some(t),
        Answer::Open { .. } => None,
    }
}

/// [`truth`] を、1 回の仕事を [`TRY_WORK`] までにして。ほかの道で決まらなかった行の、最後の試し（長く待たせない）
pub(crate) fn tried(f: &Formula, params: &Params) -> Option<bool> {
    // 平面の多項式の不等式の「ならば」は、次数によらず
    crate::expand::isolated(|| open_cells::decide(f, params)).filter(|t| *t).or_else(|| algebra::capped(TRY_WORK, || truth(f, params)))
}

/// 文の真偽と、例・反例（名前と「= 値」）。決められなければ None
pub(crate) fn known(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    match decide(f, params)?.0 {
        Answer::Known(t, at) => Some((t, at)),
        Answer::Open { .. } => None,
    }
}

/// 数の式の、分数の値（決まるとき）
pub(crate) fn fraction_of(e: &Expr, params: &Params) -> Option<crate::exact::num::Rat> {
    Builder::new(params).rational(e)
}

/// 漸化式で決まる数列の、どの番号でもの等式の真偽（[`recurring`]）
pub(crate) fn sequence_claim(f: &Formula, params: &Params) -> Option<bool> {
    recurring::decide(f, params).map(|d| d.0).or_else(|| given_form::shown(f, params).then_some(true)).or_else(|| {
        // n で成り立てば n + 1 でも成り立つ（無理数の公比の一般項）
        let step = induction::by_induction(f, params)?;
        matches!(decide(&step, params)?.0, Answer::Known(true, _)).then_some(true)
    }).or_else(|| given_form::kept(f, params).then_some(true))
}

/// 自作の関数の呼び出しと、番号の式で決まる数列の項を開いた式
pub(crate) fn opened_terms(e: &Expr) -> Expr {
    induction::opened(e)
}

/// 床・天井の等式の ∀ の文 `text` が真と示せるか
pub(crate) fn floors_everywhere(text: &str, params: &Params) -> bool {
    let Ok(f) = crate::parser::parse_formula(text, &crate::expand::names()) else { return false };
    match whole_rules::floors(&f, params) {
        Some((t, _)) => t,
        None => known(&f, params).is_some_and(|k| k.0),
    }
}

/// 小さい番号の中に反例があるか（整数の文字の ∀ の文）
pub(crate) fn refuted_small(f: &Formula, params: &Params) -> bool {
    prime_powers::refuted(f, params).is_some()
}

/// 番号の式 cn + d の (c, d)
pub(crate) fn index_form(e: &Expr, n: &str) -> Option<(i64, i64)> {
    induction::linear(e, n)
}

/// 漸化式だけで決まる項の、分数の値
pub(crate) fn term(name: &str, k: i64, params: &Params) -> Option<crate::exact::num::Rat> {
    recurring::term(name, k, params)
}

/// 中身に ∃ の無い ∀ だけの文か
fn only_all(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists, body, .. } => !exists && (only_all(body) || !quantified(body)),
        _ => false,
    }
}

struct Tried {
    truth: Option<bool>,
    used: Vec<String>,
    /// 決まらなかったとき、仕事の量の上限を大きくしても、全部の不等式を使っても、同じ計算になるなら、その仕事の量
    same: Option<algebra::Cost>,
}

/// 1 回調べる（`ways`: 軽い調べ方か、の並び）。受けない文は None
fn attempt(f: &Formula, params: &Params, work: i64, ways: &[bool]) -> Option<Tried> {
    let (((out, asked), cost), over) = {
        let (out, cost, over) = algebra::watched(|| eval::asking(|| attempted(f, params, work, ways)));
        ((out, cost), over)
    };
    out.map(|t| Tried { same: (t.truth.is_none() && !asked && !over).then_some(cost), ..t })
}

fn attempted(f: &Formula, params: &Params, work: i64, ways: &[bool]) -> Option<Tried> {
    let mut used = Vec::new();
    // 長さが 2 つ以上あれば、三角不等式だけで先に調べる。三角関数・指数関数があれば、加法定理などで開いて先に調べる
    // 等式は、三角不等式では決まらないので、長さの道は最後に
    let order = if equation(f) { ["identities", "plain", "norms"] } else { ["norms", "identities", "plain"] };
    let build = |mut b: Builder| {
        let (made, cost, _) = algebra::watched(|| algebra::within(work, || Ok(b.formula(f))).unwrap_or(Err(No::Big)));
        (b, made, cost)
    };
    // どの読み方でも同じ木になる文なら、木を作る仕事の量（2 つ目からは、量だけを数える）と、まだ使っていない木
    let (mut alike, mut kept) = (None, None);
    for way in order {
        let plain = way == "plain";
        if let (Some(cost), true) = (alike, kept.is_some() || !plain) {
            algebra::Cost::again(cost);
            if !plain {
                continue;
            }
        }
        let (b, made) = match kept.take() {
            Some(tree) => tree,
            None => {
                let (b, made, cost) = build(match way {
                    "norms" => Builder::with_norms(params),
                    "identities" => Builder::with_identities(params, Vec::new()),
                    _ => Builder::new(params),
                });
                if b.alike() {
                    alike = Some(cost);
                    if !plain {
                        kept = Some((b, made));
                        continue;
                    }
                }
                if way == "identities" {
                    if !b.found() {
                        continue;
                    }
                    let (b, made, _) = build(Builder::with_identities(params, b.angles()));
                    (b, made)
                } else {
                    (b, made)
                }
            }
        };
        used = b.used.clone();
        if !plain && !b.found() {
            continue;
        }
        let tree = match made {
            Ok(t) => t,
            Err(No::Leave) => return None,
            Err(_) => continue,
        };
        let constants = b.constants();
        // 強めても弱めても同じ文は、1 回の計算で両方を見る
        let even = constants.is_empty() && eval::even(&tree);
        // 決まらなかった前の調べ方が、軽い調べ方かどうかによらない計算だけだったら、その仕事の量
        let mut same: Option<algebra::Cost> = None;
        for &quick in ways {
            if let Some(cost) = same {
                cost.again();
                continue;
            }
            let plain = std::cell::Cell::new(None);
            let side = |strong: bool| {
                eval::quickly(quick, || {
                    algebra::within(work, || {
                        let (c, cost, _) = algebra::watched(|| eval::reduce(&tree, strong, &mut Vec::new()));
                        if even {
                            plain.set(Some((c.clone(), cost)));
                        }
                        c.and_then(|c| eval::close(c, &constants, strong))
                    })
                })
            };
            let ((truth, asked), cost, _) = algebra::watched(|| {
                eval::asking(|| {
                    if side(true) == Ok(Cond::True) {
                        return Some(true);
                    }
                    let weak = match plain.take() {
                        Some((c, cost)) => {
                            cost.again();
                            c
                        }
                        None => side(false),
                    };
                    (weak == Ok(Cond::False)).then_some(false)
                })
            });
            if truth.is_some() {
                return Some(Tried { truth, used, same: None });
            }
            same = (!asked).then_some(cost);
        }
    }
    Some(Tried { truth: None, used, same: None })
}

/// 数を入れて調べる
struct Search<'a> {
    params: &'a Params,
    left: i64,
    tried: usize,
    holds: usize,
}

impl Search<'_> {
    /// 外側から続く量化の 1 つか 2 つに数を入れて、文の全体が決まるか
    fn look(&mut self, f: &Formula) -> Option<(bool, Vec<(String, Given)>)> {
        // 頭に続く量化（向き・名前・範囲）
        let mut depth = 0;
        let mut g = f;
        while let Formula::Quant { body, .. } = g {
            depth += 1;
            g = body;
        }
        if let Some(t) = self.points_at_once(f, depth) {
            return Some(t);
        }
        for at in 0..depth {
            for pair in [false, true] {
                if pair && at + 1 >= depth {
                    continue;
                }
                for c in candidates(f, at, pair, self.params) {
                    if self.left < 0 {
                        return None;
                    }
                    let (h, exists, names) = put(f, at, &c)?;
                    // 範囲の外の値（ℕ の 0・−1）は、調べた数に入れない
                    if !exists && outside(f, at, &c, self.params) {
                        continue;
                    }
                    let before = algebra::used();
                    // 数だけになった等式・不等式は、値の差の符号で
                    near::reset(&c);
                    let first = crate::expand::isolated(|| numbers(&h, self.params));
                    // 積分・極限の展開は重いので、近似の値になると分かった辺を、もう一度は展開しない
                    let rough = near::rough();
                    let got = match first {
                        Some(t) => Some(Tried { truth: Some(t), used: Vec::new(), same: None }),
                        None => attempt(&h, self.params, TRY_WORK, &[true, false]),
                    };
                    // 複素数の値の等式は、値の差の大きさで
                    let got = match got {
                        Some(Tried { truth: Some(_), .. }) => got,
                        _ if !exists && at == 0 && names.len() == depth && !rough && crate::expand::isolated(|| near::apart(&h, self.params)) => Some(Tried { truth: Some(false), used: Vec::new(), same: None }),
                        _ => got,
                    };
                    self.left -= algebra::used() - before + TRY_WORK / 60;
                    // その数では読めない（a_0 の無い数列の n = 0 など）なら、次の数へ
                    let Some(got) = got else { continue };
                    self.tried += 1;
                    self.holds += usize::from(got.truth == Some(true));
                    // ∀ を 1 つの値にした文は弱い: それが偽なら偽。∃ なら強い: それが真なら真
                    if got.truth == Some(exists) {
                        near::told();
                        let shown = if at == 0 { names.into_iter().zip(c.iter().cloned().map(Given::Exact)).collect() } else { Vec::new() };
                        return Some((exists, shown));
                    }
                }
            }
        }
        None
    }

    /// 2 つ以上のベクトルを動く ∀ の文に、全部の文字へ一度に小さい点（0・±e₁・e₂、平面なら (±1,1) も、数なら 0・±1・1/2）を入れる（反例に全部の文字が出る）。
    /// 1 つか 2 つに入れて残りを式で調べる道は、長さが 3 つ以上あると決まらない
    fn points_at_once(&mut self, f: &Formula, depth: usize) -> Option<(bool, Vec<(String, Given)>)> {
        let mut sizes = Vec::new();
        let mut g = f;
        while let Formula::Quant { exists: false, range, body, .. } = g {
            sizes.push(dims(range.as_deref()));
            g = body;
        }
        if sizes.len() != depth || !(2..=4).contains(&depth) || sizes.iter().all(|d| *d < 2) {
            return None;
        }
        let small = |n: usize| -> Vec<Expr> {
            let along = |k: usize, v: f64| if n == 1 { Expr::Num(v) } else { Expr::Tuple((0..n).map(|i| Expr::Num(if i == k { v } else { 0.0 })).collect()) };
            let mut out = vec![along(0, 0.0), along(0, 1.0), along(0, -1.0)];
            // 数には 1/2 も（凸でない集合の、2 点の中点）
            out.push(if n > 1 { along(1, 1.0) } else { Expr::Num(0.5) });
            // 平面の斜めの点（放物線の下側の凸性など）。文字が多いときは、組が増えすぎるので入れない
            if n == 2 && depth <= 3 {
                out.extend([1.0, -1.0].map(|x| Expr::Tuple(vec![Expr::Num(x), Expr::Num(1.0)])));
            }
            out
        };
        let pools: Vec<Vec<Expr>> = sizes.iter().map(|n| small(*n)).collect();
        for mut code in 0..pools.iter().map(Vec::len).product::<usize>() {
            let values: Vec<Expr> = pools
                .iter()
                .map(|p| {
                    let v = p[code % p.len()].clone();
                    code /= p.len();
                    v
                })
                .collect();
            let (h, _, names) = put(f, 0, &values)?;
            near::reset(&values);
            // 数だけになるので、すぐ決まる（決まらない形なら、ほかの道へ）
            let truth = crate::expand::isolated(|| numbers(&h, self.params)).or_else(|| attempt(&h, self.params, TRY_WORK, &[true])?.truth)?;
            self.tried += 1;
            if !truth {
                near::told();
                return Some((false, names.into_iter().zip(values.into_iter().map(Given::Exact)).collect()));
            }
        }
        None
    }
}

/// 指数関数・三角関数の値を比べる、文字の残っていない等式・不等式の真偽（値の差の符号が正確に分かるときだけ）
fn numbers(f: &Formula, params: &Params) -> Option<bool> {
    let c = match f {
        Formula::Chain(c) => c,
        // 範囲の中の数か
        Formula::Implies(inside, then) if matches!(**inside, Formula::In(..)) => {
            return if attempt(inside, params, TRY_WORK, &[true])?.truth? { numbers(then, params) } else { Some(true) };
        }
        _ => return None,
    };
    let (read, doubts) = crate::claim::doubt::within(|| {
        let one = |e: &Expr| {
            let (e, rounded) = crate::expand::expand_exactly(e, params);
            e.ok().map(|e| (e, rounded))
        };
        c.exprs.iter().map(one).collect::<Option<Vec<_>>>()
    });
    near::expanded(read.as_ref().is_none_or(|v| v.iter().any(|s| s.1)));
    let (sides, rounded): (Vec<Expr>, Vec<bool>) = read?.into_iter().unzip();
    // 探した最大・見積もった極限の値からは、差が大きく見えても決めない
    if !doubts.is_empty() {
        return None;
    }
    // 極限・∞ までの和・積分が、近似の数になった。その数を正確な値として比べない（正しい Σ(2x)ⁿ/n! = e^{2x} が偽になっていた）
    if rounded.contains(&true) {
        return near::decide(&c.rels, &sides, params);
    }
    let curved = |e: &Expr| {
        let text = format!("{e:?}");
        ["Exp", "Sin", "Cos", "Const(E)"].iter().any(|w| text.contains(w))
    };
    let mut left = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut left));
    let unsure = std::cell::Cell::new(false);
    sides.iter().for_each(|e| {
        e.rewrite(&|x| {
            unsure.set(unsure.get() || matches!(x, Expr::Num(v) if crate::expand::unsure_number(*v)));
            None
        });
    });
    if unsure.get() || !sides.iter().any(curved) || left.iter().any(|v| !params.contains_key(v)) {
        return None;
    }
    let mut all = true;
    for (r, w) in c.rels.iter().zip(sides.windows(2)) {
        let order = crate::claim::sign_of_difference(&w[0], &w[1], params)?;
        all &= match r {
            Rel::Eq => order.is_eq(),
            Rel::Lt => order.is_lt(),
            Rel::Le => order.is_le(),
            Rel::Gt => order.is_gt(),
            Rel::Ge => order.is_ge(),
        };
    }
    Some(all)
}

/// at 番目（`pair` なら次も）の量化に入れてみる数
fn candidates(f: &Formula, at: usize, pair: bool, params: &Params) -> Vec<Vec<Expr>> {
    let mut heads = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists, range, body, .. } = g {
        heads.push((*exists, range.as_deref()));
        g = body;
    }
    let Some((ex, range)) = heads.get(at) else { return Vec::new() };
    // 点の変数には点を
    let next = heads.get(at + 1).filter(|h| h.0 == *ex);
    if dims(*range) > 1 || (pair && next.is_some_and(|h| dims(h.1) > 1)) {
        let one = points(dims(*range));
        if !pair {
            return one.into_iter().map(|p| vec![p]).collect();
        }
        let two = next.map_or(Vec::new(), |h| points(dims(h.1)));
        return one.iter().flat_map(|p| two.iter().map(move |q| vec![p.clone(), q.clone()])).collect();
    }
    let int = |r: &Option<&SetE>| r.is_some_and(|s| matches!(Builder::new(params).range_kind(s), Some(Kind::Int)));
    let num = |k: f64| Expr::Num(k);
    let part = |a: f64, b: f64| if b == 1.0 { num(a) } else { Expr::Bin(BinOp::Div, Box::new(num(a)), Box::new(num(b))) };
    let reals = [(0.0, 1.0), (1.0, 1.0), (-1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (-2.0, 1.0), (1.0, 4.0), (-1.0, 2.0), (3.0, 1.0), (-3.0, 1.0), (1.0, 10.0), (10.0, 1.0), (3.0, 4.0), (1.0, 100.0), (-10.0, 1.0), (100.0, 1.0)];
    if pair {
        let Some((next, r2)) = heads.get(at + 1).filter(|h| h.0 == *ex) else { return Vec::new() };
        let _ = next;
        let pool = |r: &Option<&SetE>| -> Vec<Expr> {
            if int(r) { (0..=5).flat_map(|k| if k == 0 { vec![0.0] } else { vec![k as f64, -(k as f64)] }).map(num).collect() } else { reals[..9].iter().map(|(a, b)| part(*a, *b)).collect() }
        };
        let (a, b) = (pool(range), pool(r2));
        let mut out: Vec<(usize, Vec<Expr>)> = a.iter().enumerate().flat_map(|(i, x)| b.iter().enumerate().map(move |(j, y)| (i + j, vec![x.clone(), y.clone()]))).collect();
        out.sort_by_key(|(k, _)| *k);
        return out.into_iter().map(|(_, v)| v).collect();
    }
    if int(range) {
        return (0..=120).flat_map(|k| if k == 0 { vec![0.0] } else { vec![k as f64, -(k as f64)] }).map(|k| vec![num(k)]).collect();
    }
    reals.iter().map(|(a, b)| vec![part(*a, *b)]).collect()
}

/// at 番目からの変数に入れる値が、その範囲に入らないと分かるか
fn outside(f: &Formula, at: usize, values: &[Expr], params: &Params) -> bool {
    let mut g = f;
    let mut k = 0;
    while let Formula::Quant { range, body, .. } = g {
        if k >= at {
            let Some(v) = values.get(k - at) else { return false };
            let gone = |s: &SetE| match (s, v) {
                (SetE::Numbers('ℕ'), Expr::Num(v)) => *v < 1.0,
                (SetE::Numbers(_), _) => false,
                (s, v) => crate::expand::isolated(|| crate::belongs::holds(&Formula::In(v.clone(), s.clone()), params)) == Some(false),
            };
            if range.as_deref().is_some_and(gone) {
                return true;
            }
        }
        k += 1;
        g = body;
    }
    false
}

/// 範囲の点の成分の数
fn dims(range: Option<&SetE>) -> usize {
    range.map_or(1, |s| crate::logic::arity(s, &crate::expand::set_def).unwrap_or(1))
}

/// 入れてみる点（1 次元なら少しの数）
fn points(n: usize) -> Vec<Expr> {
    let half = || Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(Expr::Num(2.0)));
    if n == 1 {
        return vec![Expr::Num(0.0), Expr::Num(1.0), Expr::Num(-1.0), half(), Expr::Num(2.0)];
    }
    let mut out = vec![Expr::Tuple(vec![Expr::Num(0.0); n])];
    for v in [1.0, -1.0] {
        for k in 0..n {
            out.push(Expr::Tuple((0..n).map(|i| Expr::Num(if i == k { v } else { 0.0 })).collect()));
        }
    }
    out.push(Expr::Tuple(vec![Expr::Num(1.0); n]));
    out.push(Expr::Tuple((0..n).map(|k| if k == 0 { half() } else { Expr::Num(0.0) }).collect()));
    if n == 2 {
        // 円の上の、軸と斜めの間の点
        let part = |a: f64| Expr::Bin(BinOp::Div, Box::new(Expr::Num(a)), Box::new(Expr::Num(5.0)));
        for (a, b) in [(3.0, 4.0), (-3.0, 4.0), (-3.0, -4.0), (3.0, -4.0)] {
            out.push(Expr::Tuple(vec![part(a), part(b)]));
        }
    }
    out
}

/// at 番目からの量化に数を入れた文（向きが違う量化は入れない）
fn put(f: &Formula, at: usize, values: &[Expr]) -> Option<(Formula, bool, Vec<String>)> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    if at > 0 {
        let (body, ex, names) = put(body, at - 1, values)?;
        return Some((Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }, ex, names));
    }
    let (first, rest) = values.split_first()?;
    let (inner, mut names) = if rest.is_empty() {
        ((**body).clone(), Vec::new())
    } else {
        let (g, _, names) = put(body, 0, rest)?;
        (g, names)
    };
    let inner = fill(&inner, var, first);
    names.insert(0, var.clone());
    let inner = match range {
        None => inner,
        Some(s) => {
            let inside = Formula::In(first.clone(), (**s).clone());
            if *exists { Formula::And(vec![inside, inner]) } else { Formula::Implies(Box::new(inside), Box::new(inner)) }
        }
    };
    Some((inner, *exists, names))
}

/// 例（真の ∃）・反例（偽の ∀）: 外側から続く同じ向きの量化に入れる値を、1 つずつ決める。`given` は、もう決まっている値。
/// 返すのは、値の並びと、それを入れた後の文
fn walk(f: &Formula, truth: bool, params: &Params, given: &[(String, Given)]) -> (Vec<(String, Given)>, Formula) {
    let mut out: Vec<(String, Given)> = Vec::new();
    let mut f = match f {
        // ∃! の例は、∃ の側から
        Formula::And(v) if truth && v.len() == 2 => v[0].clone(),
        f => f.clone(),
    };
    while let Formula::Quant { exists, var, range, body } = &f {
        if let Some((n, v)) = given.get(out.len()) {
            if n != var {
                break;
            }
            let next = match v {
                Given::Exact(e) => fill(body, var, e),
                Given::Set(s) => build::put_set(body, var, s),
                Given::Near(_) => {
                    out.push((n.clone(), v.clone()));
                    break;
                }
            };
            out.push((n.clone(), v.clone()));
            f = next;
            continue;
        }
        if *exists != truth || out.len() >= 4 {
            break;
        }
        // 書き並べた範囲
        let many = dims(range.as_deref());
        let items = if many > 1 {
            // 点: 範囲の中の点を入れてみる
            Some(points(many).into_iter().map(|p| (text(&p), Item::Point(p))).collect())
        } else {
            range.as_deref().and_then(listed)
        };
        if let Some(items) = items {
            let found = items.into_iter().find_map(|(_, g)| {
                let h = match &g {
                    Item::Value(e) => crate::logic::substitute(body, &|v| (v == var).then(|| e.clone())),
                    Item::Point(e) => put(&f, 0, std::slice::from_ref(e))?.0,
                    Item::Set(s) => build::put_set(body, var, s),
                };
                let hit = attempt(&h, params, TRY_WORK, &[true, false])?.truth == Some(truth);
                hit.then(|| match g {
                    // 範囲の条件は確かめ済み
                    Item::Point(e) => (fill(body, var, &e), Given::Exact(e)),
                    Item::Value(e) => (h, Given::Exact(e)),
                    Item::Set(s) => (h, Given::Set(s)),
                })
            });
            let found = found.or_else(|| {
                let p = by_parts(&f, truth, params).filter(|_| many > 1)?;
                Some((fill(body, var, &p), Given::Exact(p)))
            });
            let Some((h, v)) = found else { break };
            out.push((var.clone(), v));
            f = h;
            continue;
        }
        let Some(v) = first_value(&f, truth, params).or_else(|| end_value(&f, truth, params)).or_else(|| tried_value(&f, truth, params)) else { break };
        out.push((var.clone(), v.clone()));
        let Given::Exact(v) = v else { break };
        let Some((g, _, _)) = put(&f, 0, &[v]) else { break };
        // 範囲の条件は確かめ済み
        f = match g {
            Formula::And(mut v) if range.is_some() => v.pop().unwrap_or(Formula::True),
            Formula::Implies(_, b) if range.is_some() => *b,
            g => g,
        };
    }
    (out, f)
}

/// 点の変数の値を、成分ごとの量化に開いて 1 つずつ決める
fn by_parts(f: &Formula, truth: bool, params: &Params) -> Option<Expr> {
    let Formula::Quant { exists, range, .. } = f else { return None };
    let names: Vec<String> = (0..dims(range.as_deref())).map(|k| format!("p′{k}")).collect();
    let point = Expr::Tuple(names.iter().map(|n| Expr::Var(n.clone())).collect());
    let (body, _, _) = put(f, 0, &[point])?;
    let whole = names.iter().rev().fold(body, |b, n| Formula::Quant { exists: *exists, var: n.clone(), range: None, body: Box::new(b) });
    let (found, _) = walk(&whole, truth, params, &[]);
    let parts: Vec<Expr> = found.into_iter().map(|(_, v)| if let Given::Exact(e) = v { Some(e) } else { None }).collect::<Option<_>>()?;
    let sure = |p: &Expr| Some(attempt(&put(f, 0, std::slice::from_ref(p))?.0, params, TRY_WORK, &[true, false])?.truth == Some(truth));
    (parts.len() == names.len()).then_some(Expr::Tuple(parts)).filter(|p| sure(p) == Some(true))
}

/// 証拠の値の文
pub(crate) fn told(v: &Given) -> String {
    match v {
        // 桁の多い整数は、小さい数の和と積で書いてある
        Given::Exact(e) if matches!(e, Expr::Neg(_) | Expr::Bin(BinOp::Add | BinOp::Mul, _, _)) => format!("= {}", rational(e).map_or_else(|| text(e), |r| r.to_string())),
        Given::Exact(e) => format!("= {}", text(e)),
        Given::Near(v) => format!("≈ {}", (v * 1e6).round() / 1e6),
        Given::Set(SetE::Finite(v)) => format!("= {{{}}}", v.iter().map(text).collect::<Vec<_>>().join(", ")),
        Given::Set(_) => "= ∅".into(),
    }
}

enum Item {
    Point(Expr),
    Value(Expr),
    Set(SetE),
}

/// 有限の範囲の要素（と、その文）
fn listed(s: &SetE) -> Option<Vec<(String, Item)>> {
    match s {
        SetE::Named(n) => listed(&crate::expand::set_def(n)?),
        SetE::Finite(v) => Some(v.iter().map(|e| (text(e), Item::Value(e.clone()))).collect()),
        SetE::Image(n, s) if n == POWER_SET => {
            let v = listed(s)?;
            if v.len() > 10 {
                return None;
            }
            Some(
                (0..1usize << v.len())
                    .map(|bits| {
                        let part: Vec<&(String, Item)> = v.iter().enumerate().filter(|(k, _)| bits >> k & 1 == 1).map(|(_, e)| e).collect();
                        let items: Vec<Expr> = part.iter().filter_map(|(_, i)| if let Item::Value(e) = i { Some(e.clone()) } else { None }).collect();
                        if items.is_empty() {
                            ("∅".to_string(), Item::Set(SetE::Empty))
                        } else {
                            (format!("{{{}}}", part.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>().join(", ")), Item::Set(SetE::Finite(items)))
                        }
                    })
                    .collect(),
            )
        }
        _ => None,
    }
}

/// いちばん外側の変数の値
fn first_value(f: &Formula, truth: bool, params: &Params) -> Option<Given> {
    let v = [(true, QUICK_WORK), (false, QUICK_WORK)].into_iter().find_map(|(quick, work)| eval::quickly(quick, || value_of(f, truth, params, work)))?;
    let Given::Near(near) = v else { return Some(v) };
    // 根の近くの、書きやすい分数（1・−1/2）でも同じ答えなら、その値を
    let same = |e: &Expr| {
        let (h, _, _) = put(f, 0, std::slice::from_ref(e))?;
        (attempt(&h, params, TRY_WORK, &[true, false])?.truth == Some(truth)).then_some(())
    };
    let exact = fractions(near).into_iter().map(|r| literal::written(&r)).find(|e| same(e).is_some());
    Some(exact.map_or(Given::Near(near), Given::Exact))
}

/// [`end_value`] で、範囲の端を求めるときに調べる条件（原子）の数
const END_WORK: u64 = 300;

/// 区間と点を合わせた範囲（$(0,2)\cup\{c\}$）の、端と点
fn end_value(f: &Formula, truth: bool, params: &Params) -> Option<Given> {
    let Formula::Quant { range: Some(range), .. } = f else { return None };
    // 番号が 2 つ以上の像 $\{\frac p{2^m5^n}\}$ は、番号の値の組ごとに条件が分かれて何分もかかる。例が見つからなくても、答えは変わらない
    let ends = crate::logic::limited(END_WORK, || crate::views::line_ends(range, params))?;
    let hit = |e: &Expr| Some(attempt(&put(f, 0, std::slice::from_ref(e))?.0, params, TRY_WORK, &[true, false])?.truth == Some(truth));
    ends.into_iter().flat_map(|(a, b)| [a, b]).filter(|(v, _, open)| v.is_finite() && !open).map(|(_, e, _)| e).find(|e| hit(e) == Some(true)).map(Given::Exact)
}

/// 式の計算では出ない値（$x\sin x\le3$ の反例）: 小さい整数と $\frac\pi2$ の倍数を順に入れ、囲んだ値で確かめる
fn tried_value(f: &Formula, truth: bool, params: &Params) -> Option<Given> {
    let Formula::Quant { var, range, body, .. } = f else { return None };
    // sin などの無い文は、式の計算で出ているはず
    if quantified(body) || range.as_deref().is_some_and(|s| matches!(Builder::new(params).range_kind(s), Some(Kind::Int))) {
        return None;
    }
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    if !free.iter().all(|v| v == var || params.contains_key(v)) {
        return None;
    }
    let half_pi = |k: f64| {
        let pi = Expr::Const(crate::parser::Constant::Pi);
        Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(k)), Box::new(pi))), Box::new(Expr::Num(2.0)))
    };
    let signs = |k: u32| [f64::from(k), -f64::from(k)];
    let whole = (1..=12).flat_map(signs).map(Expr::Num);
    let turns = (1..=12).flat_map(signs).map(half_pi);
    let far = (4..=9).flat_map(|k| signs(1 << k)).map(Expr::Num);
    let hit = |e: &Expr| Some(attempt(&put(f, 0, std::slice::from_ref(e))?.0, params, TRY_WORK, &[true, false])?.truth == Some(truth));
    whole.chain(turns).chain(far).find(|e| hit(e) == Some(true)).map(Given::Exact)
}

/// 値のすぐ近くの、分母の小さい分数（連分数。小さい順）
fn fractions(v: f64) -> Vec<Rat> {
    let mut out = Vec::new();
    let (mut p, mut q) = ((1.0, v.floor()), (0.0, 1.0));
    let mut rest = v - v.floor();
    while q.1 < 1e3 && out.len() < 3 {
        if (v - p.1 / q.1).abs() < 1e-6 * (1.0 + v.abs()) {
            out.push(Rat::from(Int::from(p.1 as i64)) / Rat::from(Int::from(q.1 as i64)));
        }
        if rest < 1e-12 || v.abs() > 1e12 {
            break;
        }
        let a = (1.0 / rest).floor();
        rest = 1.0 / rest - a;
        (p, q) = ((p.1, a * p.1 + p.0), (q.1, a * q.1 + q.0));
    }
    out
}

fn value_of(f: &Formula, truth: bool, params: &Params, work: i64) -> Option<Given> {
    let mut b = Builder::new(params);
    // 式の集合 {f(t) ∣ …} を動く変数は、判定では t に替わっている（t の値を、その変数の値と言わない）
    if let Formula::Quant { exists, var, range, body } = f {
        if b.through_image(*exists, var, range.as_deref(), body).ok()?.is_some() {
            return None;
        }
    }
    let tree = algebra::within(WORK, || Ok(b.formula(f))).ok()?.ok()?;
    let constants = b.constants();
    // 余りごとに分けた整数は、当たる余りを探す
    let trees: Vec<&F> = match &tree {
        F::And(v) | F::Or(v) => v.iter().collect(),
        t => vec![t],
    };
    for t in trees {
        let F::Q { step, .. } = t else { continue };
        let Some(sample) = algebra::within(work, || Ok(eval::witness(t, truth, &constants))).ok().flatten() else { continue };
        return Some(match sample {
            Sample::Exact(v) => {
                let v = v * Rat::from(Int::from(step.0)) + Rat::from(Int::from(step.1));
                Given::Exact(literal::written(&v))
            }
            Sample::Near(v) => Given::Near(v),
        });
    }
    None
}

/// 値の文
pub(crate) fn text(e: &Expr) -> String {
    match e {
        Expr::Num(v) => format!("{v}"),
        Expr::Neg(a) => format!("−{}", text(a)),
        Expr::Const(crate::parser::Constant::Pi) => "π".into(),
        Expr::Const(crate::parser::Constant::E) => "e".into(),
        Expr::Bin(BinOp::Mul, a, b) if matches!((&**a, &**b), (Expr::Num(_), Expr::Const(_))) => if matches!(&**a, Expr::Num(v) if *v == 1.0) { text(b) } else { format!("{}{}", text(a), text(b)) },
        Expr::Bin(BinOp::Div, a, b) => format!("{}/{}", text(a), text(b)),
        Expr::Tuple(v) => format!("({})", v.iter().map(text).collect::<Vec<_>>().join(", ")),
        Expr::Var(v) => crate::expand::screen_name(v),
        _ => crate::expand::numbers(std::slice::from_ref(e), &Params::default()).map_or("（式の値）".into(), |v| format!("{}", v[0])),
    }
}

/// 範囲 `set` のどの `var` でも `body` か（決まらなければ None）
pub(crate) fn told_on(var: &str, set: &SetE, body: Formula, params: &Params) -> Option<bool> {
    monotone::told(&monotone::quant(var, Some(set), body), params)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1 つの文だけを調べる: `JUDGE_TEXT="@forall(x) …" JUDGE_TRACE=1 cargo test --lib one_statement -- --ignored --nocapture`
    #[test]
    #[ignore = "JUDGE_TEXT の文を手で調べるとき"]
    fn one_statement() {
        let text = std::env::var("JUDGE_TEXT").expect("JUDGE_TEXT に文を");
        for text in text.lines() {
            let f = crate::parser::parse_formula(text, &[]).unwrap();
            let start = std::time::Instant::now();
            let got = decide(&f, &Params::default());
            println!("{} ms {got:?} {text}", start.elapsed().as_millis());
            eval::TOTALS.with(|t| t.take().iter().for_each(|(k, (n, us, w))| println!("計 {k}: {n} 回 {} ms 仕事 {w}", us / 1000)));
        }
    }

    /// 無作為に作った文で、答えどうしが食い違わないか: ∀x φ(x) が真なら、どの数 c でも φ(c) は偽にならない。偽なら ∃x ¬φ(x) は偽にならない。
    /// ∃ はその逆。（「決められない」は、どちらとも食い違わない）
    /// 8 本に分けて並べる（1 本だと 2 分かかる）
    #[test]
    fn answers_never_contradict_each_other() {
        let all: Vec<(usize, usize)> = std::thread::scope(|s| {
            let runs: Vec<_> = (0..8u64).map(|k| std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, move || contradictions(20261223 + 7919 * k, 63)).unwrap()).collect();
            runs.into_iter().map(|r| r.join().unwrap()).collect()
        });
        let (decided, compared) = all.iter().fold((0, 0), |(a, b), (c, d)| (a + c, b + d));
        // 何も比べないテストになっていないか
        assert!(decided > 250 && compared > 300, "決まった文 {decided}・比べた数 {compared}");
        println!("決まった文 {decided} / 504、比べた数 {compared}");
    }

    /// `count` 個の文を作って調べ、決まった文の数と、比べた数を返す
    fn contradictions(mut seed: u64, count: usize) -> (usize, usize) {
        let mut pick = |n: usize| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            (seed % n as u64) as usize
        };
        let ranges = ["", "∈(0,∞)", "∈[0,1]", "∈(0,1)", "∈ℤ", "∈ℕ", "∈ℚ"];
        let inside = |r: usize, c: f64| match r {
            0 | 6 => true,
            1 => c > 0.0,
            2 => (0.0..=1.0).contains(&c),
            3 => c > 0.0 && c < 1.0,
            4 => c.fract() == 0.0,
            _ => c.fract() == 0.0 && c >= 1.0,
        };
        let terms = ["x", "y", "z", "1", "2", "x+y", "x-z", "x*y", "x^2", "y^2", "abs(x-y)", "abs(z)", "sin(x)", "sin(y)", "cos(z)", "exp(x)", "1/y", "x/(1+y^2)", "sqrt(z)", "floor(x)", "2x-1", "y*z", "max(x,y)"];
        // JUDGE_TRACE を立てると、終わらない文・遅い文が分かる
        let known = |f: &Formula, what: &dyn Fn() -> String| {
            let start = std::time::Instant::now();
            eval::trace(|| format!("始め {:?} {}", std::thread::current().id(), what()));
            let t = match decide(f, &Params::default()) {
                Some((Answer::Known(t, _), _)) => Some(t),
                _ => None,
            };
            eval::trace(|| format!("終わり {:?} {} ms {t:?}", std::thread::current().id(), start.elapsed().as_millis()));
            t
        };
        let (mut decided, mut compared) = (0, 0);
        for _ in 0..count {
            let mut atom = || format!("{} {} {}", terms[pick(terms.len())], ["<", "<=", "=", "<"][pick(4)], terms[pick(terms.len())]);
            let (a, b, c) = (atom(), atom(), atom());
            let body = match pick(4) {
                0 => a,
                1 => format!("({a}) ∧ ({b})"),
                2 => format!("({a}) ⇒ ({b})"),
                _ => format!("(({a}) ∧ ({b})) ⇒ ({c})"),
            };
            let mut heads: Vec<(usize, &str, usize)> = ["x", "y", "z"].iter().map(|v| (pick(2), *v, pick(ranges.len()))).collect();
            let k = pick(3);
            heads.swap(0, k);
            let write = |h: &[(usize, &str, usize)], body: &str| h.iter().rev().fold(body.to_string(), |s, (e, v, r)| format!("{}({v}{}) ({s})", ["@forall", "@exists"][*e], ranges[*r]));
            let text = write(&heads, &body);
            let parse = |t: &str| crate::parser::parse_formula(t, &[]).unwrap_or_else(|e| panic!("{t}: {e}"));
            let f = parse(&text);
            let Some(truth) = known(&f, &|| text.clone()) else { continue };
            decided += 1;
            let (first, rest) = heads.split_first().unwrap();
            let exists = first.0 == 1;
            // 否定した文の答えは逆
            let other = known(&Formula::Not(Box::new(f.clone())), &|| format!("¬ {text}"));
            assert_ne!(other, Some(truth), "否定と同じ答え: {text}");
            if truth == exists {
                continue;
            }
            // ∀ が真・∃ が偽: どの数を入れても同じ答え
            let inner = parse(&write(rest, &body));
            for c in [0.0, 1.0, -1.0, 0.5, 2.0, -3.0, 0.125, 10.0].into_iter().filter(|c| inside(first.2, *c)) {
                let g = crate::logic::substitute(&inner, &|v| (v == first.1).then_some(Expr::Num(c)));
                if let Some(t) = known(&g, &|| format!("{} = {c} を入れた {text}", first.1)) {
                    compared += 1;
                    assert_eq!(t, truth, "{text}\n {} = {c} では {t}、全体は {truth}", first.1);
                }
            }
        }
        (decided, compared)
    }
}

/// 書いた数がそのまま入っていると見てよい f64 の、正確な値（[`literal::exact`]）
pub(crate) fn plain_number(v: f64) -> Option<crate::exact::num::Rat> {
    literal::exact(v)
}
