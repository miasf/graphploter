//! 値としての ∧・∨・⊕・¬・⇒（文書 32 の BA1）: 0 と 1 だけの演算。
//!
//! - 行の文を、読む前に書き直す: `f(x,y)=x∧¬y` → `f(x,y)=@band(x,@bnot(y))`。入口は [`definitions`]（定義の行の全部。
//!   `expand::Defs::parse` の頭）と [`row`]（これから読む行。`equation.rs` の `compile_row` と厳密値の入口）。
//!   論理の記号が無い行は、文字を見ただけで帰る
//! - **左右の種類だけで決める**（[`rewrite`]）: 両側が値（数・座標・スライダー・`f(1,0)`）なら値の演算。両側が文（`x>0`）なら「かつ」、
//!   集合・行列なら今の読みのまま。`x∧y=x` は `(x∧y)=x`、`x>0∧y=x` は「x>0 かつ y=x」。決めていない文字だけの行 `p∨¬p` は命題論理の行のまま
//! - 強さは弱い順に ⇔ < ⇒ < ∨ < ⊕ < ∧ < ¬（回路の記法の行 `exact/bool_notation.rs` と同じ）
//! - 演算は組み込みの関数 [`Func::BAnd`] など。0・1 のほかの数が来たら値なし（[`apply`]。決めごと D1）。CPU・GPU の命令列には、
//!   今ある命令だけに直して入れる（[`lowered`]）ので、区間の計算・GLSL もそのまま使える
//! - ブール関数の微分は差分 f|ₓ₌₀ ⊕ f|ₓ₌₁（[`difference`]。D3）。式の全体が 0・1 の演算のときだけ
//! - $\{0,1\}^n$ の元に付けた 1 つの文字 `v`（[`vectors`]）は、成分 `(v_1,…,v_n)` に開く
//! - 座標の入った条件の最大・最小 $\max\{t\mid T(x,t)\le y\}$ は、点ごとの値にする（[`extent`]）
//! - ブール関数の真理値の表（0・1 でない値を取れば誤り）は [`table`]。立方体・スペクトル・状態の図が一緒に使う
//! - 座標を使う行は $\{0,1\}^k$ の点を調べて点で描き（[`draw`]）、有限の範囲の ∀・∃ は全部の組を分数で調べる（[`finite`]）

use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Params;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

pub(crate) mod draw;
pub(crate) mod heads;
pub(crate) mod extent;
pub(crate) mod finite;
pub(crate) mod index_extremes;
mod roots;
pub(crate) mod rewrite;
pub(crate) mod table;
mod vectors;

/// 計算エンジンの文での名前（`@band(a,b)`。利用者は `∧` で書く）と、関数
const OPS: [(&str, Func); 5] = [("band", Func::BAnd), ("bor", Func::BOr), ("bxor", Func::BXor), ("bnot", Func::BNot), ("bimp", Func::BImp)];

/// `@名前(…)` が値の論理の演算なら、その関数（解析器が使う）
pub(crate) fn function(name: &str) -> Option<Func> {
    OPS.iter().find(|o| o.0 == name).map(|o| o.1)
}

/// 計算エンジンの文での名前（`@` つき）
pub(crate) fn engine_name(f: Func) -> Option<String> {
    OPS.iter().find(|o| o.1 == f).map(|o| format!("@{}", o.0))
}

/// 値の論理の演算か
pub(crate) fn is_op(f: Func) -> bool {
    matches!(f, Func::BAnd | Func::BOr | Func::BXor | Func::BNot | Func::BImp)
}

/// 0・1 のほかの数を入れたときの案内
pub(crate) const ONLY_BITS: &str = "∧・∨・⊕・¬ の値は、0 と 1 の数どうしだけで決まります";

/// 演算の値。引数に 0・1 でない数があれば None
pub(crate) fn apply(f: Func, args: &[bool]) -> Option<bool> {
    Some(match (f, args) {
        (Func::BAnd, [a, b]) => *a && *b,
        (Func::BOr, [a, b]) => *a || *b,
        (Func::BXor, [a, b]) => a != b,
        (Func::BImp, [a, b]) => !a || *b,
        (Func::BNot, [a]) => !a,
        _ => return None,
    })
}

/// 数での値（0・1 でない引数があれば NaN）
pub(crate) fn value(f: Func, args: &[f64]) -> f64 {
    let bits: Option<Vec<bool>> = args.iter().map(|v| if *v == 0.0 { Some(false) } else { (*v == 1.0).then_some(true) }).collect();
    bits.and_then(|b| apply(f, &b)).map_or(f64::NAN, |v| if v { 1.0 } else { 0.0 })
}

/// 引数の中に、演算が `deep` 段より深く重なっているか
pub(crate) fn nested(args: &[Expr], deep: usize) -> bool {
    args.iter().any(|a| match a {
        Expr::Call(f, inner) if is_op(*f) => deep == 0 || nested(inner, deep - 1),
        _ => false,
    })
}

/// 今ある命令だけで書いた式: 0・1 での式に、引数ごとの「0・1 なら 0、ほかなら値なし」を足したもの
/// （0/(1 − sign|a(a − 1)|)。デルタ関数の 0/sign u と同じ仕掛けで、CPU・GPU・区間の計算のどれでも通る）
pub(crate) fn lowered(f: Func, args: &[Expr]) -> Expr {
    use crate::diff::{add, mul, sub};
    let n = Expr::Num;
    let call = |f: Func, e: Expr| Expr::Call(f, vec![e]);
    let only_bits = |a: &Expr| {
        let off = call(Func::Sign, call(Func::Abs, mul(a.clone(), sub(a.clone(), n(1.0)))));
        Expr::Bin(BinOp::Div, Box::new(n(0.0)), Box::new(sub(n(1.0), off)))
    };
    let (a, b) = (args[0].clone(), args.get(1).cloned().unwrap_or(n(0.0)));
    let ab = || mul(a.clone(), b.clone());
    let main = match f {
        Func::BAnd => ab(),
        Func::BOr => sub(add(a.clone(), b.clone()), ab()),
        Func::BXor => sub(add(a.clone(), b.clone()), mul(n(2.0), ab())),
        Func::BImp => add(sub(n(1.0), a.clone()), ab()),
        _ => sub(n(1.0), a.clone()),
    };
    args.iter().fold(main, |e, a| Expr::Bin(BinOp::Add, Box::new(e), Box::new(only_bits(a))))
}

/// LaTeX（`args` は引数の LaTeX）
pub(crate) fn latex(f: Func, args: &[String]) -> Option<String> {
    let sign = match (f, args) {
        (Func::BNot, [a]) => return Some(format!("\\lnot {a}")),
        (Func::BAnd, _) => "\\land",
        (Func::BOr, _) => "\\lor",
        (Func::BXor, _) => "\\oplus",
        (Func::BImp, _) => "\\Rightarrow",
        _ => return None,
    };
    Some(format!("\\left({}\\right)", args.join(&format!("{sign} "))))
}

/// 式の全体が 0・1 の値の演算か（ブール関数の式。微分を差分と読む。D3）
pub(crate) fn is_boolean(e: &Expr) -> bool {
    matches!(e, Expr::Call(f, _) if is_op(*f))
}

/// 差分 $\frac{\partial f}{\partial x} = f|_{x=0} \oplus f|_{x=1}$
pub(crate) fn difference(e: &Expr, var: &str) -> Expr {
    let at = |v: f64| e.substitute(&|n: &str| (n == var).then_some(Expr::Num(v)));
    Expr::Call(Func::BXor, vec![at(0.0), at(1.0)])
}

/// 式の中に、値の論理の演算があるか
pub(crate) fn uses(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if is_boolean(x) {
            found.set(true);
        }
        // 見つけたら、もう中を見ない
        found.get().then_some(Expr::Num(0.0))
    });
    found.get()
}

/// 数（とスライダー）だけの引数が 0・1 でなければ、案内を注に足す（D1。値は [`value`] が NaN にする）
pub(crate) fn explain(args: &[Expr], params: &Params) {
    for a in args {
        // 1 つの式に 1 回だけ
        if uses(a) || crate::expand::notes().iter().any(|n| n.starts_with(ONLY_BITS)) {
            continue;
        }
        let Some(v) = constant(a, params) else { continue };
        if v != 0.0 && v != 1.0 {
            crate::expand::add_note(&format!("{ONLY_BITS}（{} が入っています。[0, 1] の数で読むなら、min・max などの式で書いてください）", crate::equation::format_number(v)));
        }
    }
}

impl Expander<'_> {
    /// 展開した引数での演算。組どうしは成分ごと（$x \oplus e_1$）、関数どうしは点ごと（$h = f \oplus g$）
    pub(crate) fn bit_operation(&mut self, f: Func, vals: Vec<Val>) -> Result<Val, String> {
        if let Some(Val::Fn { arity, .. }) = vals.iter().find(|v| matches!(v, Val::Fn { .. })) {
            let arity = *arity;
            let bodies: Option<Vec<Expr>> = vals
                .into_iter()
                .map(|v| match v {
                    Val::Fn { arity: n, body } if n == arity => Some(body),
                    Val::S(e @ Expr::Num(_)) => Some(e),
                    _ => None,
                })
                .collect();
            let bodies = bodies.ok_or("∧・∨・⊕・¬ の片側が関数なら、もう片側も引数の数が同じ関数にしてください（値どうしなら f(x) のように引数を書きます）")?;
            return Ok(Val::Fn { arity, body: Expr::Call(f, bodies) });
        }
        let mut args: Vec<Expr> = vals.into_iter().filter_map(|v| if let Val::S(e) = v { Some(e) } else { None }).collect();
        // (x,y,z) ⊕ e_1 の e_1 は、同じ成分の数の基本ベクトル
        if let Some(n) = args.iter().find_map(|a| if let Expr::Tuple(v) = a { Some(v.len()) } else { None }) {
            for a in &mut args {
                if let Some(e) = self.basis_vector(a, n) {
                    *a = e;
                }
            }
        }
        if let Some(n) = args.iter().find_map(|a| if let Expr::Tuple(v) = a { Some(v.len()) } else { None }) {
            let parts: Option<Vec<&Vec<Expr>>> = args.iter().map(|a| if let Expr::Tuple(v) = a { (v.len() == n).then_some(v) } else { None }).collect();
            let parts = parts.ok_or("∧・∨・⊕・¬ の片側が組なら、もう片側も成分の数が同じ組にしてください")?;
            return Ok(Val::S(Expr::Tuple((0..n).map(|k| Expr::Call(f, parts.iter().map(|p| p[k].clone()).collect())).collect())));
        }
        if args.iter().any(|a| matches!(a, Expr::Matrix { .. } | Expr::List(..))) {
            return Err("∧・∨・⊕・¬ の値の演算は、0・1 の数・組・関数どうしに使ってください".into());
        }
        explain(&args, self.params);
        Ok(Val::S(Expr::Call(f, args)))
    }

    /// 決めていない名前 `e_1`・`e_2`・… なら、n 成分の基本ベクトルの組
    pub(crate) fn basis_vector(&self, e: &Expr, n: usize) -> Option<Expr> {
        let Expr::Var(name) = e else { return None };
        let k = basis_index(name).filter(|k| *k <= n && !self.params.contains_key(name) && self.defs.get(name).is_none())?;
        Some(Expr::Tuple((1..=n).map(|j| Expr::Num(f64::from(u8::from(j == k)))).collect()))
    }
}

/// 名前 `e1` → 1（基本ベクトル e₁ の番号）
fn basis_index(name: &str) -> Option<usize> {
    name.strip_prefix('e').and_then(|d| d.trim_start_matches('_').parse().ok()).filter(|k| *k > 0)
}

/// 値だけの行 `f(0.5,1)` が、0・1 でない数のために値なしなら、案内を注に足す
pub(crate) fn explain_value(e: &Expr, params: &Params) {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if !uses(e) || vars.iter().any(|v| !params.contains_key(v)) || crate::expand::notes().iter().any(|n| n.starts_with(ONLY_BITS)) {
        return;
    }
    // 組の値 G(1,0) は成分ごとに見る
    let parts = if let Expr::Tuple(v) = e { v.as_slice() } else { std::slice::from_ref(e) };
    if crate::expand::numbers(parts, params).is_none_or(|v| v.iter().any(|v| v.is_nan())) {
        crate::expand::add_note(&format!("{ONLY_BITS}（ほかの数が入っています）"));
    }
}

/// 数とスライダーだけの式の値
fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| !params.contains_key(v)) || e.has_notation() {
        return None;
    }
    crate::expand::numbers(std::slice::from_ref(e), params)?.first().copied().filter(|v| v.is_finite())
}

// ---------------------------------------------------------------------------
// 行の書き直しの入口
// ---------------------------------------------------------------------------

/// 名前・式の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Kind {
    /// 決めていない名前だけ（命題論理の変数・まだ無いスライダー）
    Unknown,
    /// 数
    Value,
    /// 行列など（値の演算にしない）
    Other,
    Set,
}

/// 式の一覧から分かる名前の種類
#[derive(Debug, Clone, Default)]
pub(crate) struct Names {
    kinds: BTreeMap<String, Kind>,
    /// 引数を取る名前と、その引数
    functions: BTreeMap<String, Vec<String>>,
    /// 値が数の組の名前 $w=(1,0,0)$ と、成分の数
    tuples: BTreeMap<String, usize>,
    /// 右辺が 0・1 の値の演算だけの関数（D3）
    booleans: BTreeSet<String>,
    /// スライダーの名前（$f(x,y)=(x\land a)\lor y$ も、ブール関数に数える）
    sliders: BTreeSet<String>,
}

/// 書き直しが要るかもしれない文か（文字を見るだけ）
fn candidate(line: &str) -> bool {
    line.contains(['∧', '∨', '⊕', '⊙', '⊼', '⊽', '¬', '⇒', '⇔']) || line.contains("⦄^(") || line.contains("max ⦃") || line.contains("min ⦃") || line.contains("@bigoplus") || line.contains("D_(") || line.contains("@diff(") || line.contains("{anf}")
        // 0・1 を動く文字の上線は否定
        || line.contains("conj(") && line.contains("∈⦃0,1⦄")
}

/// 定義の行を書き直す（どの行も変わらなければ None）
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    if !lines.iter().any(|l| candidate(l)) {
        return None;
    }
    let mut names = Names::read(lines, params);
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let mut changed = false;
    // D_x f は、f がブール関数だと分かってから読む
    for _ in 0..4 {
        let before = names.booleans.len();
        for (k, l) in lines.iter().enumerate() {
            // 点を取る一般の定義でも、{0,1}^n の Σ で成分の数が決まる g(p) は、成分の関数としても使えるように開く
            if !candidate(l) || l.contains('∧') && crate::forms::owns(l, lines, params) || crate::generic::definition(l).is_some() && vectors::argument(l, params).is_none() {
                continue;
            }
            if let Ok(Some(t)) = rewrite::line(l, &names, params) {
                out[k] = t;
                changed = true;
            }
        }
        names.find_booleans(&out);
        if names.booleans.len() == before {
            break;
        }
    }
    changed.then_some(out)
}

/// 式の一覧に、この名前の関数の定義の行 `名前(…)=…` があるか（定義の表に無ければ、読めない行）
pub(crate) fn unread(name: &str) -> bool {
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    lines.iter().any(|l| rewrite::defined_name(l).is_some_and(|n| n == name))
}

/// これから読む行を書き直す（変わらなければ None）。左右の種類で決まらない書き方は Err
pub(crate) fn row(source: &str, params: &Params) -> Result<Option<String>, String> {
    if !candidate(source) || source.trim_start().starts_with("@boolean(") || crate::generic::definition(source).is_some() {
        return Ok(None);
    }
    // 名前だけの命題論理の行（x∨y・スライダーと同じ名前でも）は、今の読みのまま
    let (names, sets) = (crate::expand::names(), crate::expand::set_def);
    if crate::logic::propositional(source, &names, &sets).is_some() || crate::logic::quantified_propositional(source, &names, &sets).is_some() {
        return Ok(None);
    }
    // 式の一覧の行（もう書き直してある）から、名前の種類を読む
    let defs = crate::expand::current_defs();
    let mut lines = defs.views.lines();
    // 微分形式の ∧（文書 36 の RG2）
    if source.contains('∧') && (crate::forms::owns(source, &lines, params) || crate::forms::about_chains(source, &lines, params)) || crate::views::closed_forms::owns(source, &lines, params) {
        return Ok(None);
    }
    // ∀ で数の空間を動くベクトルの u∧v は、外積
    if source.contains('∧') && crate::views::vector_claims::wedges(source, &lines, params) {
        return Ok(None);
    }
    lines.push(source);
    let mut names = Names::read(&lines, params);
    names.find_booleans(&lines.iter().map(|l| l.to_string()).collect::<Vec<_>>());
    rewrite::line(source, &names, params)
}

impl Names {
    fn read(lines: &[&str], params: &Params) -> Names {
        let mut out = Names { sliders: params.keys().cloned().collect(), tuples: heads::tuples(lines), ..Default::default() };
        // 名前が名前を使うので（B = A ∪ C）、増えなくなるまで
        for _ in 0..4 {
            let before = out.kinds.clone();
            lines.iter().for_each(|l| out.add(l, params));
            if out.kinds == before {
                break;
            }
        }
        out
    }

    /// 定義の行 1 つから、左辺の名前の種類を足す
    fn add(&mut self, line: &str, params: &Params) {
        if let Some((name, args, kind)) = rewrite::head_kind(line, self, params) {
            if let Some(args) = args {
                self.functions.entry(name.clone()).or_insert(args);
            }
            let old = self.kinds.get(&name).copied().unwrap_or(Kind::Unknown);
            self.kinds.insert(name, old.max(kind));
        }
    }

    fn kind(&self, name: &str, params: &Params) -> Kind {
        if params.contains_key(name) || crate::equation::coord_index(name).is_some() || crate::equation::is_param_var(name) || matches!(name, "theta" | "phi" | "r") {
            return Kind::Value;
        }
        self.kinds.get(name).copied().unwrap_or(Kind::Unknown)
    }

    /// 書き直した行から、右辺が 0・1 の値の演算だけの関数を集める
    fn find_booleans(&mut self, lines: &[String]) {
        loop {
            let found: Vec<String> = lines.iter().filter_map(|l| rewrite::boolean_head(l, &self.booleans, &self.sliders)).filter(|n| !self.booleans.contains(n)).collect();
            if found.is_empty() {
                return;
            }
            self.booleans.extend(found);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_are_bits_or_nothing() {
        for (f, want) in [(Func::BAnd, [0.0, 0.0, 0.0, 1.0]), (Func::BOr, [0.0, 1.0, 1.0, 1.0]), (Func::BXor, [0.0, 1.0, 1.0, 0.0]), (Func::BImp, [1.0, 1.0, 0.0, 1.0])] {
            for (k, w) in want.iter().enumerate() {
                let (a, b) = ((k / 2) as f64, (k % 2) as f64);
                assert_eq!(value(f, &[a, b]), *w, "{f:?}({a}, {b})");
            }
            assert!(value(f, &[0.5, 1.0]).is_nan() && value(f, &[0.0, 2.0]).is_nan());
        }
        assert_eq!([value(Func::BNot, &[0.0]), value(Func::BNot, &[1.0])], [1.0, 0.0]);
        assert!(value(Func::BNot, &[-1.0]).is_nan());
    }

    /// 命令列に直した式が、関数の値と同じ（0・1 でない数では値なし）
    #[test]
    fn lowered_forms_agree() {
        let at = [0.0, 1.0, 0.5, 2.0, -1.0, 1.0 + 1e-12];
        for (_, f) in OPS {
            let arity = if f == Func::BNot { 1 } else { 2 };
            let e = Expr::Call(f, ["x", "y"][..arity].iter().map(|v| Expr::Var((*v).into())).collect());
            let p = crate::eval::Program::compile(&e, &["x", "y"]).unwrap();
            for x in at {
                for y in at {
                    let mut out = [0.0];
                    p.eval_batch_real(&[&[x], &[y]], &mut out);
                    let want = value(f, &[x, y][..arity]);
                    assert!(out[0] == want || out[0].is_nan() && want.is_nan(), "{f:?}({x}, {y}) = {}、{want}", out[0]);
                }
            }
        }
    }
}
