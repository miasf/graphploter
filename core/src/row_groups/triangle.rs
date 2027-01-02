//! 三角形 $\triangle ABC$ の辺と角のいくつかを数で決めた行の下の、残りの辺・角・面積の主張。
//!
//! 決まった量から、余弦定理・正弦定理・角の和で決まる量を式のまま順に求め、主張の文字に入れて、数だけの等式にする。
//! 辺（か正弦）の比 $a:b:c=5:7:8$・$\frac a5=\frac b7=\frac c8$ だけなら、相似な三角形のどれでも同じ、角だけの主張に答える。
//! 2 辺と、その間でない角で 2 通りの三角形があるときは、何も言わない

use super::{constant, filled, names, note_values, number, squeezed, values::values_above, Group, Told};

const SIDES: [&str; 3] = ["a", "b", "c"];
const ANGLES: [&str; 3] = ["A", "B", "C"];

/// 決まった量の、式と値
#[derive(Clone)]
struct Known {
    text: String,
    value: f64,
}

#[derive(Default)]
struct Triangle {
    side: [Option<Known>; 3],
    angle: [Option<Known>; 3],
}

fn known(text: String) -> Option<Known> {
    let value = number(&text)?;
    Some(Known { text, value })
}

impl Triangle {
    /// 1 つ決める。決まる量が無ければ false
    fn grow(&mut self) -> bool {
        for k in 0..3 {
            let (m, n) = ((k + 1) % 3, (k + 2) % 3);
            if self.angle[k].is_none() {
                let found = match (&self.angle[m], &self.angle[n], &self.side[0], &self.side[1], &self.side[2]) {
                    (_, _, Some(_), Some(_), Some(_)) => {
                        let [o, p, q] = [k, m, n].map(|j| self.side[j].as_ref().map_or("", |s| s.text.as_str()));
                        known(format!("arccos((({p})^(2)+({q})^(2)-({o})^(2))/(2*({p})*({q})))"))
                    }
                    (Some(p), Some(q), ..) => known(format!("pi-({})-({})", p.text, q.text)),
                    _ => None,
                };
                // 向かいの辺が、角の分かっている辺より短ければ、鋭角に決まる
                let found = found.or_else(|| {
                    let own = self.side[k].as_ref()?;
                    [m, n].into_iter().find_map(|j| {
                        let (s, a) = (self.side[j].as_ref()?, self.angle[j].as_ref()?);
                        (own.value < s.value * (1.0 - 1e-9)).then(|| known(format!("arcsin(({})*sin({})/({}))", own.text, a.text, s.text))).flatten()
                    })
                });
                if found.is_some() {
                    self.angle[k] = found;
                    return true;
                }
            }
            if self.side[k].is_none() {
                let between = match (&self.side[m], &self.side[n], &self.angle[k]) {
                    (Some(p), Some(q), Some(a)) => known(format!("sqrt(({0})^(2)+({1})^(2)-2*({0})*({1})*cos({2}))", p.text, q.text, a.text)),
                    _ => None,
                };
                let found = between.or_else(|| {
                    let own = self.angle[k].as_ref()?;
                    [m, n].into_iter().find_map(|j| {
                        let (s, a) = (self.side[j].as_ref()?, self.angle[j].as_ref()?);
                        known(format!("({})*sin({})/sin({})", s.text, own.text, a.text))
                    })
                });
                if found.is_some() {
                    self.side[k] = found;
                    return true;
                }
            }
        }
        false
    }

    /// 数で見て、本当に三角形か
    fn real(&self) -> bool {
        let side = |k: usize| self.side[k].as_ref().map(|s| s.value);
        let angle = |k: usize| self.angle[k].as_ref().map(|s| s.value);
        let positive = (0..3).all(|k| side(k).is_none_or(|v| v > 1e-9) && angle(k).is_none_or(|v| v > 1e-9 && v < std::f64::consts::PI - 1e-9));
        let sum = (0..3).filter_map(angle).sum::<f64>();
        let whole = (0..3).all(|k| angle(k).is_some());
        let laws = (0..3).all(|k| match (side(k), side((k + 1) % 3), angle(k), angle((k + 1) % 3)) {
            (Some(p), Some(q), Some(s), Some(t)) => (p * t.sin() - q * s.sin()).abs() < 1e-7 * (1.0 + p + q),
            _ => true,
        });
        positive && laws && if whole { (sum - std::f64::consts::PI).abs() < 1e-7 } else { sum < std::f64::consts::PI }
    }
}

/// 3 辺から決まる角の $\cos A,\sin A,\tan A$ を、辺の式に（$\cos(\arccos\frac15)$ のまま聞くと遅い）
fn cosines(row: &str, t: &Triangle) -> Option<String> {
    use crate::functions::Func;
    use crate::parser::Tok;
    let s = crate::generic::Scan::new(row)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let of = |j: usize| match s.tok(j) {
            Some(Tok::Var(n)) => ANGLES.iter().position(|a| a == n),
            _ => None,
        };
        let (angle, end) = match (of(k + 1), s.tok(k + 1), of(k + 2), s.tok(k + 3)) {
            (Some(a), ..) => (a, k + 1),
            (_, Some(Tok::LParen), Some(a), Some(Tok::RParen)) => (a, k + 3),
            _ => {
                k += 1;
                continue;
            }
        };
        // cos A の後ろが演算か関係のときだけ（cos A(…)・cos AB は、ほかの読み）
        let closed = matches!(s.tok(end + 1), None | Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::RParen)) || s.tok(end + 1).is_some() && s.chars(s.end(end), s.len()).trim_start().starts_with(['=', '<', '>', '≤', '≥', '≠']);
        let inner = t.angle[angle].as_ref().and_then(|a| a.text.strip_prefix("arccos(")).and_then(|r| r.strip_suffix(')'));
        let new = match (s.tok(k), inner, closed) {
            (Some(Tok::Func(Func::Cos)), Some(c), true) => format!("({c})"),
            (Some(Tok::Func(Func::Sin)), Some(c), true) => format!("sqrt(1-({c})^(2))"),
            (Some(Tok::Func(Func::Tan)), Some(c), true) => format!("(sqrt(1-({c})^(2))/({c}))"),
            _ => {
                k += 1;
                continue;
            }
        };
        out += &s.chars(from, s.start(k));
        out += &format!(" {new} ");
        from = s.end(end);
        k = end + 1;
    }
    Some(out + &s.chars(from, s.len()))
}

/// 辺の比の行の、3 つの比の数。正弦の比も同じ（正弦定理）
fn ratio(row: &str) -> Option<[String; 3]> {
    let t = squeezed(row);
    let parts: Vec<String> = match t.split_once('=') {
        Some(("a:b:c" | "sinA:sinB:sinC", r)) => r.split(':').map(String::from).collect(),
        _ => {
            let sides: Vec<&str> = t.split('=').collect();
            let of = |k: usize| {
                let inner = sides[k].strip_prefix("((")?.strip_suffix("))")?;
                let (name, by) = inner.split_once(")/(")?;
                (name == SIDES[k] || name.strip_prefix("sin") == Some(ANGLES[k])).then(|| by.to_string())
            };
            if sides.len() != 3 {
                return None;
            }
            (0..3).map(of).collect::<Option<_>>()?
        }
    };
    let parts: [String; 3] = parts.try_into().ok()?;
    parts.iter().all(|p| number(p).is_some_and(|v| v > 0.0)).then_some(parts)
}

pub(super) fn read(group: &Group) -> Option<Told> {
    let is_triangle = |l: &String| squeezed(l) == "△ABC";
    if !group.above.iter().chain(&group.lines).any(is_triangle) || !group.row.contains(['=', '<', '>']) || group.row.contains(['⇒', '⇔', '⦃', '∈', ',']) {
        return None;
    }
    let values = values_above(group);
    // 辺・角の条件が、値を決めた行だけのとき
    let scale = group.above.iter().find_map(|l| ratio(l));
    let other = |l: &String| !is_triangle(l) && ratio(l).is_none() && super::valued(l).is_none() && names(l).iter().any(|n| SIDES.contains(&n.as_str()) || ANGLES.contains(&n.as_str()) || matches!(n.as_str(), "R" | "S" | "r" | "s"));
    if group.above.iter().chain(&group.lines).any(other) {
        return None;
    }
    let mut t = Triangle::default();
    for k in 0..3 {
        let of = |n: &str| values.iter().find(|(m, _)| m == n).and_then(|(_, v)| known(v.clone()));
        t.side[k] = of(SIDES[k]);
        t.angle[k] = of(ANGLES[k]);
    }
    if let Some(s) = &scale {
        // 大きさは決まらないので、角だけの主張に
        if values.iter().any(|v| SIDES.contains(&v.0.as_str()) || ANGLES.contains(&v.0.as_str())) || !names(group.row).iter().all(|n| ANGLES.contains(&n.as_str())) {
            return None;
        }
        for k in 0..3 {
            t.side[k] = known(s[k].clone());
        }
    }
    if t.side.iter().all(Option::is_none) && t.angle.iter().filter(|a| a.is_some()).count() < 2 {
        return None;
    }
    while t.grow() {}
    if !t.real() {
        return None;
    }
    let mut all: Vec<(String, String)> = Vec::new();
    for k in 0..3 {
        all.extend(t.side[k].iter().map(|s| (SIDES[k].to_string(), s.text.clone())));
        all.extend(t.angle[k].iter().map(|s| (ANGLES[k].to_string(), s.text.clone())));
    }
    if let (Some(a), Some(b), Some(c), Some(angle)) = (&t.side[0], &t.side[1], &t.side[2], &t.angle[2]) {
        // 面積は、始めに決めた量だけの短い式の方が、正確に比べられる。角が決まっていれば ab sin C/2、3 辺ならヘロンの公式
        let (a, b, c) = (&a.text, &b.text, &c.text);
        let area = (0..3)
            .find(|k| values.iter().any(|v| v.0 == ANGLES[*k]))
            .and_then(|k| Some(format!("(({})*({})*sin({})/(2))", t.side[(k + 1) % 3].as_ref()?.text, t.side[(k + 2) % 3].as_ref()?.text, t.angle[k].as_ref()?.text)))
            .unwrap_or_else(|| format!("(sqrt((({a})+({b})+({c}))*(-({a})+({b})+({c}))*(({a})-({b})+({c}))*(({a})+({b})-({c})))/(4))"));
        let around = |n: &str| !values.iter().any(|v| v.0 == n);
        if around("S") {
            all.push(("S".into(), area.clone()));
        }
        if around("R") {
            let k = (0..3).find(|k| values.iter().any(|v| v.0 == ANGLES[*k])).unwrap_or(2);
            let (s, g) = (t.side[k].as_ref()?, t.angle[k].as_ref()?);
            let _ = angle;
            all.push(("R".into(), if k == 2 && !values.iter().any(|v| v.0 == "C") { format!("(({a})*({b})*({c})/(4*{area}))") } else { format!("(({})/(2*sin({})))", s.text, g.text) }));
        }
        if around("r") {
            all.push(("r".into(), format!("(2*{area}/(({a})+({b})+({c})))")));
        }
    }
    let row = filled(&cosines(group.row, &t)?, &all)?;
    // 文字が残れば、決まらない量の主張
    if names(&row).iter().any(|n| n != "e") || names(group.row).iter().all(|n| values.iter().any(|v| v.0 == *n)) {
        return None;
    }
    let truth = constant(&row, group.space)?;
    note_values(group, &values);
    Some(Told::new(truth, if truth { "上の行の辺と角から、余弦定理・正弦定理で求めた値では成り立つ（真）".into() } else { "上の行の辺と角から、余弦定理・正弦定理で求めた値では成り立たない（偽）".into() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ratios_of_sides() {
        for t in ["a:b:c=5:7:8", "sin A: sin B: sin C=5:7:8", "((a)/(5))=((b)/(7))=((c)/(8))", "((sin A)/(5))=((sin B)/(7))=((sin C)/(8))"] {
            assert_eq!(ratio(t), Some(["5", "7", "8"].map(String::from)), "{t}");
        }
        assert!(ratio("((a)/(sin A))=((b)/(sin B))").is_none() && ratio("a:b=1:2").is_none() && ratio("((b)/(5))=((a)/(7))=((c)/(8))").is_none());
    }
}
