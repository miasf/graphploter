//! 点を名前と座標で並べた行 $A(1,2),\ B(4,6)$ を、点を決める行 $A=(1,2)$・$B=(4,6)$ に。
//!
//! - 下の行の $AB=5$・$\overrightarrow{AB}=(3,4)$・$AB\perp CD$・$\triangle ABC=6$ は、[`super::figures`] が今までどおり読む
//! - その行だけなら、点の並びの図
//! - 座標に決めていない文字のある点 $A(a,b),\ B(c,d)$ の下の、長さ・ベクトル・垂直・平行は、座標の式に開いて「どの値でも」の等式にする
//!
//! 読むのは、大文字 1 文字の後ろに 2 つか 3 つの成分が並ぶ形だけの行。その名前の関数・スライダーがあれば、関数の値のまま

use crate::derivatives::told_with;
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, split};

/// 点 1 つ: 名前と成分
#[derive(Clone, Debug, PartialEq)]
struct Point {
    name: char,
    at: Vec<String>,
}

/// 点の並びの行。ほかの形が混じっていれば None
fn points(line: &str) -> Option<Vec<Point>> {
    let t = line.trim();
    // 2 つ以上なら A=(1,2), B=(4,6) とも書く（1 つだけの A=(1,2) は、今までの点を決める行）
    let spelled: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let listed = spelled.contains("),") && spelled.matches("=(").count() == spelled.matches('=').count() && spelled.contains("=(");
    let plain = if listed { spelled.replace("=(", "(") } else { t.to_string() };
    let t = plain.as_str();
    if !t.starts_with(|c: char| c.is_ascii_uppercase()) || t.contains(['=', '<', '>', '≤', '≥', '∈', '∼', ';', '⦃', '⟦', '@', '|', '⇒', '⇔', '→']) {
        return None;
    }
    let mut out: Vec<Point> = Vec::new();
    for part in split(t, |c| c == ',') {
        let part = part.trim();
        let name = part.chars().next().filter(char::is_ascii_uppercase)?;
        let rest = part[1..].trim_start();
        if !rest.starts_with('(') || matching(rest) != Some(rest.len() - 1) || out.iter().any(|p| p.name == name) {
            return None;
        }
        let at: Vec<String> = split(&rest[1..rest.len() - 1], |c| c == ',').iter().map(|c| c.trim().to_string()).collect();
        // 成分は数の式（大文字・組・集合は無い）
        let number = |c: &String| !c.is_empty() && c.chars().all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || c.is_whitespace() || "+-*/^._(){}".contains(c)) && Scan::new(c).is_some();
        if !(2..=3).contains(&at.len()) || !at.iter().all(number) || out.first().is_some_and(|p| p.at.len() != at.len()) {
            return None;
        }
        out.push(Point { name, at });
    }
    (!listed || out.len() > 1).then_some(out)
}

/// 決めた行・スライダーのある名前か
fn taken(n: char, src: &str, own: &str, params: &Params) -> bool {
    let name = n.to_string();
    params.contains_key(&name) || src.lines().map(str::trim).filter(|l| *l != own && points(l).is_none()).any(|l| left_name(l).as_deref() == Some(&name) || l.starts_with(&format!("{n}:")) || l.starts_with(&format!("{n}(")) || l.starts_with(&format!("{n}_")) || l.starts_with(&format!("{n}∈")))
}

/// 決めていない文字のある点の長さ・向きを、座標の式に。点のほかの大文字が残れば None
fn coordinates(own: &str, all: &[Point]) -> Option<String> {
    let of = |n: char| all.iter().find(|p| p.name == n);
    let way = |n: &str| -> Option<Vec<String>> {
        let mut c = n.chars();
        let (a, b) = (c.next()?, c.next()?);
        let zero = Point { name: 'O', at: vec!["0".into(); all[0].at.len()] };
        let pick = |n: char| of(n).cloned().or_else(|| (n == 'O').then(|| zero.clone()));
        let (a, b) = (pick(a)?, pick(b)?);
        Some(a.at.iter().zip(&b.at).map(|(a, b)| format!("(({b})-({a}))")).collect())
    };
    let dot = |u: &[String], v: &[String]| format!("({})", u.iter().zip(v).map(|(a, b)| format!("{a}*{b}")).collect::<Vec<_>>().join("+"));
    let square = |n: &str| way(n).map(|v| format!("({})", v.iter().map(|a| format!("{a}^(2)")).collect::<Vec<_>>().join("+")));
    let length = |n: &str| square(n).map(|q| format!(" sqrt{q} "));
    let mut text: String = own.chars().filter(|c| !c.is_whitespace()).collect();
    for (head, tail) in [("abs({vec_", "})"), ("@norm({vec_", "})"), ("conj(", ")"), ("abs(", ")")] {
        while let Some(k) = text.find(head) {
            let from = k + head.len();
            let name = text.get(from..from + 2)?.to_string();
            if !text[from + 2..].starts_with(tail) {
                break;
            }
            text.replace_range(k..from + 2 + tail.len(), &length(&name)?);
        }
    }
    // 内積・垂直・平行
    let arrow = |t: &str| -> Option<Vec<String>> { way(t.trim().strip_prefix("{vec_").and_then(|t| t.strip_suffix('}')).unwrap_or(t.trim())) };
    for (sign, upright) in [('⟂', true), ('∥', false)] {
        if let Some((a, b)) = text.split_once(sign) {
            let (u, v) = (arrow(a)?, arrow(b)?);
            return Some(match (upright, u.len()) {
                (true, _) => format!("{}=0", dot(&u, &v)),
                (false, 2) => format!("{}*{}={}*{}", u[0], v[1], u[1], v[0]),
                _ => return None,
            });
        }
    }
    let mut from = 0;
    while let Some(k) = text[from..].find("{vec_").map(|k| k + from) {
        let end = k + text[k..].find('}')? + 1;
        let u = arrow(&text[k..end])?;
        // 内積
        if text[end..].starts_with("*{vec_") {
            let stop = end + text[end..].find('}')? + 1;
            let now = dot(&u, &arrow(&text[end + 1..stop])?);
            text.replace_range(k..stop, &now);
            from = k + now.len();
            continue;
        }
        let now = format!("({})", u.join(","));
        text.replace_range(k..end, &now);
        from = k + now.len();
    }
    // 長さの 2 乗は、根号を付けない
    while let Some(k) = text.find(")) ^(2)").filter(|k| text[..*k].contains(" sqrt(")) {
        let from = text[..k].rfind(" sqrt(")?;
        let inner = text[from + 5..k + 2].to_string();
        text.replace_range(from..k + 7, &inner);
    }
    // 長さ AB
    let mut out = String::new();
    let c: Vec<char> = text.chars().collect();
    let mut k = 0;
    while k < c.len() {
        if c[k].is_ascii_uppercase() {
            let next = c.get(k + 1).filter(|c| c.is_ascii_uppercase())?;
            let squared = c.get(k + 2..k + 6).is_some_and(|t| t == ['^', '(', '2', ')']);
            out += &if squared { square(&format!("{}{next}", c[k]))? } else { length(&format!("{}{next}", c[k]))? };
            k += if squared { 6 } else { 2 };
        } else {
            out.push(c[k]);
            k += 1;
        }
    }
    Some(out)
}

/// 点を並べた行を、点を決める行に直す。一覧の行が変わったときだけ、その文を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if crate::implicit_maps::fragment() {
        return None;
    }
    // AB//CD は AB∥CD
    for row in rows.iter_mut() {
        let t: Vec<char> = row.chars().filter(|c| !c.is_whitespace()).collect();
        if t.len() == 6 && t[2..4] == ['/', '/'] && [0, 1, 4, 5].iter().all(|k| t[*k].is_ascii_uppercase()) {
            *row = format!("{}{}∥{}{}", t[0], t[1], t[4], t[5]);
        }
        // 決めた点の向きの垂直・平行 \vec{AB}⟂\vec{AC} は、AB⟂AC と同じ
        if let Some((sign, (a, b))) = ['⟂', '∥'].into_iter().find_map(|s| Some((s, row.split_once(s)?))) {
            let arrow = |t: &str| t.trim().strip_prefix("{vec_").and_then(|t| t.strip_suffix('}')).filter(|t| t.len() == 2 && t.bytes().all(|c| c.is_ascii_uppercase())).map(String::from);
            let point = |n: char| n == 'O' || src.lines().any(|l| points(l).is_some_and(|p| p.iter().any(|p| p.name == n)) || l.trim().strip_prefix(n).and_then(|r| r.trim_start().strip_prefix('=')).is_some_and(|r| r.trim_start().starts_with('(')));
            if let (Some(a), Some(b)) = (arrow(a), arrow(b)) {
                if a.chars().chain(b.chars()).all(point) {
                    *row = format!("{a}{sign}{b}");
                }
            }
        }
    }
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let free = |ps: &Vec<Point>, own: &str| !ps.iter().any(|p| taken(p.name, src, own, params));
    // 1 つだけの B(2,3) は、ベータ関数の値。一覧に自分の行が入っていても、点 B と決めない
    let beta = |ps: &Vec<Point>, own: &str| ps.len() == 1 && ps[0].name == 'B' && !src.lines().any(|l| l.trim() != own && points(l).is_some());
    for row in rows.iter_mut() {
        let Some(ps) = points(row).filter(|p| free(p, row.trim())) else { continue };
        // 1 つだけの B(2,3) は、ベータ関数の値。1 つだけの T(a,b) は、決めていない関数の値
        let free_letter = |c: &String| Scan::new(c).is_some_and(|s| s.names().iter().any(|n| !params.contains_key(n) && !matches!(n.as_str(), "pi" | "e")));
        let lone = ps.len() == 1 && ps[0].at.iter().any(free_letter) && !src.lines().any(|l| l.trim() != row.trim() && points(l).is_some());
        if lone || beta(&ps, row.trim()) {
            continue;
        }
        let at: Vec<String> = ps.iter().map(|p| format!("({})", p.at.join(","))).collect();
        let names: Vec<String> = ps.iter().map(|p| p.name.to_string()).collect();
        let letters = ps.iter().flat_map(|p| &p.at).any(|c| Scan::new(c).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if !params.contains_key(v) && !matches!(v.as_str(), "pi" | "e")))));
        let note = format!("点 {} を決める行", names.join("、"));
        if letters {
            *row = crate::derivatives::answer(crate::derivatives::Answer { kind: format!("{note}（座標の文字の値が決まっていないので、図はありません。下の行では、どの値でもの点と読みます）"), latex: String::new() });
        } else {
            *row = if at.len() == 1 { at[0].clone() } else { format!("[{}]", at.join(",")) };
            told_with(row, vec![note], Vec::new());
        }
    }
    let mut changed = false;
    let mut all: Vec<Point> = Vec::new();
    let mut lines: Vec<String> = src.lines().flat_map(|l| match points(l).filter(|p| free(p, l.trim()) && !(beta(p, l.trim()) && own.iter().any(|r| r == l.trim()))) {
        Some(ps) => {
            changed = true;
            let now = ps.iter().map(|p| format!("{}=({})", p.name, p.at.join(","))).collect::<Vec<_>>();
            all.extend(ps);
            now
        }
        None => vec![l.to_string()],
    }).collect();
    // A=(a,b) と書いた点も
    for l in src.lines() {
        let Some((n, r)) = l.split_once('=') else { continue };
        if let Some(p) = points(&format!("{}{}", n.trim(), r.trim())).filter(|p| p.len() == 1 && n.trim().len() == 1) {
            all.extend(p);
        }
    }
    // 下の行の {vec_a}={vec_AB} は、成分の組に
    for l in lines.iter_mut().filter(|l| l.contains("{vec_") && l.contains('=')) {
        let Some((n, r)) = l.split_once('=') else { continue };
        let inner = n.trim().strip_prefix("{vec_").and_then(|n| n.strip_suffix('}')).filter(|n| n.len() == 1);
        let pair: Option<Vec<char>> = r.trim().strip_prefix("{vec_").and_then(|r| r.strip_suffix('}')).filter(|r| r.len() == 2).map(|r| r.chars().collect());
        let (Some(_), Some(pair)) = (inner, pair) else { continue };
        let of = |c: char| all.iter().find(|p| p.name == c).map(|p| p.at.clone()).or_else(|| (c == 'O' && !all.is_empty()).then(|| vec!["0".into(); all[0].at.len()]));
        if let (Some(a), Some(b)) = (of(pair[0]), of(pair[1])) {
            *l = format!("{}=({})", n.trim(), a.iter().zip(&b).map(|(a, b)| format!("({b})-({a})")).collect::<Vec<_>>().join(","));
            changed = true;
        }
    }
    let known = |v: &str| params.contains_key(v) || matches!(v, "pi" | "e") || src.lines().any(|l| left_name(l).as_deref() == Some(v));
    let lettered = all.iter().flat_map(|p| &p.at).filter_map(|c| Scan::new(c)).any(|s| s.names().iter().any(|n| !known(n)));
    if lettered {
        for row in rows.iter_mut().filter(|r| r.contains(['=', '⟂', '∥', '<', '>', '≤', '≥']) && !r.contains(['⦃', '⟦', '△', '@', '∈', '⇒', '⇔']) || r.contains("@norm(")) {
            let used: Vec<String> = all.iter().map(|p| p.name.to_string()).collect();
            if left_name(row).is_some_and(|n| used.contains(&n)) || !used.iter().any(|n| row.contains(n.as_str())) {
                continue;
            }
            if let Some(now) = coordinates(row, &all) {
                // ベクトルの等式・垂直・平行は、四則の等式なので、ここで答える
                let sides = split(&now, |c| c == '=');
                let tuple = |t: &str| -> Option<Vec<String>> { (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| split(&t[1..t.len() - 1], |c| c == ',').iter().map(|c| c.to_string()).collect()) };
                let pairs: Option<Vec<(String, String)>> = match sides.as_slice() {
                    [a, b] if row.contains("{vec_") || row.contains(['⟂', '∥']) => match (tuple(a), tuple(b)) {
                        (Some(a), Some(b)) if a.len() > 1 && a.len() == b.len() => Some(a.into_iter().zip(b).collect()),
                        _ => Some(vec![(a.to_string(), b.to_string())]),
                    },
                    _ => None,
                };
                // 長さどうしの等式は、根号の中どうし（どちらも 0 以上）。根号の無い等式も
                let root = |t: &str| t.trim().strip_prefix("sqrt").filter(|t| t.starts_with('(') && matching(t) == Some(t.len() - 1)).map(String::from);
                let pairs = pairs.or_else(|| match sides.as_slice() {
                    [a, b] => match (root(a), root(b)) {
                        (Some(a), Some(b)) => Some(vec![(a, b)]),
                        _ => (!now.contains("sqrt") && !now.contains("abs")).then(|| vec![(a.to_string(), b.to_string())]),
                    },
                    _ => None,
                });
                let pairs = pairs.unwrap_or_default();
                let found = if pairs.is_empty() { None } else { super::subscripted_maps::gap(&pairs.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>()) };
                if let Some(found) = found {
                    let kind = match found {
                        None => "成り立つ（真）。座標の文字がどの値でも（両辺の差を展開すると 0 です）".to_string(),
                        Some(at) => format!("いつも成り立つ式ではありません（座標の文字を決める条件の式と読みました）。成り立たない例: {at}"),
                    };
                    *row = crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
                    told_with(row, vec!["点の座標を入れて計算しました".into()], Vec::new());
                    continue;
                }
                told_with(&now, vec!["点の座標を入れて計算しました".into()], Vec::new());
                // 一覧に残る自分の行を、条件の行と読まないように
                lines.iter_mut().filter(|l| l.trim() == row.trim()).for_each(|l| *l = now.clone());
                *row = now;
            }
        }
    }
    changed.then(|| lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_points() {
        let names = |t: &str| points(t).map(|p| p.iter().map(|p| p.name).collect::<String>());
        assert_eq!(names("A(1,2),B(4,6)").as_deref(), Some("AB"));
        assert_eq!(names("P(1,0,-1)").as_deref(), Some("P"));
        for t in ["A(1)", "A(1,2)=3", "f(1,2)", "P(A,B)", "A(1,2),B(1,2,3)", "A(1,2)B(3,4)", "A(1,2),A(3,4)"] {
            assert_eq!(names(t), None, "{t}");
        }
        for t in ["M=((0,1),x)", "M=((0,∞),⋆)", "T(p,(1,0),(1,0))", "E((1,2),(3,6))", "P=((0,0),(0,0),(2,1))", "A=(1,2)"] {
            assert_eq!(names(t), None, "{t}");
        }
        assert_eq!(names("A=(1,2), B=(4,6)").as_deref(), Some("AB"));
        let all = points("A(a,b),B(c,d)").unwrap();
        assert_eq!(coordinates("{vec_AB} =(c-a,d-b)", &all).as_deref(), Some("(((c)-(a)),((d)-(b)))=(c-a,d-b)"));
        assert_eq!(coordinates("AC=1", &all), None);
    }
}
