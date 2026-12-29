//! 多項式の環 $\mathbb F_p[x]$ の中の計算: 和・積・べき・割り切れる割り算・$\gcd$・形式微分 $f'$・$\frac{d}{dx}f$・代入 $f(2)$ と、等式。
//!
//! 環は、行の終わりに `… in 𝔽₅[x]`・`…∈𝔽₅[x]`・`…（𝔽₅[x]）` で書くか、そう書いて決めた名前（`f=x^5+2x^2 in 𝔽₅[x]`・`f(x)=…∈𝔽₅[x]`）から決まる。
//! 係数は $p$ で割った余りなので、$(x^5+2x^2)'=5x^4+4x=4x$（$\mathbb F_5$）。関数でなく式として比べるので、$x^5=x$ は偽
//! （$\mathbb F_5$ のどの元でも値は同じだが、違う多項式）

use super::eval::{placed, Cx, Res, Stop, Val};
use super::ring::{self, factor, factors_text, padd, pdivrem, pgcd, pmul, pneg, poly_text, Poly};
use super::syntax::{parse, Node};
use super::{Answer, Sheet, Shown};
use crate::views::set_of_sets::{matching, outside};

/// 多項式の次数の目安（超えれば断る）
const DEGREE: usize = 20_000;

/// 名前を付けた多項式の行
struct Named {
    name: String,
    /// 右辺（環を除く）
    body: String,
    p: u64,
    letter: String,
}

struct Field<'a> {
    p: u64,
    letter: &'a str,
    named: &'a [Named],
    sheet: &'a Sheet<'a>,
    /// 微分を使ったか
    slopes: std::cell::Cell<bool>,
    /// 定数でない多項式の微分が 0 になったか
    lost: std::cell::Cell<bool>,
}

/// 行の終わりに書いた環 $\mathbb F_p[x]$ と、その前の文
fn ringed<'t>(text: &'t str, sheet: &Sheet) -> Option<(&'t str, u64, String)> {
    let read = |t: &str| {
        let t = t.trim();
        let field = t.contains("{vec_F}_") || crate::views::set_of_sets::name_of(t).is_some_and(|n| sheet.page.text(&n).is_some());
        if !field || t.contains('/') {
            return None;
        }
        match Cx::new(&sheet.page, None, false).eval(&parse(t)?, &mut Vec::new()) {
            Ok(Val::Polys(p, x)) => Some((p, x)),
            _ => None,
        }
    };
    if let (body, Some(place)) = placed(text) {
        return read(place).map(|(p, x)| (body, p, x));
    }
    if let Some((k, _)) = outside(text, |c| c == '∈').last() {
        if let Some((p, x)) = read(&text[k + '∈'.len_utf8()..]) {
            return Some((text[..*k].trim(), p, x));
        }
    }
    let k = text.rfind(" (").map(|k| k + 1).filter(|k| matching(&text[*k..]) == Some(text.trim_end().len() - k - 1))?;
    let (p, x) = read(&text[k + 1..text.trim_end().len() - 1])?;
    Some((text[..k].trim(), p, x))
}

/// 行の頭の名前 `f`・`f(x)` と、右辺
pub(super) fn headed(line: &str) -> Option<(String, Option<String>, &str)> {
    let (a, b) = line.split_once('=')?;
    let a = a.trim();
    let (name, arg) = a.split_once('(').map_or((a, None), |(n, r)| (n.trim(), r.strip_suffix(')').map(|r| r.trim().to_string())));
    let one = |t: &str| t.chars().next().is_some_and(char::is_alphabetic) && t.chars().skip(1).all(|c| c.is_ascii_digit() || c == '_');
    let fine = one(name) && if a.contains('(') { arg.as_deref().is_some_and(one) } else { crate::equation::coord_index(name).is_none() };
    fine.then(|| (crate::views::unwritten(name), arg, b.trim()))
}

/// 括弧の外の 1 つだけの $a\mid b$・$a\nmid b$（ほかの関係・条件が無いとき）の、左・否定か・右
pub(super) fn divides_at(text: &str) -> Option<(&str, bool, &str)> {
    if text.contains(['⦃', '⇒', '⇔', '∧', '∨', '¬']) || text.contains("@forall") || text.contains("@exists") {
        return None;
    }
    let [(k, c @ ('∣' | '∤'))] = outside(text, |c| "∣∤=≠<>≤≥∈∉,".contains(c))[..] else { return None };
    Some((text[..k].trim(), c == '∤', text[k + c.len_utf8()..].trim()))
}

fn table(sheet: &Sheet) -> Vec<Named> {
    let mut out: Vec<Named> = Vec::new();
    for l in &sheet.lines {
        let Some((name, arg, right)) = headed(l) else { continue };
        if sheet.page.params.contains_key(&name) || out.iter().any(|n| n.name == name) {
            continue;
        }
        if let Some((body, p, letter)) = ringed(right, sheet).filter(|r| arg.as_ref().is_none_or(|a| *a == r.2)) {
            out.push(Named { name, body: body.into(), p, letter });
        }
    }
    out
}

fn say<T>(t: impl Into<String>) -> Res<T> {
    Err(Stop::Say(t.into()))
}

/// 形式微分: $(x^k)'=kx^{k-1}$
fn slope(a: &[u64], p: u64) -> Poly {
    let mut out: Poly = a.iter().enumerate().skip(1).map(|(k, c)| (u128::from(*c) * (k as u128 % u128::from(p)) % u128::from(p)) as u64).collect();
    while out.last() == Some(&0) {
        out.pop();
    }
    out
}

impl Field<'_> {
    fn name(&self) -> String {
        format!("{}[{}]", ring::field_name(self.p), self.letter)
    }

    fn of_name(&self, n: &str) -> Option<&Named> {
        self.named.iter().find(|x| x.name == n)
    }

    fn whole(&self, n: &Node) -> Res<i128> {
        match n {
            Node::Num(v) => Ok(*v),
            Node::Neg(a) => Ok(-self.whole(a)?),
            Node::Paren(v) if v.len() == 1 => self.whole(&v[0]),
            Node::Name(m) => match self.sheet.page.params.get(m).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 1e15) {
                Some(v) => {
                    self.sheet.page.note(m);
                    Ok(v.re as i128)
                }
                None => Err(Stop::Not),
            },
            Node::Op { op: op @ ('+' | '-' | '*'), a, b, .. } => {
                let (a, b) = (self.whole(a)?, self.whole(b)?);
                match op {
                    '+' => a.checked_add(b),
                    '-' => a.checked_sub(b),
                    _ => a.checked_mul(b),
                }
                .ok_or(Stop::Not)
            }
            Node::Pow(a, k) => {
                let k = u32::try_from(self.whole(k)?).map_err(|_| Stop::Not)?;
                self.whole(a)?.checked_pow(k).ok_or(Stop::Not)
            }
            _ => Err(Stop::Not),
        }
    }

    /// 名前か、その導関数か（後ろの括弧は、掛け算でなく代入）
    fn callable(&self, n: &Node) -> bool {
        match n {
            Node::Name(m) => self.of_name(m).is_some(),
            Node::Call("diff", a) => self.callable(a),
            _ => false,
        }
    }

    /// 並べた積の最後が、名前か、その導関数か
    fn ends_in_name(&self, n: &Node) -> bool {
        self.callable(n) || matches!(n, Node::Op { op: '*' | '/', b, .. } if self.ends_in_name(b))
    }

    fn slope(&self, a: &[u64]) -> Poly {
        let d = slope(a, self.p);
        self.lost.set(self.lost.get() || d.is_empty() && a.len() > 1);
        d
    }

    fn times(&self, a: &[u64], b: &[u64]) -> Res<Poly> {
        if a.len() + b.len() > DEGREE {
            return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
        }
        Ok(pmul(a, b, self.p))
    }

    fn poly(&self, n: &Node, depth: usize) -> Res<Poly> {
        let p = self.p;
        let sub = |n: &Node| self.poly(n, depth);
        Ok(match n {
            Node::Name(m) if m == self.letter => vec![0, 1],
            Node::Name(m) => match self.of_name(m) {
                Some(d) if depth > 0 => {
                    if d.p != p || d.letter != self.letter {
                        return say(format!("{m} は {}[{}] の多項式なので、{} の中では計算できません", ring::field_name(d.p), d.letter, self.name()));
                    }
                    self.sheet.page.note(m);
                    self.poly(&parse(&d.body).ok_or(Stop::Not)?, depth - 1)?
                }
                Some(_) => return Err(Stop::Not),
                None => self.constant(n)?,
            },
            Node::Num(_) => self.constant(n)?,
            Node::Paren(v) if v.len() == 1 => sub(&v[0])?,
            Node::Neg(a) => pneg(&sub(a)?, p),
            Node::Call("diff", a) => {
                self.slopes.set(true);
                self.slope(&sub(a)?)
            }
            Node::Op { op: '∂', a, b, .. } => {
                if **a != Node::Name(self.letter.into()) {
                    return Err(Stop::Not);
                }
                self.slopes.set(true);
                self.slope(&sub(b)?)
            }
            Node::Call("gcd", a) => {
                let Node::Paren(v) = &**a else { return Err(Stop::Not) };
                let mut g = Vec::new();
                for i in v {
                    g = pgcd(&g, &sub(i)?, p);
                }
                g
            }
            Node::Op { op: '*', a, b, juxt: true } if self.ends_in_name(a) && matches!(&**b, Node::Paren(v) if v.len() == 1) => match &**a {
                // 2f(x)・f(x)g(x) は、左から並べた積 ((2f)(x))。括弧は、すぐ前の名前への代入
                Node::Op { op, a: left, b: name, juxt } => sub(&Node::Op { op: *op, a: left.clone(), b: Box::new(Node::Op { op: '*', a: name.clone(), b: b.clone(), juxt: true }), juxt: *juxt })?,
                _ => {
                    let (f, at) = (sub(a)?, sub(b)?);
                    if f.len().saturating_mul(at.len()) > DEGREE {
                        return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
                    }
                    f.iter().rev().fold(Vec::new(), |s, c| padd(&pmul(&s, &at, p), &if *c == 0 { Vec::new() } else { vec![*c] }, p))
                }
            },
            Node::Op { op, a, b, .. } => {
                let (a, b) = (sub(a)?, sub(b)?);
                match op {
                    '+' => padd(&a, &b, p),
                    '-' => padd(&a, &pneg(&b, p), p),
                    '*' => self.times(&a, &b)?,
                    '%' if b.is_empty() => return say("0 では割れません"),
                    '%' => pdivrem(&a, &b, p).1,
                    '/' if b.is_empty() => return say("0 では割れません"),
                    '/' => {
                        let (q, r) = pdivrem(&a, &b, p);
                        if !r.is_empty() {
                            return say(format!("{} は {} で割り切れないので、商は {} に入りません（商 {}、余り {}）", poly_text(&a, self.letter), poly_text(&b, self.letter), self.name(), poly_text(&q, self.letter), poly_text(&r, self.letter)));
                        }
                        q
                    }
                    _ => return Err(Stop::Not),
                }
            }
            Node::Pow(a, k) => {
                let k = self.whole(k)?;
                let mut base = sub(a)?;
                if k < 0 {
                    // 逆元があるのは、0 でない定数だけ
                    let [c] = base.as_slice() else {
                        return say(format!("{} は {} の単元でない（逆元があるのは、0 でない定数だけ）ので、逆元はありません", poly_text(&base, self.letter), self.name()));
                    };
                    base = vec![ring::inverse_mod(*c, p).ok_or(Stop::Not)?];
                }
                let mut k = k.unsigned_abs();
                if base.len() > 1 && k.saturating_mul(base.len() as u128 - 1) > DEGREE as u128 {
                    return say(format!("計算が大きすぎます（多項式の次数は {DEGREE} まで）"));
                }
                let mut out = vec![1];
                while k > 0 {
                    if k & 1 == 1 {
                        out = pmul(&out, &base, p);
                    }
                    k >>= 1;
                    if k > 0 {
                        base = pmul(&base, &base, p);
                    }
                }
                out
            }
            _ => return Err(Stop::Not),
        })
    }

    fn constant(&self, n: &Node) -> Res<Poly> {
        let v = self.whole(n)?.rem_euclid(i128::from(self.p)) as u64;
        Ok(if v == 0 { Vec::new() } else { vec![v] })
    }
}

impl Sheet<'_> {
    /// $\mathbb F_p[x]$ の多項式を動かす ∃ の文（[`super::factor_claims`]）
    fn some_factor_modulo(&self, line: &str, named: &[Named]) -> Res<Option<Answer>> {
        let Some(c) = super::factor_claims::read(line).filter(|c| c.place.contains("{vec_F}_")) else { return Ok(None) };
        let Some((_, p, letter)) = ringed(&format!("0 in {}", c.place), self) else { return Ok(None) };
        if c.names.iter().any(|q| *q == letter || named.iter().any(|n| n.name == *q) || self.page.params.contains_key(q)) {
            return Ok(None);
        }
        let copy = |n: &Named| Named { name: n.name.clone(), body: n.body.clone(), p: n.p, letter: n.letter.clone() };
        let gap = |with: &[String]| -> Res<Poly> {
            let own = c.names.iter().zip(with).map(|(q, v)| Named { name: q.clone(), body: v.clone(), p, letter: letter.clone() });
            let all: Vec<Named> = named.iter().map(copy).chain(own).collect();
            let k = Field { p, letter: &letter, named: &all, sheet: self, slopes: Default::default(), lost: Default::default() };
            Ok(padd(&k.poly(&c.left, all.len() + 1)?, &pneg(&k.poly(&c.right, all.len() + 1)?, p), p))
        };
        let x = if letter.chars().count() == 1 { letter.clone() } else { format!("{{{letter}}}") };
        let count = c.names.len();
        let got = super::factor_claims::trials(count, &x).iter().map(|t| gap(t)).collect::<Res<Vec<_>>>()?;
        let less = |a: &[u64], b: &[u64]| padd(a, &pneg(b, p), p);
        let rest = got[0].clone();
        let slopes: Vec<Poly> = got[1..=count].iter().map(|g| less(g, &rest)).collect();
        let total = slopes.iter().fold(Vec::new(), |s: Poly, a| padd(&s, a, p));
        // x を入れた値で、q² と q（𝔽₂ では 0・1 で同じ値）を見分ける
        let two = if p == 2 { Vec::new() } else { vec![2] };
        for (g, by) in got[count + 1..].iter().zip([vec![1], two, vec![0, 1]]) {
            if less(g, &rest) != pmul(&total, &by, p) {
                return Ok(None);
            }
        }
        let common = slopes.iter().fold(Vec::new(), |g: Poly, a| pgcd(&g, a, p));
        let left = if common.is_empty() { rest.clone() } else { pdivrem(&rest, &common, p).1 };
        let show = |a: &[u64]| poly_text(a, &letter);
        let field = format!("{}[{letter}]", ring::field_name(p));
        let note = if common.is_empty() { format!("{field} の中で計算しました") } else if left.is_empty() { format!("{field} の中で、係数の最大公約数 {} で割り切れるので、あります", show(&common)) } else { format!("{field} の中で、係数の最大公約数 {} で割った余りが {} なので、ありません", show(&common), show(&left)) };
        let kind = if left.is_empty() != c.not { "成り立つ（真）" } else { "成り立たない（偽）" };
        Ok(Some(Answer::Shown(Shown { kind: kind.into(), notes: vec![note], defines: None, uses: Vec::new(), picture: None })))
    }

    /// $\mathbb F_p[x]$ の中の等式・値・名前を付ける行。そうでない行は None
    pub(super) fn polynomials(&self, line: &str) -> Res<Option<Answer>> {
        if !line.contains("{vec_F}_") && !self.lines.iter().any(|l| l.contains("{vec_F}_") && l.contains("@gauss(")) {
            return Ok(None);
        }
        let named = table(self);
        if let Some(a) = self.some_factor_modulo(line, &named)? {
            return Ok(Some(a));
        }
        let head = headed(line).filter(|h| named.iter().any(|n| n.name == h.0 && ringed(h.2, self).is_some_and(|r| r.0 == n.body)));
        let text = head.as_ref().map_or(line, |h| h.2);
        let (body, p, letter) = match ringed(text, self) {
            Some(r) => r,
            // 環を書いていない行 f'・f' = 4x は、使う名前の環
            None => {
                let mut names = Vec::new();
                match parse(line) {
                    Some(n) => n.names(&mut names),
                    None => return Ok(None),
                }
                let Some(n) = named.iter().find(|n| names.contains(&n.name)) else { return Ok(None) };
                (line, n.p, n.letter.clone())
            }
        };
        // 割り切る g∣f
        if let Some((a, not, b)) = divides_at(body) {
            let field = Field { p, letter: &letter, named: &named, sheet: self, slopes: Default::default(), lost: Default::default() };
            let (Some(a), Some(b)) = (parse(a), parse(b)) else { return Ok(None) };
            let (a, b) = (field.poly(&a, named.len() + 1)?, field.poly(&b, named.len() + 1)?);
            let (q, r) = if a.is_empty() { (Vec::new(), b.clone()) } else { pdivrem(&b, &a, p) };
            let show = |a: &[u64]| poly_text(a, &letter);
            let note = if r.is_empty() { format!("{} の中で、{} = ({})({})", field.name(), show(&b), show(&a), show(&q)) } else { format!("{} の中で割った余りは {}", field.name(), show(&r)) };
            let kind = if r.is_empty() != not { "成り立つ（真）" } else { "成り立たない（偽）" };
            return Ok(Some(Answer::Shown(Shown { kind: kind.into(), notes: vec![note], defines: None, uses: Vec::new(), picture: None })));
        }
        let Some(node) = parse(body) else { return Ok(None) };
        let field = Field { p, letter: &letter, named: &named, sheet: self, slopes: Default::default(), lost: Default::default() };
        let depth = named.len() + 1;
        let show = |a: &[u64]| poly_text(a, &letter);
        let mut notes = Vec::new();
        let answer = |kind: String, notes: Vec<String>, defines: Option<String>| Ok(Some(Answer::Shown(Shown { kind, notes, defines, uses: Vec::new(), picture: None })));
        if let Node::Rel(sides, signs) = &node {
            if signs.iter().any(|c| !matches!(c, '=' | '≠')) {
                return Ok(None);
            }
            let sides = sides.iter().map(|n| field.poly(n, depth)).collect::<Res<Vec<_>>>()?;
            let holds = signs.iter().enumerate().all(|(k, c)| (sides[k] == sides[k + 1]) == (*c == '='));
            notes.push(format!("{} の中で展開すると、{}", field.name(), sides.iter().map(|s| show(s)).collect::<Vec<_>>().join(" と ")));
            // 係数の余りが同じでなければ、値がどこでも同じでも、違う多項式
            let alike = |a: &[u64], b: &[u64]| pdivrem(&padd(a, &pneg(b, p), p), &frobenius(p), p).1.is_empty();
            if !holds && signs == &['='] && p <= 64 && alike(&sides[0], &sides[1]) {
                notes.push(format!("{} のどの元を入れても値は同じですが、多項式としては違います", ring::field_name(p)));
            }
            slopes(&field, &mut notes);
            return answer(if holds { "成り立つ（真）" } else { "成り立たない（偽）" }.into(), notes, None);
        }
        let a = field.poly(&node, depth)?;
        notes.push(format!("{} の元", field.name()));
        if a.len() > 2 && (a.len() as u64) < 64 {
            if let Some(v) = factor(&a, p, 200_000) {
                let lead = a[a.len() - 1];
                let whole = v.len() == 1 && v[0].1 == 1;
                notes.push(if whole { format!("{} の上で既約", ring::field_name(p)) } else { format!("因数分解: {}{}", if lead == 1 { String::new() } else { lead.to_string() }, factors_text(&v, &letter)) });
            }
        }
        slopes(&field, &mut notes);
        let kind = match &head {
            Some((n, arg, _)) => format!("{}{} = {}", crate::expand::screen_name(n), arg.as_ref().map_or(String::new(), |a| format!("({a})")), show(&a)),
            None => format!("値 {}", show(&a)),
        };
        answer(kind, notes, head.map(|h| h.0))
    }
}

/// $x^p-x$（どの元でも 0 になる多項式の、いちばん次数の低いもの）
fn frobenius(p: u64) -> Poly {
    let mut f = vec![0; p as usize + 1];
    f[p as usize] = 1;
    f[1] = p - 1;
    f
}

fn slopes(f: &Field, notes: &mut Vec<String>) {
    if f.slopes.get() {
        // f′ = 0 は、f が定数という意味ではない
        let lost = if f.lost.get() { format!("。{0}{1} の微分が 0 になるので、f′ = 0 でも f が定数とは限りません（ここでも定数ではありません）", f.letter, super::ring::raised(f.p as usize)) } else { String::new() };
        notes.push(format!("微分は、項ごとに ({0}ᵏ)′ = k·{0}ᵏ⁻¹（k も {1} で割った余り）{lost}", f.letter, f.p));
    }
}
