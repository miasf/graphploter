//! 左辺にも $O$・$o$ のある規則: $o(x)+o(x)=o(x)$・$O(x)\,o(x)=o(x^2)$・$x\,O(x^2)=O(x^3)$・$O(x^2)=o(x)\ (x\to0)$。
//!
//! 左辺の記号は、その大きさのどの関数でもよい。だから、左辺の項ごとに、右辺の大きさとの比 $\frac{g}{G}$ の極限を見る:
//!
//! | 右辺 | 左辺の項が入る条件 |
//! |---|---|
//! | $O(G)$ | 比が有限の値に近づく |
//! | $o(G)$ | 比が 0 に近づく。$o(g)$ の項なら、有限の値でもよい |
//!
//! 入らない項が 1 つでもあれば偽（ほかの項の関数を 0 にすれば、その項だけが残る）

use super::{exact_limit, factors, outside, parse, product, read_toward, split_right, terms, Limit, Sign, Toward, TOWARD};
use crate::eval::Params;
use crate::parser::Expr;
use crate::scene::Scene;

/// 左辺の項: 小さい方（$o$）か・大きさ。記号の無い項は None
fn size(t: &Expr) -> Option<(Option<bool>, Expr)> {
    let mut fs = Vec::new();
    factors(t, false, &mut fs);
    let (marks, rest): (Vec<_>, Vec<_>) = fs.into_iter().partition(|(f, _)| matches!(f, Expr::Var(v) if Sign::of(v).is_some()));
    let mut small = None;
    for (m, under) in &marks {
        let Expr::Var(v) = m else { return None };
        let own = match Sign::of(v)? {
            Sign::Big => false,
            Sign::Small => true,
            _ => return None,
        };
        (!under).then_some(())?;
        small = Some(small.unwrap_or(false) || own);
    }
    Some((small, product(rest)))
}

/// 左辺に記号のある主張 `f=O(g)`。この形でなければ None
pub(super) fn told(text: &str, params: &Params) -> Option<Scene> {
    let (toward, body) = match text.strip_prefix(TOWARD) {
        Some(rest) => {
            let (i, _) = super::close(rest)?;
            (read_toward(&rest[..i]).ok()??, rest[i + 1..].trim())
        }
        None => (Toward { var: "n".into(), target: Expr::Num(f64::INFINITY), side: 0, implied: true }, text),
    };
    let cuts = outside(body, &|c| c == '=');
    let [(i, _)] = cuts.as_slice() else { return None };
    let (left, right) = (parse(&body[..*i]).ok()?, parse(&body[i + 1..]).ok()?);
    if !super::NAMES.iter().any(|n| left.uses_var(n)) {
        return None;
    }
    let (sign, h, g) = split_right(&right)?;
    let strict = match sign {
        Sign::Big => false,
        Sign::Small => true,
        _ => return None,
    };
    let mut names = Vec::new();
    [&left, &right].iter().for_each(|e| e.collect_vars(&mut names));
    if names.iter().any(|v| *v != toward.var && !super::NAMES.contains(&v.as_str()) && !params.contains_key(v)) {
        return None;
    }
    let mut all = Vec::new();
    terms(&left, false, &mut all);
    if let Some(h) = &h {
        terms(h, true, &mut all);
    }
    // 記号の無い項は、まとめて 1 つの関数
    let mut plain: Option<Expr> = None;
    let mut parts = Vec::new();
    for (t, minus) in &all {
        let (small, g) = size(t)?;
        match small {
            Some(s) => parts.push((Some(s), g)),
            None => {
                let t = if *minus { Expr::Neg(Box::new(t.clone())) } else { t.clone() };
                plain = Some(plain.map_or(t.clone(), |p| crate::diff::add(p, t)));
            }
        }
    }
    parts.extend(plain.map(|p| (None, p)));
    let mut open = false;
    let mut kind = None;
    for (small, e) in &parts {
        // 大きさの比（x → 0 の 1/x も ∞ と分かるように）
        let ratio = Expr::Call(crate::functions::Func::Abs, vec![crate::diff::div(e.clone(), g.clone())]);
        let limit = exact_limit(&ratio, &toward.var, &toward.target, toward.side, params);
        let fits = match limit {
            Limit::Value(v) => !strict || v == 0.0 || *small == Some(true),
            Limit::Infinite(_) => false,
            Limit::None | Limit::Unknown => {
                open = true;
                continue;
            }
        };
        if !fits && kind.is_none() {
            let what = match small {
                Some(true) => "左辺の o の項",
                Some(false) => "左辺の O の項",
                None => "左辺の、記号の無い項",
            };
            let ratio = if matches!(limit, Limit::Infinite(_)) { "右辺の大きさとの比が ∞ になる" } else { "右辺と同じ大きさの" };
            kind = Some(format!("成り立たない（偽）。{what}に、{ratio}ものがあります"));
        }
    }
    let kind = match kind {
        Some(k) => k,
        None if open => "真か偽か、決められません: 大きさの比の極限が分かりません".into(),
        None => "成り立つ（真）。左辺のどの項も、右辺の大きさに収まります".into(),
    };
    let note = if toward.implied { "（n → ∞ と読みました）" } else { "" };
    Some(Scene::new(format!("{kind}{note}")))
}
