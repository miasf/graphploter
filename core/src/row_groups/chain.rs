//! 合成関数の偏微分（連鎖律）: $z=f(x,y),\ x=u+v,\ y=u-v$ の下の $\frac{\partial z}{\partial u}=\frac{\partial f}{\partial x}+\frac{\partial f}{\partial y}$。
//! $f$ は決めていない、何回でも微分できる関数。
//!
//! 行に出てくる導関数が $k$ 階までなら、等式の両辺は、点 $(x,y)$ での $f$ の $k$ 階までの偏微分係数だけで決まる。
//! $k$ 次までの多項式 $f=\sum c_{ij}x^iy^j$ の偏微分係数は、どの点でもどんな値の組にもなる。だから、係数 $c_{ij}$ を文字のままにした
//! 多項式で、どの $u,v,c_{ij}$ でも成り立つことが、どの $f$ でも成り立つことと同じ

use super::{ask, equation, names, renamed, single, squeezed, Group, Told};
use crate::views::set_of_sets::{matching, split};

/// $f(x,y)$ の、微分する階数ごとの偏微分
struct General {
    /// (x の次数, y の次数, 係数の名前)
    terms: Vec<(u32, u32, String)>,
}

impl General {
    fn new(order: u32, taken: &[String]) -> Option<General> {
        // 係数の名前は、一覧に無い文字から
        let mut free = (0..).map(|k| format!("C_{k}")).filter(|n| !taken.contains(&n.replace('_', "")) && !taken.contains(n));
        let mut terms = Vec::new();
        for total in 0..=order {
            for i in 0..=total {
                terms.push((i, total - i, free.next()?));
            }
        }
        Some(General { terms })
    }

    /// $\partial_x^a\partial_y^bf$ の、点 (x, y) を入れた文
    fn at(&self, a: u32, b: u32, x: &str, y: &str) -> String {
        let fall = |n: u32, k: u32| (0..k).map(|j| n - j).product::<u32>();
        let parts: Vec<String> = self.terms.iter().filter(|(i, j, _)| *i >= a && *j >= b).map(|(i, j, c)| format!("{}*{c}*({x})^({})*({y})^({})", fall(*i, a) * fall(*j, b), i - a, j - b)).collect();
        // 0 乗は書かない
        let clean = parts.iter().map(|p| p.replace(&format!("*({x})^(0)"), "").replace(&format!("*({y})^(0)"), "")).collect::<Vec<_>>();
        if clean.is_empty() { "0".into() } else { format!("({})", clean.join("+")) }
    }
}

/// `@diff(…)` の中の、変数ごとの階数（`u`・`u,2`・`x,y`・`x,1,y,1`）
fn orders(inside: &str) -> Option<Vec<(String, u32)>> {
    let mut out: Vec<(String, u32)> = Vec::new();
    for p in split(inside, |c| c == ',') {
        let p = p.trim();
        if let Ok(n) = p.parse::<u32>() {
            out.last_mut()?.1 = n;
        } else {
            out.push((single(p)?, 1));
        }
    }
    (!out.is_empty()).then_some(out)
}

/// 行の中の導関数 1 つ: 始まり・終わり・変数と階数・微分される名前
struct Part {
    from: usize,
    to: usize,
    by: Vec<(String, u32)>,
    of: String,
}

/// `@diff(x) f`・`f_(x)`・`z_(u)` を全部。`who`: 微分される名前
fn parts(row: &str, who: &[&str]) -> Option<Vec<Part>> {
    let mut out = Vec::new();
    for (at, _) in row.match_indices("@diff(") {
        let open = at + "@diff".len();
        let end = open + matching(&row[open..])?;
        let by = orders(&row[open + 1..end])?;
        let rest = &row[end + 1..];
        let skip = rest.len() - rest.trim_start().len();
        let word: String = rest.trim_start().chars().take_while(|c| c.is_alphanumeric()).collect();
        // @diff(x) f の後ろが (x,y) の形でもよい
        let of = who.iter().find(|n| word == **n)?.to_string();
        out.push(Part { from: at, to: end + 1 + skip + word.len(), by, of });
    }
    for n in who {
        for (at, _) in row.match_indices(&format!("{n}_(")) {
            if row[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{') {
                continue;
            }
            let open = at + n.len() + 1;
            let end = open + matching(&row[open..])?;
            // f_(xy) は x と y で 1 回ずつ
            let by: Vec<(String, u32)> = row[open + 1..end].chars().filter(|c| !c.is_whitespace()).map(|c| (c.to_string(), 1)).collect();
            out.push(Part { from: at, to: end + 1, by, of: n.to_string() });
        }
    }
    out.sort_by_key(|p| p.from);
    Some(out)
}

pub(super) fn read(group: &Group) -> Option<Told> {
    let (left, _) = equation(group.row)?;
    if !group.row.contains("@diff(") && !group.row.contains("_(") || single(left).is_some() {
        return None;
    }
    // z=f(x,y) の行
    let rows: Vec<String> = group.lines.iter().chain(group.above).cloned().collect();
    let (z, f) = rows.iter().find_map(|l| {
        let (h, r) = equation(l)?;
        let f = squeezed(r).strip_suffix("(x,y)").and_then(single)?;
        Some((single(h)?, f)).filter(|(z, f)| z != f && z.len() == 1 && !matches!(z.as_str(), "x" | "y"))
    })?;
    // f を決めた行があれば、ふつうの微分
    if rows.iter().any(|l| squeezed(l).starts_with(&format!("{f}(x,y)="))) {
        return None;
    }
    let put = |n: &str| rows.iter().find_map(|l| equation(l).filter(|(h, _)| single(h).as_deref() == Some(n)).map(|(_, r)| r.trim().to_string()));
    let (x, y) = (put("x")?, put("y")?);
    let inner: Vec<String> = names(&x).into_iter().chain(names(&y)).collect();
    if inner.is_empty() || inner.iter().any(|n| matches!(n.as_str(), "x" | "y") || *n == z || *n == f || group.params.contains_key(n)) || rows.iter().any(|l| x.contains('\'') || y.contains('\'') || l.contains('⦃')) {
        return None;
    }
    // x=g(t) のように、決めていない関数は、今までの段が読む
    if [&x, &y].iter().any(|t| crate::parser::parse(t).is_err()) {
        return None;
    }
    let found = parts(group.row, &[&f, &z])?;
    let order = found.iter().map(|p| p.by.iter().map(|b| b.1).sum::<u32>()).max().filter(|k| (1..=3).contains(k))?;
    let general = General::new(order, &rows.iter().flat_map(|l| names(l)).chain(names(group.row)).collect::<Vec<_>>())?;
    let whole = general.at(0, 0, &x, &y);
    let plain = |t: &str| renamed(t, &|n| if n == "x" { Some(format!("({x})")) } else if n == "y" { Some(format!("({y})")) } else if n == z || n == f { Some(whole.clone()) } else { None });
    let (mut out, mut at) = (String::new(), 0);
    for p in &found {
        if p.from < at {
            return None;
        }
        out += &plain(&group.row[at..p.from])?;
        // cos θ ∂f/∂x は (cos θ)·∂f/∂x
        if out.trim_end().ends_with(|c: char| c.is_alphanumeric() || c == ')' || c == '}') {
            out.push('*');
        }
        let outer = p.by.iter().all(|(n, _)| n == "x" || n == "y");
        out += &if outer {
            let count = |n: &str| p.by.iter().filter(|b| b.0 == n).map(|b| b.1).sum::<u32>();
            general.at(count("x"), count("y"), &x, &y)
        } else if p.by.iter().all(|(n, _)| inner.contains(n)) && p.of == z {
            p.by.iter().rev().fold(whole.clone(), |body, (n, k)| {
                let word = crate::generic::body::written(n);
                if *k == 1 { format!("( @diff({word}) {body} )") } else { format!("( @diff({word},{k}) {body} )") }
            })
        } else {
            return None;
        };
        at = p.to;
    }
    out += &plain(&group.row[at..])?;
    let mut letters: Vec<String> = inner.clone();
    letters.extend(names(&out));
    letters.extend(general.terms.iter().map(|t| t.2.replace('_', "")));
    letters.sort();
    letters.dedup();
    letters.retain(|n| !matches!(n.as_str(), "e" | "i") && !group.params.contains_key(n));
    let every: String = letters.iter().map(|n| format!("@forall({}) ", crate::generic::body::written(n))).collect();
    let out = format!("{every}({out})");
    let said = ask(&[], &out, &crate::eval::Params::new(), group.space)?;
    let truth = said.truth?;
    Some(Told { firm: true, ..Told::new(truth, if truth { format!("合成関数の微分の公式（連鎖律）で、何回でも微分できるどの {f} でも成り立つ（真）") } else { format!("合成関数の微分の公式（連鎖律）で計算すると、左右が違う {f} があります（偽）") }) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn derivatives_in_a_row() {
        let p = parts("@diff(u) z = @diff(x) f + @diff(y,2) f", &["f", "z"]).unwrap();
        assert_eq!(p.iter().map(|p| (p.of.as_str(), p.by[0].0.as_str(), p.by[0].1)).collect::<Vec<_>>(), [("z", "u", 1), ("f", "x", 1), ("f", "y", 2)]);
        let p = parts("z_(u)=f_(xy)", &["f", "z"]).unwrap();
        assert_eq!(p[1].by.len(), 2);
    }

    #[test]
    fn a_general_polynomial() {
        let g = General::new(1, &[]).unwrap();
        assert_eq!(g.at(1, 0, "u", "v"), "(1*C_2)");
        assert_eq!(g.at(2, 0, "u", "v"), "0");
    }
}
