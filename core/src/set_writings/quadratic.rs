//! 2 次形式の符号で決めた行列の族 $\{A\in\mathbb R^{n\times n}\mid A=A^\top,\ x^\top Ax\ge0\ \forall x\}$（半正定値）・$x^\top Ax>0\ \forall x\ne0$（正定値）と、
//! 逆向きの $\le$・$<$。大きさは $\mathbb R^{2\times2}$・$M_2(\mathbb R)$・$\mathbb R^{n\times n}$（$n$ はスライダーか、数の行）。
//!
//! - **属するか**: $x^\top Ax=x^\top Sx$（$S=\frac{A+A^\top}2$）を、合同変換で平方の和に直して厳密に決める（[`against`]）。属さなければ、
//!   $x^\top Ax$ の符号が合わない $x$ を必ず言う。成分に根号があれば、主小行列式の符号で決め、$x$ は小さい整数の組から探す
//! - **図**: $2\times2$ は、成分の条件（$a\ge0,\ d\ge0,\ ad\ge b^2$）で書いた行列の集合に直して、今までの道が描く
//! - $\forall x$ に $x\ne0$ の無い $x^\top Ax>0$ は、$x=0$ で成り立たないので、書いたとおり空集合

use super::{builder, conditions, Page, Told};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{Int, Rat};
use crate::exact::term::{add, mul, neg, sub, Term};
use crate::exact::values::real_sign;
use crate::views::set_of_sets::{bare, matching, outside, split};

/// 族
struct Family {
    size: usize,
    /// 対称の条件があるか
    even: bool,
    /// ≥・> なら 1、≤・< なら -1
    sign: i32,
    strict: bool,
    /// x≠0 だけを動くか
    apart: bool,
}

/// `x^(T)Ax>=0` の比べ（A は `a`）。返すのは、符号・真に・動く文字
fn form<'a>(text: &'a str, a: &str) -> Option<(i32, bool, &'a str)> {
    let (mark, k) = [">=", "<=", "≥", "≤", ">", "<"].iter().find_map(|m| text.find(m).map(|k| (*m, k)))?;
    let (l, r) = (text[..k].trim(), text[k + mark.len()..].trim());
    let (own, flip) = if r == "0" { (l, 1) } else if l == "0" { (r, -1) } else { return None };
    let plain = |t: &str| t.chars().filter(|c| !c.is_whitespace() && *c != '*').collect::<String>();
    // 内積 ⟨Ax,x⟩・⟨x,Ax⟩・Ax·x も
    let x = if let Some(inner) = own.strip_prefix("@dot(").and_then(|r| r.strip_suffix(')')) {
        let [p, q] = split(inner, |c| c == ',')[..] else { return None };
        let x = if plain(p).len() < plain(q).len() { p } else { q };
        let other = if x == p { q } else { p };
        (!x.is_empty() && plain(other) == plain(&format!("{a}{x}"))).then_some(x.trim())?
    } else {
        let (x, rest) = own.split_once("^(T)")?;
        let x = x.trim();
        if x.is_empty() || plain(rest) != plain(&format!("{a}{x}")) {
            return None;
        }
        x
    };
    let sign = if mark.starts_with(['>', '≥']) { flip } else { -flip };
    Some((sign, matches!(mark, ">" | "<"), x))
}

/// 条件 `∀x…, x^T A x ≥ 0`（∀ は前にも後ろにも書く）
fn condition(text: &str, a: &str) -> Option<(i32, bool, bool)> {
    let t = bare(text);
    let k = t.find("@forall(")?;
    let open = k + "@forall".len();
    let end = open + matching(&t[open..])?;
    let range = t[open + 1..end].trim();
    let body = if k == 0 { &t[end + 1..] } else { &t[..k] };
    if k > 0 && !t[end + 1..].trim().is_empty() {
        return None;
    }
    let (sign, strict, x) = form(bare(body), a)?;
    let own: String = range.chars().filter(|c| !c.is_whitespace()).collect();
    // どの x でも・0 でないどの x でも
    let rest = own.strip_prefix(&x.replace(' ', ""))?;
    let apart = rest.ends_with("∖⦃0⦄") || rest.ends_with("≠0") || rest.ends_with("∖@fracpart(0)") || rest.ends_with("∖(⦃0⦄)");
    let over = rest.trim_end_matches("∖⦃0⦄").trim_end_matches("∖(⦃0⦄)").trim_end_matches("∖@fracpart(0)").trim_end_matches("≠0").trim_end_matches(',');
    let whole = over.is_empty() || over.strip_prefix('∈').is_some_and(|s| s.starts_with('ℝ') || s.split('×').all(|p| p == "[-∞,∞]"));
    whole.then_some((sign, strict, apart))
}

/// 大きさ `ℝ^(2×2)`・`M_2(ℝ)`・`ℝ^(n×n)`
fn square(text: &str, page: &Page, told: &mut Told) -> Option<Result<usize, String>> {
    let t: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let parts: Vec<&str> = if let Some(i) = t.strip_prefix("ℝ^(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<&str> = i.split('×').collect();
        (v.len() == 2).then_some(v)?
    } else {
        let r = t.strip_prefix("M_")?.strip_suffix("(ℝ)")?;
        let r = r.strip_prefix('(').and_then(|r| r.strip_suffix(')')).unwrap_or(r);
        let v: Vec<&str> = r.split(',').collect();
        if v.len() == 1 { vec![v[0], v[0]] } else { v }
    };
    let mut size = |s: &str| {
        let own = page.right(s);
        if own.is_some() || page.params.contains_key(s) {
            told.uses(s);
        }
        super::rational(own.unwrap_or(s), page.params).filter(|q| q.denominator().is_one()).and_then(|q| usize::try_from(q.numerator().clone()).ok()).filter(|n| *n >= 1)
    };
    let (r, c) = (size(parts[0]), size(parts.get(1)?));
    Some(match (r, c) {
        (Some(r), Some(c)) if r == c => Ok(r),
        (Some(_), Some(_)) => Err("xᵀAx は、正方行列 A で決まります".into()),
        _ => Err(format!("行列の大きさ {} の値が決まりません（{} のスライダーか、{} = 2 の行を足してください）", parts.join("×"), parts[0], parts[0])),
    })
}

/// 2 次形式の条件のある族（ほかの条件が残れば None）
fn family(text: &str, page: &Page, told: &mut Told) -> Option<Result<Family, String>> {
    let (head, cond) = builder(text)?;
    if !cond.contains("^(T)") && !cond.contains("@dot(") {
        return None;
    }
    let (a, mut parts, set) = match head.split_once('∈') {
        Some((a, s)) => (a.trim(), conditions(cond), s.trim()),
        None => {
            let mut parts = conditions(cond);
            let at = parts.iter().position(|c| c.strip_prefix(head).is_some_and(|r| r.trim_start().starts_with('∈')))?;
            let set = parts.remove(at).strip_prefix(head)?.trim_start().strip_prefix('∈')?.trim();
            (head, parts, set)
        }
    };
    let mut quadratic = None;
    let mut even = false;
    // ∀x の後ろの「, x≠0」は、分かれて届く
    let apart = parts.iter().position(|p| p.ends_with("≠0") && !p.contains('@'));
    if let Some(k) = apart {
        parts.remove(k);
    }
    for p in &parts {
        let plain: String = bare(p).chars().filter(|c| !c.is_whitespace()).collect();
        if plain == format!("{a}={a}^(T)") || plain == format!("{a}^(T)={a}") {
            even = true;
        } else if let Some(q) = condition(p, a).filter(|_| quadratic.is_none()) {
            quadratic = Some(q);
        } else {
            return None;
        }
    }
    let (sign, strict, own) = quadratic?;
    let size = match square(set, page, told)? {
        Ok(n) => n,
        Err(e) => return Some(Err(e)),
    };
    Some(Ok(Family { size, even, sign, strict, apart: own || apart.is_some() }))
}

/// 書いた行列の成分
fn grid(text: &str, page: &Page) -> Option<Result<Vec<Vec<Term>>, String>> {
    let inner = text.trim().strip_prefix('⟦')?.strip_suffix('⟧')?;
    let rows: Vec<Vec<&str>> = split(inner, |c| c == ';').into_iter().map(|r| split(r, |c| c == ',')).collect();
    if rows.iter().any(|r| r.len() != rows[0].len()) {
        return None;
    }
    let one = |t: &&str| crate::exact::convert_source_with(t, page.params, 50_000).0.ok().map(|c| c.term).filter(|t| t.is_number());
    let out: Option<Vec<Vec<Term>>> = rows.iter().map(|r| r.iter().map(one).collect()).collect();
    Some(out.ok_or_else(|| "行列の成分の値が決まりません".into()))
}

/// xᵀSx の値
fn value(s: &[Vec<Term>], x: &[Rat]) -> Term {
    let n = Term::Num;
    add((0..x.len()).flat_map(|i| (0..x.len()).map(move |j| (i, j))).map(|(i, j)| mul(vec![n(x[i].clone()), s[i][j].clone(), n(x[j].clone())])).collect())
}

/// 有理数の対称行列 s で、xᵀsx < 0（`strict` なら ≤ 0、x≠0）となる x。無ければ None
fn below(s: &[Vec<Rat>], strict: bool) -> Option<Vec<Rat>> {
    let n = s.len();
    let mut m = s.to_vec();
    // 合同変換 PᵀSP の P の列
    let mut p: Vec<Vec<Rat>> = (0..n).map(|k| (0..n).map(|j| Rat::from(i64::from(j == k))).collect()).collect();
    let mut flat = None;
    for k in 0..n {
        if m[k][k] < Rat::ZERO {
            return Some(p[k].clone());
        }
        if m[k][k] == Rat::ZERO {
            // 2α s_kj + s_jj = -1 となる α p_k + p_j
            if let Some(j) = (k + 1..n).find(|&j| m[k][j] != Rat::ZERO) {
                let a = -(&m[j][j] + Rat::from(1)) / (Rat::from(2) * &m[k][j]);
                return Some((0..n).map(|i| &a * &p[k][i] + &p[j][i]).collect());
            }
            flat.get_or_insert_with(|| p[k].clone());
            continue;
        }
        for j in k + 1..n {
            let f = &m[k][j] / &m[k][k];
            if f == Rat::ZERO {
                continue;
            }
            for i in 0..n {
                let d = &f * &p[k][i];
                p[j][i] -= d;
            }
            for i in 0..n {
                let d = &f * &m[k][i];
                m[j][i] -= d;
            }
            for i in 0..n {
                let d = &f * &m[i][k];
                m[i][j] -= d;
            }
        }
    }
    flat.filter(|_| strict)
}

/// 行列式（成分は式）
fn determinant(m: &[Vec<Term>], rows: &[usize]) -> Term {
    let [first, rest @ ..] = rows else { return Term::one() };
    // rows の行と列の主小行列を、1 行目で開く
    fn minor(m: &[Vec<Term>], r: &[usize], c: &[usize]) -> Term {
        let [i, below @ ..] = r else { return Term::one() };
        add(c.iter()
            .enumerate()
            .map(|(k, j)| {
                let left: Vec<usize> = c.iter().copied().filter(|x| x != j).collect();
                let t = mul(vec![m[*i][*j].clone(), minor(m, below, &left)]);
                if k % 2 == 0 { t } else { neg(t) }
            })
            .collect())
    }
    let _ = (first, rest);
    minor(m, rows, rows)
}

/// 符号の合わない x。どの x でも合えば None
fn against(s: &[Vec<Term>], strict: bool) -> Result<Option<Option<Vec<Rat>>>, String> {
    let exact: Option<Vec<Vec<Rat>>> = s.iter().map(|r| r.iter().map(|t| t.as_rat().cloned()).collect()).collect();
    if let Some(m) = exact {
        return Ok(below(&m, strict).map(Some));
    }
    let n = s.len();
    let unsure = || "成分の式の符号が決まらないので、属するかを決められません".to_string();
    if n > 5 {
        return Err(unsure());
    }
    // 主小行列式の符号（半正定値は全部の主小行列式 ≥ 0、正定値は全部 > 0）
    let mut good = true;
    for set in 1u32..1 << n {
        let rows: Vec<usize> = (0..n).filter(|k| set >> k & 1 == 1).collect();
        let d = determinant(s, &rows);
        let sign = if crate::exact::ball::is_zero(&d, &mut Vec::new()) == Some(true) { 0 } else { real_sign(&d).ok_or_else(unsure)? };
        good &= sign > 0 || sign == 0 && !strict;
    }
    if good {
        return Ok(None);
    }
    // 小さい整数の組
    let side = 7i64;
    let found = (1..side.pow(n as u32)).find_map(|k| {
        let mut k = k;
        let x: Vec<Rat> = (0..n)
            .map(|_| {
                let v = k % side;
                k /= side;
                Rat::from(if v > 3 { 3 - v } else { v })
            })
            .collect();
        let v = value(s, &x);
        let bad = real_sign(&v).is_some_and(|q| q < 0);
        bad.then_some(x)
    });
    Ok(Some(found))
}

/// 説明の x（分母を払った整数の組）
fn shown(x: &[Rat]) -> (Vec<Rat>, String) {
    let mut m = Int::ONE;
    for q in x {
        let d = Int::from(q.denominator().clone());
        let g = Rat::from(m.clone()) / Rat::from(d);
        // lcm(m, d) = m·(g の分母)
        m *= Int::from(g.denominator().clone());
    }
    let v: Vec<Rat> = x.iter().map(|q| q * Rat::from(m.clone())).collect();
    let text = format!("({})", v.iter().map(super::said).collect::<Vec<_>>().join(", "));
    (v, text)
}

impl Family {
    fn name(&self) -> String {
        let word = match (self.sign > 0, self.strict) {
            (true, false) => "半正定値",
            (true, true) => "正定値",
            (false, false) => "半負定値",
            (false, true) => "負定値",
        };
        format!("{0}×{0} の{word}の{1}行列", self.size, if self.even { "対称" } else { "" })
    }

    /// 属するかと、その理由
    fn holds(&self, a: &[Vec<Term>]) -> Result<(bool, String), String> {
        let n = self.size;
        if a.len() != n || a[0].len() != n {
            return Ok((false, format!("{}×{} の行列なので、{n}×{n} の行列の集合の元ではありません", a.len(), a[0].len())));
        }
        if self.strict && !self.apart {
            return Ok((false, "x = 0 で xᵀAx = 0 なので、どの x でも成り立つことはありません（x ≠ 0 と書くと、正定値の条件です）".into()));
        }
        if self.even {
            for i in 0..n {
                for j in 0..i {
                    let same = crate::exact::ball::is_zero(&sub(a[i][j].clone(), a[j][i].clone()), &mut Vec::new()).ok_or("成分が等しいかを決められません")?;
                    if !same {
                        return Ok((false, format!("({}, {}) 成分と ({}, {}) 成分が違うので、A = Aᵀ ではありません", j + 1, i + 1, i + 1, j + 1)));
                    }
                }
            }
        }
        let half = Term::rat(if self.sign > 0 { 1 } else { -1 }, 2);
        let s: Vec<Vec<Term>> = (0..n).map(|i| (0..n).map(|j| mul(vec![half.clone(), add(vec![a[i][j].clone(), a[j][i].clone()])])).collect()).collect();
        let word = |t: &str| t.to_string();
        Ok(match against(&s, self.strict)? {
            None => (true, word(match (self.sign > 0, self.strict) {
                (true, false) => "xᵀAx は平方の和なので、どの x でも 0 以上です",
                (true, true) => "xᵀAx は平方の和で、0 になるのは x = 0 だけです",
                (false, false) => "−xᵀAx は平方の和なので、どの x でも xᵀAx は 0 以下です",
                (false, true) => "−xᵀAx は平方の和で、0 になるのは x = 0 だけです",
            })),
            Some(None) => (false, word("主小行列式に、符号の合わないものがあります")),
            Some(Some(x)) => {
                let (v, text) = shown(&x);
                let t = value(a, &v);
                let own = t.as_rat().map_or_else(|| format!("{:.4}", crate::exact::ball::value(&t, 64).map_or(f64::NAN, |b| b.to_f64().0)).replace('-', "−"), super::said);
                let mark = match (self.sign > 0, own == "0") {
                    (_, true) => String::new(),
                    (true, _) => " < 0".into(),
                    (false, _) => " > 0".into(),
                };
                (false, format!("x = {text} で xᵀAx = {own}{mark}"))
            }
        })
    }

    /// 2×2 の、成分の条件で書いた集合
    fn drawn(&self, page: &Page) -> Option<String> {
        if self.size != 2 {
            return None;
        }
        let letters: Vec<&str> = ["a", "b", "c", "d", "p", "q", "r", "s", "u", "v"].into_iter().filter(|l| page.free(l)).collect();
        let [a, b, c, d] = *letters.get(..4)? else { return None };
        let c = if self.even { b } else { c };
        if self.strict && !self.apart {
            return Some("∅".into());
        }
        let all = if self.even { vec![a, b, d] } else { vec![a, b, c, d] };
        let mut conds: Vec<String> = all.iter().map(|l| format!("({l}∈ℝ)")).collect();
        let (up, wide) = match (self.sign > 0, self.strict) {
            (true, false) => (">=", ">="),
            (true, true) => (">", ">"),
            (false, false) => ("<=", ">="),
            (false, true) => ("<", ">"),
        };
        conds.push(format!("({a}{up}0)"));
        conds.push(format!("({d}{up}0)"));
        conds.push(if self.even { format!("({a}*{d}{wide}{b}^(2))") } else { format!("(4*{a}*{d}{wide}({b}+{c})^(2))") });
        Some(format!("⦃⟦{a},{b};{c},{d}⟧∣{}⦄", conds.join("∧")))
    }
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    let marked = |l: &str| (l.contains("^(T)") || l.contains("@dot(")) && l.contains("@forall(");
    if !marked(line) && !(line.contains(['∈', '∉']) && page.lines.iter().any(|l| marked(l))) {
        return Ok(None);
    }
    let marks = outside(line, |c| "∈∉=⊆⊂∧∨⇒⇔".contains(c));
    if let [(k, mark @ ('∈' | '∉'))] = marks[..] {
        let mut own = Told::default();
        let set = page.spelled(line[k + mark.len_utf8()..].trim(), &mut own);
        let Some(f) = family(set, page, &mut own) else { return Ok(None) };
        let f = f?;
        let element = page.spelled(line[..k].trim(), &mut own);
        let Some(a) = grid(element, page) else { return Ok(None) };
        let (holds, why) = f.holds(&a?)?;
        // 成分のスライダーが動いたら、計算し直す
        for n in crate::generic::Scan::new(element).map(|s| s.names()).unwrap_or_default() {
            if page.params.contains_key(&n) {
                told.uses(&n);
            }
        }
        own.names.iter().for_each(|n| told.uses(n));
        let truth = holds == (mark == '∈');
        let kind = format!("{}: {why}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" });
        return Ok(Some(answer(Answer { kind, latex: String::new() })));
    }
    // 集合だけの行・定義の行
    let (head, set) = match line.split_once('=') {
        Some((h, r)) if !h.contains('⦃') => (Some(h.trim()), r.trim()),
        _ => (None, line.trim()),
    };
    let Some(f) = family(set, page, told) else { return Ok(None) };
    let f = f?;
    Ok(Some(match f.drawn(page) {
        Some(t) => {
            told.note(format!("{}の集合を、成分の条件で描きました", f.name()));
            head.map_or_else(|| t.clone(), |h| format!("{h}={t}"))
        }
        // 図の無い大きさは、何の集合かを言う（属するかは、⟦…⟧∈P の行で）
        None => {
            let n = f.size;
            let free = if f.even { n * (n + 1) / 2 } else { n * n };
            let own = head.map_or(String::new(), |h| format!("{h} の定義: "));
            answer(Answer { kind: format!("{own}{}の集合（動ける成分が {free} 個なので、図は描きません。行列が属するかは、∈ の行で確かめられます）", f.name()), latex: String::new() })
        }
    }))
}
