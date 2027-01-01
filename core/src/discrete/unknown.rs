//! 座標でもスライダーでもない文字 1 つの方程式 $t^2=4$・$s^2-5s+6=0$・$\sin\theta=\frac12$ の行。
//!
//! 描く座標が無いので図は無く、解（実数）を答える。今までは「変数 s は使えません」の誤りだった行だけを受ける。
//! 解は座標 $x$ の方程式の行と同じ道（[`crate::exact::solve::equation_report`]。元の式に入れて確かめてある）で、厳密に求まったときだけ

use crate::eval::Params;
use crate::exact::Outcome;
use crate::parser::{Chain, Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// 並べる解の個数
const LISTED: usize = 12;

/// 方程式の、ただ 1 つの決めていない文字。座標・値を決める行・記号のある行では None
pub(crate) fn letter(s: &str, chains: &[Chain], params: &Params) -> Option<String> {
    if s.matches('=').count() != 1 || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦∞'".contains(c)) || ["@diff(", "@int", "@sum", "@prod", "@lim(", "@cases", "@forall", "@exists"].iter().any(|w| s.contains(w)) {
        return None;
    }
    let [chain] = chains else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    // s = 3 は s を決める行
    if matches!(l, Expr::Var(_)) || super::letters::is_head(l) {
        return None;
    }
    let mut free = Vec::new();
    l.collect_vars(&mut free);
    r.collect_vars(&mut free);
    free.sort();
    free.dedup();
    free.retain(|n| !params.contains_key(n));
    let [x] = free.as_slice() else { return None };
    let greek = ["alpha", "beta", "gamma", "theta", "phi", "varphi", "psi", "lambda", "mu"].contains(&x.as_str()) && !crate::high_rows::mentioned(s, x);
    let short = greek || x.chars().count() == 1 && !matches!(x.as_str(), "x" | "y" | "z" | "w" | "r" | "e" | "i");
    // a > 0 と宣言した文字の √(a²) = a は、方程式でなく、宣言した範囲での主張
    // v² = g(v,v) は、計量の決まりの書き方
    let paired = s.replace(' ', "").contains(&format!("({x},{x})"));
    // f(2)f(3)=f(6) の f は、決めていない関数
    let function = !crate::antiderivatives::valued_letters(s, params).is_empty();
    (short && !paired && !function && !crate::expand::is_defined(x) && !crate::high_rows::ranged(s, x, params)).then(|| x.clone())
}

pub(crate) fn row(row: &Row) -> Option<Shaped> {
    let s = row.source;
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let x = letter(s, &chains, row.params)?;
    // 4 次元以上では t も座標のことがある
    if crate::equation::coord_index(&x).is_some_and(|k| k < row.space.dims) {
        return None;
    }
    let report = crate::exact::solve::equation_report(s, row.params, crate::exact::DEFAULT_WORK / 5)?;
    let name = crate::expand::screen_name(&x);
    let answer = listed(&report, &name)?;
    crate::views::note_sliders(s, row.params);
    Some(Shaped::Scene(Scene::new(format!("{name} の方程式（図の座標ではない文字）。{answer}"))))
}

/// 方程式の解 `report` の文: 「実数の解は 2 個: t = -1、2」
pub(crate) fn listed(report: &crate::exact::Report, name: &str) -> Option<String> {
    let Outcome::Found(crate::exact::term::Term::List(points)) = &report.outcome else { return None };
    let values: Vec<f64> = points.iter().map(|p| crate::exact::ball::value(p, 64).ok().map(|v| v.to_f64().0)).collect::<Option<_>>()?;
    let list = values.iter().take(LISTED).map(|v| super::shown(*v)).collect::<Vec<_>>().join("、");
    Some(if values.is_empty() {
        // 一般解・区間・解なしは、厳密な答えの行が言う
        if report.latex.contains("実数の解はありません") { "実数の解はありません".to_string() } else { "解は下の厳密な答えに".to_string() }
    } else if values.len() > LISTED {
        format!("実数の解は {} 個: {list}、…", values.len())
    } else {
        format!("実数の解は {} 個: {name} = {list}", values.len())
    })
}
