//! 組の同値類で作る数: 整数 $(a,b)\sim(c,d)\iff a+d=b+c$（類は差 $a-b$）と、有理数 $(p,q)\sim(r,s)\iff ps=qr$（類は比 $\frac pq$）。
//!
//! - 関係の式から、類ごとに 1 つに決まる値 $u$ を読む（[`Kernel`]）: $u(p)=u(q)$ の形に直せる多項式の等式か、比の等式
//! - $[(1,3)]\cdot[(5,2)]=[(1,7)]$ のような計算は、類をその値に置きかえた式 $(-2)\cdot3=-6$ を、今までの道が答える。成分ごとの計算ではない
//! - 演算の決まり $[(a,b)]\cdot[(c,d)]=[(ac+bd,ad+bc)]$ の行は、代表の取り方によらないかを、代表を動かした式どうしの多項式の等式で決める。
//!   等しくなければ、同じ類の代表で値の違う例を出す

use std::rc::Rc;

use super::super::{pretty, term_text};
use super::change::put;
use super::map::terms;
use super::{classes, quietly, replaced, Answer, Class, Page};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{as_int, Rat};
use crate::exact::term::{add, div, mul, neg, sub, Term};
use crate::relation::sign_text;
use crate::scene::Scene;
use crate::views::set_of_sets::{outside, split};

/// 類ごとに決まる値
#[derive(Clone)]
enum Kernel {
    /// 多項式 $u(l_1,l_2)$
    Value(Term),
    /// 比 $l_1/l_2$
    Ratio,
}

#[derive(Clone)]
struct Pairs {
    sign: String,
    /// 左の組の文字
    vars: [String; 2],
    kernel: Kernel,
}

/// 多項式に
fn poly(t: &Term, vars: &[String]) -> Option<MPoly> {
    let n = vars.len();
    match t {
        Term::Num(q) => Some(MPoly::constant(n, q.clone())),
        Term::Sym(s) => vars.iter().position(|v| v == s).map(|k| MPoly::var(n, k)),
        Term::Add(v) => v.iter().try_fold(MPoly::zero(n), |a, x| a.add(&poly(x, vars)?).ok()),
        Term::Mul(v) => v.iter().try_fold(MPoly::one(n), |a, x| a.mul(&poly(x, vars)?).ok()),
        Term::Pow(b, e) => {
            let k = as_int(e.as_rat()?).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k <= 100)?;
            poly(b, vars)?.pow(k).ok()
        }
        _ => None,
    }
}

/// 分子と分母の多項式に
fn fraction(t: &Term, vars: &[String]) -> Option<(MPoly, MPoly)> {
    let one = || MPoly::one(vars.len());
    match t {
        Term::Add(v) => v.iter().try_fold((MPoly::zero(vars.len()), one()), |(n, d), x| {
            let (a, b) = fraction(x, vars)?;
            Some((n.mul(&b).ok()?.add(&a.mul(&d).ok()?).ok()?, d.mul(&b).ok()?))
        }),
        Term::Mul(v) => v.iter().try_fold((one(), one()), |(n, d), x| {
            let (a, b) = fraction(x, vars)?;
            Some((n.mul(&a).ok()?, d.mul(&b).ok()?))
        }),
        Term::Pow(b, e) => {
            let k = as_int(e.as_rat()?).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 100)?;
            let (n, d) = fraction(b, vars)?;
            let (n, d) = if k < 0 { (d, n) } else { (n, d) };
            let k = k.unsigned_abs() as u32;
            Some((n.pow(k).ok()?, d.pow(k).ok()?))
        }
        t => Some((poly(t, vars)?, one())),
    }
}

/// 2 つの式が、文字のどの値でも等しいか（分数の式も）
fn identical(a: &Term, b: &Term, vars: &[String]) -> Option<bool> {
    let ((n, d), (m, e)) = (fraction(a, vars)?, fraction(b, vars)?);
    Some(n.mul(&e).ok()?.sub(&m.mul(&d).ok()?).ok()?.is_zero())
}

/// 一覧の、2 つ組どうしの関係 1 つ
fn relation(page: &Page) -> Option<Pairs> {
    let all: Vec<_> = page.relations().into_iter().filter(|r| r.1.len() == 2).collect();
    let [(sign, l, r, body)] = all.as_slice() else { return None };
    let equations: Vec<&str> = split(body, |c| c == '∧' || c == ',').into_iter().map(|t| t.trim()).filter(|t| !t.contains('≠')).collect();
    let [one] = equations.as_slice() else { return None };
    let sides = split(one, |c| c == '=');
    let [a, b] = sides.as_slice() else { return None };
    if one.contains(['∈', '<', '>', '∨', '⇒', '@']) {
        return None;
    }
    let vars: Vec<String> = l.iter().chain(r).cloned().collect();
    let read = |t: &str| quietly(page, t, |row| terms(row, t, &vars, true, false)).ok().filter(|v| v.len() == 1).map(|v| v[0].clone());
    let gap = sub(read(a)?, read(b)?);
    let own = [l[0].clone(), l[1].clone()];
    let (whole, below) = fraction(&gap, &vars)?;
    // 比: ±(l₁r₂ − l₂r₁)
    let sym = |k: usize| Term::Sym(vars[k].clone());
    let cross = poly(&sub(mul(vec![sym(0), sym(3)]), mul(vec![sym(1), sym(2)])), &vars)?;
    if whole == cross || whole == cross.neg() {
        return Some(Pairs { sign: sign.clone(), vars: own, kernel: Kernel::Ratio });
    }
    // ここから先は、分母に文字の無い等式だけ
    let below = below.as_constant()?;
    let whole = whole.scale(&(Rat::ONE / below));
    // 値の差: u(l) − u(r)
    let zero = put(&gap, &vars, &vec![Term::zero(); 4]);
    let u = sub(put(&gap, &vars[2..], &[Term::zero(), Term::zero()]), zero);
    let other = put(&u, &vars[..2], &[sym(2), sym(3)]);
    let fits = whole.sub(&poly(&sub(u.clone(), other), &vars)?).ok()?.is_zero();
    if !fits || u.is_zero() {
        return None;
    }
    // 1 つ目の成分が増えると増える向きに
    let first = put(&u, &own, &[Term::one(), Term::zero()]);
    let u = if first.as_rat().is_some_and(|q| *q < Rat::ZERO) { neg(u) } else { u };
    Some(Pairs { sign: sign.clone(), vars: own, kernel: Kernel::Value(u) })
}

impl Pairs {
    fn value(&self, p: &[Term; 2]) -> Term {
        match &self.kernel {
            Kernel::Value(u) => put(u, &self.vars, p),
            Kernel::Ratio => div(p[0].clone(), p[1].clone()),
        }
    }

    /// 類の値の文（成分の文から）
    fn text(&self, parts: &[String; 2]) -> Option<String> {
        match &self.kernel {
            Kernel::Value(u) => {
                let at: Vec<String> = parts.iter().map(|p| format!("({p})")).collect();
                crate::algebra::put(&crate::exact::latex::to_engine(u), &self.vars.iter().collect::<Vec<_>>(), &at).map(|t| format!("({t})"))
            }
            Kernel::Ratio => Some(format!("((({})/({})))", parts[0], parts[1])),
        }
    }

    /// 値の名前
    fn name(&self) -> String {
        match &self.kernel {
            Kernel::Value(_) if self.difference() => format!("整数 {} − {}", self.vars[0], self.vars[1]),
            Kernel::Value(u) => format!("値 {}", pretty(&crate::exact::latex::to_engine(u))),
            Kernel::Ratio => format!("有理数 {}/{}", self.vars[0], self.vars[1]),
        }
    }

    /// 差 $a-b$ か
    fn difference(&self) -> bool {
        matches!(&self.kernel, Kernel::Value(u) if *u == sub(Term::Sym(self.vars[0].clone()), Term::Sym(self.vars[1].clone())))
    }

    /// 同じ類の別の代表（`s` は動かす量）
    fn moved(&self, p: &[Term; 2], s: &Term) -> Option<[Term; 2]> {
        match &self.kernel {
            Kernel::Ratio => Some([mul(vec![s.clone(), p[0].clone()]), mul(vec![s.clone(), p[1].clone()])]),
            // u = c·v + (ほかの文字の式) の v を解く
            Kernel::Value(u) => (0..2).find_map(|k| {
                let at = |x: Term, w: Term| if k == 0 { put(u, &self.vars, &[x, w]) } else { put(u, &self.vars, &[w, x]) };
                let w = Term::Sym(self.vars[1 - k].clone());
                let rest = at(Term::zero(), w.clone());
                let c = sub(at(Term::one(), w.clone()), rest.clone());
                let vars = &self.vars[..];
                let constant = poly(&c, vars)?.as_constant().filter(|c| !c.is_zero())?;
                let line = identical(&at(Term::Sym(self.vars[k].clone()), w), &add(vec![mul(vec![Term::Num(constant.clone()), Term::Sym(self.vars[k].clone())]), rest.clone()]), vars)?;
                if !line {
                    return None;
                }
                let f = |w: &Term| put(&rest, std::slice::from_ref(&self.vars[1 - k]), std::slice::from_ref(w));
                let other = add(vec![p[1 - k].clone(), s.clone()]);
                let v = add(vec![p[k].clone(), div(sub(f(&p[1 - k]), f(&other)), Term::Num(constant))]);
                Some(if k == 0 { [v, other] } else { [other, v] })
            }),
        }
    }
}

/// 組の成分の文
fn components(inner: &str) -> Option<[String; 2]> {
    let t = inner.trim().strip_prefix('(')?.strip_suffix(')')?;
    match split(t, |c| c == ',').as_slice() {
        [a, b] => Some([a.trim().to_string(), b.trim().to_string()]),
        _ => None,
    }
}

/// 決まりの行 `類 記号 類=類`（左の成分は、違う文字）
struct Law {
    letters: Vec<String>,
    /// 左辺の文（類は `\u{2}番号\u{3}`）と、類ごとの成分
    left: String,
    parts: Vec<[String; 2]>,
    result: [String; 2],
}

fn law(line: &str, p: &Pairs, page: &Page) -> Option<Law> {
    let cuts = outside(line, |c| "=≠<>≤≥∧∨⇒⇔∈".contains(c));
    let [(k, '=')] = cuts.as_slice() else { return None };
    let (l, r) = (line[..*k].trim(), line[k + 1..].trim());
    let own = |c: &Class| c.space.as_ref().is_none_or(|s| *s == p.sign);
    let (left, right) = (classes(l), classes(r));
    let [one] = right.as_slice() else { return None };
    if one.from != 0 || one.to != r.len() || left.is_empty() || !left.iter().chain(&right).all(own) {
        return None;
    }
    let parts = left.iter().map(|c| components(&c.inner)).collect::<Option<Vec<_>>>()?;
    let mut letters: Vec<String> = Vec::new();
    for x in parts.iter().flatten() {
        if x.chars().count() != 1 || !x.starts_with(char::is_alphabetic) || letters.contains(x) || page.params.contains_key(x) {
            return None;
        }
        letters.push(x.clone());
    }
    // 掛け算・足し算・引き算・割り算・符号・べきだけ
    let mut n = 0;
    let mut text = String::new();
    let mut from = 0;
    for c in &left {
        text.push_str(&l[from..c.from]);
        text.push_str(&format!("\u{2}{n}\u{3}"));
        n += 1;
        from = c.to;
    }
    text.push_str(&l[from..]);
    let bare: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    if bare == "\u{2}0\u{3}" || !text.chars().all(|c| "+-*/()^·\u{2}\u{3} ".contains(c) || c.is_ascii_digit()) {
        return None;
    }
    Some(Law { letters, left: text, parts, result: components(&one.inner)? })
}

/// 決まりを調べた答え
enum Verdict {
    /// 代表によらず、数の計算と同じ
    Standard,
    /// 代表によらないが、数の計算とは違う
    Other,
    /// 代表の取り方で変わる例
    Broken(String),
    Open,
}

/// 文字に小さい数を入れた点の全部（桁ごとに 0〜3）
fn small(n: usize) -> impl Iterator<Item = Vec<i64>> {
    (0..4usize.pow(n as u32)).map(move |k| (0..n).map(|j| ((k / 4usize.pow(j as u32)) % 4) as i64).collect())
}

fn examine(page: &Page, p: &Pairs, w: &Law) -> Result<Verdict, String> {
    let read = |t: &str| quietly(page, t, |row| terms(row, t, &w.letters, true, false));
    let one = |t: &str| read(t).and_then(|v| <[Term; 1]>::try_from(v).map(|[t]| t).map_err(|_| format!("{} を読めません", pretty(t))));
    let result = [one(&w.result[0])?, one(&w.result[1])?];
    let own = p.value(&result);
    // 数としての計算
    let mut text = w.left.clone();
    for (k, c) in w.parts.iter().enumerate() {
        text = text.replace(&format!("\u{2}{k}\u{3}"), &p.text(c).ok_or("類の値の式を作れません")?);
    }
    let number = one(&text)?;
    if identical(&own, &number, &w.letters) == Some(true) {
        return Ok(Verdict::Standard);
    }
    // 類ごとに、代表を動かして比べる
    let s = "s′".to_string();
    let vars: Vec<String> = w.letters.iter().cloned().chain([s.clone()]).collect();
    let mut open = false;
    for c in &w.parts {
        let point = [Term::Sym(c[0].clone()), Term::Sym(c[1].clone())];
        // 成分の文字 (a, b) を、関係の文字 (l₁, l₂) の式で動かす
        let Some(moved) = p.moved(&point, &Term::Sym(s.clone())) else {
            open = true;
            continue;
        };
        let at = |t: &Term, to: &[Term; 2]| put(t, c, to);
        match identical(&at(&own, &moved), &own, &vars) {
            Some(true) => continue,
            None => {
                open = true;
                continue;
            }
            Some(false) => {}
        }
        for values in small(w.letters.len()) {
            for by in [1, 2, 3] {
                if matches!(p.kernel, Kernel::Ratio) && by == 1 {
                    continue;
                }
                let v: Vec<Term> = values.iter().map(|x| Term::int(*x)).collect();
                let fill = |t: &Term| put(&put(t, &w.letters, &v), std::slice::from_ref(&s), &[Term::int(by)]);
                let fits = |q: &[Term; 2]| !matches!(p.kernel, Kernel::Ratio) || !q[1].is_zero();
                let reps: Vec<[Term; 2]> = w.parts.iter().map(|d| [fill(&Term::Sym(d[0].clone())), fill(&Term::Sym(d[1].clone()))]).collect();
                let other = [fill(&moved[0]), fill(&moved[1])];
                let before = [fill(&result[0]), fill(&result[1])];
                let after = [fill(&at(&result[0], &moved)), fill(&at(&result[1], &moved))];
                if !reps.iter().all(fits) || !fits(&other) || !fits(&before) || !fits(&after) || other.iter().chain(&after).any(|t| t.as_rat().is_none_or(|q| *q < Rat::ZERO || as_int(q).is_none())) {
                    continue;
                }
                if identical(&p.value(&before), &p.value(&after), &[]) != Some(false) {
                    continue;
                }
                let show = |q: &[Term; 2]| format!("[({}, {})]", term_text(&q[0], false), term_text(&q[1], false));
                let mine = [fill(&point[0]), fill(&point[1])];
                let rest: Vec<String> = w.parts.iter().zip(&reps).filter(|(d, _)| *d != c).map(|(_, r)| show(r)).collect();
                let with = if rest.is_empty() { String::new() } else { format!("（もう 1 つは {}）", rest.join(", ")) };
                return Ok(Verdict::Broken(format!("{} = {} なのに{with}、結果は {} と {} で違う類", show(&mine), show(&other), show(&before), show(&after))));
            }
        }
        return Ok(Verdict::Broken("代表を動かすと、結果の類の値の式が変わります".into()));
    }
    Ok(if open { Verdict::Open } else { Verdict::Other })
}

/// 比の類の上の写像の決まり $f([(p,q)])=\frac pq$ の、名前・文字・値の文
fn functions(page: &Page) -> Vec<(String, [String; 2], String)> {
    page.lines.iter().filter_map(|l| super::rule(l, page.params)).filter_map(|(n, args, body)| {
        let v = components(&args)?;
        (v.iter().all(|x| x.chars().count() == 1) && v[0] != v[1] && classes(&body).is_empty()).then_some((n, v, body))
    }).collect()
}

/// 値が代表の取り方によらないか（よらなければ `Ok(None)`、よれば例）
fn invariant(page: &Page, p: &Pairs, vars: &[String; 2], body: &str) -> Result<Option<String>, String> {
    let v = quietly(page, body, |row| terms(row, body, vars, true, false))?;
    let own = [Term::Sym(vars[0].clone()), Term::Sym(vars[1].clone())];
    let s = "s′".to_string();
    let open = || "値が代表の取り方によらないかを、式から決められません".to_string();
    let moved = p.moved(&own, &Term::Sym(s.clone())).ok_or_else(open)?;
    let all = [vars[0].clone(), vars[1].clone(), s.clone()];
    let same = v.iter().map(|t| identical(&put(t, vars, &moved), t, &all)).collect::<Option<Vec<_>>>().ok_or_else(open)?;
    if same.iter().all(|x| *x) {
        return Ok(None);
    }
    let show = |q: [i64; 2]| format!("[({}, {})]", q[0], q[1]);
    for q in small(2).filter(|q| q[1] != 0) {
        let at = |k: i64| v.iter().map(|t| put(t, vars, &[Term::int(k * q[0]), Term::int(k * q[1])])).collect::<Vec<_>>();
        let (a, b) = (at(1), at(2));
        if a.iter().zip(&b).any(|(a, b)| identical(a, b, &[]) == Some(false)) {
            let text = |v: &[Term]| v.iter().map(|t| term_text(t, false)).collect::<Vec<_>>().join(", ");
            return Ok(Some(format!("{} = {} なのに、値は {} と {}", show([q[0], q[1]]), show([2 * q[0], 2 * q[1]]), text(&a), text(&b))));
        }
    }
    Err(open())
}

/// 比の類の上の写像の行と、その値を使う行（差の類は、今までの道 `descents` が答える）
fn function(line: &str, p: &Pairs, page: &Page) -> Result<Option<Answer>, String> {
    if !matches!(p.kernel, Kernel::Ratio) {
        return Ok(None);
    }
    let all = functions(page);
    if let Some((name, vars, body)) = super::rule(line, page.params).and_then(|r| all.iter().find(|f| f.0 == r.0)) {
        page.uses(&p.sign);
        let left = format!("{}([({}, {})])", crate::expand::screen_name(name), vars[0], vars[1]);
        let kind = match invariant(page, p, vars, body)? {
            None => format!("成り立つ（真）: {left} の値は、代表の取り方で変わりません（2 つ目の成分が 0 でない組の上で）"),
            Some(e) => format!("成り立たない（偽）: {left} の値は、代表の取り方で変わるので、商の上の写像になりません（{e}）"),
        };
        return Ok(Some(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))));
    }
    let mut text = line.to_string();
    let mut notes = Vec::new();
    for (name, vars, body) in &all {
        while let Some((from, to, parts)) = classes(&text).into_iter().find_map(|c| {
            let before = text[..c.from].trim_end().strip_suffix('(')?.trim_end();
            let head = before.strip_suffix('}').map_or(before, |b| b).strip_suffix(name.as_str())?;
            let head = head.strip_suffix('{').unwrap_or(head);
            let end = text[c.to..].len() - text[c.to..].trim_start().strip_prefix(')')?.len() + c.to;
            (!head.ends_with(|c: char| c.is_alphanumeric() || c == '_')).then_some((head.len(), end, components(&c.inner)?))
        }) {
            if let Some(e) = invariant(page, p, vars, body)? {
                return Err(format!("{} は代表の取り方で値が変わるので、商の上の写像になりません（{e}）", crate::expand::screen_name(name)));
            }
            let value = crate::algebra::put(body, &vars.iter().collect::<Vec<_>>(), &parts.map(|t| format!("({t})"))).ok_or("値の式に、組の成分を入れられません")?;
            text.replace_range(from..to, &format!("({value})"));
            notes = vec![format!("{} の値は代表の取り方によらないので、書いた代表で計算しました", crate::expand::screen_name(name))];
            page.uses(name);
        }
    }
    page.uses(&p.sign);
    Ok((text != line).then_some(Answer::Text(text, notes)))
}

/// 演算の呼び名
fn operation(left: &str) -> &'static str {
    let bare: String = left.chars().filter(|c| !c.is_whitespace() && *c != '(' && *c != ')').collect();
    match bare.as_str() {
        "\u{2}0\u{3}+\u{2}1\u{3}" => "足し算",
        "\u{2}0\u{3}-\u{2}1\u{3}" => "引き算",
        "\u{2}0\u{3}*\u{2}1\u{3}" | "\u{2}0\u{3}\u{2}1\u{3}" | "\u{2}0\u{3}·\u{2}1\u{3}" => "掛け算",
        "\u{2}0\u{3}/\u{2}1\u{3}" => "割り算",
        "-\u{2}0\u{3}" => "符号を変えること",
        "\u{2}0\u{3}^-1" => "逆数を取ること",
        _ => "この計算",
    }
}

/// `X=(ℕ×ℕ)/∼` の名前
pub(super) fn defines(line: &str) -> Option<String> {
    let (h, r) = line.split_once('=')?;
    (r.contains('×') && r.contains('/') && !h.contains(['ℤ', 'ℚ', 'ℕ', 'ℝ', 'ℂ', '@', '['])).then(|| crate::views::set_of_sets::name_of(h)).flatten()
}

/// 組の集合の商 `(ℕ×ℕ)/∼`・`ℤ=(ℕ×ℕ)/∼`・`X=(ℤ×ℕ)/∼`
fn space(line: &str, page: &Page) -> Result<Option<Answer>, String> {
    let compact: String = line.split_whitespace().collect();
    let (head, body, sign) = match split(&compact, |c| "=≅".contains(c)).as_slice() {
        [b] => (None, b.to_string(), '='),
        [h, b] => (Some(h.to_string()), b.to_string(), if compact.contains('≅') { '≅' } else { '=' }),
        _ => return Ok(None),
    };
    let Some((left, by)) = super::space::peel(&body).rsplit_once('/').map(|(l, r)| (super::space::peel(l).to_string(), super::space::peel(r).to_string())) else { return Ok(None) };
    let sides = split(&left, |c| c == '×');
    let [a, b] = sides.as_slice() else { return Ok(None) };
    let (a, b) = (super::space::peel(a).to_string(), super::space::peel(b).to_string());
    let part = |t: &str| matches!(t, "ℕ" | "ℤ" | "ℤ∖⦃0⦄" | "ℕ∪⦃0⦄");
    if !part(&a) || !part(&b) {
        return Ok(None);
    }
    let Some(p) = relation(page).filter(|p| p.sign == by) else { return Ok(None) };
    page.uses(&p.sign);
    let shown = format!("({a}×{b})/{}", sign_text(&p.sign)).replace("ℤ∖⦃0⦄", "(ℤ∖{0})").replace("ℕ∪⦃0⦄", "(ℕ∪{0})");
    let (target, what) = match &p.kernel {
        Kernel::Ratio => {
            if b == "ℤ" || b == "ℕ∪⦃0⦄" {
                return Err(format!("{shown} は、2 つ目の成分に 0 があるので商になりません（(0, 0) がどの組とも関係を持ち、推移律が壊れます）。ℤ×(ℤ∖{{0}}) か ℤ×ℕ で割ってください"));
            }
            match (a.as_str(), b.as_str()) {
                ("ℤ", _) => ("ℚ", "有理数全体"),
                ("ℤ∖⦃0⦄", _) => ("ℚ∖{0}", "0 でない有理数全体"),
                ("ℕ", "ℕ") => ("正の有理数", "正の有理数全体"),
                ("ℕ", _) => ("ℚ∖{0}", "0 でない有理数全体"),
                (_, "ℕ") => ("0 以上の有理数", "0 以上の有理数全体"),
                _ => ("ℚ", "有理数全体"),
            }
        }
        // 差は、どの整数にもなる（ℤ∖{0} どうしでも、1 − 1 = 0）
        Kernel::Value(_) if p.difference() => ("ℤ", "整数の全部"),
        Kernel::Value(_) => return Ok(None),
    };
    let name = head.as_deref().map(|h| h.replace("⦃", "{").replace('⦄', "}"));
    let sets = ["ℤ", "ℚ", "ℕ", "ℝ", "ℂ"];
    let claim = name.as_deref().filter(|h| sets.contains(h) || sign == '≅');
    let core = format!("類 [({}, {})] は、{} と 1 つずつ対応し、{what}になります", p.vars[0], p.vars[1], p.name());
    let kind = match claim {
        Some(h) if h == target => format!("成り立つ（真）: {shown} の{core}"),
        Some(h) => format!("成り立たない（偽）: {shown} の{core}（{h} ではありません）"),
        None => format!("{shown}（{core}）"),
    };
    let (ratio, zero_a, zero_b) = (matches!(p.kernel, Kernel::Ratio), a != "ℤ" && a != "ℕ∪⦃0⦄", b != "ℤ" && b != "ℕ∪⦃0⦄");
    let (low_a, low_b) = (i64::from(a.starts_with('ℤ')) * -6, i64::from(b.starts_with('ℤ')) * -6);
    Ok(Some(Answer::Own(Rc::new(move |row| {
        let mut s = Scene::new(kind.clone());
        if row.draw {
            // 同じ類の組を、同じ色に
            let mut groups: std::collections::BTreeMap<(i64, i64), Vec<crate::scene::P3>> = std::collections::BTreeMap::new();
            for x in low_a..=6 {
                for y in low_b..=6 {
                    if zero_a && x == 0 || zero_b && y == 0 {
                        continue;
                    }
                    let key = if ratio {
                        let g = { let (mut a, mut b) = (x.abs(), y.abs()); while b > 0 { (a, b) = (b, a % b); } a.max(1) } * y.signum();
                        (x / g, y / g)
                    } else {
                        (x - y, 0)
                    };
                    groups.entry(key).or_default().push(row.place(&[x as f64, y as f64]));
                }
            }
            for ((x, y), points) in &groups {
                let tone = if ratio { (3 * x + 5 * y).rem_euclid(8) } else { x.rem_euclid(8) } as u8;
                if points.len() > 1 {
                    s.line(crate::scene::Layer::new(crate::scene::Role::Aux, points).tone(tone));
                }
                s.point(crate::scene::Layer::new(crate::scene::Role::Main, points).tone(tone));
            }
            s.note("図は、組 (横, 縦) の点。同じ類の点を、同じ色の線で結んでいます");
        }
        Ok(s)
    }))))
}

/// `[(1,3)]∈(ℕ×ℕ)/∼`
fn member(line: &str, page: &Page) -> Option<Result<Answer, String>> {
    let cuts = outside(line, |c| "∈∉".contains(c));
    let [(k, sign)] = cuts.as_slice() else { return None };
    let (left, right) = (line[..*k].trim(), line[k + sign.len_utf8()..].split_whitespace().collect::<String>());
    let all = classes(left);
    let [c] = all.as_slice() else { return None };
    let parts = components(&c.inner).filter(|_| c.from == 0 && c.to == left.len())?;
    let (set, by) = super::space::peel(&right).rsplit_once('/').map(|(l, r)| (super::space::peel(l).to_string(), super::space::peel(r).to_string()))?;
    let sides = split(&set, |c| c == '×');
    let [a, b] = sides.as_slice() else { return None };
    let sets = [super::space::peel(a).to_string(), super::space::peel(b).to_string()];
    let p = relation(page).filter(|p| p.sign == by)?;
    page.uses(&p.sign);
    parts.iter().for_each(|t| page.reads(t));
    let mut inside = true;
    for (t, s) in parts.iter().zip(&sets) {
        let v = quietly(page, t, |row| terms(row, t, &[], false, false)).ok()?;
        let q = v.first().filter(|_| v.len() == 1)?.as_rat()?.clone();
        inside &= as_int(&q).is_some_and(|n| match s.as_str() {
            "ℕ" => n > crate::exact::num::Int::ZERO,
            "ℕ∪⦃0⦄" => n >= crate::exact::num::Int::ZERO,
            "ℤ∖⦃0⦄" => n != crate::exact::num::Int::ZERO,
            _ => true,
        });
        if !matches!(s.as_str(), "ℕ" | "ℤ" | "ℕ∪⦃0⦄" | "ℤ∖⦃0⦄") {
            return None;
        }
    }
    let kind = format!("{}: ({}, {}) は {} {}", if inside != (*sign == '∉') { "成り立つ（真）" } else { "成り立たない（偽）" }, parts[0], parts[1], set.replace('⦃', "{").replace('⦄', "}"), if inside { "の元なので、類の 1 つです" } else { "の元でないので、類がありません" });
    Some(Ok(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))))
}

pub(super) fn read(line: &str, page: &Page) -> Result<Option<Answer>, String> {
    if line.contains(['∈', '∉']) && line.contains('×') && line.contains('/') {
        if let Some(a) = member(line, page) {
            return a.map(Some);
        }
    }
    if line.contains('×') && line.contains('/') && !line.contains(['⇔', '∈', '∣']) {
        return space(line, page);
    }
    if line.contains(['⇔', '→', '⦃', '∩', '∪', '⊂', '⊆']) || !line.contains(['[', '@']) {
        return Ok(None);
    }
    let all = classes(line);
    if all.is_empty() || !all.iter().all(|c| components(&c.inner).is_some()) {
        return Ok(None);
    }
    let Some(p) = relation(page) else { return Ok(None) };
    if let Some(a) = function(line, &p, page)? {
        return Ok(Some(a));
    }
    if !all.iter().all(|c| c.space.as_ref().is_none_or(|s| *s == p.sign)) {
        return Ok(None);
    }
    page.uses(&p.sign);
    let sign = sign_text(&p.sign);
    if let Some(w) = law(line, &p, page) {
        let what = operation(&w.left);
        let kind = match examine(page, &p, &w)? {
            Verdict::Standard => format!("成り立つ（真）: {what}の結果の類は、代表の取り方で変わりません。類を {} と見たときの{what}と同じです", p.name()),
            Verdict::Other => format!("結果の類は、代表の取り方で変わりません（演算の決まり）。ただし、類を {} と見たときの{what}とは違う値です", p.name()),
            Verdict::Broken(e) => format!("成り立たない（偽）: 結果の類が代表の取り方で変わるので、類の演算になりません。{e}"),
            Verdict::Open => return Err(format!("結果の類が代表の取り方によらないかを、関係 {sign} の式から決められません")),
        };
        return Ok(Some(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))));
    }
    page.reads(line);
    let rest = replaced(line, &all, |_| " ".into());
    // 類 1 つだけの行: 図は今までの道。どの数に当たるかを添える
    let value = |c: &Class| components(&c.inner).and_then(|parts| p.text(&parts));
    if rest.trim().is_empty() {
        let number = value(&all[0]).and_then(|t| quietly(page, &t, |row| terms(row, &t, &[], false, false)).ok()).filter(|v| v.len() == 1 && v[0].is_number());
        let Some(v) = number else { return Ok(None) };
        let what = p.name();
        return Ok(Some(Answer::Text(line.into(), vec![format!("この類は、{what} と見ると {}", term_text(&v[0], false))])));
    }
    // 類どうしの等しさは、今までの道
    let joined = |c: &Class| all.iter().any(|b| b.to <= c.from && line[b.to..c.from].trim().is_empty());
    let bare = rest.chars().all(|c| "=≠ ".contains(c)) && !all.iter().any(joined);
    let plain = |t: &str| {
        // 量化の頭のほかは、数と計算の記号だけ
        let mut t = t.to_string();
        for q in ["@forall(", "@exists("] {
            while let Some(k) = t.find(q) {
                let Some(e) = crate::views::set_of_sets::matching(&t[k + q.len() - 1..]) else { return false };
                t.replace_range(k..k + q.len() + e, " ");
            }
        }
        t.chars().all(|c| "+-*/()^·=≠<>≤≥∧∨⇒¬. ".contains(c) || c.is_ascii_alphanumeric())
    };
    // 類の外の文字は、スライダーか、類の中にも出る文字だけ（関数の値 f([…]) は、ほかの道）
    let foreign = crate::parser::tokenize(&rest).map_or(true, |t| t.iter().any(|t| match &t.tok {
        crate::parser::Tok::Func(_) | crate::parser::Tok::Recip(..) => true,
        crate::parser::Tok::Var(v) => !page.params.contains_key(v) && !all.iter().any(|c| crate::generic::uses(&c.inner, v)),
        _ => false,
    }));
    if bare || foreign || !plain(&rest) {
        return Ok(None);
    }
    // 差・比のほかの値は、演算の決まりが 1 通りでない
    let standard = p.difference() || matches!(p.kernel, Kernel::Ratio);
    let computed = rest.contains(['+', '*', '/', '^', '·']) || rest.contains('-') || all.windows(2).any(|w| line[w[0].to..w[1].from].trim().is_empty());
    if !standard && computed {
        return Err(format!("関係 {sign} の類どうしの計算の決まりが 1 つに決まりません。数の作り方の関係（a + d = b + c・ps = qr）の類なら計算できます"));
    }
    // 一覧に演算の決まりがあれば、数の計算と同じかを見てから
    for l in page.lines.iter().filter(|l| l.as_str() != line) {
        let Some(w) = law(l, &p, page) else { continue };
        let own = operation(&w.left);
        let used = match own {
            "足し算" => rest.contains('+'),
            "掛け算" => rest.contains(['*', '·']) || all.windows(2).any(|w| line[w[0].to..w[1].from].trim().is_empty()),
            "引き算" | "符号を変えること" => rest.contains('-'),
            "割り算" => rest.contains('/'),
            _ => false,
        };
        if used {
            match examine(page, &p, &w)? {
                Verdict::Standard => {}
                Verdict::Broken(e) => return Err(format!("一覧の{own}の決まりは、代表の取り方で結果が変わるので、計算できません。{e}")),
                _ => return Err(format!("一覧の{own}の決まりは、類を {} と見たときの{own}と違うので、この行はまだ計算できません", p.name())),
            }
        }
    }
    if matches!(p.kernel, Kernel::Ratio) {
        for c in &all {
            let Some([_, q]) = components(&c.inner) else { continue };
            if quietly(page, &q, |row| terms(row, &q, &[], false, false)).is_ok_and(|v| v.len() == 1 && v[0].is_zero()) {
                return Err(format!("{} は 2 つ目の成分が 0 なので、有理数の類になりません", pretty(&c.inner)));
            }
        }
    }
    // 決めていない文字の入った等式は、どの値でも成り立つか（恒等式か）
    let mut free: Vec<String> = Vec::new();
    if let (Ok(toks), false) = (crate::parser::tokenize(line), line.contains("@forall(") || line.contains("@exists(")) {
        for t in toks {
            if let crate::parser::Tok::Var(v) = t.tok {
                if !page.params.contains_key(&v) && !free.contains(&v) && v.chars().count() == 1 {
                    free.push(v);
                }
            }
        }
    }
    let texts: Option<Vec<String>> = all.iter().map(value).collect();
    let Some(texts) = texts else { return Ok(None) };
    let next = std::cell::RefCell::new(texts.into_iter());
    let new = replaced(line, &all, |c| {
        // 並べて書いた類の積
        format!("{}{}", if joined(c) { "*" } else { "" }, next.borrow_mut().next().unwrap_or_default())
    });
    if !free.is_empty() {
        let sides = split(&new, |c| c == '=');
        let [a, b] = sides.as_slice() else { return Ok(None) };
        let read = |t: &str| quietly(page, t, |row| terms(row, t, &free, true, false)).ok().filter(|v| v.len() == 1).map(|v| v[0].clone());
        let (Some(a), Some(b)) = (read(a), read(b)) else { return Ok(None) };
        let Some(same) = identical(&a, &b, &free) else { return Ok(None) };
        let kind = if same { format!("成り立つ（真）: どの {} でも、類を {} と見た値が等しくなります", free.join(", "), p.name()) } else { format!("成り立たない（偽）: 類を {} と見た値は、{} によっては違います", p.name(), free.join(", ")) };
        return Ok(Some(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))));
    }
    // 比 a/b と見た文に、b = 0 の組が入りうるときは、値の無い点を「反例」と言わない（類そのものはある）
    let hollow = crate::parser::parse_formula(&new, &crate::expand::names()).is_ok_and(|f| crate::expand::isolated(|| crate::judge::holes::decide(&f, page.params)).is_some());
    if hollow {
        let kind = format!("真か偽か、この方法では決められません（類を {} と見ると、値の無い組があります）", p.name());
        return Ok(Some(Answer::Own(Rc::new(move |_| Ok(Scene::new(kind.clone()))))));
    }
    Ok(Some(Answer::Text(new, vec![format!("[ ] は、関係 {sign} の類。類を {} と見て計算しました", p.name())])))
}
