//! 別の行で決めたはり合わせの商 $X/{\sim}$（文書 42 の ST7）。$X$ が区間・長方形・$S^n$・$\mathbb R$ のとき、∼ の行を開いて、1 行で書いた商
//! `[0,1]×[0,1]/((0,t)∼(1,1-t))` にする（読む・描くのは `views/quotient/identify.rs`・`glued.rs`）。
//!
//! ∼ の決め方は 2 通り:
//!
//! 1. **はり合わせの行** $(0,t)\sim(1,1-t)$・$x\sim-x$（何行でも・カンマで並べても）。`x∼y⇔…` の行が無く、一覧のどこかに $X/{\sim}$ があるときだけ
//! 2. **式で決めた行** $x\sim y\iff x=\pm y$・$x-y\in\mathbb Z$。条件の形から、同じ同一視と言えるときだけ開く
//!
//! 宣言と問い: `p∼q` の行は、**値の決まっていない文字**（スライダーでも、ほかの行で決めた名前でもない文字）があれば宣言、無ければ、2 点が同じ類かの問い。
//! スライダーだけの行 $(0,a)\sim(1,1-a)$ は、今の値の 2 点についての問い（宣言と読むと、いつも「真」になってしまう）で、そう注に書く

use super::classes::brackets;
use super::memberships::point_of;
use super::pair_classes::left_term;
use super::point_classes::both_signs;
use super::{Read, Sheet};
use crate::parser::Tok;
use crate::relation::forms;
use crate::views::quotient::GLUING;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 行の中の商 `X/∼`・`X/(∼)`・`X/((0,t)∼…)` 1 つ
struct Over {
    from: usize,
    to: usize,
    set: String,
    /// その場に書いた同一視（∼ だけなら None）
    items: Option<String>,
}

fn overs(line: &str) -> Vec<Over> {
    let mut out: Vec<Over> = Vec::new();
    for (k, _) in line.match_indices('/') {
        let rest = line[k + 1..].trim_start();
        let start = line.len() - rest.len();
        let (to, items) = if rest.starts_with('∼') {
            (start + '∼'.len_utf8(), None)
        } else {
            let Some(end) = rest.starts_with('(').then(|| matching(rest)).flatten() else { continue };
            let inner = bare(&rest[..=end]);
            if inner == "∼" {
                (start + end + 1, None)
            } else if inner.contains('∼') && !inner.contains(['∈', '⇔', '∣']) {
                let inner = rest[1..end].trim();
                (start + end + 1, Some(if inner.contains(',') && matching(inner) == Some(inner.len() - 1) && split(&inner[1..inner.len() - 1], |c| c == ',').iter().all(|t| t.contains('∼')) { inner[1..inner.len() - 1].into() } else { inner.to_string() }))
            } else {
                continue;
            }
        };
        // 左: 集合の演算より外の記号まで
        let left = &line[..k];
        let mut depth = 0i32;
        let from = left.char_indices().rev().find_map(|(j, c)| {
            match c {
                ')' | ']' | '⦄' | '}' => depth += 1,
                '(' | '[' | '⦃' | '{' => depth -= 1,
                _ => {}
            }
            (depth < 0 || depth == 0 && "=≠∈∉∧∨¬⇒⇔,∣⊆⊂".contains(c)).then_some(j + c.len_utf8())
        });
        let from = from.unwrap_or(0);
        let set = left[from..].trim();
        if !set.is_empty() && out.last().is_none_or(|o| o.to <= from) {
            out.push(Over { from: from + (left[from..].len() - left[from..].trim_start().len()), to, set: set.into(), items });
        }
    }
    out
}

/// 集合の文を、同一視で割れる形（区間・長方形・S^n・D^n・ℝ^n）に。名前は、決めた行を開く
fn space(text: &str, sheet: &Sheet, depth: usize) -> Option<(String, Vec<String>)> {
    let t = bare(text);
    let written = |t: &str| t.starts_with(['[', 'ℝ']) || t.starts_with("S^") || t.starts_with("D^");
    if let Some(n) = name_of(t).filter(|_| depth < 8 && t != "ℝ") {
        if sheet.params.contains_key(&n) {
            return None;
        }
        let right = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_ref() == Some(&n)).map(|p| p.1))?;
        let (s, mut used) = space(right, sheet, depth + 1)?;
        used.push(n);
        return Some((s, used));
    }
    // 画面が送る形 ⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄・⦃x∣x∈([0,1])⦄
    if let Some(inner) = braced(t) {
        let [v, cond] = split(inner, |c| c == '∣')[..] else { return None };
        let rest = bare(cond).strip_prefix(v)?.trim_start().strip_prefix('∈')?;
        return space(rest, sheet, depth + 1);
    }
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ").replace("( ", "(");
    // I^2 の I
    if let Some(n) = t.strip_suffix("^(2)").filter(|n| name_of(n).is_some() && !n.starts_with(['S', 'D', 'ℝ'])) {
        let (s, used) = space(n, sheet, depth + 1)?;
        return s.starts_with('[').then(|| (format!("{s}×{s}"), used)).filter(|_| split(&s, |c| c == '×').len() == 1);
    }
    let factors = split(&t, |c| c == '×');
    // 因子の名前 I×I も開く
    if factors.len() > 1 {
        let mut used = Vec::new();
        let list = factors.iter().map(|f| space(f, sheet, depth + 1).map(|(s, u)| (used.extend(u), s).1)).collect::<Option<Vec<_>>>()?;
        return Some((list.join("×"), used));
    }
    written(&t).then(|| (t, Vec::new()))
}

/// ∼ を ⇔ で決めた行
fn relation(sheet: &Sheet) -> Option<(Vec<String>, Vec<String>, String)> {
    sheet.lines.iter().filter(|l| l.contains('⇔')).filter_map(|l| crate::parser::relation_head(&l.replacen(":⇔", "⇔", 1))).find(|h| h.0 == "∼").map(|h| (h.1, h.2, h.3))
}

/// 値の決まっていない文字があるか・スライダーがあるか
fn letters(text: &str, sheet: &Sheet) -> (bool, Vec<String>) {
    let toks = crate::parser::tokenize(text).unwrap_or_default();
    let (mut free, mut sliders) = (false, Vec::new());
    for t in toks {
        let Tok::Var(v) = t.tok else { continue };
        if sheet.params.contains_key(&v) {
            sliders.push(v);
        } else if !sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h).as_ref() == Some(&v) || h.trim_start().starts_with(&format!("{v}(")))) {
            free = true;
        }
    }
    (free, sliders)
}

/// 行の全部が `p∼q`（カンマで並べたもの）なら、その組
fn pairs(line: &str) -> Option<Vec<&str>> {
    if !line.contains('∼') || line.contains(['⇔', '⇒', '∧', '∨', '¬', '@', '=', '∈', '∣', '[', '<', '>', '≠', '~']) || !overs(line).is_empty() {
        return None;
    }
    let items = split(line, |c| c == ',');
    items
        .iter()
        .all(|t| {
            let sides = split(t, |c| c == '∼');
            // X∼N(0,1)・X∼f は乱数の宣言
            sides.len() == 2 && sides.iter().all(|s| !s.is_empty()) && !sides[0].starts_with(char::is_uppercase)
        })
        .then_some(items)
}

/// 宣言の組すべて。動かす文字のある組が 1 つも無ければ、数だけの組 $0\sim1$ も（区間の両端の同一視。スライダーの組は、今の値の問い）
fn declared(sheet: &Sheet) -> Vec<String> {
    let some = declared_by(sheet, |_, (free, _)| *free);
    // 長方形の 1 組の点どうし (0,1/3)∼(1,2/3) は、辺の貼り合わせにならない
    if some.is_empty() { declared_by(sheet, |t, (_, sliders)| sliders.is_empty() && !t.contains(',')) } else { some }
}

fn declared_by(sheet: &Sheet, usable: impl Fn(&str, &(bool, Vec<String>)) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for l in &sheet.lines {
        for t in pairs(l).unwrap_or_default().iter().filter(|t| usable(t, &letters(t, sheet))) {
            if !out.iter().any(|o| o == t) {
                out.push(t.to_string());
            }
        }
    }
    out
}

/// 区間の両端の値
fn ends(text: &str, sheet: &Sheet) -> Option<(f64, f64)> {
    let inner = text.strip_prefix('[')?.strip_suffix(']')?;
    let [a, b] = split(inner, |c| c == ',')[..] else { return None };
    let value = |t: &str| crate::equation::eval_constant_with(t, sheet.params).ok().map(|v| v.0);
    Some((value(a)?, value(b)?))
}

/// ⇔ で決めた ∼ と同じ、割る側の文。読み取れなければ None
fn divisor(set: &str, (left, right, body): &(Vec<String>, Vec<String>, String), sheet: &Sheet) -> Option<String> {
    if let ([a, b], [c, d]) = (left.as_slice(), right.as_slice()) {
        // (a,b)∼(c,d)⇔a-c∈ℤ∧b-d∈ℤ
        if !matches!(set, "ℝ^(2)" | "ℝ×ℝ") {
            return None;
        }
        let body = bare(body);
        let [p, q] = split(body, |c| c == '∧')[..] else { return None };
        let one = |t: &str, x: &str, y: &str| -> Option<String> {
            let t = bare(t);
            if matches!(t.split_whitespace().collect::<String>().as_str(), s if s == format!("{x}={y}") || s == format!("{y}={x}")) {
                return Some("⦃0⦄".into());
            }
            {
                let form = super::class_sums::of_difference(x, y, t)?;
                super::class_sums::period(&form)?;
                form.strip_prefix("0∈").map(String::from)
            }
        };
        let (p, q) = one(p, a, c).zip(one(q, b, d)).or_else(|| one(q, a, c).zip(one(p, b, d)))?;
        return (p != "⦃0⦄" || q != "⦃0⦄").then(|| format!("({}×{})", grouped(&p), grouped(&q)));
    }
    let ([x], [y]) = (left.as_slice(), right.as_slice()) else { return None };
    // 差で決まる関係
    if let Some(form) = super::class_sums::of_difference(x, y, body) {
        let group = match form.strip_prefix("0∈") {
            Some(g) => g.to_string(),
            None => format!("{}ℤ", super::class_sums::modulus(&form).map(|n| if n.chars().all(char::is_alphanumeric) { n.to_string() } else { format!("({n})") })?),
        };
        if set == "ℝ" && (group == "ℚ" || super::class_sums::period(&format!("0∈{group}")).is_some()) {
            return Some(if group == "ℚ" || group == "ℤ" { group } else { format!("({group})") });
        }
        if set == "ℝ^(2)" && matches!(group.as_str(), "ℤ^(2)" | "ℤ×ℤ") {
            return Some("ℤ^(2)".into());
        }
        // 長さが周期の区間は、両端だけが同じ類
        let (a, b) = ends(set, sheet)?;
        let period = crate::equation::eval_constant_with(&super::class_sums::period(&format!("0∈{group}"))?, sheet.params).ok()?.0.abs();
        let inner = &set[1..set.len() - 1];
        return (period == b - a).then(|| format!("({})", split(inner, |c| c == ',').join("∼")));
    }
    let cond = crate::parser::parse_formula(&both_signs(body), &[]).ok()?;
    let turned = match set {
        "ℝ" => forms::opposite_on_line(&cond, x, y),
        s if s.starts_with("S^") => forms::opposite_on_sphere(&cond, x, y),
        s => ends(s, sheet).is_some_and(|(a, b)| a == -b) && forms::opposite_on_line(&cond, x, y),
    };
    turned.then(|| format!("({x}∼-{x})"))
}

fn grouped(t: &str) -> String {
    if t.chars().count() > 1 && !t.starts_with('⦃') { format!("({t})") } else { t.into() }
}

/// 一覧の中の、はり合わせの商（割る前の集合・割る側・使った名前）。違うものだけ
fn spaces(sheet: &Sheet, given: &[String]) -> Vec<(String, String, Vec<String>)> {
    let mut out: Vec<(String, String, Vec<String>)> = Vec::new();
    for l in &sheet.lines {
        for o in overs(l).into_iter().filter(|o| o.items.is_none()) {
            if let Some((s, used)) = space(&o.set, sheet, 0) {
                if !out.iter().any(|x| x.0 == s) {
                    out.push((s, format!("({})", given.join(",")), used));
                }
            }
        }
    }
    // 商の行がまだ無くても、割れる集合の行が 1 つだけなら、その集合のはり合わせ
    if out.is_empty() && !given.is_empty() {
        let sets: Vec<String> = sheet.lines.iter().filter_map(|l| l.split_once('=')).filter_map(|(h, _)| name_of(h)).filter(|n| n.starts_with(char::is_uppercase)).collect();
        for n in sets {
            if let Some((s, used)) = space(&n, sheet, 0).filter(|x| x.0 != n) {
                if !out.iter().any(|x| x.0 == s) {
                    out.push((s, format!("({})", given.join(",")), used));
                }
            }
        }
        out.truncate(if out.len() == 1 { 1 } else { 0 });
    }
    out
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !sheet.lines.iter().any(|l| l.contains('∼') && (l.contains('/') || pairs(l).is_some())) || crate::parser::relation_head(line).is_some() {
        return Ok(None);
    }
    let by_formula = relation(sheet);
    let given = if by_formula.is_some() { Vec::new() } else { declared(sheet) };
    if line.contains('/') {
        if let Some(t) = opened(line, sheet, &by_formula, &given, notes)? {
            return Ok(Some(t));
        }
    }
    if by_formula.is_some() || !line.contains(['∼', '[', '@']) || line.contains('/') && !overs(line).is_empty() {
        return Ok(None);
    }
    let all = spaces(sheet, &given);
    if all.is_empty() {
        return Ok(None);
    }
    // 宣言の行
    if let Some(items) = pairs(line).filter(|v| v.iter().any(|t| letters(t, sheet).0)) {
        if let Some(t) = items.iter().find(|t| !letters(t, sheet).0) {
            return Err(format!("{t} には動かす文字が無いので、はり合わせの宣言でなく問いになります。1 行に 1 つずつ分けて書いてください"));
        }
        let new = format!("{GLUING}{}/({}))", all[0].0, items.join(","));
        super::depends(&new, all[0].2.clone());
        return Ok(Some(new));
    }
    questions(line, sheet, &given, &all, notes)
}

/// 商 `X/∼` を開く
fn opened(line: &str, sheet: &Sheet, by_formula: &Option<(Vec<String>, Vec<String>, String)>, given: &[String], notes: &mut Vec<String>) -> Read {
    let mut out = String::new();
    let mut from = 0;
    let mut used: Vec<String> = Vec::new();
    for o in overs(line) {
        let Some((set, names)) = space(&o.set, sheet, 0) else { continue };
        let right = match (&o.items, by_formula) {
            // その場に書いた同一視: 割る前の集合の名前だけ開く
            (Some(items), _) if !names.is_empty() => format!("({items})"),
            (Some(_), _) => continue,
            (None, Some(r)) => {
                let Some(d) = divisor(&set, r, sheet) else {
                    return Err(format!("∼ の定義の行から、{} をどう貼り合わせるかを読み取れません。読めるのは x = ±y の形（ℝ・S^n・[−a, a]）と、x − y ∈ ℤ の形（ℝ・ℝ^2・長さが周期の区間）です。ほかは、⇔ の行の代わりに (0, t) ∼ (1, 1 − t) のような、はり合わせの行で書いてください。類を一覧にするなら、割る前の集合を有限集合にしてください", crate::views::quotient::shown(&o.set)));
                };
                notes.push(format!("∼ の定義の行から、{}/{} と同じ商と読みました", crate::views::quotient::shown(&set), crate::views::quotient::shown(&d)));
                used.push("∼".into());
                d
            }
            (None, None) if given.is_empty() => {
                let slid = sheet.lines.iter().filter_map(|l| pairs(l)).flatten().any(|t| !letters(t, sheet).1.is_empty());
                let why = if slid { "（スライダーの文字だけの行は、今の値の 2 点が同じ類かの問いと読みます。宣言は、スライダーでない文字で書いてください）" } else { "" };
                return Err(format!("{}/∼ の同一視 ∼ を決める行がありません。(0, t) ∼ (1, 1 − t) や x ∼ −x のように、同じ点にする 2 つを、動かす文字を使って ∼ の左右に書いた行か、x ∼ y ⇔ … の行を足してください{why}", crate::views::quotient::shown(&o.set)));
            }
            (None, None) => format!("({})", given.join(",")),
        };
        used.extend(names);
        out.push_str(&line[from..o.from]);
        // 「[p] ∈ X/∼」は、p が X の点か
        let before = out.trim_end();
        let member = before.ends_with(['∈', '∉']).then(|| brackets(before)).and_then(|b| b.into_iter().last()).filter(|b| matches!(before[b.to..].trim(), "∈" | "∉"));
        if let Some(b) = member {
            let sign = if before.ends_with('∉') { '∉' } else { '∈' };
            let (p, head) = (point_of(&b).0, before[..b.from].to_string());
            out = format!("{head}(({p}){sign}({set}))");
        } else {
            out.push_str(&format!("{set}/{right}"));
        }
        from = o.to;
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&line[from..]);
    super::depends(&out, used);
    Ok(Some(out))
}

/// 2 点が同じ類かの問い `p∼q`・`[p]=[q]`・`[p]≠[q]` と、類 1 つ `[p]`
fn questions(line: &str, sheet: &Sheet, given: &[String], all: &[(String, String, Vec<String>)], notes: &mut Vec<String>) -> Read {
    let boxes: Vec<_> = brackets(line)
        .into_iter()
        .filter(|b| !line[b.to..].trim_start().starts_with('_') && (!b.class || point_of(b).1.as_deref() == Some("∼")))
        .filter(|b| b.class || !letters(&b.inner, sheet).0)
        .collect();
    // 下付きの ∼ は、2 点の間の ∼ でない
    let marks: Vec<usize> = line.match_indices('∼').map(|p| p.0).filter(|k| !boxes.iter().any(|b| b.from <= *k && *k < b.to)).collect();
    let whole = boxes.len() == 1 && line[..boxes[0].from].trim().is_empty() && line[boxes[0].to..].trim().is_empty();
    let paired = boxes.windows(2).any(|w| matches!(line[w[0].to..w[1].from].trim(), "=" | "≠"));
    if marks.is_empty() && !whole && !paired || line.starts_with(GLUING) {
        return Ok(None);
    }
    if !marks.is_empty() && pairs(line).is_none() && !line.contains(['∧', '∨', '¬', '⇒', '⇔', '@']) {
        return Ok(None);
    }
    if given.is_empty() {
        return Err("∼ を決める行がありません。(0, t) ∼ (1, 1 − t) のように、スライダーでない文字を使ったはり合わせの行を足してください".into());
    }
    let [(set, right, names)] = all else {
        return Err(format!("∼ で割った商が 2 つ以上あるので、どの商の点かを決められません（{}）。M = X/∼ と名前を付けて、[p]_M = [q]_M のように書いてください", all.iter().map(|a| crate::views::quotient::shown(&a.0)).collect::<Vec<_>>().join("・")));
    };
    let class = |p: &str| format!("[{}]_({set}/{right})", p.trim());
    let mut parts: Vec<(usize, usize, String)> = boxes.iter().map(|b| (b.from, b.to, class(&point_of(b).0))).collect();
    let mut sliders = Vec::new();
    for k in marks {
        let start = left_term(&line[..k]);
        let rest = &line[k + '∼'.len_utf8()..];
        let end = k + '∼'.len_utf8() + super::memberships::term_end(rest);
        let (p, q) = (&line[start..k], &line[k + '∼'.len_utf8()..end]);
        for t in [p, q] {
            let (free, s) = letters(t, sheet);
            if free {
                return Err(format!("{} の中の文字の値が決まっていないので、同じ類かを答えられません。数かスライダーで書いてください", t.trim()));
            }
            sliders.extend(s);
        }
        parts.push((start, end, format!(" {}∼{}", class(p), class(q))));
    }
    parts.sort_by_key(|p| p.0);
    let mut out = String::new();
    let mut from = 0;
    for (a, b, t) in parts {
        if a < from {
            return Ok(None);
        }
        out.push_str(&line[from..a]);
        out.push_str(&t);
        from = b;
    }
    out.push_str(&line[from..]);
    if !sliders.is_empty() {
        sliders.sort();
        sliders.dedup();
        notes.push(format!("{} はスライダーなので、宣言でなく、今の値の 2 点についての問いです", sliders.join("・")));
    }
    let out = out.trim().to_string();
    super::depends(&out, names.clone());
    Ok(Some(out))
}
