//! 有理数を係数にした剰余環 $\mathbb Q[t]/(f)$ と、2 次の体 $\mathbb Q(\sqrt d)$ の元の計算（どちらも同じ部品。$\sqrt d$ は $t^2-d$ の $t$ の類）。
//! 係数は分数のまま。$\mathbb R[t]/(f)$・$\mathbb C[t]/(f)$ も、書いた数が有理数なら同じ計算。

use super::eval::{placed, Stop};
use super::syntax::{parse, Node};
use crate::eval::Params;

type Res<T> = Result<T, Stop>;

/// 分数（分母は正。既約）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Q(pub i128, pub i128);

pub(crate) fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

fn over<T>(v: Option<T>) -> Res<T> {
    v.ok_or_else(|| Stop::Say("計算が大きすぎます（分子か分母の桁が多すぎます）".into()))
}

impl Q {
    pub const ZERO: Q = Q(0, 1);
    pub const ONE: Q = Q(1, 1);

    pub fn new(n: i128, d: i128) -> Q {
        let g = gcd(n, d).max(1) * d.signum();
        Q(n / g, d / g)
    }
    pub fn add(self, o: Q) -> Option<Q> {
        Some(Q::new(self.0.checked_mul(o.1)?.checked_add(o.0.checked_mul(self.1)?)?, self.1.checked_mul(o.1)?))
    }
    pub fn neg(self) -> Q {
        Q(-self.0, self.1)
    }
    pub fn mul(self, o: Q) -> Option<Q> {
        let (g, h) = (gcd(self.0, o.1).max(1), gcd(o.0, self.1).max(1));
        Some(Q::new((self.0 / g).checked_mul(o.0 / h)?, (self.1 / h).checked_mul(o.1 / g)?))
    }
    pub fn inv(self) -> Option<Q> {
        (self.0 != 0).then(|| Q::new(self.1, self.0))
    }
    pub fn f(self) -> f64 {
        self.0 as f64 / self.1 as f64
    }
    /// 有理数の平方根
    pub fn root(self) -> Option<Q> {
        let r = |v: i128| { let s = (v as f64).sqrt().round() as i128; (v >= 0 && s * s == v).then_some(s) };
        Some(Q(r(self.0)?, r(self.1)?))
    }
    pub fn text(self) -> String {
        let n = self.0.to_string().replace('-', "−");
        if self.1 == 1 { n } else { format!("{n}/{}", self.1) }
    }
    /// 計算エンジンの文
    pub fn written(self) -> String {
        if self.1 == 1 { self.0.to_string() } else { format!("(({})/({}))", self.0, self.1) }
    }
    /// 小数の値（スライダー）の分数
    pub fn of(v: f64) -> Option<Q> {
        (0..=6).map(|k| 10i128.pow(k)).find_map(|d| { let n = v * d as f64; ((n - n.round()).abs() < 1e-9 && n.abs() < 1e15).then(|| Q::new(n.round() as i128, d)) })
    }
}

pub(super) type Poly = Vec<Q>;

fn trim(mut a: Poly) -> Poly {
    while a.last().is_some_and(|c| c.0 == 0) {
        a.pop();
    }
    a
}

pub(super) fn add(a: &[Q], b: &[Q]) -> Option<Poly> {
    let at = |v: &[Q], k: usize| v.get(k).copied().unwrap_or(Q::ZERO);
    (0..a.len().max(b.len())).map(|k| at(a, k).add(at(b, k))).collect::<Option<Poly>>().map(trim)
}

fn neg(a: &[Q]) -> Poly {
    a.iter().map(|c| c.neg()).collect()
}

pub(super) fn mul(a: &[Q], b: &[Q]) -> Option<Poly> {
    if a.is_empty() || b.is_empty() {
        return Some(Vec::new());
    }
    let mut out = vec![Q::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(x.mul(*y)?)?;
        }
    }
    Some(trim(out))
}

pub(super) fn divrem(a: &[Q], b: &[Q]) -> Option<(Poly, Poly)> {
    let lead = b.last()?.inv()?;
    let mut r = trim(a.to_vec());
    let mut q = vec![Q::ZERO; (r.len() + 1).saturating_sub(b.len())];
    while r.len() >= b.len() {
        let k = r.len() - b.len();
        let c = r[r.len() - 1].mul(lead)?;
        q[k] = c;
        for (i, x) in b.iter().enumerate() {
            r[k + i] = r[k + i].add(c.mul(*x)?.neg())?;
        }
        r.pop();
        r = trim(r);
    }
    Some((trim(q), r))
}

/// $2t^2-\frac13$ の文
pub(super) fn poly_text(a: &[Q], letter: &str) -> String {
    let mut out = String::new();
    for (k, c) in a.iter().enumerate().rev().filter(|(_, c)| c.0 != 0) {
        let size = Q(c.0.abs(), c.1);
        let x = match k {
            0 => String::new(),
            1 => letter.to_string(),
            _ => format!("{letter}{}", super::ring::raised(k)),
        };
        let body = match (size == Q::ONE, k) {
            (true, 1..) => x,
            (_, 0) => size.text(),
            _ if size.1 != 1 => format!("({}){x}", size.text()),
            _ => format!("{}{x}", size.text()),
        };
        out.push_str(match (out.is_empty(), c.0 < 0) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        });
        out.push_str(&body);
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 割る多項式と、$t$ の類の書き方
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Field {
    pub(super) f: Poly,
    /// $\sqrt d$ の $d$（2 次の体）か、不定元の文字
    pub(super) root: Result<i128, String>,
    pub base: char,
}

impl Field {
    pub fn name(&self) -> String {
        match &self.root {
            Ok(d) => format!("{}(√{})", self.base, signed(*d)),
            Err(x) => {
                let x = crate::expand::screen_name(x);
                format!("{}[{x}]/({})", self.base, poly_text(&self.f, &x))
            }
        }
    }

    pub fn shown(&self, a: &[Q]) -> String {
        let Ok(d) = &self.root else { return format!("[{}]", poly_text(a, &self.root.as_ref().err().map_or("t".into(), |x| crate::expand::screen_name(x)))) };
        // a + b√d の順
        let (p, q) = (a.first().copied().unwrap_or(Q::ZERO), a.get(1).copied().unwrap_or(Q::ZERO));
        let part = poly_text(&[Q::ZERO, Q(q.0.abs(), q.1)], &format!("√{}", signed(*d)));
        match (p.0, q.0) {
            (_, 0) => p.text(),
            (0, _) => format!("{}{part}", if q.0 < 0 { "−" } else { "" }),
            _ => format!("{} {} {part}", p.text(), if q.0 < 0 { "−" } else { "+" }),
        }
    }

    fn reduce(&self, a: &[Q]) -> Res<Poly> {
        Ok(over(divrem(a, &self.f))?.1)
    }

    pub(super) fn times(&self, a: &[Q], b: &[Q]) -> Res<Poly> {
        self.reduce(&over(mul(a, b))?)
    }

    pub(super) fn inverse(&self, a: &[Q]) -> Res<Poly> {
        if a.is_empty() {
            return Err(Stop::Say("0 には逆元がありません（0 では割れません）".into()));
        }
        let (mut r0, mut r1) = (a.to_vec(), self.f.clone());
        let (mut s0, mut s1): (Poly, Poly) = (vec![Q::ONE], Vec::new());
        while !r1.is_empty() {
            let (q, r) = over(divrem(&r0, &r1))?;
            let s = over(mul(&q, &s1).and_then(|t| add(&s0, &neg(&t))))?;
            (r0, r1, s0, s1) = (r1, r, s1, s);
        }
        match r0.as_slice() {
            [c] => self.times(&s0, &[over(c.inv())?]),
            g => {
                let lead = over(g[g.len() - 1].inv())?;
                let g = over(mul(g, &[lead]))?;
                let x = self.root.as_ref().err().map_or("t".into(), |x| crate::expand::screen_name(x));
                Err(Stop::Say(format!("{} は {} の単元ではありません（割る多項式と共通の因数 {} を持つので、掛けて 1 になる元が無い）", self.shown(a), self.name(), poly_text(&g, &x))))
            }
        }
    }

    /// $a$ を掛ける写像の、トレースと行列式（ノルム）
    pub(super) fn trace_norm(&self, a: &[Q]) -> Res<(Q, Q)> {
        let n = self.f.len() - 1;
        let mut m: Vec<Poly> = Vec::new();
        for k in 0..n {
            let mut e = vec![Q::ZERO; k];
            e.push(Q::ONE);
            let mut c = self.times(a, &e)?;
            c.resize(n, Q::ZERO);
            m.push(c);
        }
        let trace = over((0..n).try_fold(Q::ZERO, |s, k| s.add(m[k][k])))?;
        let mut det = Q::ONE;
        for k in 0..n {
            let Some(p) = (k..n).find(|i| m[*i][k].0 != 0) else { return Ok((trace, Q::ZERO)) };
            if p != k {
                m.swap(p, k);
                det = det.neg();
            }
            det = over(det.mul(m[k][k]))?;
            let inv = over(m[k][k].inv())?;
            for i in k + 1..n {
                let c = over(m[i][k].mul(inv))?;
                for j in k..n {
                    m[i][j] = over(c.mul(m[k][j]).and_then(|x| m[i][j].add(x.neg())))?;
                }
            }
        }
        Ok((trace, det))
    }
}

fn signed(d: i128) -> String {
    if d < 0 { format!("(−{})", -d) } else { d.to_string() }
}

/// 一覧の中で読む
pub(super) struct Reader<'a> {
    pub params: &'a Params,
    pub defs: &'a [(String, String)],
    pub used: std::cell::RefCell<Vec<String>>,
}

pub(super) enum Out {
    Is(bool),
    /// 数（ノルム・トレース）
    Number(Q, String),
    Element(Field, Poly),
}

impl Reader<'_> {
    fn note(&self, n: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == n) {
            u.push(n.into());
        }
    }

    fn text(&self, n: &str) -> Option<&str> {
        self.defs.iter().find(|d| d.0 == n).map(|d| d.1.as_str())
    }

    /// $\mathbb Q(\sqrt d)$・$\mathbb Q[t]/(f)$ か、その名前
    pub fn field(&self, text: &str) -> Res<Option<Field>> {
        match parse(text) {
            Some(n) => self.field_node(&n),
            None => Ok(None),
        }
    }

    fn field_node(&self, n: &Node) -> Res<Option<Field>> {
        Ok(match n {
            Node::Name(m) => match self.text(m) {
                Some(t) if t.contains(['ℚ', 'ℝ', 'ℂ']) && !t.contains(['⦃', '∣']) => {
                    let f = self.field(t)?;
                    if f.is_some() {
                        self.note(m);
                    }
                    f
                }
                _ => None,
            },
            Node::Paren(v) if v.len() == 1 => self.field_node(&v[0])?,
            Node::Op { op: '*', a, b, .. } => match (&**a, &**b) {
                (Node::Board('ℚ'), Node::Paren(v)) if v[..] == [Node::Name("i".into())] && self.text("i").is_none() && !self.params.contains_key("i") => {
                    Some(Field { f: vec![Q::ONE, Q::ZERO, Q::ONE], root: Ok(-1), base: 'ℚ' })
                }
                (Node::Board('ℚ'), Node::Paren(v)) if v.len() == 1 => {
                    let Node::Call("sqrt", d) = &v[0] else { return Ok(None) };
                    let Node::Paren(d) = &**d else { return Ok(None) };
                    let d = self.rational(&d[0])?;
                    if d.1 != 1 {
                        return Err(Stop::Say("ℚ(√d) の d は、整数にしてください".into()));
                    }
                    if let Some(r) = d.root() {
                        return Err(Stop::Say(format!("d = {} は平方数（√{0} = {}）なので、ℚ(√{0}) は ℚ のままで、2 次の体になりません", d.0, r.0)));
                    }
                    Some(Field { f: vec![d.neg(), Q::ZERO, Q::ONE], root: Ok(d.0), base: 'ℚ' })
                }
                _ => None,
            },
            Node::Op { op: '/', a, b, .. } => {
                let Node::Op { op: '*', a: base, b: x, .. } = &**a else { return Ok(None) };
                let (Node::Board(base @ ('ℚ' | 'ℝ' | 'ℂ')), Node::Class(x)) = (&**base, &**x) else { return Ok(None) };
                let Node::Name(x) = &**x else { return Ok(None) };
                let line = Field { f: Vec::new(), root: Err(x.clone()), base: *base };
                let f = self.polynomial(b, &line)?;
                if f.len() < 2 {
                    return Err(Stop::Say("割る多項式は、1 次以上にしてください".into()));
                }
                let lead = over(f[f.len() - 1].inv())?;
                Some(Field { f: over(mul(&f, &[lead]))?, ..line })
            }
            _ => None,
        })
    }

    /// 整数の文（数・スライダー・それらの式）
    pub fn whole(&self, text: &str) -> Res<i128> {
        let v = self.rational(&parse(text).ok_or(Stop::Not)?)?;
        if v.1 == 1 { Ok(v.0) } else { Err(Stop::Say(format!("{} は整数ではありません", v.text()))) }
    }

    /// 1 変数の多項式（文字は `letter`。係数は数・スライダー・決めた数）
    pub fn coefficients(&self, text: &str, letter: &str) -> Res<Poly> {
        self.polynomial(&parse(text).ok_or(Stop::Not)?, &Field { f: Vec::new(), root: Err(letter.into()), base: 'ℚ' })
    }

    fn rational(&self, n: &Node) -> Res<Q> {
        let none = Field { f: Vec::new(), root: Err(String::new()), base: 'ℚ' };
        match self.polynomial(n, &none)?.as_slice() {
            [] => Ok(Q::ZERO),
            [c] => Ok(*c),
            _ => Err(Stop::Not),
        }
    }

    /// 式の値。`k.f` が空なら、割らずに多項式のまま
    pub(super) fn polynomial(&self, n: &Node, k: &Field) -> Res<Poly> {
        let cut = |p: Poly| if k.f.is_empty() { Ok(p) } else { k.reduce(&p) };
        match n {
            Node::Num(v) => Ok(trim(vec![Q(*v, 1)])),
            Node::Name(m) if k.root.as_ref().err() == Some(m) => cut(vec![Q::ZERO, Q::ONE]),
            // ℚ(i)・ℚ(√−1) の i
            Node::Name(m) if m == "i" && k.root == Ok(-1) && self.text(m).is_none() && !self.params.contains_key(m) => cut(vec![Q::ZERO, Q::ONE]),
            Node::Name(m) => {
                if let Some(t) = self.text(m) {
                    self.note(m);
                    let (body, _) = placed(t);
                    // 自分で自分を使う定義は、定義の鎖の長さで止める
                    if self.used.borrow().len() > 64 || super::mentions(body, m) {
                        return Err(Stop::Not);
                    }
                    return self.polynomial(&parse(body).ok_or(Stop::Not)?, k);
                }
                let v = self.params.get(m).filter(|v| v.im == 0.0).and_then(|v| Q::of(v.re)).ok_or(Stop::Not)?;
                self.note(m);
                Ok(trim(vec![v]))
            }
            Node::Paren(v) if v.len() == 1 => self.polynomial(&v[0], k),
            Node::Class(a) if k.root.is_err() && !k.f.is_empty() => self.polynomial(a, k),
            Node::Neg(a) => Ok(neg(&self.polynomial(a, k)?)),
            Node::Call("sqrt", d) => {
                let v = self.rational(d)?;
                if let Some(r) = v.root() {
                    return Ok(trim(vec![r]));
                }
                let Ok(d) = k.root else { return Err(Stop::Not) };
                // √(d m²) = m√d
                match over(v.mul(Q::new(1, d)))?.root() {
                    Some(m) => Ok(vec![Q::ZERO, m]),
                    None => Err(Stop::Say(format!("√{} は {} の元ではありません", v.text(), k.name()))),
                }
            }
            Node::Call("conj", a) if k.root.is_ok() => {
                let mut v = self.polynomial(a, k)?;
                if let Some(b) = v.get_mut(1) {
                    *b = b.neg();
                }
                Ok(v)
            }
            Node::Call(w @ ("N" | "Tr"), a) if !k.f.is_empty() => {
                let (t, n) = k.trace_norm(&self.polynomial(a, k)?)?;
                Ok(trim(vec![if *w == "N" { n } else { t }]))
            }
            Node::Op { op, a, b, .. } => {
                let (a, b) = (self.polynomial(a, k)?, self.polynomial(b, k)?);
                match op {
                    '+' => over(add(&a, &b)),
                    '-' => over(add(&a, &neg(&b))),
                    '*' => cut(over(mul(&a, &b))?),
                    '/' => match b.as_slice() {
                        [c] => over(mul(&a, &[over(c.inv())?])),
                        b if !k.f.is_empty() => k.times(&a, &k.inverse(b)?),
                        _ => Err(Stop::Not),
                    },
                    _ => Err(Stop::Not),
                }
            }
            Node::Pow(a, e) => {
                let e = self.rational(e)?;
                let a = self.polynomial(a, k)?;
                if e.1 != 1 || e.0.abs() > 4096 || k.f.is_empty() && !(0..=64).contains(&e.0) {
                    return Err(Stop::Not);
                }
                let a = if e.0 < 0 { k.inverse(&a)? } else { a };
                (0..e.0.unsigned_abs()).try_fold(vec![Q::ONE], |s, _| cut(over(mul(&s, &a))?))
            }
            _ => Err(Stop::Not),
        }
    }

    /// 2 次の整数の環 $\mathbb Z[i]$・$\mathbb Z[\sqrt d]$ の中の、割り切る $a\mid b$。商の成分が整数か（環・行の形が違えば None）
    pub fn divides(&self, text: &str, place: &str) -> Res<Option<(bool, String)>> {
        let Some(inner) = place.trim().strip_prefix('ℤ').map(str::trim_start).and_then(|t| t.strip_prefix("@gauss(")).and_then(|t| t.strip_suffix(')')) else { return Ok(None) };
        let Some((a, not, b)) = super::polys::divides_at(text) else { return Ok(None) };
        let Some(k) = self.field(&format!("ℚ({})", inner.trim()))? else { return Ok(None) };
        let read = |t: &str| self.polynomial(&parse(t).ok_or(Stop::Not)?, &k);
        let (a, b) = (read(a)?, read(b)?);
        let own = |p: &Poly| p.iter().all(|c| c.1 == 1);
        let name = if inner.trim() == "i" { "ℤ[i]".to_string() } else { format!("ℤ[√{}]", signed(k.root.clone().unwrap_or_default())) };
        for p in [&a, &b] {
            if !own(p) {
                return Err(Stop::Say(format!("{} は {name} の元ではありません", k.shown(p))));
            }
        }
        if a.is_empty() {
            return Ok(Some((b.is_empty() != not, format!("{name} の中で、0 が割り切るのは 0 だけです"))));
        }
        let q = k.times(&b, &k.inverse(&a)?)?;
        let says = if own(&q) { format!("{name} の中で、商は {}", k.shown(&q)) } else { format!("商 {} は {name} の元ではありません", k.shown(&q)) };
        Ok(Some((own(&q) != not, says)))
    }

    /// 体（剰余環）`k` の中で読んだ行
    pub fn answer(&self, text: &str, k: &Field) -> Res<Out> {
        match parse(text).ok_or(Stop::Not)? {
            Node::Rel(s, signs) if signs.iter().all(|c| matches!(c, '=' | '≠')) => {
                let v = s.iter().map(|n| self.polynomial(n, k)).collect::<Res<Vec<Poly>>>()?;
                Ok(Out::Is(signs.iter().enumerate().all(|(i, c)| (v[i] == v[i + 1]) == (*c == '='))))
            }
            Node::Call(w @ ("N" | "Tr"), a) => {
                let a = self.polynomial(&a, k)?;
                let (t, n) = k.trace_norm(&a)?;
                let s = k.shown(&a);
                Ok(if w == "N" { Out::Number(n, format!("ノルム: {s} とその共役の積（{s} を掛ける写像の行列式）")) } else { Out::Number(t, format!("トレース: {s} とその共役の和（{s} を掛ける写像の対角の和）")) })
            }
            n => Ok(Out::Element(k.clone(), self.polynomial(&n, k)?)),
        }
    }

    /// 行の中の `N_(K/ℚ)(`・`{Tr}_(K/ℚ)(` を、体と命令に分ける
    pub fn scripts(&self, text: &str) -> Option<(String, String)> {
        let mut out = text.to_string();
        let mut place: Option<String> = None;
        for (head, word) in [("{Tr}_(", "{trace}"), ("{Nm}_(", "{norm}"), ("N_(", "{norm}")] {
            while let Some(k) = out.find(head) {
                let open = k + head.len() - 1;
                let end = crate::views::set_of_sets::matching(&out[open..])? + open;
                let field = out[open + 1..end].trim().strip_suffix("ℚ")?.trim().strip_suffix('/')?.trim().to_string();
                if place.as_ref().is_some_and(|p| *p != field) {
                    return None;
                }
                place = Some(field);
                out.replace_range(k..=end, word);
            }
        }
        Some((out, place?))
    }

    /// `… in K` の行の、名前の無い `N(…)`・`{Tr} (…)`
    pub fn words(&self, text: &str) -> String {
        let mut out = text.replace("{Tr} (", "{trace}(").replace("{Tr}(", "{trace}(");
        if self.text("N").is_none() {
            out = out.replace("N(", "{norm}(");
        }
        out
    }

    /// 一覧の中の、係数が無限の剰余環（名前の付いたもの）が 1 つなら、それ
    pub fn only(&self) -> Option<Field> {
        let mut found: Option<Field> = None;
        for (n, t) in self.defs {
            if t.contains("@gauss(") && t.contains('/') && t.starts_with(['ℚ', 'ℝ', 'ℂ']) {
                let f = self.field(t).ok()??;
                self.note(n);
                if found.is_some() {
                    return None;
                }
                found = Some(f);
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(d: i128) -> Field {
        Field { f: vec![Q(-d, 1), Q::ZERO, Q::ONE], root: Ok(d), base: 'ℚ' }
    }

    #[test]
    fn quadratic_fields() {
        let k = root(2);
        let a = vec![Q(3, 1), Q(1, 1)];
        // (3+√2)⁻¹ = (3−√2)/7、N = 7、Tr = 6
        let b = k.inverse(&a).ok().unwrap();
        assert_eq!(b, vec![Q(3, 7), Q(-1, 7)]);
        assert_eq!(k.times(&a, &b).ok().unwrap(), vec![Q::ONE]);
        assert_eq!(k.trace_norm(&a).ok().unwrap(), (Q(6, 1), Q(7, 1)));
        assert_eq!(k.shown(&b), "3/7 − (1/7)√2");
        let i = root(-1);
        assert_eq!(i.times(&[Q(1, 1), Q(1, 1)], &[Q(1, 1), Q(1, 1)]).ok().unwrap(), vec![Q::ZERO, Q(2, 1)]);
        assert_eq!(i.shown(&[Q::ZERO, Q(-1, 1)]), "−√(−1)");
    }

    #[test]
    fn not_a_field() {
        // ℚ[t]/(t²−1) の t−1 は零因子
        let k = Field { f: vec![Q(-1, 1), Q::ZERO, Q::ONE], root: Err("t".into()), base: 'ℚ' };
        assert!(k.inverse(&[Q(-1, 1), Q::ONE]).is_err());
        assert_eq!(k.inverse(&[Q::ZERO, Q::ONE]).ok().unwrap(), vec![Q::ZERO, Q::ONE]);
        assert_eq!(k.trace_norm(&[Q(-1, 1), Q::ONE]).ok().unwrap().1, Q::ZERO);
    }
}
