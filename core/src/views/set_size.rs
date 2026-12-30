//! 集合の行の説明を、数学の意味で言う（文書 33 の TI13）: 全部を見つけた有限集合は「有限集合（2 個: 1, 3）」。
//!
//! 今までの道は、描いた印から「像集合（近似）」と言っていた。ここは、描いた後に、集合の要素が**全部**分かるかを正確な道に聞く:
//!
//! - 数直線の集合は、端で切った数直線（[`super::topology::elements`]。開閉・長さの文と同じもの）
//! - 有限集合・整数の条件・解ける条件・約数の集合は、要素を並べる道（[`super::set_of_sets::elements`]。大きさ $|A|$ と同じもの）
//! - 平面・空間の点の条件は、成分ごとの影 $\{x\mid\exists y\ \dots\}$ を量化の無い条件に直し、影が有限集合なら、組すべてを文の判定で調べる
//!
//! どれでも決まらなければ何も言わない（「像集合（近似）」のまま）

mod solutions;

use super::setmath::Num;
use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// 文に並べる要素の数
const SHOWN: usize = 8;
/// 影の組を調べる数の上限
const PAIRS: usize = 256;

/// 集合の像を描いた、要素が有限個かもしれない絵か（枝ごとに分けたものも）。区間・領域は、行の説明のために数直線の全体で決めてある
/// （開閉と長さの文が付いた）ときだけ見る（長い計算を足さない）
fn imaged(p: &Plot) -> bool {
    match p {
        Plot::SetImage(i) => i.scattered() || super::topology::settled(),
        Plot::Multi(v) => !v.is_empty() && v.iter().all(imaged),
        Plot::Scene(s) => s.kind.starts_with("有理数 ℚ の像"),
        _ => false,
    }
}

/// 行の集合（定義の行なら右辺）。点の名前 P の集合は、平面の点の集合に直す
fn read(source: &str, params: &Params) -> Option<SetE> {
    let parse = |s: &str| crate::parser::parse_set(s.trim(), &crate::expand::names()).ok();
    let set = parse(source).or_else(|| parse(source.split_once('=')?.1))?;
    match crate::equation::named_point_set(&Formula::Set(set), params) {
        Formula::Set(s) => Some(s),
        _ => None,
    }
}

/// 描いた集合の要素が全部分かれば、行の種類の文を有限集合にする。∃ の番号を途中までしか調べずに描いた絵なら、全部の要素の絵に替える
pub(crate) fn name(source: &str, plot: Plot, params: &Params, space: &Space) -> Plot {
    if !imaged(&plot) || crate::expand::kind_label().is_some() || crate::set_image::value_color() {
        return plot;
    }
    let Some(set) = read(source, params) else { return plot };
    let Some((text, items)) = crate::expand::trial(|| words(&set, params).or_else(|| solutions::words(&set, params))) else { return plot };
    match crate::expand::def_line() {
        Some(name) => crate::expand::mark_def_line(&name, Some(text.clone())),
        None => crate::expand::set_kind(text.clone()),
    }
    let partial = |n: &str| n.contains(crate::logic::PARTIAL_NOTE);
    if items.is_empty() || !crate::expand::noted(&partial) {
        return plot;
    }
    crate::expand::note_params(&plot.used_params());
    let notes = crate::expand::notes();
    crate::expand::clear_notes();
    notes.iter().filter(|n| !partial(n)).for_each(|n| crate::expand::add_note(n));
    let at: Vec<Vec<f64>> = items.iter().map(|p| p.iter().map(|n| n.v).collect()).collect();
    crate::set_image::dots(at.iter().map(Vec::as_slice), text, space)
}

/// 有限集合の文と要素。要素が全部は分からなければ None
fn words(set: &SetE, params: &Params) -> Option<(String, Vec<Vec<Num>>)> {
    // 複素平面の集合の点の数と並びは、注に書いてある（views/complex_sets.rs）
    if super::complex_sets::is_complex(set) {
        return super::set_of_sets::finite_count(set).map(|n| (if n == 0.0 { "空集合" } else { "有限集合" }.into(), Vec::new()));
    }
    let items = elements(set, params)?;
    Some((text_of(&items), items))
}

/// 集合の文の要素の全部（連立の解も）。有限個に決まらなければ None
pub(crate) fn finite(source: &str, params: &Params) -> Option<Vec<Vec<Num>>> {
    let set = read(source, params)?;
    let all = |w: &(String, Vec<Vec<Num>>)| w.0 == "空集合" || w.0.starts_with("有限集合") && !w.1.is_empty();
    crate::expand::trial(|| words(&set, params).or_else(|| solutions::words(&set, params))).filter(all).map(|w| w.1)
}

fn text_of(items: &[Vec<Num>]) -> String {
    if items.is_empty() {
        return "空集合".into();
    }
    let list: Vec<String> = items.iter().take(SHOWN).map(|p| point_text(p)).collect();
    format!("有限集合（{} 個: {}{}）", crate::timing::count_text(items.len() as f64), crate::generic::atoms::shown(&list.join(", ")), if items.len() > SHOWN { ", …" } else { "" })
}

/// 整数の要素の並びの、有限集合の文（[`crate::set_image::whole_elements`]）
pub(crate) fn listed(v: &[Vec<f64>]) -> Option<String> {
    let nums: Vec<Vec<Num>> = v.iter().map(|p| p.iter().map(|x| super::setmath::number(&Expr::Num(*x))).collect()).collect::<Option<_>>()?;
    Some(text_of(&nums))
}

/// 要素の名前が i の集合 {i² ∣ i ∈ (0, 3)} の i は、虚数単位でなく文字
pub(super) fn lettered(set: SetE) -> SetE {
    match &set {
        SetE::Builder { point, cond } => match crate::bound::imaginary_element(point, cond) {
            Some((point, cond)) => SetE::Builder { point, cond: Box::new(cond) },
            None => set,
        },
        _ => set,
    }
}

/// 0 で割り切れるか・0 を法とする余りの条件 `mod(n, 0) = 0`（0 ∣ n）があるか。計算では値が無いので、集合の要素を言い切れない
fn by_zero(set: &SetE) -> bool {
    let found = std::cell::Cell::new(false);
    Formula::Set(set.clone()).rewrite_exprs(&|e| {
        e.rewrite(&|x| {
            if matches!(x, Expr::Call(crate::functions::Func::Mod, a) if a.get(1) == Some(&Expr::Num(0.0))) {
                found.set(true);
            }
            None
        });
        Some(e.clone())
    });
    found.get()
}

/// 集合の要素の全部（小さい順）。有限個に決まらなければ None
pub(crate) fn elements(set: &SetE, params: &Params) -> Option<Vec<Vec<Num>>> {
    let mut set = set.clone();
    for _ in 0..32 {
        let SetE::Named(n) = &set else { break };
        set = crate::expand::set_def(n)?;
    }
    let set = &lettered(set);
    if by_zero(set) {
        return None;
    }
    let dims = crate::logic::arity(set, &crate::expand::set_def).ok()?;
    if dims == 1 {
        if let Some(v) = super::topology::elements(set) {
            return Some(v.into_iter().map(|n| vec![n]).collect());
        }
    }
    super::set_of_sets::elements(set)
        .or_else(|| {
            let v = crate::set_image::whole_elements(set, params)?;
            v.iter().map(|p| p.iter().map(|x| super::setmath::number(&Expr::Num(*x))).collect()).collect()
        })
        .or_else(|| match dims {
            // 方程式 1 本の解の全体（文書 33）
            1 => solutions::words(set, params).filter(|w| !w.1.is_empty() || w.0 == "空集合").map(|w| w.1).or_else(|| counted(set, params)),
            2 | 3 => shadows(set, params),
            _ => None,
        })
}

/// 式では解けない方程式 $\{x\mid e^x=x+2\}$ の解の全部。漏れが無いことを区間の計算で示せたときだけ
pub(super) fn counted(set: &SetE, params: &Params) -> Option<Vec<Vec<Num>>> {
    let SetE::Builder { point: Expr::Var(x), cond } = set else { return None };
    let (mut range, mut rest) = (None, Vec::new());
    for f in crate::logic::conjuncts(cond) {
        match f {
            Formula::In(Expr::Var(v), s @ (SetE::Numbers('ℝ') | SetE::Interval { .. })) if v == x && range.is_none() => range = Some(s.clone()),
            f @ Formula::Chain(_) => rest.push(f.clone()),
            _ => return None,
        }
    }
    let roots = crate::judge::real_zeros::solutions(x, range.as_ref(), &Formula::And(rest), params)?;
    Some(roots.into_iter().map(|r| vec![r.exact.as_ref().and_then(super::setmath::number).unwrap_or_else(|| Num::new(Expr::Num(r.at), r.at, None))]).collect())
}

/// 点の条件で書いた集合の交わり $A\cap B$ を、条件を並べた 1 つの集合 $\{(x,y)\mid\varphi,\ \psi\}$ にする（名前は開く）。ほかの形は None
pub(super) fn merged(set: &SetE, depth: usize) -> Option<SetE> {
    if depth > 32 {
        return None;
    }
    match set {
        SetE::Named(n) => merged(&crate::expand::set_def(n)?, depth + 1),
        SetE::Builder { point: Expr::Tuple(p), .. } if p.iter().all(|e| matches!(e, Expr::Var(_))) => Some(set.clone()),
        SetE::Inter(a, b) => {
            let (SetE::Builder { point: Expr::Tuple(p), cond: f }, SetE::Builder { point: Expr::Tuple(q), cond: g }) = (merged(a, depth + 1)?, merged(b, depth + 1)?) else { return None };
            if p.len() != q.len() {
                return None;
            }
            let own = |v: &str| q.iter().position(|e| matches!(e, Expr::Var(n) if n == v)).map(|k| p[k].clone());
            let g = crate::logic::substitute(&g, &own);
            Some(SetE::Builder { point: Expr::Tuple(p), cond: Box::new(Formula::And(vec![*f, g])) })
        }
        _ => None,
    }
}

/// 点の条件 $\{(x,y)\mid x^2+y^2=1,\ y=x\}$ の要素: 成分ごとの影がどれも有限集合なら、組すべてを調べる
fn shadows(set: &SetE, params: &Params) -> Option<Vec<Vec<Num>>> {
    let set = merged(set, 0)?;
    let SetE::Builder { point, cond } = &set else { return None };
    let names: Vec<String> = crate::bound::distinct_names(point)?.into_iter().map(String::from).collect();
    // 不等式だけの条件（領域）は、点にならない
    if !has_equation(cond) {
        return None;
    }
    let mut pairs: Vec<Vec<Num>> = vec![Vec::new()];
    for v in &names {
        let body = names.iter().filter(|w| *w != v).fold((**cond).clone(), |f, w| Formula::Quant { exists: true, var: w.clone(), range: None, body: Box::new(f) });
        let flat = crate::judge::regions::exact(&body, params, &crate::expand::set_def, std::slice::from_ref(v))?;
        let side = super::topology::elements(&SetE::Builder { point: Expr::Var(v.clone()), cond: Box::new(flat) })?;
        if pairs.len() * side.len() > PAIRS {
            return None;
        }
        pairs = pairs.iter().flat_map(|p| side.iter().map(move |n| p.iter().chain([n]).cloned().collect())).collect();
    }
    // 小数でしか分からない成分では、条件を正確に調べられない
    if pairs.iter().flatten().any(|n| !is_exact(n)) {
        return None;
    }
    let mut out = Vec::new();
    for p in pairs {
        let at = |v: &str| names.iter().position(|n| n == v).map(|k| p[k].expr());
        if crate::judge::holds(&crate::logic::substitute(cond, &at), params)? {
            out.push(p);
        }
    }
    Some(out)
}

/// 条件に等式があるか
fn has_equation(f: &Formula) -> bool {
    match f {
        Formula::Chain(c) => c.rels.contains(&crate::parser::Rel::Eq),
        Formula::And(v) | Formula::Or(v) => v.iter().any(has_equation),
        _ => false,
    }
}

/// 点の文（数 1 つなら数）
pub(super) fn point_text(p: &[Num]) -> String {
    let parts: Vec<String> = p.iter().map(number_text).collect();
    match parts.as_slice() {
        [one] => one.clone(),
        // 小数でしか分からない成分があれば、点の全体に ≈ を 1 つ
        _ if parts.iter().any(|t| t.starts_with('≈')) => format!("≈ ({})", p.iter().map(|n| super::table::number_text(n.v)).collect::<Vec<_>>().join(", ")),
        _ => format!("({})", parts.join(", ")),
    }
}

/// 数の文: 正確に書けるもの（1/3・√2）はそのまま、書けないものは「≈ 0.7391」
fn number_text(n: &Num) -> String {
    let decimal = super::table::number_text(n.v);
    if decimal.replace('−', "-").parse() == Ok(n.v) {
        return decimal;
    }
    match exact_text(n) {
        Some(t) => t,
        None => format!("≈ {decimal}"),
    }
}

/// 式から正確に決まった数か（解いて出た、小数でしか分からない端でないか）
pub(crate) fn is_exact(n: &Num) -> bool {
    n.q.is_some() || !matches!(n.expr(), Expr::Num(_))
}

/// 式から正確に決まった数の、地の文（√2・(1+√5)/2）。小数でしか分からない数・長い式は None
pub(crate) fn exact_text(n: &Num) -> Option<String> {
    if !is_exact(n) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let params = Params::new();
    let term = crate::exact::convert::Converter::new(&defs, &params).term(&n.expr()).ok()?;
    let near = crate::exact::ball::value(&term, 64).ok()?.to_f64();
    // 式の値が、解いた値と合うときだけ
    ((near.0 - n.v).abs() <= 1e-9 * n.v.abs().max(1.0) && near.1.abs() <= 1e-12).then(|| crate::exact::plain::text(&term))?
}
