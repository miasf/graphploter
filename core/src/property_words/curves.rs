//! 曲線・曲面の量の短い書き方を、定義の式に。
//!
//! | 書き方 | 定義 |
//! |---|---|
//! | $\kappa_c(t)$・$\kappa(c)$（$c(t)=(\dots)$） | $\frac{\lvert c'(t)\times c''(t)\rvert}{\lvert c'(t)\rvert^3}$ |
//! | $\tau_c(t)$・$\tau(c)$（空間の曲線） | $\frac{\det(c'(t),c''(t),c'''(t))}{\lvert c'(t)\times c''(t)\rvert^2}$ |
//! | $K_X(u,v)$・$K(X)$（$X(u,v)=(\dots)$） | $\frac{LN-M^2}{EG-F^2}$ |
//! | $H_X(u,v)$・$H(X)$ | $\frac{EN-2FM+GL}{2(EG-F^2)}$（法線は $X_u\times X_v$ の向き） |
//! | $K_f(x,y)$・$H_f(x,y)$（$f(x,y)$ は数） | グラフ $(x,y,f(x,y))$ の量 |
//!
//! 引数の無い $\kappa(c)$ は、曲線の文字のままの式（等式なら、どの $t$ でも）。$H_f$ は、ほかの段がヘッセ行列と読むので、グラフの平均曲率は
//! $H(f)$ と書いたときだけ。κ・τ・K・H を行で決めた一覧では、何もしない

use super::*;
use crate::parser::Tok;

#[derive(Clone, Copy, PartialEq)]
enum Quantity {
    Bend,
    Twist,
    Gauss,
    Mean,
}

fn quantity(name: &str) -> Option<(Quantity, &'static str)> {
    Some(match name {
        "kappa" => (Quantity::Bend, "曲率 κ"),
        "tau" => (Quantity::Twist, "捩率（ねじれ率）τ"),
        "K" => (Quantity::Gauss, "ガウス曲率 K"),
        "H" => (Quantity::Mean, "平均曲率 H"),
        _ => return None,
    })
}

/// この段が見る字の並びがあるか
pub(super) fn about(l: &str) -> bool {
    ["{tau}", "{kappa_", "{tau_", "H_(", "{kappa}_", "{kappa} (", "{kappa}(", "tau_(", "tau (", "tau(", "K_(", "K(", "H("].iter().any(|h| l.contains(h))
}

/// 名前の付いた曲線・曲面の、量の式。引数 `at` が無ければ、決めた行の文字で
fn formula(sheet: &Sheet, q: Quantity, name: &str, at: Option<Vec<String>>) -> Option<(String, String)> {
    let (args, body) = sheet.page.function(name)?;
    let f = crate::views::written(name);
    let size = {
        let b = body.trim();
        if b.starts_with('(') && matching(b) == Some(b.len() - 1) { split(&b[1..b.len() - 1], |c| c == ',').len() } else { 1 }
    };
    let at = at.unwrap_or_else(|| args.clone());
    if at.len() != args.len() {
        return None;
    }
    let p = at.join(",");
    let shown = show(name);
    match (q, args.len(), size) {
        (Quantity::Bend, 1, 2 | 3) => Some((format!("((abs({f}'({p})×{f}''({p})))/(abs({f}'({p}))^(3)))"), format!("κ = |{shown}′ × {shown}″| / |{shown}′|³"))),
        (Quantity::Twist, 1, 3) => Some((
            format!("(({f}'({p})×{f}''({p}))*{f}'''({p}))/(abs({f}'({p})×{f}''({p}))^(2))"),
            format!("τ = ({shown}′ × {shown}″)·{shown}‴ / |{shown}′ × {shown}″|²"),
        ))
        .map(|(t, by)| (format!("({t})"), by)),
        (Quantity::Gauss | Quantity::Mean, 2, 1 | 3) => {
            let (u, v) = (crate::views::written(&args[0]), crate::views::written(&args[1]));
            let graph = size == 1;
            let d = |k: &str| format!("{f}_({k})({p})");
            // グラフ (u, v, f(u, v)) の接ベクトルと、2 階の偏導関数
            let first = |k: usize| match (graph, k) {
                (true, 0) => format!("(1,0,{})", d(&u)),
                (true, _) => format!("(0,1,{})", d(&v)),
                (false, 0) => d(&u),
                (false, _) => d(&v),
            };
            let second = |k: &str| if graph { format!("(0,0,{})", d(k)) } else { d(k) };
            let normal = |k: &str| format!("({}*({}×{}))", second(k), first(0), first(1));
            let (a, b, c) = (normal(&format!("{u}{u}")), normal(&format!("{u}{v}")), normal(&format!("{v}{v}")));
            let dot = |i: usize, j: usize| format!("({}*{})", first(i), first(j));
            let area = format!("({}*{}-{}^(2))", dot(0, 0), dot(1, 1), dot(0, 1));
            Some(match q {
                Quantity::Gauss => (format!("(({a}*{c}-{b}^(2))/({area}^(2)))"), "K = (LN − M²) / (EG − F²)".into()),
                _ => (
                    format!("(({}*{c}-2*{}*{b}+{}*{a})/(2*{area}^((3)/(2))))", dot(0, 0), dot(0, 1), dot(1, 1)),
                    format!("H = (EN − 2FM + GL) / (2(EG − F²))（法線は {} の向き）", if graph { "上".to_string() } else { format!("{shown}_{u} × {shown}_{v}") }),
                ),
            })
        }
        _ => None,
    }
}

/// 行の中の短い書き方を、定義の式に
pub(super) fn read(sheet: &mut Sheet, t: &str) -> Option<String> {
    if !about(t) {
        return None;
    }
    let s = Scan::new(t)?;
    let (mut out, mut from, mut changed) = (String::new(), 0, false);
    let mut k = 0;
    while k < s.len_tokens() {
        let here = k;
        k += 1;
        let Some(Tok::Var(v)) = s.tok(here) else { continue };
        // κ_c は、字句では 1 つの名前 kappa_c のこともある
        let (head, joined) = match v.split_once('_') {
            Some((h, c)) => (h, Some(c.to_string())),
            None => (v.as_str(), None),
        };
        let Some((q, word)) = quantity(head) else { continue };
        if sheet.page.taken(head) || sheet.bound(head).is_some() || sheet.page.function(head).is_some() {
            continue;
        }
        let call = |k: usize| s.close(k).filter(|_| s.tok(k) == Some(&Tok::LParen)).map(|c| (s.arguments(k, c), c + 1));
        let own = |n: &str| name_of(n).or_else(|| Some(n.trim().to_string())).filter(|n| sheet.page.function(n).is_some());
        // 添字の κ_(c)(t)・κ_c(t)・κ_c と、κ(c)
        let sub = match (joined, s.tok(here + 1)) {
            (Some(c), _) => Some((c, here + 1)),
            (None, Some(Tok::Sub)) => match call(here + 2) {
                Some((a, end)) if a.len() == 1 => Some((a[0].clone(), end)),
                _ => match s.tok(here + 2) {
                    Some(Tok::Var(c)) => Some((c.clone(), here + 3)),
                    _ => None,
                },
            },
            _ => None,
        };
        let (name, at, end) = match sub {
            Some((c, next)) => {
                let Some(name) = own(&c) else { continue };
                match call(next) {
                    Some((a, end)) => (name, Some(a), end),
                    None => (name, None, next),
                }
            }
            None => {
                let Some((a, end)) = call(here + 1) else { continue };
                let [c] = a.as_slice() else { continue };
                let Some(name) = own(c) else { continue };
                (name, None, end)
            }
        };
        // H_f(x, y) はヘッセ行列
        if q == Quantity::Mean && at.is_some() && sheet.page.function(&name).is_some_and(|(_, b)| !b.trim().starts_with('(')) {
            continue;
        }
        let Some((text, by)) = formula(sheet, q, &name, at) else { continue };
        sheet.by(format!("{word}: {by}"));
        out += &s.chars(from, s.start(here));
        out += &text;
        from = s.end(end - 1);
        k = end;
        changed = true;
    }
    if !changed {
        return None;
    }
    out += &s.chars(from, s.len());
    Some(out)
}
