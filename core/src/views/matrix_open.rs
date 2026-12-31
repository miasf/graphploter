//! 行列の書き方の、文の段での読み替え。どれも、中の名前の値が行列のときだけ（数・集合・真理値の同じ記号は、今までの読みのまま）。
//!
//! | 書いた形 | 読む形 |
//! |---|---|
//! | $\sigma_1(A)$・$\sigma_k(A)$ | 大きい方から k 番目の特異値（`@singat`。両端は σ_max・σ_min） |
//! | $\operatorname{nullity}A$・$\kappa(A)$ | $\dim\ker A$・$\operatorname{cond}(A)$ |
//! | $A\odot B$ | 成分ごとの積 $A\circ B$ |
//! | $p_A(\lambda)$・$\mu_A(\lambda)$ | 固有多項式 $\chi_A$・最小多項式 $m_A$（p・μ を決めた行が無いとき） |
//! | $\{(1,1)\}^\perp$ | $\operatorname{span}\{(1,1)\}^\perp$ |
//! | $\forall x\ne0\ (x^\top Ax>0)$・$\{v\mid Av=4v\}$ | x・v は $\mathbb R^n$（n は A の大きさ） |
//!
//! 入口は [`crate::generic`] の `linear`（定義の行も、描く行も）。値の計算は [`super::matrix_values`]

use std::cell::RefCell;
use std::collections::HashMap;

use crate::eval::Params;

/// 名前の頭（この前が文字なら、別の名前の途中）
fn starts_word(cs: &[char], at: usize) -> bool {
    at == 0 || !(cs[at - 1].is_alphabetic() || matches!(cs[at - 1], '_' | '}' | '@'))
}

fn spaces(cs: &[char], mut at: usize) -> usize {
    while cs.get(at) == Some(&' ') {
        at += 1;
    }
    at
}

/// `at` から始まる 1 つの因子（名前・括弧・行列。後ろの転置まで）の終わり
fn atom(cs: &[char], at: usize) -> Option<usize> {
    let mut end = match cs.get(at)? {
        '(' | '⟦' => super::matching(cs, at)? + 1,
        '{' => cs[at..].iter().position(|c| *c == '}')? + at + 1,
        c if c.is_alphabetic() => at + 1,
        _ => return None,
    };
    if cs.get(end) == Some(&'_') {
        let digits = cs[end + 1..].iter().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 {
            end += 1 + digits;
        } else if cs.get(end + 1) == Some(&'(') {
            end = super::matching(cs, end + 1)? + 1;
        }
    }
    let turned = cs[end..].iter().take(4).collect::<String>();
    Some(if ["^(T)", "^(†)", "^(∗)"].contains(&turned.as_str()) { end + 4 } else { end })
}

/// `end` で終わる 1 つの因子（べきの付いた括弧も）の始まり
fn atom_before(cs: &[char], end: usize) -> Option<usize> {
    let last = *cs.get(end.checked_sub(1)?)?;
    let mut at = match last {
        ')' | '⟧' => {
            let mut depth = 0;
            (0..end).rev().find(|k| {
                depth += match cs[*k] {
                    ')' | '⟧' | ']' => 1,
                    '(' | '⟦' | '[' => -1,
                    _ => 0,
                };
                depth == 0
            })?
        }
        '}' => (0..end).rev().find(|k| cs[*k] == '{')?,
        c if c.is_alphanumeric() => {
            let digits = cs[..end].iter().rev().take_while(|c| c.is_ascii_digit()).count();
            if digits > 0 && end > digits + 1 && cs[end - digits - 1] == '_' { atom_before(cs, end - digits - 1)? } else if digits > 0 { return None } else { end - 1 }
        }
        _ => return None,
    };
    if at > 1 && matches!(cs[at - 1], '^' | '_') {
        at = atom_before(cs, at - 1)?;
    }
    Some(at)
}

/// 行列の大きさを、値から調べる
struct Sizes<'a> {
    lines: Vec<String>,
    params: &'a Params,
    known: RefCell<HashMap<String, Option<(usize, usize)>>>,
}

impl Sizes<'_> {
    fn of(&self, text: &str) -> Option<(usize, usize)> {
        // A ⊙ B ⊙ C の左の因子の中の ⊙ も、成分ごとの積
        let text = &text.replace('⊙', "∘");
        if let Some(v) = self.known.borrow().get(text) {
            return *v;
        }
        let v = crate::expand::isolated(|| {
            let _defs = crate::expand::install(crate::expand::Defs::parse(&self.lines.join("\n"), self.params));
            let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
            crate::expand::matrix_value(&e, self.params).ok()?.map(|(r, c, _)| (r, c)).filter(|(r, c)| r * c > 1)
        });
        self.known.borrow_mut().insert(text.to_string(), v);
        v
    }

    /// 名前 `name`（`p`・`{mu}` など）を、行かスライダーが決めているか。`σ_1(A)=4` は、A が行列なら決める行ではない
    fn taken(&self, name: &str) -> bool {
        let bare = |t: &str| t.chars().filter(|c| !matches!(c, '{' | '}' | ' ')).collect::<String>();
        let name = bare(name);
        self.params.contains_key(&name.replace('_', "")) || self.lines.iter().any(|l| {
            let Some((head, _)) = l.split_once('=') else { return false };
            let head = bare(head);
            let Some(rest) = head.strip_prefix(&name) else { return false };
            if rest.is_empty() {
                return true;
            }
            let last = rest.rsplit_once('(').and_then(|(_, a)| a.strip_suffix(')'));
            rest.starts_with(['(', '_']) && last.is_some_and(|a| a.starts_with(char::is_alphabetic) && a.chars().all(char::is_alphanumeric) && self.of(a).is_none())
        })
    }
}

fn text(cs: &[char]) -> String {
    cs.iter().collect::<String>().trim().to_string()
}

/// 行 1 つを、左から順に読み替える
fn change(line: &str, sizes: &Sizes) -> Option<String> {
    let cs: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut k = 0;
    let mut hit = false;
    while k < cs.len() {
        match named(&cs, k, sizes).or_else(|| operator_norm(&cs, k, sizes)).or_else(|| product(&cs, k, sizes)).or_else(|| complement(&cs, k)) {
            Some((new, to)) => {
                out.push_str(&new);
                k = to;
                hit = true;
            }
            None => {
                out.push(cs[k]);
                k += 1;
            }
        }
    }
    let made = if hit { filled(&out, sizes) } else { line.to_string() };
    ranged(&made, sizes).or(hit.then_some(made))
}

/// 範囲の無い $\sum_k\sigma_k(A)$ の範囲（特異値の個数）
fn filled(line: &str, sizes: &Sizes) -> String {
    let head = format!("@{}(", super::matrix_values::SINGULAR);
    let mut open = Vec::new();
    for (at, _) in line.match_indices(&head) {
        let cs: Vec<char> = line[at + head.len() - 1..].chars().collect();
        let Some((inner, _)) = argument(&cs, 0) else { continue };
        if let Some((v, (r, c))) = inner.split_once(',').and_then(|(v, m)| Some((v, sizes.of(m)?))) {
            open.push((v.to_string(), r.min(c)));
        }
    }
    super::tensor_uses::ranged(line, &open)
}

/// `head` の後の引数（括弧か、すぐ後ろの因子 1 つ）と、その終わり
fn argument(cs: &[char], at: usize) -> Option<(String, usize)> {
    let at = spaces(cs, at);
    if cs.get(at) == Some(&'(') {
        let end = super::matching(cs, at)?;
        return Some((text(&cs[at + 1..end]), end + 1));
    }
    let end = atom(cs, at)?;
    Some((text(&cs[at..end]), end))
}

/// 名前で呼ぶもの
fn named(cs: &[char], k: usize, sizes: &Sizes) -> Option<(String, usize)> {
    if !matches!(cs[k], '{' | 'p' | 'n') || !starts_word(cs, k) {
        return None;
    }
    let here = |w: &str| cs[k..].iter().copied().take(w.chars().count()).eq(w.chars()).then(|| k + w.chars().count());
    if let Some(at) = here("{sigma}_") {
        let digits = cs[at..].iter().take_while(|c| c.is_ascii_digit()).count();
        // Σ_k σ_k(A) の k（和の番号のときだけ）
        if let (0, Some('('), Some(v), Some(')'), Some('(')) = (digits, cs.get(at), cs.get(at + 1), cs.get(at + 2), cs.get(spaces(cs, at + 3))) {
            if !v.is_ascii_alphabetic() || !super::tensor_uses::summed(&cs.iter().collect::<String>(), *v) {
                return None;
            }
            let (inner, to) = argument(cs, spaces(cs, at + 3))?;
            sizes.of(&inner)?;
            return Some((format!("@{}({v},{inner})", super::matrix_values::SINGULAR), to));
        }
        let n: usize = text(&cs[at..at + digits]).parse().ok().filter(|n| *n > 0)?;
        let open = spaces(cs, at + digits);
        if cs.get(open) != Some(&'(') || sizes.taken(&format!("sigma_{n}")) {
            return None;
        }
        let (inner, to) = argument(cs, open)?;
        let (r, c) = sizes.of(&inner)?;
        return Some((match n {
            1 => format!("{{sigma}}_(max)({inner})"),
            n if n == r.min(c) => format!("{{sigma}}_(min)({inner})"),
            n => format!("@{}({n},{inner})", super::matrix_values::SINGULAR),
        }, to));
    }
    if let Some(at) = here("{nullity}").or_else(|| here("nullity")).filter(|_| !sizes.taken("nullity")) {
        let (inner, to) = argument(cs, at)?;
        sizes.of(&inner)?;
        return Some((format!("@dim(@ker({inner}))"), to));
    }
    if let Some(at) = here("{kappa}") {
        let at = spaces(cs, at);
        if cs.get(at) != Some(&'(') || sizes.taken("kappa") {
            return None;
        }
        let (inner, to) = argument(cs, at)?;
        sizes.of(&inner).filter(|s| s.1 > 1)?;
        return Some((condition(cs, k, &inner, to), to));
    }
    // cond(D)=4 は、D が行列なら関数の定義でなく等式
    if let Some(at) = here("{cond}").filter(|_| k == 0) {
        let at = spaces(cs, at);
        let (inner, to) = argument(cs, at).filter(|_| cs.get(at) == Some(&'(') && !sizes.taken("cond"))?;
        sizes.of(&inner).filter(|s| s.1 > 1)?;
        return (cs.get(spaces(cs, to)) == Some(&'=')).then(|| (condition(cs, k, &inner, to), to));
    }
    // diag の後ろの、括弧の無い列ベクトル
    if let Some(at) = here("{diag}") {
        let at = spaces(cs, at);
        if cs.get(at) != Some(&'⟦') {
            return None;
        }
        let end = super::matching(cs, at)? + 1;
        return Some((format!("{{diag}}({})", text(&cs[at..end])), end));
    }
    let polynomial = |a: char, to: usize, head: &str, name: String| {
        let open = spaces(cs, to);
        (cs.get(open) == Some(&'(') && a.is_ascii_uppercase() && !sizes.taken(head) && sizes.of(&a.to_string()).is_some_and(|(r, c)| r == c)).then_some((name, open))
    };
    if let Some(at) = here("p_(").filter(|at| cs.get(at + 1) == Some(&')')) {
        return polynomial(cs[at], at + 2, "p", format!("{{chi_{}}}", cs[at]));
    }
    if let Some(at) = here("{mu_").filter(|at| cs.get(at + 1) == Some(&'}')) {
        return polynomial(cs[at], at + 2, "mu", format!("m_({})", cs[at]));
    }
    None
}

/// 条件数の文。行の頭にあって = が続くときは、定義と読まれない形
fn condition(cs: &[char], k: usize, inner: &str, to: usize) -> String {
    let head = if k == 0 && cs.get(spaces(cs, to)) == Some(&'=') { "@cond" } else { "{cond}" };
    format!("{head}({inner})")
}

/// `‖A‖_op` の下付きは、文字の積 o·p でなく 2 と同じ。等式の中の `‖A‖_F` は √tr(A†A)
fn operator_norm(cs: &[char], k: usize, sizes: &Sizes) -> Option<(String, usize)> {
    let head: Vec<char> = "@lpnorm(".chars().collect();
    if !cs[k..].starts_with(&head) {
        return None;
    }
    let end = super::matching(cs, k + head.len() - 1)?;
    let inner = text(&cs[k + head.len()..end]);
    // 等式の中の F は、決めていない文字ではない。関数の定義の行 f(X)=‖X‖_F² は、微分の段が F のまま読む
    let claim = || cs.iter().any(|c| "=≠<>≤≥".contains(*c)) && crate::parser::definition_head(&text(cs)).is_none_or(|h| h.1.is_empty());
    if let Some(a) = inner.strip_suffix(",F").filter(|_| claim() && !sizes.taken("F")) {
        sizes.of(a).filter(|s| s.1 > 1)?;
        return Some((format!("sqrt(@tr(({a})^(†)({a})))"), end + 1));
    }
    let a = inner.strip_suffix(",op")?;
    sizes.of(a)?;
    Some((format!("@lpnorm({},2)", change(a, sizes).unwrap_or_else(|| a.to_string())), end + 1))
}

/// 両側が行列（ベクトル）の ⊙
fn product(cs: &[char], k: usize, sizes: &Sizes) -> Option<(String, usize)> {
    if cs[k] != '⊙' {
        return None;
    }
    let mut end = k;
    while end > 0 && cs[end - 1] == ' ' {
        end -= 1;
    }
    let from = atom_before(cs, end)?;
    let at = spaces(cs, k + 1);
    let to = atom(cs, at)?;
    // 鎖 A ⊙ B ⊙ C の左の因子も、1 つ前の因子だけを見ればよい
    (sizes.of(&text(&cs[from..end])).is_some() && sizes.of(&text(&cs[at..to])).is_some()).then(|| ("∘".to_string(), k + 1))
}

/// 有限個のベクトルの直交補空間 `⦃(1,1)⦄^(⟂)`
fn complement(cs: &[char], k: usize) -> Option<(String, usize)> {
    if cs[k] != '⦃' {
        return None;
    }
    let end = super::matching(cs, k)?;
    let after = spaces(cs, end + 1);
    let mark: String = cs[after..].iter().take(4).collect();
    let inner = text(&cs[k + 1..end]);
    (mark == "^(⟂)" && inner.starts_with(['(', '⟦']) && !inner.contains('∣')).then(|| (format!("@span({inner})"), after))
}

/// 大きさを書かないベクトルの範囲
fn ranged(line: &str, sizes: &Sizes) -> Option<String> {
    let whole = unranged(line, sizes);
    let line = whole.as_deref().unwrap_or(line);
    // 2 つ目からの ∀・∃ も
    match ranged_once(line, sizes) {
        Some(t) => Some(ranged(&t, sizes).unwrap_or(t)),
        None => whole,
    }
}

/// 範囲を書かない `@exists(v) v≠0∧Av=3v` の v に、範囲 ℝ を補う（行列に掛かる文字だけ。後で ℝⁿ にする）
fn unranged(line: &str, sizes: &Sizes) -> Option<String> {
    for q in ["@forall(", "@exists("] {
        for (at, _) in line.match_indices(q) {
            let rest = &line[at + q.len()..];
            let Some((v, body)) = rest.split_once(')') else { continue };
            if v.chars().count() != 1 || !v.starts_with(|c: char| c.is_ascii_lowercase()) || without_nonzero(body, v) == body {
                continue;
            }
            let t = format!("{}{q}{v}∈ℝ){body}", &line[..at]);
            if ranged_once(&t[at..], sizes).is_some() {
                return Some(t);
            }
        }
    }
    None
}

/// `v≠0` を除いた文（`Av≠0` の中の `v≠0` は残す）
fn without_nonzero(body: &str, v: &str) -> String {
    let mark = format!("{v}≠0");
    let mut out = String::new();
    let mut rest = body;
    while let Some(at) = rest.find(&mark) {
        let before = rest[..at].chars().next_back().or(out.chars().next_back());
        out.push_str(&rest[..at]);
        if before.is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | '}' | '_' | '+' | '-' | '*')) {
            out.push_str(&mark);
        }
        rest = &rest[at + mark.len()..];
    }
    out + rest
}

fn ranged_once(line: &str, sizes: &Sizes) -> Option<String> {
    let space = |n: usize| vec!["[-∞,∞]"; n].join("×");
    // 名前の直後に行列が左から掛かっている所 `A x`・`(A-4I)x`
    let acted = |body: &str, v: &str| -> Option<usize> {
        let cs: Vec<char> = body.chars().collect();
        let name: Vec<char> = v.chars().collect();
        (1..cs.len()).filter(|k| cs[*k..].starts_with(&name) && cs.get(k + name.len()).is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '∈' | '_'))).find_map(|k| {
            let mut end = k;
            while end > 0 && cs[end - 1] == ' ' {
                end -= 1;
            }
            let from = atom_before(&cs, end)?;
            let t = text(&cs[from..end]);
            sizes.of(&t).map(|s| s.1).filter(|n| *n >= 2)
        })
    };
    // 片側だけに行列のある等式 `Av=3v`・`Ax≠0`（数 x の `Ax=xA` は、どちらの側も行列）
    let vector = |body: &str, v: &str| {
        let matrix = |s: &str| s.chars().any(|c| c.is_ascii_uppercase() && sizes.of(&c.to_string()).is_some());
        body.split(['∧', '∨', '⇒', '⇔']).any(|p| match p.split(['=', '≠']).collect::<Vec<_>>()[..] {
            [l, r] => matrix(l) != matrix(r) && acted(&format!(" {l}"), v).or_else(|| acted(&format!(" {r}"), v)).is_some(),
            _ => false,
        })
    };
    for (q, at) in ["@forall(", "@exists("].into_iter().flat_map(|q| line.match_indices(q).map(move |(at, _)| (q, at))) {
        let rest = &line[at + q.len()..];
        let Some((v, after)) = rest.split_once('∈') else { continue };
        let single = v.chars().count() == 1 || v.starts_with("{vec_") && v.ends_with('}');
        // 範囲を書かない ∃v (v ≠ 0 ∧ Av = 3v)
        let Some(tail) = after.strip_prefix('ℝ').filter(|t| t.starts_with([')', '∖']) && single) else { continue };
        let Some(close) = tail.find(')').filter(|_| !tail.starts_with("∖⦃(")) else { continue };
        let body = &tail[close + 1..];
        // 数 x と行列の積 Ax は行列なので、x が行列に掛かって数になる x^⊤Ax・行列の値の等式だけ
        // A v = 3v の v は、0 でないと書いてあるか、両辺にあるとき
        let rest = without_nonzero(body, v);
        let nonzero = tail.starts_with('∖') || rest != body;
        if !body.contains(&format!("{v}^(T)")) && !(nonzero && vector(&rest, v)) {
            continue;
        }
        if let Some(n) = acted(&format!(" {body}"), v) {
            return Some(format!("{}{q}{v}∈{}{tail}", &line[..at], space(n)));
        }
    }
    let (at, body) = line.find('⦃').and_then(|at| Some((at, line[at..].strip_prefix('⦃')?)))?;
    let cs: Vec<char> = line[at..].chars().collect();
    let end = super::matching(&cs, 0)?;
    let (v, _) = body.split_once('∣')?;
    let v = v.trim();
    let single = v.chars().count() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase()) || v.starts_with("{vec_") && v.ends_with('}');
    let inner: String = cs[1..end].iter().collect();
    let condition = inner.split_once('∣')?.1.to_string();
    if !single || condition.contains(['∈', '∣', '∧', '∨']) || !condition.contains('=') {
        return None;
    }
    let n = acted(&format!(" {condition}"), v)?;
    let after: String = cs[end + 1..].iter().collect();
    Some(format!("{}⦃{v}∣({v}∈{})∧({condition})⦄{after}", &line[..at], space(n)))
}

/// 行と定義の行を読み替える。直した定義の行（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    const MARKS: [&str; 13] = ["{cond}", ",op)", ",F)", "{sigma}_", "nullity", "{kappa}", "{diag}", "p_(", "{mu_", "⊙", "⦄", "@forall(", "@exists("];
    let marked = |l: &str| MARKS.iter().any(|m| l.contains(m));
    let all = || src.lines().chain(rows.iter().map(String::as_str));
    // 行列が 1 つも無い頁は、すぐ帰る
    if !all().any(marked) || !all().any(|l| l.contains(['⟦', '(']) || l.contains("{diag}")) {
        return None;
    }
    if !all().any(|l| l.contains('⟦') || l.contains("{diag}")) && !all().any(|l| l.contains(['⊙', '⟂'])) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(str::trim).chain(rows.iter().map(|r| r.trim())).map(String::from).collect();
    let sizes = Sizes { lines: crate::textbook::entries::settled(&lines, params), params, known: RefCell::new(HashMap::new()) };
    // 自分で決めた演算 a ⊙ b = … があれば、⊙ はその演算
    let own = all().any(|l| l.split_once('=').is_some_and(|(h, _)| h.contains('⊙') && change(h, &sizes).is_none()));
    let read = |l: &str| if !marked(l) || own && l.contains('⊙') { None } else { change(l, &sizes) };
    let new: Vec<String> = src.lines().map(|l| read(l).unwrap_or_else(|| l.to_string())).collect();
    let mine: Vec<Option<String>> = rows.iter().map(|r| read(r)).collect();
    for (r, t) in rows.iter_mut().zip(mine) {
        if let Some(t) = t {
            *r = t;
        }
    }
    let new = new.join("\n");
    (new != src).then_some(new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(src: &str, row: &str) -> String {
        let mut rows = [row.to_string()];
        open(src, &mut rows, &Params::new());
        rows[0].clone()
    }

    #[test]
    fn only_matrices_are_read_again() {
        let a = "A=⟦3,1;1,3⟧\nC=⟦1,2,3;4,5,6⟧";
        assert_eq!(opened(a, "{sigma}_1(A)+{sigma}_2(C)"), "{sigma}_(max)(A)+{sigma}_(min)(C)");
        assert_eq!(opened(a, "{sigma}_1(6)"), "{sigma}_1(6)");
        assert_eq!(opened(a, "{nullity} C^(T)"), "@dim(@ker(C^(T)))");
        assert_eq!(opened(a, "2nullity (C)"), "2@dim(@ker(C))");
        assert_eq!(opened(a, "(A⊙A)^(2)⊙A"), "(A∘A)^(2)∘A");
        assert_eq!(opened(a, "P⊙Q"), "P⊙Q");
        assert_eq!(opened(a, "p_(A)( {lambda} )"), "{chi_A}( {lambda} )");
        assert_eq!(opened(&format!("{a}\np_(A)(x)=x"), "p_(A)(3)"), "p_(A)(3)");
        assert_eq!(opened(a, "⦃(1,1)⦄^(⟂)"), "@span((1,1))^(⟂)");
        assert_eq!(opened(a, "V=⦃v∣Av=4v⦄"), "V=⦃v∣(v∈[-∞,∞]×[-∞,∞])∧(Av=4v)⦄");
        assert_eq!(opened(a, "@forall(x∈ℝ∖⦃0⦄) x^(T)Ax>0"), "@forall(x∈[-∞,∞]×[-∞,∞]∖⦃0⦄) x^(T)Ax>0");
        assert_eq!(opened(a, "@exists(v∈ℝ∖⦃0⦄) Av=4v"), "@exists(v∈[-∞,∞]×[-∞,∞]∖⦃0⦄) Av=4v");
        assert_eq!(opened(a, "@exists( {lambda} ∈ℝ) @exists(v∈ℝ∖⦃0⦄) Av= {lambda} v"), "@exists( {lambda} ∈ℝ) @exists(v∈[-∞,∞]×[-∞,∞]∖⦃0⦄) Av= {lambda} v");
        assert_eq!(opened(a, "@forall(x∈ℝ∖⦃0⦄) Ax=xA"), "@forall(x∈ℝ∖⦃0⦄) Ax=xA");
        assert_eq!(opened(a, "@forall(x∈ℝ) Ax=xA"), "@forall(x∈ℝ) Ax=xA");
        assert_eq!(opened(a, "@lpnorm(A,F)=2"), "sqrt(@tr((A)^(†)(A)))=2");
        assert_eq!(opened(a, "f(A)=@lpnorm(A,F)^(2)"), "f(A)=@lpnorm(A,F)^(2)");
        assert_eq!(opened(a, "@forall(x∈ℝ∖⦃0⦄) x^(2)>0"), "@forall(x∈ℝ∖⦃0⦄) x^(2)>0");
    }

    #[test]
    fn an_operation_of_ones_own_stays() {
        assert_eq!(opened("A=⟦3,1;1,3⟧\na⊙b=a+b+1", "A⊙A"), "A⊙A");
    }
}
