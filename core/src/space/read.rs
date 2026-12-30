//! 空間・元・基底・線型写像の文を読む（文書 37 の LN5）。
//!
//! 演算の強さ: $+$・$\oplus$ ＜ $\cap$ ＜ $\otimes$・$\times$ ＜ $/$ ＜ 肩の $^\perp$・$^*$ ＜ $\ker$・$\operatorname{Im}$ などの名前

use fieldnum::elimination::{solve, Grid};
use fieldnum::multilinear::{Poly, Rat};
use fieldnum::subspace::{times, Span};

use super::element::{Env, Halt, Letter, Reader, Shape, Value, COORD, UNIT};
use super::{maps, named_text, plain, say, shown_name, tidy, unify, Field, Kind, Linear, Space, World, BIG};
use crate::views::{matching, split_args, split_outside};

type Read<T> = Result<Option<T>, String>;

pub(super) fn big<T>(v: Option<T>) -> Result<T, String> {
    v.ok_or_else(|| BIG.into())
}

/// 全体を囲む括弧を外す（組なら None）
pub(super) fn unwrapped(t: &str) -> Option<String> {
    let cs: Vec<char> = t.chars().collect();
    if cs.first() != Some(&'(') || matching(&cs, 0) != Some(cs.len() - 1) {
        return None;
    }
    let inner: String = cs[1..cs.len() - 1].iter().collect();
    (split_args(&inner)?.len() == 1).then_some(inner)
}

/// 全体を囲む括弧の中（組でも）
pub(super) fn strip(t: &str) -> Option<String> {
    let cs: Vec<char> = t.trim().chars().collect();
    (cs.first() == Some(&'(') && matching(&cs, 0) == Some(cs.len() - 1)).then(|| cs[1..cs.len() - 1].iter().collect())
}

/// 括弧の外の `marks` で切る（前に付いた記号と、文）
pub(super) fn cuts(t: &str, marks: &[char]) -> Vec<(char, String)> {
    let mut out = vec![(' ', String::new())];
    let mut depth = 0i32;
    for c in t.chars() {
        match c {
            '(' | '[' | '⟦' | '⦃' | '{' => depth += 1,
            ')' | ']' | '⟧' | '⦄' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && marks.contains(&c) {
            out.push((c, String::new()));
        } else {
            out.last_mut().expect("空でない").1.push(c);
        }
    }
    if out.len() > 1 && out[0].1.trim().is_empty() {
        out.remove(0);
    }
    out.into_iter().map(|(c, t)| (c, tidy(&t))).collect()
}

/// `名前(…)後ろ` の、括弧の中と後ろ
fn argument(rest: &str) -> Option<(String, String)> {
    let cs: Vec<char> = rest.trim_start().chars().collect();
    if cs.first() != Some(&'(') {
        return None;
    }
    let end = matching(&cs, 0)?;
    Some((cs[1..end].iter().collect(), cs[end + 1..].iter().collect::<String>().trim().to_string()))
}

/// 肩の `^(…)` が終わりにあれば、その前と中
fn power(t: &str) -> Option<(String, String)> {
    let cs: Vec<char> = t.chars().collect();
    if cs.last() != Some(&')') {
        return None;
    }
    let open = (0..cs.len()).rev().find(|k| cs[*k] == '(' && matching(&cs, *k) == Some(cs.len() - 1))?;
    (open > 1 && cs[open - 1] == '^').then(|| (cs[..open - 1].iter().collect(), cs[open + 1..cs.len() - 1].iter().collect()))
}

/// 係数の体（ℝ・ℚ・ℂ・𝔽_p）
enum Scalars {
    Real,
    Complex,
    Prime(u64),
}

fn scalars(t: &str) -> Result<Scalars, String> {
    match t.trim() {
        "ℝ" | "ℚ" | "[-∞,∞]" => Ok(Scalars::Real),
        "ℂ" => Ok(Scalars::Complex),
        t => match t.strip_prefix("{vec_F}_").map(|p| p.trim_matches(['(', ')']).parse::<u64>()) {
            Some(Ok(p)) => prime(p).map(Scalars::Prime),
            _ => Err(format!("係数の体 {} は、ℝ・ℚ・ℂ か、素数 p の 𝔽ₚ にしてください", plain(t))),
        },
    }
}

fn prime(p: u64) -> Result<u64, String> {
    if p > 1 && p < 1 << 31 && (2..).take_while(|d| d * d <= p).all(|d| p % d != 0) { Ok(p) } else { Err(format!("𝔽ₚ の p = {p} は、素数にしてください（p で割った余りで割り算ができるのは、素数のときだけ）")) }
}

/// 写像か行列の、線型写像としての値
pub(super) struct Operator {
    pub linear: Linear,
    /// 写像の始域・終域が、全体の空間でないとき（部分空間・商）
    pub domain: Option<Space>,
    pub target: Option<Space>,
}

impl Operator {
    pub fn plain(linear: Linear) -> Operator {
        Operator { linear, domain: None, target: None }
    }

    pub fn from(&self) -> Space {
        self.domain.clone().unwrap_or_else(|| Space::whole(self.linear.field, self.linear.from.clone()))
    }

    pub fn to(&self) -> Space {
        self.target.clone().unwrap_or_else(|| Space::whole(self.linear.field, self.linear.to.clone()))
    }

    /// 始域と終域が、どちらも全体の空間か
    pub fn free(&self) -> bool {
        self.domain.is_none() && self.target.is_none()
    }

    /// 核（商から出る写像なら、商の中の）
    pub fn kernel(&self) -> Option<Space> {
        let (l, d) = (&self.linear, self.from());
        let zero = self.target.as_ref().and_then(|t| t.over.clone()).unwrap_or_else(|| Span::zero(l.matrix.rows));
        let span = zero.preimage(&l.field, &l.matrix)?.meet(&l.field, &d.span)?;
        Some(Space { span, complex: d.complex && l.over_c(), ..d })
    }

    /// 像
    pub fn image(&self) -> Option<Space> {
        let (l, d, t) = (&self.linear, self.from(), self.to());
        let span = d.span.image(&l.field, &l.matrix)?;
        let span = match &t.over { Some(n) => span.sum(&l.field, n)?, None => span };
        Some(Space { span, complex: t.complex && d.complex && l.over_c(), ..t })
    }
}

impl World<'_> {
    fn whole_number(&self, text: &str) -> Result<usize, String> {
        let v = Reader::new(self).text(text, &Env::new()).map_err(Halt::text)?;
        let n = (v.shape == Shape::Num).then(|| v.items[0].number()).flatten().filter(|r| r.d == 1 && (0..=400).contains(&r.n));
        n.map(|r| r.n as usize).ok_or_else(|| format!("大きさ {} は、0 以上の整数にしてください", plain(text)))
    }

    /// 空間の文（空間でなければ None。空間なのに計算できなければ Err）
    pub fn space(&self, text: &str) -> Read<Space> {
        let t = tidy(text);
        if t.is_empty() {
            return Ok(None);
        }
        if let Some(inner) = unwrapped(&t) {
            return self.space(&inner);
        }
        let parts = cuts(&t, &['+', '-', '⊕']);
        if parts.len() > 1 {
            return self.sum(&parts);
        }
        let parts = cuts(&t, &['∩']);
        if parts.len() > 1 {
            return self.folded(&parts, |a, b| {
                let (a, b) = unify(a, b)?;
                if !(a.plain() && b.plain()) {
                    return affine_meet(&a, &b);
                }
                Ok(Some(Space { complex: a.complex && b.complex, ..a.with(big(a.span.meet(&a.field, &b.span))?) }))
            });
        }
        let parts = cuts(&t, &['⊗', '×']);
        if parts.len() > 1 {
            let tensor = parts[1].0 == '⊗';
            return self.folded(&parts, |a, b| {
                if !(a.is_whole() && b.is_whole()) {
                    return Err("⊗・× は、ℝⁿ のような全体の空間どうしで使えます".into());
                }
                if a.complex != b.complex {
                    return Err("⊗・× は、同じ体の上の空間どうしで使えます".into());
                }
                let kind = match (a.kind.shape(), b.kind.shape()) {
                    (x, y) if tensor => Kind::Tensor(Box::new(x.clone()), Box::new(y.clone())),
                    (Kind::Tuple(m), Kind::Tuple(n)) => Kind::Tuple(m + n),
                    _ => return Err("× は、ℝᵐ × ℝⁿ の形で使えます".into()),
                };
                Ok(Some(Space::whole(a.field, if a.complex { kind.complexified() } else { kind })))
            });
        }
        let parts = cuts(&t, &['/']);
        if parts.len() > 1 {
            return self.folded(&parts, |a, b| {
                let (a, b) = unify(a, b)?;
                if a.shift.is_some() || !b.plain() || a.over.is_some() {
                    return Err("商 V/U は、部分空間どうしで書いてください".into());
                }
                if !big(b.span.inside(&a.field, &a.span))? {
                    return Err("商 V/U の U は、V の部分空間にしてください".into());
                }
                Ok(Some(Space { over: Some(b.span), complex: a.complex && b.complex, ..a }))
            });
        }
        self.single(&t)
    }

    fn folded(&self, parts: &[(char, String)], f: impl Fn(&Space, &Space) -> Read<Space>) -> Read<Space> {
        let mut out: Option<Space> = None;
        for (_, p) in parts {
            let Some(s) = self.space(p)? else { return Ok(None) };
            out = match out {
                None => Some(s),
                Some(a) => match f(&a, &s)? {
                    None => return Ok(None),
                    s => s,
                },
            };
        }
        Ok(out)
    }

    /// 和 $U+W$・$U\oplus W$ と、平行移動 $v+U$
    fn sum(&self, parts: &[(char, String)]) -> Read<Space> {
        let mut total: Option<Space> = None;
        let mut rest = String::new();
        for (sign, p) in parts {
            let s = if *sign == '-' { None } else { self.space(p)? };
            let Some(s) = s else {
                rest.push_str(&format!("{}{p}", if *sign == '-' { "-" } else { "+" }));
                continue;
            };
            if s.over.is_some() {
                return Err("商空間どうしの和は、まだ計算できません".into());
            }
            total = Some(match total {
                None => s,
                Some(a) => {
                    let (a, b) = unify(&a, &s)?;
                    let span = big(a.span.sum(&a.field, &b.span))?;
                    if *sign == '⊕' && span.dim() < a.span.dim() + b.span.dim() {
                        return Err("⊕ で書いた和は、直和ではありません（共通部分が 0 だけではない）。+ と書いてください".into());
                    }
                    let shift = match (&a.shift, &b.shift) {
                        (None, None) => None,
                        (Some(x), None) | (None, Some(x)) => Some(x.clone()),
                        (Some(x), Some(y)) => Some(big(x.iter().zip(y).map(|(p, q)| fieldnum::elimination::Arith::add(&a.field, p, q)).collect::<Option<Vec<_>>>())?),
                    };
                    moved(Space { complex: a.complex && b.complex, ..a.with(span) }, shift)?
                }
            });
        }
        let Some(total) = total else { return Ok(None) };
        if rest.is_empty() {
            return Ok(Some(total));
        }
        let rest = rest.trim_start_matches('+');
        let (point, total) = self.vector(rest, &total)?;
        let old = total.shift.clone();
        let shift = match old {
            None => point,
            Some(x) => big(x.iter().zip(&point).map(|(p, q)| fieldnum::elimination::Arith::add(&total.field, p, q)).collect::<Option<Vec<_>>>())?,
        };
        moved(total.with(total.span.clone()), Some(shift)).map(Some)
    }

    fn single(&self, t: &str) -> Read<Space> {
        let real = Field(None);
        if let Some(rest) = t.strip_prefix("@ker") {
            let Some(o) = self.operator(rest)? else { return Ok(None) };
            return big(o.kernel()).map(Some);
        }
        if let Some(rest) = t.strip_prefix("Im").filter(|r| !r.starts_with(|c: char| c.is_alphanumeric())) {
            let Some(o) = self.operator(rest)? else { return Ok(None) };
            return big(o.image()).map(Some);
        }
        if let Some((args, rest)) = t.strip_prefix("@span").and_then(argument) {
            if !rest.is_empty() {
                return Ok(self.lifted(t)?);
            }
            return self.spanned(&args, real, None).map(Some);
        }
        if let Some((k, rest)) = t.strip_prefix("{scalars}").and_then(argument) {
            // 𝔽ₚ の上で張る空間は、張る元を余りにしてから掃き出す
            if let (Some((args, more)), Ok(k)) = (rest.strip_prefix("@span").and_then(argument), scalars(&k)) {
                if more.is_empty() {
                    return match k {
                        Scalars::Prime(p) => self.spanned(&args, Field(Some(p)), None),
                        Scalars::Real => self.spanned(&args, real, Some(false)),
                        Scalars::Complex => self.spanned(&args, real, Some(true)),
                    }
                    .map(Some);
                }
            }
            let Some(s) = self.space(&rest)? else { return Ok(None) };
            return Ok(Some(match (scalars(&k)?, &s.kind) {
                (Scalars::Real, _) => Space { complex: false, ..s },
                (Scalars::Complex, _) if s.field.0.is_none() && big(s.turns())? => Space { complex: true, ..s },
                (Scalars::Complex, Kind::Complex(_)) => return Err(format!("{} は、i 倍で閉じていないので、ℂ の上の部分空間ではありません（ℝ の上では {} 次元）", plain(&rest), s.real_dim())),
                (Scalars::Complex, _) => return Err(format!("{} は、ℂ の上の空間ではありません（i 倍ができない）", plain(&rest))),
                (Scalars::Prime(p), kind) => super::lift(&s, Field(Some(p)), kind)?,
            }));
        }
        if let Some(rest) = t.strip_prefix("{Lambda}^") {
            let Some((k, rest)) = argument(rest) else { return Ok(None) };
            let k = self.whole_number(&k)?;
            let Some(s) = self.space(&rest)? else { return Ok(None) };
            if !s.is_whole() {
                return Err("Λᵏ は、ℝⁿ のような全体の空間か、写像・行列に付けてください".into());
            }
            if s.kind.dim() > 24 {
                return Err(BIG.into());
            }
            let wedge = Kind::Wedge(Box::new(s.kind.shape().clone()), k);
            return Ok(Some(Space::whole(s.field, if s.complex { wedge.complexified() } else { Kind::Wedge(Box::new(s.kind), k) })));
        }
        if let Some((args, rest)) = t.strip_prefix("{polys}").and_then(argument) {
            let args = split_args(&args).unwrap_or_default();
            let ([k, v, n], true) = (args.as_slice(), rest.is_empty()) else { return self.lifted(t) };
            let Some(v) = named_text(&v.text) else { return Err("多項式の空間は ℝ[t]_{≤ n} の形で書いてください".into()) };
            let field = match scalars(&k.text)? {
                Scalars::Real | Scalars::Complex => real,
                Scalars::Prime(p) => Field(Some(p)),
            };
            let over = |kind: Kind| if k.text.trim() == "ℂ" { kind.complexified() } else { kind };
            let deg = Reader::new(self).text(&n.text, &Env::new()).map_err(Halt::text)?.items[0].number();
            return match deg {
                Some(r) if r == Rat::int(-1) => Ok(Some(Space { span: Span::zero(0), ..Space::whole(field, Kind::Null) })),
                _ => Ok(Some(Space::whole(field, over(Kind::Poly(v, self.whole_number(&n.text)?))))),
            };
        }
        if let Some((args, rest)) = t.strip_prefix("{Hom}").and_then(argument) {
            let parts = split_args(&args).unwrap_or_default();
            let ([a, b], true) = (parts.as_slice(), rest.is_empty()) else { return Ok(None) };
            let (Some(a), Some(b)) = (self.space(&a.text)?, self.space(&b.text)?) else { return Ok(None) };
            if !a.is_whole() || !b.is_whole() {
                return Err("Hom(V, W) の V と W は、ℝⁿ のような全体の空間にしてください".into());
            }
            // ℂ の上の空間どうしなら、ℂ の上で線型な写像の全体
            if a.complex && b.complex {
                let (x, y) = (Box::new(a.kind.shape().clone()), b.kind.shape().clone());
                return Ok(Some(Space::whole(a.field, if y == Kind::Tuple(1) { Kind::Dual(x) } else { Kind::Hom(x, Box::new(y)) }.complexified())));
            }
            let kind = if b.kind == Kind::Tuple(1) { Kind::Dual(Box::new(a.kind)) } else { Kind::Hom(Box::new(a.kind), Box::new(b.kind)) };
            return Ok(Some(Space::whole(a.field, kind)));
        }
        if let Some(rest) = t.strip_prefix("{ann}") {
            if self.space(rest)?.is_some_and(|s| s.kind.is_complex()) {
                return Err("複素の空間の零化空間は、まだ計算できません（直交補空間なら U^⊥）".into());
            }
            return self.dual_side(rest);
        }
        if t.starts_with("@fracpart") || t.starts_with('⦃') && !t.contains('∣') {
            let inner = crate::textbook::braces::as_set(t).unwrap_or_else(|| t.to_string()).strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).map(String::from);
            let Some(inner) = inner else { return Ok(None) };
            return self.point(&inner).map(Some);
        }
        if t.starts_with('⦃') {
            return self.set_builder(t);
        }
        if let Some(s) = self.standard(t)? {
            return Ok(Some(s));
        }
        // T^{-1}(S)・T(U)
        if let Some((head, arg)) = self.applied(t) {
            let Some(arg) = arg else { return Ok(None) };
            let Some(o) = self.operator(&head.0)? else { return Ok(None) };
            let l = &o.linear;
            return if head.1 {
                let target = match self.space(&arg)? { Some(s) => s, None => self.point(&arg)? };
                self.preimage(&o, &target).map(Some)
            } else {
                let Some(u) = self.space(&arg)? else { return Ok(None) };
                let (_, u) = unify(&Space::whole(l.field, l.from.clone()), &u)?;
                if !o.free() {
                    return Err("始域か終域が部分空間・商の写像の、部分空間の像は、まだ計算できません（Im T なら計算できます）".into());
                }
                let out = Space { field: l.field, kind: l.to.clone(), span: big(u.span.image(&l.field, &l.matrix))?, shift: None, over: None, complex: u.complex && l.over_c() };
                moved(out, match &u.shift { Some(s) => Some(big(fieldnum::subspace::apply(&l.field, &l.matrix, s))?), None => None }).map(Some)
            };
        }
        self.lifted(t)
    }

    /// 肩の付いた空間と、名前
    fn lifted(&self, t: &str) -> Read<Space> {
        if let Some((base, up)) = power(t) {
            return match up.as_str() {
                // 複素の空間では、座標の実数の内積で直交する所が、エルミート内積の直交補空間。零化空間（共役にしない）とは違う
                "°" if self.space(&base)?.is_some_and(|s| s.kind.is_complex()) => Err("複素の空間の零化空間は、まだ計算できません（直交補空間なら U^⊥）".into()),
                "⟂" | "°" => self.dual_side(&base),
                "∗" => {
                    let Some(s) = self.space(&base)? else { return Ok(None) };
                    if !s.plain() {
                        return Err("双対は、部分空間に付けてください".into());
                    }
                    let n = s.dim();
                    let kind = if s.is_whole() { s.kind.shape().clone() } else { Kind::Tuple(n) };
                    let kind = Kind::Dual(Box::new(kind));
                    Ok(Some(Space::whole(s.field, if s.complex { kind.complexified() } else { kind })))
                }
                _ => Ok(None),
            };
        }
        match named_text(t) {
            Some(n) if !self.params.contains_key(&n) => self.named(&n),
            _ => Ok(None),
        }
    }

    /// $U^\perp$・零化空間
    fn dual_side(&self, base: &str) -> Read<Space> {
        let Some(s) = self.space(base)? else { return Ok(None) };
        if !s.plain() {
            return Err("U⊥ の U は、部分空間（原点を通るもの）にしてください".into());
        }
        Ok(Some(s.with(big(s.span.annihilator(&s.field))?)))
    }

    /// `T^(-1)(S)`・`T(U)` の、写像の文と逆か、引数の文
    #[allow(clippy::type_complexity)]
    fn applied(&self, t: &str) -> Option<((String, bool), Option<String>)> {
        let cs: Vec<char> = t.chars().collect();
        if cs.last() != Some(&')') {
            return None;
        }
        let open = (0..cs.len()).rev().find(|k| cs[*k] == '(' && matching(&cs, *k) == Some(cs.len() - 1))?;
        let head: String = cs[..open].iter().collect();
        let arg: String = cs[open + 1..cs.len() - 1].iter().collect();
        if head.is_empty() || head.ends_with(['^', '_']) {
            return None;
        }
        if let Some(h) = head.strip_suffix("^(-1)") {
            return Some(((h.into(), true), Some(arg)));
        }
        let name = named_text(&head)?;
        let is = self.is_map(&name) || self.function(&name).is_some() || self.constant(&name).is_some_and(|t| t.starts_with('⟦'));
        // T(U): U が空間のときだけ
        is.then(|| ((head, false), matches!(self.space(&arg), Ok(Some(_))).then_some(arg)))
    }

    /// 逆像
    fn preimage(&self, o: &Operator, target: &Space) -> Result<Space, String> {
        let l = &o.linear;
        let (_, s) = unify(&Space::whole(l.field, l.to.clone()), target)?;
        let f = l.field;
        let mut span = big(s.span.preimage(&f, &l.matrix))?;
        if let Some(d) = &o.domain {
            span = big(span.meet(&f, &d.span))?;
        }
        if o.domain.as_ref().is_some_and(|d| d.over.is_some()) || o.target.as_ref().is_some_and(|d| d.over.is_some()) {
            return Err("商空間の間の写像の逆像は、まだ計算できません".into());
        }
        let out = Space { field: f, kind: l.from.clone(), span, shift: None, over: None, complex: s.complex && l.over_c() && o.domain.as_ref().is_none_or(|d| d.complex) };
        let Some(b) = &s.shift else { return Ok(out) };
        // T(x) + s = b の解
        let mut columns: Vec<Vec<Rat>> = match &o.domain { Some(d) => d.span.basis.clone(), None => Span::whole(&f, l.matrix.cols).basis };
        let n = columns.len();
        let images = big(columns.iter().map(|c| fieldnum::subspace::apply(&f, &l.matrix, c)).collect::<Option<Vec<_>>>())?;
        let all = [images, s.span.basis.clone()].concat();
        let a = Grid::new(all.len(), l.matrix.rows, all.concat()).transpose();
        match big(solve(&f, &a, &Grid::new(b.len(), 1, b.clone())))?.particular {
            None => Err("逆像は空集合です（像の外にある）".into()),
            Some(x) => {
                columns.truncate(n);
                let at = big(fieldnum::subspace::combination(&f, &x.a[..n], &columns, l.matrix.cols))?;
                moved(out, Some(at))
            }
        }
    }

    /// $\mathbb R^n$・$\mathbb C^n$・$\mathbb F_p^n$・$M_{m,n}(\mathbb R)$
    fn standard(&self, t: &str) -> Read<Space> {
        let real = Field(None);
        let (head, up) = match power(t) {
            Some((h, u)) => (h, Some(u)),
            None => (t.to_string(), None),
        };
        if head == "[-∞,∞]" && up.is_none() {
            return Ok(Some(Space::whole(real, Kind::Tuple(1))));
        }
        if matches!(head.as_str(), "ℝ" | "ℚ" | "ℂ") || head.starts_with("{vec_F}_") {
            let k = scalars(&head)?;
            let field = if let Scalars::Prime(p) = k { Field(Some(p)) } else { real };
            let complex = matches!(k, Scalars::Complex);
            let kind = match up {
                None => Kind::Tuple(1),
                Some(u) => match u.split_once('×') {
                    Some((r, c)) => Kind::Matrix(self.whole_number(r)?, self.whole_number(c)?),
                    None => Kind::Tuple(self.whole_number(&u)?),
                },
            };
            return Ok(Some(Space::whole(field, if complex { kind.complexified() } else { kind })));
        }
        // M_n(K)・M_(m,n)(K)
        let Some(rest) = t.strip_prefix("M_").filter(|_| !self.known("M")) else { return Ok(None) };
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        let (size, rest) = if digits.is_empty() {
            match argument(rest) {
                Some(x) => x,
                None => return Ok(None),
            }
        } else {
            (digits.clone(), rest[digits.len()..].trim().to_string())
        };
        if self.known(&format!("M{size}")) {
            return Ok(None);
        }
        let mut complex = false;
        let field = match rest.as_str() {
            // 画面は、左辺の M_2(ℝ) の (ℝ) を落とすことがある
            "" => real,
            r => match unwrapped(r).map(|k| scalars(&k)) {
                Some(Ok(Scalars::Real)) => real,
                Some(Ok(Scalars::Prime(p))) => Field(Some(p)),
                Some(Ok(Scalars::Complex)) => {
                    complex = true;
                    real
                }
                _ => return Ok(None),
            },
        };
        let sizes: Vec<usize> = split_args(&size).unwrap_or_default().iter().map(|a| self.whole_number(&a.text)).collect::<Result<_, _>>()?;
        let kind = match sizes.as_slice() {
            [n] => Kind::Matrix(*n, *n),
            [m, n] => Kind::Matrix(*m, *n),
            _ => return Ok(None),
        };
        Ok(Some(Space::whole(field, if complex { kind.complexified() } else { kind })))
    }

    /// 張る空間。`complex` は係数の体（真: ℂ、偽: ℝ、None: 書いていないので、成分が複素数なら ℂ）
    fn spanned(&self, args: &str, field: Field, complex: Option<bool>) -> Result<Space, String> {
        let (_, mut kind, mut rows) = self.listed_elements(args)?;
        let over = complex.unwrap_or(kind.is_complex()) && field.0.is_none();
        if over {
            if !kind.is_complex() {
                kind = kind.complexified();
                rows = rows.into_iter().map(|v| v.into_iter().flat_map(|x| [x, Rat::ZERO]).collect()).collect();
            }
            rows = rows.into_iter().flat_map(|v| { let w = super::turned(&v); [v, w] }).collect();
        }
        let n = kind.dim();
        let rows: Vec<Vec<Rat>> = rows.into_iter().map(|v| v.into_iter().map(|x| field.reduce(x)).collect::<Option<_>>()).collect::<Option<_>>().ok_or("分母が 0 になる成分があります")?;
        Ok(Space { field, span: big(Span::of(&field, &rows, n))?, kind, shift: None, over: None, complex: over })
    }

    /// 書き並べた元の、いちばん狭い全体の空間と座標（行列 1 つだけなら、その列）
    fn listed_elements(&self, args: &str) -> Result<(Field, Kind, Vec<Vec<Rat>>), String> {
        let r = Reader::new(self);
        let texts: Vec<String> = split_args(args).unwrap_or_default().into_iter().map(|a| a.text).collect();
        if texts.is_empty() {
            return Err("中に、元を書いてください".into());
        }
        let mut values: Vec<Value> = Vec::new();
        for t in &texts {
            values.push(r.text(t, &Env::new()).map_err(|e| match e {
                Halt::Rough(why) if !why.contains('√') => format!("{} は、多項式でも数の組でも行列でもないので、まだ張る空間を計算できません", plain(t)),
                e => e.text(),
            })?);
        }
        if let ([v], true) = (values.as_slice(), texts.len() == 1 && !texts[0].contains('⟦')) {
            if let (Shape::Mat(..), Some(g)) = (v.shape, v.grid()) {
                values = (0..g.cols).map(|j| Value::of_grid(&Grid::new(g.rows, 1, g.column(j)))).collect();
            }
        }
        let kind = self.smallest(&r, &values)?;
        let rows = values.iter().map(|v| numbers(&r, &kind, v)).collect::<Result<_, _>>()?;
        Ok((Field(None), kind, rows))
    }

    /// 元の並びを全部含む、いちばん狭い全体の空間
    fn smallest(&self, r: &Reader, values: &[Value]) -> Result<Kind, String> {
        let shapes: Vec<Shape> = values.iter().filter(|v| !v.is_zero() || v.shape != Shape::Num).map(|v| v.shape).collect();
        let vars: std::collections::BTreeSet<u32> = values.iter().flat_map(|v| &v.items).flat_map(|p| p.vars()).collect();
        let complex = vars.contains(&UNIT);
        let letters: Vec<u32> = vars.into_iter().filter(|v| *v != UNIT).collect();
        let Some(first) = shapes.first() else { return Ok(Kind::Null) };
        if shapes.iter().any(|s| s != first) {
            return Err("元の種類か、成分の数がそろっていません".into());
        }
        let kind = match (*first, letters.as_slice()) {
            (Shape::Num, []) => Kind::Tuple(1),
            (Shape::Num, [t]) => {
                let deg = values.iter().flat_map(|v| v.items[0].0.keys()).map(|m| m.iter().find(|x| x.0 == *t).map_or(0, |x| x.1)).max().unwrap_or(0);
                Kind::Poly(r.name(*t), deg as usize)
            }
            (Shape::Vec(n), []) => Kind::Tuple(n),
            (Shape::Mat(a, b), []) => Kind::Matrix(a, b),
            (_, l) => return Err(format!("{} が決まっていません", l.iter().map(|v| crate::expand::screen_name(&r.name(*v))).collect::<Vec<_>>().join("・"))),
        };
        Ok(if complex { kind.complexified() } else { kind })
    }

    /// $\{v\}$
    fn point(&self, text: &str) -> Result<Space, String> {
        let (field, kind, rows) = self.listed_elements(text)?;
        let [v] = rows.as_slice() else { return Err("元を 1 つだけ書いてください".into()) };
        let n = kind.dim();
        let complex = kind.is_complex();
        moved(Space { field, span: Span::zero(n), kind, shift: None, over: None, complex }, Some(v.clone()))
    }

    /// 空間 `s` の中の元として読む（広い方の空間にそろえて返す）
    pub fn vector(&self, text: &str, s: &Space) -> Result<(Vec<Rat>, Space), String> {
        let r = Reader::new(self);
        r.size.set(Some(s.kind.side()));
        let v = r.text(text, &Env::new()).map_err(Halt::text)?;
        if let Ok(c) = numbers(&r, &s.kind, &v) {
            let c = big(c.into_iter().map(|x| s.field.reduce(x)).collect::<Option<Vec<_>>>())?;
            return Ok((c, s.clone()));
        }
        let kind = self.smallest(&r, std::slice::from_ref(&v))?;
        let c = numbers(&r, &kind, &v)?;
        let n = kind.dim();
        let complex = kind.is_complex();
        let p = Space { field: Field(None), kind, span: Span::zero(n), shift: Some(c), over: None, complex };
        let (p, s) = unify(&p, s)?;
        Ok((p.shift.unwrap_or_default(), s))
    }

    /// 文字を動かして書いた集合 $\{(0,0,t)\mid t\in\mathbb R\}$・$\{(s,t,s-t)\mid s,t\in\mathbb R\}$: 成分がどれも 1 次式なら、文字ごとの係数の並びが張る空間
    fn swept(&self, head: &str, cond: &str) -> Read<Space> {
        let Some(conds) = maps::conditions(cond) else { return Ok(None) };
        let mut letters: Vec<(String, Option<Space>)> = Vec::new();
        for c in &conds {
            // s,t∈ℝ の s
            let Some((l, range)) = c.split_once('∈').or_else(|| named_text(c).map(|_| (c.as_str(), "ℝ"))).filter(|_| conds.last().is_some_and(|c| c.contains('∈'))) else { return Ok(None) };
            let over = if matches!(range.trim(), "ℝ" | "[-∞,∞]" | "(-∞,∞)") {
                None
            } else {
                // u∈U の U は、数の組の部分空間。{u+v | u∈U, v∈V} だけの行は、今までの集合の行（図も）が答える
                if !super::COMPARED.with(|c| c.get()) {
                    return Ok(None);
                }
                match self.space(range.trim()).ok().flatten().filter(|s| s.plain() && s.field.0.is_none() && matches!(s.kind, Kind::Tuple(n) if n > 1)) {
                    Some(s) => Some(s),
                    None => return Ok(None),
                }
            };
            let Some(names) = split_args(l).and_then(|v| v.iter().map(|a| named_text(&a.text)).collect::<Option<Vec<_>>>()) else { return Ok(None) };
            letters.extend(names.into_iter().map(|n| (n, over.clone())));
        }
        if letters.is_empty() || letters.iter().any(|l| self.known(&l.0)) {
            return Ok(None);
        }
        let mut r = Reader::new(self);
        r.free = false;
        // 動く数の数。u∈U の u は、U の基底の数だけ
        let mut count = 0u32;
        let mut env = Env::new();
        for (l, over) in &letters {
            let value = match over {
                None => {
                    count += 1;
                    Value::num(Poly::var(COORD + count - 1))
                }
                Some(s) => {
                    let rows = s.rows();
                    let items = (0..s.kind.dim()).map(|i| rows.iter().enumerate().filter(|(_, b)| !b[i].is_zero()).try_fold(Poly::zero(), |p, (k, b)| p.add(&Poly::var(COORD + count + k as u32).scale(b[i])?))).collect::<Option<Vec<_>>>();
                    count += rows.len() as u32;
                    Value { shape: super::element::Shape::Vec(s.kind.dim()), items: big(items)? }
                }
            };
            env.insert(l.clone(), Letter { value, arg: None });
        }
        let count = count as usize;
        // 成分を並べた (s,t,s-t) か、ベクトルの式 t(1,-1,1)・s(1,0,1)+t(0,1,1)
        let coords: Vec<Poly> = match head.strip_prefix('(').and_then(|h| h.strip_suffix(')')).and_then(split_args).filter(|p| p.len() > 1) {
            Some(parts) => {
                let mut out = Vec::new();
                for p in &parts {
                    let Ok(v) = r.text(&p.text, &env) else { return Ok(None) };
                    let [p] = v.items.as_slice() else { return Ok(None) };
                    out.push(p.clone());
                }
                out
            }
            None => match r.text(head, &env) {
                Ok(Value { shape: super::element::Shape::Vec(n), items }) if n > 1 => items,
                _ => return Ok(None),
            },
        };
        let n = coords.len();
        let mut rows = vec![vec![Rat::ZERO; n]; count];
        let mut base = vec![Rat::ZERO; n];
        for (i, p) in coords.iter().enumerate() {
            for (m, x) in &p.0 {
                match m.as_slice() {
                    [] => base[i] = *x,
                    [(v, 1)] if *v >= COORD && ((*v - COORD) as usize) < count => rows[(*v - COORD) as usize][i] = *x,
                    _ => return Ok(None),
                }
            }
        }
        let field = Field(None);
        let space = Space { field, kind: Kind::Tuple(n), span: big(Span::of(&field, &rows, n))?, shift: None, over: None, complex: false };
        moved(space, base.iter().any(|x| !x.is_zero()).then_some(base)).map(Some)
    }

    /// $\{(x,y,z)\in V\mid 1\ 次の等式\}$。等式でない・1 次でない条件なら None
    fn set_builder(&self, t: &str) -> Read<Space> {
        let Some(inner) = t.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) else { return Ok(None) };
        let Some(sides) = split_outside(inner, '∣') else { return Ok(None) };
        let [head, cond] = sides.as_slice() else { return Ok(None) };
        let head = tidy(&head.text);
        let letters: Option<Vec<String>> = match head.strip_prefix('(').and_then(|h| h.strip_suffix(')')) {
            Some(h) => split_args(h).and_then(|v| v.iter().map(|a| named_text(&a.text)).collect()),
            None => named_text(&head).map(|n| vec![n]),
        };
        // {(t,t,t) | t∈ℝ} は、同じ文字を成分に何度も書いた、文字を動かす集合
        let once = letters.filter(|l| l.iter().enumerate().all(|(k, a)| !l[..k].contains(a)));
        let (Some(letters), Some(conds)) = (once, maps::conditions(&cond.text)) else { return self.swept(&head, &cond.text) };
        let mut ambient: Option<Space> = None;
        let mut equations: Vec<(String, String)> = Vec::new();
        for c in &conds {
            if let Some((l, range)) = c.split_once('∈').filter(|(l, _)| tidy(l) == head) {
                let _ = l;
                let boxes = split_outside(range, '×').unwrap_or_default();
                let s = if boxes.iter().all(|b| matches!(b.text.trim(), "[-∞,∞]" | "(-∞,∞)" | "ℝ")) { Some(Space::whole(Field(None), Kind::Tuple(boxes.len()))) } else { self.space(range)? };
                let Some(s) = s.filter(Space::plain) else { return Ok(None) };
                ambient = Some(s);
                continue;
            }
            if c.contains(['∈', '<', '>', '≤', '≥', '≠', '∧', '∨', '⇒']) {
                return Ok(None);
            }
            let parts: Vec<String> = split_outside(c, '=').unwrap_or_default().into_iter().map(|a| a.text).collect();
            if parts.len() < 2 {
                return Ok(None);
            }
            equations.extend(parts.windows(2).map(|w| (w[0].clone(), w[1].clone())));
        }
        let guesses: Vec<Space> = match ambient {
            Some(a) => vec![a],
            None if letters.len() > 1 => vec![Space::whole(Field(None), Kind::Tuple(letters.len()))],
            // {c | c₁v₁ + c₂v₂ = 0}: 使っている成分の、いちばん大きい番号
            None => {
                let used = super::words(&cond.text).iter().filter_map(|w| w.strip_prefix(letters[0].as_str())?.trim_start_matches('_').parse::<usize>().ok()).max();
                match used { Some(n) if n > 1 && n < 60 => vec![Space::whole(Field(None), Kind::Tuple(n))], _ => return Ok(None) }
            }
        };
        let Some(a) = guesses.into_iter().next() else { return Ok(None) };
        let n = a.kind.dim();
        let mut r = Reader::new(self);
        r.free = false;
        r.size.set(Some(a.kind.side()));
        let coords: Vec<Poly> = (0..n as u32).map(|k| Poly::var(COORD + k)).collect();
        let Some((v, arg)) = maps::element(&r, &a.kind, &coords) else { return Ok(None) };
        let mut env = Env::new();
        if let [one] = letters.as_slice() {
            env.insert(one.clone(), Letter { value: v, arg });
        } else {
            if letters.len() != v.items.len() {
                return Ok(None);
            }
            for (l, p) in letters.iter().zip(&v.items) {
                env.insert(l.clone(), Letter { value: Value::num(p.clone()), arg: None });
            }
        }
        // 多項式の変数は、束縛する字として使える
        if let (Kind::Poly(t, _), false) = (a.kind.shape(), letters.len() > 1) {
            env.entry(t.clone()).or_insert(Letter { value: Value::num(Poly::var(r.var(t))), arg: None });
        }
        let (mut rows, mut right) = (Vec::new(), Vec::new());
        for (x, y) in &equations {
            let d = match r.text(x, &env).and_then(|p| p.plus(r.text(y, &env)?, true)) {
                Ok(d) => d,
                Err(Halt::Rough(_)) => return Ok(None),
                Err(e) => return if super::worded_space(t) || arg.is_some() { Err(e.text()) } else { Ok(None) },
            };
            for p in d.items.iter().flat_map(|p| p.split(&|v| v < COORD).into_values()) {
                let mut row = vec![Rat::ZERO; n];
                let mut constant = Rat::ZERO;
                for (m, x) in &p.0 {
                    let x = a.field.reduce(*x).ok_or("分母が 0 になる係数があります")?;
                    match m.as_slice() {
                        [] => constant = x,
                        [(v, 1)] => row[(v - COORD) as usize] = x,
                        _ if x.is_zero() => {}
                        _ => return Ok(None),
                    }
                }
                rows.push(row);
                right.push(fieldnum::elimination::Arith::neg(&a.field, &constant));
            }
        }
        let f = a.field;
        let span = big(big(Span::vanishing(&f, &rows, n))?.meet(&f, &a.span))?;
        let mut out = a.with(span);
        // 共役の入った条件は、ℂ の上の部分空間にならないことがある
        out.complex = a.complex && big(out.turns())?;
        if right.iter().all(|x| x.is_zero()) {
            return Ok(Some(out));
        }
        if !a.is_whole() {
            return Ok(None);
        }
        let s = big(solve(&f, &Grid::new(rows.len(), n, rows.concat()), &Grid::new(right.len(), 1, right)))?;
        match s.particular {
            // 空集合は、空間ではない
            None => Ok(None),
            Some(x) => moved(out, Some(x.a)).map(Some),
        }
    }

    /// 線型写像の文: 写像の名前・行列の式・合成 $S\circ T$（写像も行列でもなければ None）
    pub fn operator(&self, text: &str) -> Read<Operator> {
        let t = tidy(text);
        if let Some(inner) = unwrapped(&t) {
            return self.operator(&inner);
        }
        let parts = cuts(&t, &['∘']);
        if parts.len() > 1 {
            let mut out: Option<Operator> = None;
            for (_, p) in &parts {
                let Some(b) = self.operator(p)? else { return Ok(None) };
                out = Some(match out {
                    None => b,
                    Some(a) => {
                        if a.linear.from.dim() != b.linear.to.dim() {
                            return Err(format!("{} は合成できません（終域と始域が違う）", plain(&t)));
                        }
                        let matrix = big(times(&a.linear.field, &a.linear.matrix, &b.linear.matrix))?;
                        Operator { linear: Linear { matrix, to: a.linear.to, ..b.linear }, domain: b.domain, target: a.target }
                    }
                });
            }
            return Ok(out);
        }
        // Λ^k T
        if let Some((k, rest)) = t.strip_prefix("{Lambda}^").and_then(argument) {
            let Some(o) = self.operator(&rest)? else { return Ok(None) };
            let k = self.whole_number(&k)?;
            if !o.free() || o.linear.from.is_complex() {
                return Err("Λᵏ は、ℝⁿ・ℝᵐ の間の写像か、実数の行列に付けてください".into());
            }
            let l = o.linear;
            let size = |n: usize| Kind::Wedge(Box::new(Kind::Tuple(n)), k).dim();
            if l.matrix.rows.max(l.matrix.cols) > 12 || size(l.matrix.rows) * size(l.matrix.cols) > 4000 {
                return Err(BIG.into());
            }
            let ring = super::Checked::new(l.field);
            let a = fieldnum::exterior::Matrix::new((0..l.matrix.rows).map(|i| l.matrix.row(i).to_vec()).collect(), l.matrix.cols);
            let c = big(ring.done(fieldnum::exterior::compound(&ring, &a, k, 4000)))?;
            let matrix = Grid::new(c.rows.len(), c.cols, c.rows.concat());
            return Ok(Some(Operator::plain(Linear { field: l.field, from: Kind::Wedge(Box::new(l.from), k), to: Kind::Wedge(Box::new(l.to), k), matrix })));
        }
        if let Some(name) = named_text(&t) {
            if self.params.contains_key(&name) && !self.known(&name) {
                return Ok(None);
            }
            if let Some(m) = self.map(&name)? {
                return match m.read_linear(self) {
                    Ok(l) => Ok(Some(Operator { linear: l.clone(), domain: (!m.from.is_whole()).then(|| m.from.clone()), target: (!m.to.is_whole()).then(|| m.to.clone()) })),
                    Err(e) => Err(format!("{} は、{}", shown_name(&name), e.text())),
                };
            }
        }
        // 行列の式（写像の名前は、その行列）。大きさの分からない I は、使っている写像・行列に合わせる
        let mut r = Reader::new(self);
        r.free = false;
        let mut used: Option<std::rc::Rc<maps::Map>> = None;
        for w in super::words(&t) {
            if let Some(m) = if self.is_map(&w) || self.function(&w).is_some() { self.map(&w)? } else { None } {
                r.size.set(Some(m.from.kind.side()));
                used = Some(m);
            } else if let Some(g) = self.constant(&w).and_then(|c| r.text(&c, &Env::new()).ok()).and_then(|v| v.grid()).filter(|g| g.cols > 1) {
                r.size.set(Some(g.rows));
            }
        }
        let v = match r.text(&t, &Env::new()) {
            Ok(v) => v,
            Err(Halt::Cannot(_)) if used.is_none() && super::words(&t).iter().any(|w| !self.known(w) && !self.params.contains_key(w)) => return Ok(None),
            // 虚部 Im(sin a) など
            Err(Halt::Rough(_)) if used.is_none() && !t.contains('⟦') && !super::words(&t).iter().any(|w| self.constant(w).is_some_and(|c| c.contains('⟦'))) => return Ok(None),
            Err(e) => return Err(e.text()),
        };
        // 点や数は、写像ではない（1 列の行列と書いたものは写像）
        if matches!(v.shape, Shape::Vec(_)) && used.is_none() && !t.contains('⟦') && !super::words(&t).iter().any(|w| self.constant(w).is_some_and(|c| c.contains('⟦'))) {
            return Ok(None);
        }
        if v.shape == Shape::Num && used.is_none() && !t.contains('⟦') {
            return Ok(None);
        }
        // 複素数の成分の行列は、ℂⁿ → ℂᵐ
        let complex = v.is_complex() || used.as_ref().is_some_and(|m| m.from.complex && m.read_linear(self).as_ref().is_ok_and(Linear::over_c));
        let g = if complex { v.doubled() } else { v.grid() }.ok_or("行列の成分は、数にしてください")?;
        let (from, to) = match &used {
            Some(m) if m.from.kind.dim() == g.cols && m.to.kind.dim() == g.rows => (m.from.kind.clone(), m.to.kind.clone()),
            _ if complex => (Kind::Tuple(g.cols / 2).complexified(), Kind::Tuple(g.rows / 2).complexified()),
            _ => (Kind::Tuple(g.cols), Kind::Tuple(g.rows)),
        };
        Ok(Some(Operator::plain(Linear { field: Field(None), from, to, matrix: g })))
    }

    /// 自分で決めた空間 $V=(\mathbb R_{>0},\oplus,\odot)$ の次元
    pub(super) fn custom_dim(&self, text: &str) -> Result<Option<usize>, String> {
        let Some(name) = named_text(&unwrapped(text).unwrap_or_else(|| text.to_string())) else { return Ok(None) };
        let (Some(o), true) = (&self.custom, self.constant(&name).is_some_and(|t| t.contains(",⊕,⊙)"))) else { return Ok(None) };
        match super::custom::examine(o, self.params).1 {
            Some((n, _)) => Ok(Some(n)),
            None => Err(format!("{} は、法則が全部は確かめられないので、次元を言えません（{0} の行を見てください）", shown_name(&name))),
        }
    }

    /// 基底の文 `((1,1),(1,-1))`・`(1,t,t^2)`・名前・列が基底の行列。`kind` の空間での座標
    pub fn basis(&self, text: &str, field: Field, kind: &Kind) -> Result<Vec<Vec<Rat>>, String> {
        let t = tidy(text);
        let named = named_text(&t);
        let source = match &named {
            Some(n) => match self.constant(n) {
                Some(s) => s,
                // 標準の基底 E・𝓔
                None if matches!(n.as_str(), "E" | "cal_E" | "cal_S") => return Ok(Space::whole(field, kind.clone()).rows()),
                None => return Err(format!("基底 {} が決まっていません（{0} = ((1, 1), (1, −1)) のような行を足してください）", shown_name(n))),
            },
            None => t.clone(),
        };
        if let Some(n) = named_text(&source).filter(|n| self.constant(n).is_some()) {
            let _ = n;
            return self.basis(&source, field, kind);
        }
        let cs: Vec<char> = source.chars().collect();
        let list = matches!(cs.first(), Some('(' | '[' | '⦃')) && matching(&cs, 0) == Some(cs.len() - 1);
        let r = Reader::new(self);
        r.size.set(Some(kind.side()));
        // 商 V/U の基底 ([v_1],[v_2]) の、代表の元
        let source = source.replace("@gauss", "");
        let cs: Vec<char> = source.chars().collect();
        let bare = |t: &str| t.trim().strip_prefix('[').and_then(|t| t.strip_suffix(']')).filter(|_| list).unwrap_or(t).to_string();
        let coords = |v: &Value| -> Result<Vec<Rat>, String> { big(numbers(&r, kind, v)?.into_iter().map(|x| field.reduce(x)).collect::<Option<Vec<_>>>()) };
        if list {
            let inner: String = cs[1..cs.len() - 1].iter().collect();
            let parts = split_args(&inner).unwrap_or_default();
            // 1 次元の空間の基底 (3)、多項式の基底 (1,t,t²)、組の並び
            return parts.iter().map(|p| coords(&r.text(&bare(&p.text), &Env::new()).map_err(Halt::text)?)).collect();
        }
        let v = r.text(&source, &Env::new()).map_err(Halt::text)?;
        let Shape::Mat(rows, cols) = v.shape else { return Err(format!("{} を、基底の並びとして読めません", plain(text))) };
        (0..cols).map(|j| coords(&Value { shape: if rows == 1 { Shape::Num } else { Shape::Vec(rows) }, items: (0..rows).map(|i| v.items[i * cols + j].clone()).collect() })).collect()
    }
}

/// 元の座標（数だけ）
pub(super) fn numbers(r: &Reader, kind: &Kind, v: &Value) -> Result<Vec<Rat>, String> {
    let c = maps::coordinates(r, kind, v).ok_or_else(|| format!("{} は、{} の元ではありません", say::value_text(r, v), say::kind_text(kind, Field(None))))?;
    c.iter().map(Poly::number).collect::<Option<_>>().ok_or_else(|| format!("{} に、決まっていない文字があります", say::value_text(r, v)))
}

/// 平行移動を付ける（基底で割った余りにそろえる）
pub(super) fn moved(s: Space, shift: Option<Vec<Rat>>) -> Result<Space, String> {
    let shift = match shift {
        None => None,
        Some(v) => Some(big(s.span.residue(&s.field, &v))?).filter(|v| v.iter().any(|x| !x.is_zero())),
    };
    Ok(Space { shift, ..s })
}

/// 平行移動した空間どうしの共通部分
fn affine_meet(a: &Space, b: &Space) -> Read<Space> {
    let f = a.field;
    let n = a.kind.dim();
    let mut rows = Vec::new();
    let mut right = Vec::new();
    for s in [a, b] {
        for w in big(s.span.annihilator(&f))?.basis {
            let v = s.shift.clone().unwrap_or_else(|| vec![Rat::ZERO; n]);
            right.push(big(fieldnum::subspace::apply(&f, &Grid::new(1, n, w.clone()), &v))?[0]);
            rows.push(w);
        }
    }
    let out = a.with(big(a.span.meet(&f, &b.span))?);
    if rows.is_empty() {
        return Ok(Some(out));
    }
    let s = big(solve(&f, &Grid::new(rows.len(), n, rows.concat()), &Grid::new(right.len(), 1, right)))?;
    match s.particular {
        None => Err("共通部分は空集合です".into()),
        Some(x) => moved(out, Some(x.a)).map(Some),
    }
}
