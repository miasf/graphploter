//! 教科書で意味の決まっている名前。行で決めていないときだけ、定義のとおりの式にする。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $f(\mathbb H)$・$z\in\mathbb H$・$f(\mathbb D)$（$f(z)$ は複素数の関数） | 上半平面 $\{z\mid\operatorname{Im}z>0\}$・開円板 $\{z\mid\lvert z\rvert<1\}$ |
//! | $B_d(p,r)$（$d(x,y)=\dots$ の行がある） | 球 $\{q\mid d(q,p)<r\}$ |
//! | $(1,0,0)\in S^2$・$X=S^1$・$\mathbb S^2$（$S$ を数に決めていない） | 単位球面 $\{(x,y,z)\mid x^2+y^2+z^2=1\}$・単位円周 |
//! | $S^1\setminus\{(1,0)\}$・$S^1\times[0,1]$・$D^2\cap A$（集合の演算の中） | 単位円周・単位球面・閉じた単位円板（球） |
//! | $\operatorname{proj}_uv$（$u$ がベクトルの行） | $\frac{u\cdot v}{u\cdot u}u$ |
//! | $P(A\mid B)$（$A$・$B$ が集合の行） | $\frac{P(A\cap B)}{P(B)}$。$P$ を決めていなければ、どの元も同じ確からしさ $\frac{\lvert A\cap B\rvert}{\lvert B\rvert}$ |

use super::{Read, Sheet};
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};

fn var(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) => Some(v),
        _ => None,
    }
}

/// 名前 `n` で始まる行 `n=…`・`n(…)=…`・`n_(…)…=…` があるか
pub(super) fn given(sheet: &Sheet, n: &str) -> bool {
    let head = |l: &str| -> Option<bool> {
        let s = Scan::new(l)?;
        let mut k = 1;
        if s.tok(k) == Some(&Tok::Sub) {
            k = s.close(k + 1)? + 1;
        }
        // proj_u v=(1,1) は、値の主張
        if s.tok(k) == Some(&Tok::LParen) {
            let end = s.close(k)?;
            // 数だけを渡した frac(2.75)=3/4 は、値の主張
            if !(k + 1..end).any(|j| var(s.tok(j)).is_some()) {
                return Some(false);
            }
            k = end + 1;
        }
        Some(var(s.tok(0)) == Some(n) && s.tok(k) == Some(&Tok::Rel(Rel::Eq)))
    };
    sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.contains('=') && head(l) == Some(true))
}

/// 組で決めたベクトルの行 `u=(1,1)` の、成分の数
fn size(sheet: &Sheet, n: &str) -> Option<usize> {
    sheet.lines.iter().find_map(|l| {
        let s = Scan::new(l)?;
        (var(s.tok(0)) == Some(n) && s.tok(1) == Some(&Tok::Rel(Rel::Eq)) && s.tok(2) == Some(&Tok::LParen) && s.close(2)? + 1 == s.len_tokens()).then(|| s.arguments(2, s.len_tokens() - 1).len()).filter(|n| (2..=3).contains(n))
    })
}

fn function<'a>(sheet: &'a Sheet, n: &str) -> Option<&'a (Vec<String>, String)> {
    sheet.functions().get(n)
}

pub(super) fn complex(v: &str) -> bool {
    matches!(v, "z" | "w" | "zeta")
}

/// 字句 `k` からの、名前か括弧の組（終わりの字句の次と、文）
fn operand(s: &Scan, k: usize) -> Option<(usize, String)> {
    let end = if s.tok(k) == Some(&Tok::LParen) { s.close(k)? } else { var(s.tok(k)).map(|_| k)? };
    Some((end + 1, s.chars(s.start(k), s.end(end))))
}

/// 集合の行 `A=⦃…⦄`・`A=[0,2]` の右辺
fn set_row<'a>(sheet: &'a Sheet, n: &str) -> Option<&'a str> {
    sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(l, _)| crate::views::set_of_sets::name_of(l).as_deref() == Some(n)).map(|x| crate::views::set_of_sets::bare(x.1)).filter(|r| r.starts_with(['⦃', '[', '(', ']']) || r.contains(['∪', '∩', '∖']))
}

/// 条件付き確率 $P(A\mid B)$。両側が、集合の行の名前と ∩・∪・∖ だけのとき（確率変数の $P(X>1\mid Y=2)$ は、確率の行の読み）
fn conditional(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    use crate::views::set_of_sets::{matching, split};
    if !line.contains("P(") || !line.contains('∣') || line.trim_start().starts_with("P(") && line.contains("⦃") {
        return None;
    }
    let (mut out, mut from, mut uniform) = (String::new(), 0, false);
    for (k, _) in line.match_indices("P(") {
        let part = k > 0 && line[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '{');
        if k < from || part {
            continue;
        }
        let Some(end) = matching(&line[k + 1..]) else { continue };
        let sides = split(&line[k + 2..k + 1 + end], |c| c == '∣');
        let names = |t: &str| Scan::new(t).map(|s| s.names()).filter(|v| !v.is_empty() && t.chars().all(|c| c.is_alphanumeric() || c.is_whitespace() || "_(){}∩∪∖".contains(c)));
        let own = sheet.others.iter().any(|l| l.trim() != line.trim() && l.trim_start().starts_with("P(") && !l.contains('∣'));
        let [a, b] = sides.as_slice() else {
            // 同じ行の、条件の無い P(A ∩ B)・P(B) も、同じ確からしさで（全体の集合 Ω の行があるとき）
            let [a] = sides.as_slice() else { continue };
            let Some(p) = names(a) else { continue };
            let rows: Option<Vec<&str>> = p.iter().map(|n| set_row(sheet, n)).collect();
            if own || sheet.params.contains_key("P") || !rows.is_some_and(|r| r.iter().all(|r| r.starts_with('⦃') && !r.contains('∣'))) || set_row(sheet, "Omega").is_none() {
                continue;
            }
            out += &line[from..k];
            out += &format!("(({{count}}({}))/({{count}}({{Omega}})))", a.trim());
            uniform = true;
            from = k + 2 + end;
            continue;
        };
        let (Some(p), Some(q)) = (names(a), names(b)) else { continue };
        let rows: Option<Vec<&str>> = p.iter().chain(&q).map(|n| set_row(sheet, n)).collect();
        let Some(rows) = rows else { continue };
        out += &line[from..k];
        // 名前だけなら、括弧で包まない
        let set = |t: &str, joined: bool| if joined && t.contains(['∩', '∪', '∖']) { format!("({})", t.trim()) } else { t.trim().to_string() };
        let (both, b) = (format!("{}∩{}", set(a, true), set(b, true)), set(b, false));
        out += &if own || sheet.params.contains_key("P") {
            format!("((P({both}))/(P({b})))")
        } else if rows.iter().all(|r| r.starts_with('⦃') && !r.contains('∣')) {
            uniform = true;
            format!("(({{count}}({both}))/({{count}}({b})))")
        } else {
            return None;
        };
        from = k + 2 + end;
    }
    if from == 0 {
        return None;
    }
    if uniform {
        notes.push("P を決めていないので、どの元も同じ確からしさ: P(A∣B) = |A∩B| / |B|".into());
    }
    Some(out + &line[from..])
}

/// 事象の独立 $A\perp B$（両側が集合の行の名前）: $P(A\cap B)=P(A)P(B)$。決めたベクトルなら、直交 $u\cdot v=0$
fn independent(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<Result<String, String>> {
    let (a, b) = line.trim().split_once('⟂')?;
    let (a, b) = (a.trim(), b.trim());
    // 決めたベクトルどうしは、内積が 0 か
    let vector = |t: &str| {
        let n = crate::views::set_of_sets::name_of(t);
        n.is_some() && sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(l, r)| {
            let inside = r.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')'));
            crate::views::set_of_sets::name_of(l) == n && inside.is_some_and(|r| !crate::views::set_of_sets::outside(r, |c| c == ',').is_empty())
        })
    };
    if vector(a) && vector(b) {
        return Some(Ok(format!("{a}·{b}=0")));
    }
    let finite = |t: &str| {
        let n = crate::views::set_of_sets::name_of(t)?;
        set_row(sheet, &n).map(|r| r.starts_with('⦃') && !r.contains('∣'))
    };
    let (p, q) = (finite(a)?, finite(b)?);
    let said = "A ⟂ B は、事象の独立 P(A∩B) = P(A)P(B)";
    if sheet.functions().contains_key("P") {
        notes.push(said.into());
        return Some(Ok(format!("P({a}∩{b})=P({a})*P({b})")));
    }
    if !p || !q {
        return None;
    }
    if set_row(sheet, "Omega").is_none() {
        return Some(Err(format!("{said} を調べます。確率を P(S) = |S|/4 のような行で決めるか、全体の集合 Ω = {{…}} の行を足してください")));
    }
    notes.push(format!("{said}。P を決めていないので、Ω のどの元も同じ確からしさ"));
    Some(Ok(format!("{{count}}({a}∩{b})*{{count}}({{Omega}})={{count}}({a})*{{count}}({b})")))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(new) = independent(line, sheet, notes) {
        return new.map(Some);
    }
    if let Some(new) = divisors(line, sheet, notes) {
        return Ok(Some(new));
    }
    let marks = ["{vec_H}", "{vec_D}", "B_(", "{proj}_", "S^(", "{vec_S}", "D^("];
    if let Some(new) = conditional(line, sheet, notes) {
        return Ok(Some(new));
    }
    if !marks.iter().any(|m| line.contains(m)) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let new = plane(&s, k, sheet, notes).or_else(|| ball(&s, k, sheet, notes)).or_else(|| projection(&s, k, sheet)).or_else(|| sphere(&s, k, sheet)).or_else(|| in_operation(&s, k, sheet, notes));
        let Some((end, text)) = new else {
            k += 1;
            continue;
        };
        out += &s.chars(from, s.start(k));
        out += &text;
        from = s.end(end - 1);
        k = end;
    }
    Ok((from > 0).then(|| out + &s.chars(from, s.len())))
}

/// 環 $R$ の 0 でない零因子の全部 $Z_{\mathrm{div}}(R)$
fn divisors(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let k = line.find("Z_(div)(")?;
    if given(sheet, "Z") {
        return None;
    }
    let open = k + "Z_(div)".len();
    let end = open + crate::views::set_of_sets::matching(&line[open..])?;
    let ring = line[open + 1..end].trim();
    notes.push(format!("Z_div({0}) は、{0} の 0 でない零因子 {{a ≠ 0 ∣ ∃b ≠ 0, ab = 0}}", ring));
    Some(format!("{}⦃a∣(a∈{ring})∧(a≠0)∧(@exists(b∈{ring}∖⦃0⦄) ab=0)⦄{}", &line[..k], &line[end + 1..]))
}

/// $\mathbb H$・$\mathbb D$: 複素数の関数の引数か、$z\in$ の右
fn plane(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(usize, String)> {
    let name = var(s.tok(k)).filter(|n| matches!(*n, "vec_H" | "vec_D") && !given(sheet, n))?;
    let before = |j: usize| k.checked_sub(j).and_then(|i| s.tok(i));
    let image = before(1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen) && var(before(2)).and_then(|f| function(sheet, f)).is_some_and(|(args, _)| matches!(args.as_slice(), [v] if complex(v)));
    let member = before(1) == Some(&Tok::Sym('∈')) && var(before(2)).is_some_and(complex);
    if !image && !member {
        return None;
    }
    // u,v,w ∈ ℍ と並べた文字は四元数（hypercomplex/any.rs）
    if member && name == "vec_H" && before(3) == Some(&Tok::Comma) && !(0..k - 1).step_by(2).all(|j| var(s.tok(j)).is_some_and(complex)) {
        return None;
    }
    let (text, said) = if name == "vec_H" { ("⦃z∣(z∈ℂ)∧( Im (z)>0)⦄", "ℍ は上半平面 {z ∣ Im z > 0}") } else { ("⦃z∣(z∈ℂ)∧(abs(z)<1)⦄", "𝔻 は開円板 {z ∣ |z| < 1}") };
    if !notes.iter().any(|n| n == said) {
        notes.push(said.into());
    }
    Some((k + 1, text.into()))
}

/// 距離 $d$ の開いた球 $B_d(p,r)$
fn ball(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(usize, String)> {
    if var(s.tok(k)) != Some("B") || s.tok(k + 1) != Some(&Tok::Sub) || s.close(k + 2) != Some(k + 4) || given(sheet, "B") {
        return None;
    }
    let d = var(s.tok(k + 3))?;
    function(sheet, d).filter(|f| f.0.len() == 2)?;
    let end = s.close(k + 5).filter(|_| s.tok(k + 5) == Some(&Tok::LParen))?;
    let parts = s.arguments(k + 5, end);
    let [center, radius] = parts.as_slice() else { return None };
    // 中心の成分の数だけの座標で
    let dims = Scan::new(center).and_then(|c| match c.tok(0) {
        Some(Tok::LParen) if c.close(0)? + 1 == c.len_tokens() => Some(c.arguments(0, c.len_tokens() - 1).len()),
        Some(Tok::Var(v)) if c.len_tokens() == 1 => size(sheet, v),
        _ => None,
    });
    let point = match dims {
        Some(2) => "(x,y)",
        Some(3) => "(x,y,z)",
        Some(_) => return None,
        None => "x",
    };
    let said = format!("B_{0}(p, r) は、距離 {0} の開いた球 {{q ∣ {0}(q, p) < r}}", crate::expand::screen_name(d));
    if !notes.contains(&said) {
        notes.push(said);
    }
    // p 進の距離は、整数の中で
    let whole = point == "x" && function(sheet, d).is_some_and(|f| f.1.contains("@padicabs("));
    if whole {
        notes.push(format!("p 進の距離の球 B_{} は、整数の中で調べました", crate::expand::screen_name(d)));
    }
    let inside = if whole { "(x∈ℤ)∧" } else { "" };
    Some((end + 1, format!("⦃{point}∣{inside}{}({point},{})<{}⦄", s.chars(s.start(k + 3), s.end(k + 3)).trim(), center.trim(), radius.trim())))
}

/// 単位球面 $S^n$（$n\le3$）の行か
fn is_sphere(text: &str) -> bool {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    t.strip_prefix("S^(").or_else(|| t.strip_prefix("{vec_S}^(")).is_some_and(|r| matches!(r, "1)" | "2)" | "3)"))
}

/// 単位球面 $S^n$: 集合の行の右辺の全部か、$\in$ の右。貼り合わせの行（$S^2/{\sim}$）がある一覧では、その段が読む
fn sphere(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String)> {
    let name = var(s.tok(k)).filter(|n| matches!(*n, "S" | "vec_S"))?;
    let (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) = (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) else { return None };
    let point = match n {
        n if *n == 1.0 => ["(x,y)", "x^(2)+y^(2)"],
        n if *n == 2.0 => ["(x,y,z)", "x^(2)+y^(2)+z^(2)"],
        n if *n == 3.0 => ["(x,y,z,w)", "x^(2)+y^(2)+z^(2)+w^(2)"],
        _ => return None,
    };
    let last = k + 5 == s.len_tokens();
    let place = match k.checked_sub(1).and_then(|j| s.tok(j)) {
        Some(Tok::Rel(Rel::Eq)) => k == 2 && last && var(s.tok(0)).is_some_and(|n| n.starts_with(char::is_uppercase)),
        Some(Tok::Sym('∈' | '∉')) => !matches!(s.tok(k + 5), Some(Tok::Cross | Tok::Slash | Tok::Star)),
        None => last && name == "vec_S",
        _ => false,
    };
    let own = sheet.params.contains_key(name) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(name) && !is_sphere(r)));
    if !place || own || sheet.lines.iter().any(|l| l.contains('∼')) {
        return None;
    }
    Some((k + 5, format!("⦃{}∣{}=1⦄", point[0], point[1])))
}

/// 集合の演算の中の単位球面 $S^n$・閉じた単位球 $D^n$（$n\le3$）: $S^1\setminus\{(1,0)\}$・$S^1\times[0,1]$・$D^2\setminus\{0\}$（0 は原点）。
/// $S^1\times S^1$ だけの行（トーラスの図）と、貼り合わせの一覧は、その機能が読む
fn in_operation(s: &Scan, k: usize, sheet: &Sheet, notes: &mut Vec<String>) -> Option<(usize, String)> {
    let power = |j: usize| -> Option<(&str, usize)> {
        let name = var(s.tok(j)).filter(|n| matches!(*n, "S" | "vec_S" | "D" | "vec_D"))?;
        match (s.tok(j + 1), s.tok(j + 2), s.tok(j + 3), s.tok(j + 4)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) => (1..=3).find(|d| *d as f64 == *n).map(|d| (name, d)),
            _ => None,
        }
    };
    let (name, n) = power(k)?;
    let after = k + 5;
    let joins = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∖' | '∩' | '∪' | '△' | '⊆' | '⊂' | '⊊' | '⊇' | '⊃' | '⊋') | Tok::Cross));
    let before = k.checked_sub(1).and_then(|j| s.tok(j));
    // 部分空間の中の演算 @relbd(S^(1)) の空間
    let space = before == Some(&Tok::LParen) && matches!(k.checked_sub(2).and_then(|j| s.tok(j)), Some(Tok::Op(o)) if o.starts_with("rel"));
    if !space && !joins(before) && !joins(s.tok(after)) {
        return None;
    }
    // トーラス S¹×S¹ の図
    let circle = |j: usize| power(j).is_some_and(|(name, n)| n == 1 && name.ends_with('S'));
    let torus = circle(0) && s.tok(5) == Some(&Tok::Cross) && circle(6) && s.len_tokens() == 11;
    let own = |name: &str| sheet.params.contains_key(name) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| crate::views::set_of_sets::name_of(h).as_deref() == Some(name) && !is_sphere(r)));
    if torus || own(name) || sheet.lines.iter().any(|l| l.contains('∼')) {
        return None;
    }
    let letters = &["x", "y", "z", "w"][..=n];
    let point = format!("({})", letters.join(","));
    let squares = letters.iter().map(|v| format!("{v}^(2)")).collect::<Vec<_>>().join("+");
    let solid = name.ends_with('D');
    // D^n は n 次元の球なので、座標は n 個
    let (point, squares) = if solid && n >= 2 {
        (format!("({})", letters[..n].join(",")), squares.rsplit_once('+').map_or(squares.clone(), |p| p.0.to_string()))
    } else if solid {
        ("x".into(), "x^(2)".into())
    } else {
        (point, squares)
    };
    let what = match (solid, n) {
        (false, 1) => "単位円周",
        (false, _) => "単位球面",
        (true, 1) => "区間 [−1, 1]",
        (true, 2) => "閉じた単位円板",
        (true, _) => "閉じた単位球",
    };
    let up = ["¹", "²", "³"][n - 1];
    let said = format!("{}{up} は{what}", if solid { "D" } else { "S" });
    if !notes.contains(&said) {
        notes.push(said);
    }
    let size = if solid { n } else { n + 1 };
    let set = format!("⦃{point}∣{squares}{}1⦄", if solid { "<=" } else { "=" });
    // D²∖{0} の 0 は、原点
    let origin = size >= 2 && matches!((s.tok(after), s.tok(after + 1), s.tok(after + 2), s.tok(after + 3)), (Some(Tok::Sym('∖')), Some(Tok::Sym('⦃')), Some(Tok::Num(z)), Some(Tok::Sym('⦄'))) if *z == 0.0);
    if origin {
        return Some((after + 4, format!("{set}∖⦃({})⦄", vec!["0"; size].join(","))));
    }
    Some((after, set))
}

/// 正射影 $\operatorname{proj}_uv$
fn projection(s: &Scan, k: usize, sheet: &Sheet) -> Option<(usize, String)> {
    if var(s.tok(k)) != Some("proj") || s.tok(k + 1) != Some(&Tok::Sub) || s.close(k + 2) != Some(k + 4) || given(sheet, "proj") {
        return None;
    }
    let u = var(s.tok(k + 3)).filter(|u| size(sheet, u).is_some())?;
    let (end, v) = operand(s, k + 5)?;
    // proj_v(u,W) の W は、重みの行列（views/decompose）
    let matrix = |n: &str| sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(l, r)| l.trim() == n && r.trim_start().starts_with(['⟦', '{'])));
    if s.arguments(k + 5, end - 1).iter().any(|a| matrix(a.trim())) && s.tok(k + 5) == Some(&Tok::LParen) {
        return None;
    }
    let u = crate::views::written(u);
    Some((end, format!("((({u}·{v})/({u}·{u})){u})")))
}
