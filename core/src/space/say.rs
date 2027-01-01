//! 空間と写像の行の答えの文と、図の中身（文書 37 の LN5）。図を描くのは `views/subspaces/spaces.rs`。

use fieldnum::trees::CollectTree as _;
use fieldnum::elimination::Arith;
use fieldnum::multilinear::{Poly, Rat};
use fieldnum::subspace::{relations, Span};

use super::element::{Env, Halt, Letter, Reader, Shape, Value, COORD, UNIT};
use super::maps::{self, Fault, Map};
use super::read::{big, cuts, unwrapped};
use super::{definition, named_text, plain, shown_name, tidy, unify, words, Def, Field, Kind, Space, World};
use crate::views::{split_args, split_outside};

/// 行の答え
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub kind: String,
    /// 答えが次元（数 1 つ）の行の、その数
    pub number: Option<usize>,
    pub notes: Vec<String>,
    /// この行が決める名前
    pub defines: Option<String>,
    /// 使ったスライダーと定義
    pub uses: Vec<String>,
    pub picture: Option<Picture>,
}

/// 平面・空間の部分空間 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Flat {
    pub dims: usize,
    pub basis: Vec<Vec<f64>>,
    pub shift: Vec<f64>,
    pub label: String,
    /// 答えの空間か（材料なら偽）
    pub answer: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Picture {
    /// 部分空間と、その材料
    Flats(Vec<Flat>),
    /// 商 V/U: U に平行な層（V の中の、U の外の向き `across` へずらす）
    Layers { flat: Flat, across: Vec<Vec<f64>> },
    /// 線型写像（行の順の行列）。始域の、核に平行な層が、像の 1 点に写る
    Map { name: String, from: usize, to: usize, matrix: Vec<f64>, kernel: Vec<Vec<f64>>, image: Vec<Vec<f64>> },
    /// 多項式の並び（係数、次数の低い順）と名前
    Polys(Vec<(Vec<f64>, String)>),
    /// 1 次関係: ベクトルと、係数の空間の基底
    Chain { vectors: Vec<Vec<f64>>, basis: Vec<Vec<f64>> },
}

const DIGITS: [&str; 2] = ["₀₁₂₃₄₅₆₇₈₉", "⁰¹²³⁴⁵⁶⁷⁸⁹"];

fn small(n: usize, up: bool) -> String {
    n.to_string().bytes().filter_map(|b| DIGITS[usize::from(up)].chars().nth(usize::from(b - b'0'))).collect()
}

pub(super) fn number(r: &Rat) -> String {
    let n = r.n.to_string().replace('-', "−");
    if r.d == 1 { n } else { format!("{n}/{}", r.d) }
}

/// 全体の空間の名前
pub(super) fn kind_text(k: &Kind, f: Field) -> String {
    let real = f.0.map_or("ℝ".to_string(), |p| format!("𝔽{}", small(p as usize, false)));
    match k {
        Kind::Null => "{0}".into(),
        Kind::Tuple(1) => real,
        Kind::Tuple(n) => format!("{real}{}", small(*n, true)),
        Kind::Poly(t, n) => format!("{real}[{t}]（{n} 次以下）"),
        Kind::Matrix(r, c) => format!("{r}×{c} の行列の空間"),
        Kind::Complex(k) => match &**k {
            Kind::Matrix(r, c) => format!("{r}×{c} の複素行列の空間"),
            k => kind_text(k, f).replace('ℝ', "ℂ"),
        },
        Kind::Wedge(b, k) => format!("Λ{}({})", small(*k, true), kind_text(b, f)),
        Kind::Tensor(a, b) => format!("{} ⊗ {}", kind_text(a, f), kind_text(b, f)),
        Kind::Dual(b) => format!("({})*", kind_text(b, f)),
        Kind::Hom(a, b) => format!("Hom({}, {})", kind_text(a, f), kind_text(b, f)),
    }
}

pub(super) fn space_name(s: &Space) -> String {
    if let Some(n) = &s.over {
        // 商は「上 / 下」で（ℝ²/span{(1, 1)}）
        return format!("{}/{}", space_name(&above(s)), basis_text(&Space { span: n.clone(), ..above(s) }));
    }
    if s.is_whole() { kind_text(&s.kind, s.field) } else { basis_text(s) }
}

/// 商 V/N の V（商でなければ、そのまま）
fn above(s: &Space) -> Space {
    Space { over: None, ..s.clone() }
}

/// 多項式の文（変数の次数の大きい順）
fn poly_text(r: &Reader, p: &Poly) -> String {
    let mut terms: Vec<(Vec<(u32, u32)>, Rat)> = p.0.iter().map(|(m, x)| (m.clone(), *x)).collect();
    terms.sort_by_key(|(m, _)| std::cmp::Reverse(m.iter().filter(|v| v.0 != UNIT).map(|v| v.1).sum::<u32>()));
    let mut out = String::new();
    for (m, x) in terms {
        let letters: String = m.iter().map(|(v, k)| {
            let n = if *v >= COORD { format!("c{}", small((v - COORD) as usize + 1, false)) } else { r.name(*v) };
            if *k == 1 { n } else { format!("{n}{}", small(*k as usize, true)) }
        }).collect();
        let negative = x.n < 0;
        let size = if negative { x.neg() } else { x };
        let body = if letters.is_empty() { number(&size) } else if size == Rat::ONE { letters } else if size.d == 1 { format!("{}{letters}", number(&size)) } else { format!("({}){letters}", number(&size)) };
        out.push_str(match (out.is_empty(), negative) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
        out.push_str(&body);
    }
    if out.is_empty() { "0".into() } else { out }
}

pub(super) fn value_text(r: &Reader, v: &Value) -> String {
    let t: Vec<String> = v.items.iter().map(|p| poly_text(r, p)).collect();
    match v.shape {
        Shape::Num => t[0].clone(),
        Shape::Vec(_) => format!("({})", t.join(", ")),
        Shape::Mat(_, c) => format!("[{}]", t.chunks(c).map(|r| r.join(" ")).collect::<Vec<_>>().join("; ")),
    }
}

/// 座標から、元の文
pub(super) fn element_text(k: &Kind, v: &[Rat]) -> String {
    let list = |v: &[Rat]| format!("({})", v.iter().map(number).collect::<Vec<_>>().join(", "));
    match k.shape() {
        Kind::Wedge(_, _) | Kind::Tensor(..) | Kind::Dual(_) | Kind::Hom(..) | Kind::Null => list(v),
        _ => {
            let params = Default::default();
            let w = World::new(Vec::new(), &params);
            let r = Reader::new(&w);
            let c: Vec<Poly> = v.iter().map(|x| Poly::constant(*x)).collect();
            maps::element(&r, k, &c).map_or_else(|| list(v), |(v, _)| value_text(&r, &v))
        }
    }
}

/// 基底の 1 本を、分母を払って整数の比に（𝔽ₚ ではそのまま）
pub(super) fn cleared(b: &[Rat], f: Field) -> Vec<Rat> {
    let gcd = |mut a: i128, mut b: i128| { while b != 0 { (a, b) = (b, a % b); } a.abs().max(1) };
    let lcm = b.iter().try_fold(1i128, |m, x| (m / gcd(m, x.d)).checked_mul(x.d));
    match (f.0, lcm.map(Rat::int)) {
        (None, Some(k)) => b.iter().map(|x| x.mul(k)).collect::<Option<_>>().unwrap_or_else(|| b.to_vec()),
        _ => b.to_vec(),
    }
}

/// `(2, 1, 0) + span{(1, −1, −1)}`
pub(super) fn basis_text(s: &Space) -> String {
    let base = if s.span.basis.is_empty() { "{0}".to_string() } else { format!("span{}{{{}}}", if s.kind.is_complex() { if s.complex { "_ℂ" } else { "_ℝ" } } else { "" }, s.rows().iter().map(|b| element_text(&s.kind, &cleared(b, s.field))).collect::<Vec<_>>().join(", ")) };
    match &s.shift {
        None => base,
        Some(v) if s.span.basis.is_empty() => format!("{{{}}}", element_text(&s.kind, v)),
        Some(v) => format!("{} + {base}", element_text(&s.kind, v)),
    }
}

fn floats(v: &[Rat]) -> Vec<f64> {
    v.iter().map(|x| x.value()).collect()
}

pub(super) fn flat(s: &Space, label: &str, answer: bool) -> Option<Flat> {
    let Kind::Tuple(dims @ 1..=3) = s.kind else { return None };
    (s.field.0.is_none() && s.over.is_none()).then(|| Flat {
        dims,
        basis: s.span.basis.iter().map(|b| floats(b)).collect(),
        shift: s.shift.as_ref().map_or(vec![0.0; dims], |v| floats(v)),
        label: label.into(),
        answer,
    })
}

/// 多項式の空間の基底のグラフ
fn graphs(s: &Space) -> Option<Picture> {
    let Kind::Poly(..) = s.kind else { return None };
    if s.field.0.is_some() || !s.plain() || s.span.basis.is_empty() || s.span.basis.len() > 8 {
        return None;
    }
    Some(Picture::Polys(s.span.basis.iter().map(|b| (floats(b), element_text(&s.kind, b))).collect()))
}

/// 直和でない ⊕ の誤りか（真偽の行では、偽の理由にする）
fn not_direct(e: &str) -> bool {
    e.contains("直和ではありません")
}

const RELATIONS: &[char] = &['=', '≠', '⊆', '⊂', '⊊', '⊇', '⊃', '⊋', '∈', '∉', '∋', '≃', '≅'];

impl World<'_> {
    /// 多項式・行列などの空間の写像（今までの道に渡せないもの）を使っているか
    fn odd(&self, t: &str) -> bool {
        words(t).iter().any(|w| self.declared.get(w).is_some_and(|d| d.spacey() && [&d.from, &d.to].iter().any(|s| self.strict(s))))
    }

    pub(super) fn uses(&self, line: &str) -> Vec<String> {
        self.reach(line).into_iter().collect()
    }

    fn answer(&self, line: &str, kind: String) -> Shown {
        Shown { kind, uses: self.uses(line), ..Default::default() }
    }

    /// 行の答え（この機能の行でなければ None）
    pub(super) fn row(&self, line: &str) -> Result<Option<Shown>, String> {
        if let Some((name, d)) = maps::declaration(line) {
            let d = self.declared.get(&name).filter(|k| k.rule == d.rule).cloned().unwrap_or(d);
            return if d.spacey() { self.map_row(line, &name, &d).map(Some) } else { Ok(None) };
        }
        let t = tidy(line);
        if let Some(rest) = t.strip_prefix("@spaceall").and_then(unwrapped_fields) {
            return self.statement(line, &rest).map(Some);
        }
        if let Some(parts) = self.moving(&t) {
            return self.statement(line, &parts).map(Some);
        }
        if let Some(rest) = t.strip_prefix("{relations}") {
            return self.chain(line, rest).map(Some);
        }
        if t.contains('⟂') {
            if let Some(out) = self.upright(line, &t)? {
                return Ok(Some(out));
            }
        }
        if self.planar(&t) {
            return Ok(None);
        }
        // 規則の行 D(p)=p'（宣言 D:V→W は別の行）
        if let Some((name, Def::Function(..))) = definition(&t) {
            if let Some(d) = self.declared.get(&name).filter(|d| d.spacey() && d.rule.is_empty()) {
                if self.function(&name).is_some_and(|f| t.ends_with(&f.1)) {
                    return self.map_row(line, &name, d).map(Some);
                }
            }
        }
        let sides = cuts(&t, RELATIONS);
        if sides.len() < 2 {
            return self.value_row(line, &t);
        }
        if let Some((name, Def::Value(right))) = definition(&t) {
            if self.constant(&name).as_deref() == Some(&right) {
                return self.definition_row(line, &name, &right);
            }
        }
        super::COMPARED.with(|c| c.set(true));
        let out = self.relation(line, &sides);
        super::COMPARED.with(|c| c.set(false));
        out
    }

    fn definition_row(&self, line: &str, name: &str, right: &str) -> Result<Option<Shown>, String> {
        let big_space = matches!(self.standard_size(right), Some(n) if n > 3);
        // ℂ² の中の 1 次の条件の集合（今までの図は、実数の座標だけ）
        let complex = right.starts_with('⦃') && right.contains('ℂ') && self.space(right).is_ok_and(|s| s.is_some_and(|s| s.kind.is_complex()));
        if !complex && (self.ordinary(right) || !(self.strict(right) || big_space)) {
            return Ok(None);
        }
        let Some(s) = self.space(right)? else {
            let odd = right.starts_with('⦃') && ["{polys}", "{vec_F}_"].iter().any(|w| right.contains(w));
            return if odd { Err(format!("{} は、1 次の等式だけで決まる集合ではないので、部分空間として読めません", shown_name(name))) } else { Ok(None) };
        };
        // 平面・空間の部分空間は、張る空間の行の図（`values` が書き直す）。行列の集合は、今までの行（次元は注で）
        if matches!(s.kind, Kind::Tuple(2 | 3)) && s.field.0.is_none() && s.plain() {
            return Ok(None);
        }
        let mut out = self.described(line, &s, &shown_name(name), right);
        out.defines = Some(name.into());
        Ok(Some(out))
    }

    /// `ℝ^(n)` の n
    fn standard_size(&self, t: &str) -> Option<usize> {
        (t.starts_with("ℝ^(") || t.starts_with("ℂ^(")).then(|| self.space(t).ok().flatten().map(|s| s.kind.dim())).flatten()
    }

    /// 空間 1 つの説明
    fn described(&self, line: &str, s: &Space, name: &str, text: &str) -> Shown {
        let place = kind_text(&s.kind, s.field);
        let same = plain(text) == name;
        let head = if same || matches!(text.chars().next(), Some('⦃')) { name.to_string() } else { format!("{name} = {}", plain(text)) };
        let kind = if s.over.is_some() {
            format!("商空間 {head}（{} 次元）", s.dim())
        } else if s.is_whole() {
            if head == place || head.contains(&format!("= {place}")) || matches!(s.kind, Kind::Wedge(..) | Kind::Tensor(..) | Kind::Dual(_) | Kind::Hom(..)) { format!("{head}（{} 次元の空間）", s.dim()) } else { format!("{head} = {place} の全体（{} 次元）", s.dim()) }
        } else if s.shift.is_some() {
            format!("{head} = {}（{} 次元の部分空間を平行に動かしたもの。0 を通らないので、部分空間ではない）", basis_text(s), s.dim())
        } else {
            format!("{head} = {}（{} 次元、{place} の中）", basis_text(s), s.dim())
        };
        let mut out = self.answer(line, kind);
        out.notes.extend(scalar_note(s));
        // 体 𝔽₇ だけの行: 逆元の一覧
        if let (true, Kind::Tuple(1), Some(p)) = (s.is_whole(), &s.kind, s.field.0) {
            out.notes.extend(crate::rings::inverses(&crate::rings::ring::Ring::modulo(p as u64)));
        }
        if s.is_whole() && !matches!(s.kind, Kind::Tuple(_) | Kind::Wedge(..) | Kind::Tensor(..) | Kind::Dual(_) | Kind::Hom(..)) && s.dim() <= 9 {
            out.notes.push(format!("基底: {}", s.rows().iter().map(|b| element_text(&s.kind, &cleared(b, s.field))).collect::<Vec<_>>().join("、")));
        }
        if let Kind::Dual(_) = s.kind {
            out.notes.push("双対空間は、1 次式 V → ℝ の全体。次元は V と同じ".into());
        }
        if let Kind::Wedge(b, k) = &s.kind {
            out.notes.push(format!("{} 個から {k} 個を選ぶ組の数だけ、基底 e_i ∧ … があります", b.dim()));
        }
        out.picture = graphs(s);
        out
    }

    /// 関係の記号の無い行: 空間・次元・元の値
    fn value_row(&self, line: &str, t: &str) -> Result<Option<Shown>, String> {
        if let Some(x) = t.strip_prefix("@dim") {
            if self.ordinary(x) {
                return Ok(None);
            }
            if let Some(n) = self.custom_dim(x)? {
                return Ok(Some(Shown { number: Some(n), ..self.answer(line, format!("dim {} = {n}", plain(x))) }));
            }
            if super::read::cuts(t, &['+', '-']).len() == 1 {
                let Some(s) = self.space(x)? else {
                    let set = x.contains('⦃') || named_text(&unwrapped(x).unwrap_or_else(|| x.to_string())).and_then(|n| self.constant(&n)).is_some_and(|t| t.starts_with('⦃'));
                    return if set { Err(format!("{} は、部分空間として読めません（1 次の等式だけで決まる集合の次元を計算します）", plain(x))) } else { Ok(None) };
                };
                let inner = unwrapped(x).unwrap_or_else(|| x.to_string());
                let mut out = self.answer(line, format!("{} = {}", dim_text(&inner), s.dim()));
                out.number = Some(s.dim());
                out.notes.extend(scalar_note(&s));
                self.explain_dims(&inner, &s, &mut out);
                self.draw(&inner, &s, &mut out);
                return Ok(Some(out));
            }
        }
        if let Some(out) = self.dual_row(line, t)? {
            return Ok(Some(out));
        }
        if let Some(rest) = t.strip_prefix("{extend}") {
            return self.extended(line, rest).map(Some);
        }
        if let Some(out) = self.matrix_row(line, t)? {
            return Ok(Some(out));
        }
        if let Some(out) = self.wedge_row(line, t)? {
            return Ok(Some(out));
        }
        let complex = || named_text(t).and_then(|n| self.constant(&n)).is_some_and(|c| c.starts_with('⦃') && c.contains('ℂ') && self.space(&c).is_ok_and(|s| s.is_some_and(|s| s.kind.is_complex())));
        let own = self.strict(t) || complex() || t.contains(['/', '⊕', '⟂']) || t.starts_with("Im") && !self.ordinary(t) || t.contains("^(-1)(") || matches!(self.standard_size(t), Some(n) if n > 3);
        if self.ordinary(t) || !own {
            return Ok(None);
        }
        if let Some(n) = named_text(t) {
            // 名前だけの行: 平面・空間の部分空間は、張る空間の図で（`values`）
            let Some(s) = self.named(&n)? else { return Ok(None) };
            if matches!(s.kind, Kind::Tuple(2 | 3)) && s.field.0.is_none() && s.plain() {
                return Ok(None);
            }
        }
        let s = match self.space(t) {
            Ok(Some(s)) => s,
            // 元の値 D(t^3)
            Ok(None) => return Ok(self.element_row(line, t)),
            Err(e) => return Err(e),
        };
        let mut out = self.described(line, &s, &plain(t), t);
        self.explain_dims(t, &s, &mut out);
        self.draw(t, &s, &mut out);
        Ok(Some(out))
    }

    /// 自分で決めた演算の行 `x⊕y=xy`
    pub(super) fn operation_row(&self, line: &str) -> Option<Shown> {
        let c = self.custom.as_ref()?.declares(line)?;
        let mut out = self.answer(line, format!("{} {c} の定義", if c == '⊕' { "和" } else { "定数倍" }));
        out.defines = Some(c.to_string());
        out.uses = self.custom_names();
        let mut rule = plain(&tidy(line)).replace(c, &format!(" {c} ")).replacen('=', " = ", 1);
        // x^(a) → x^a
        for a in ('a'..='z').filter(|a| line.contains(&format!("^({a})"))) {
            rule = rule.replace(&format!("^({a})"), &format!("^{a}"));
        }
        out.notes.push(rule);
        Some(out)
    }

    /// 双対基底 $\mathcal B^*$
    fn dual_row(&self, line: &str, t: &str) -> Result<Option<Shown>, String> {
        let Some(name) = t.strip_suffix("^(∗)").and_then(named_text) else { return Ok(None) };
        let Some(text) = self.constant(&name).filter(|t| t.starts_with(['(', '[', '⦃']) && !t.contains(['∣', '∈'])) else { return Ok(None) };
        let inner = text.trim_start_matches(['⦃', '[']).trim_end_matches(['⦄', ']']).to_string();
        let inner = super::read::strip(&inner).unwrap_or(inner);
        // 組の並びか、多項式の並びだけ（1 本のベクトル (1,2) の共役転置は、今までの読み）
        let Ok(Some(s)) = self.space(&format!("@span({inner})")) else { return Ok(None) };
        if matches!(s.kind, Kind::Tuple(1)) || !s.is_whole() {
            return Ok(None);
        }
        if s.kind.is_complex() {
            return Err("複素の空間の双対基底は、まだ計算できません".into());
        }
        let b = self.basis(&text, s.field, &s.kind)?;
        let Some(d) = big(fieldnum::subspace::dual_basis(&s.field, &b))? else { return Ok(None) };
        let names: Vec<String> = match &s.kind {
            Kind::Tuple(n) if *n <= 3 => ["x", "y", "z"][..*n].iter().map(|t| t.to_string()).collect(),
            Kind::Poly(..) => (0..s.kind.dim()).map(|k| format!("c{}", small(k, false))).collect(),
            k => (1..=k.dim()).map(|k| format!("x{}", small(k, false))).collect(),
        };
        let form = |row: &[Rat]| linear_form(row, &names);
        let n = shown_name(&name);
        let mut out = self.answer(line, format!("{n} の双対基底（bᵢ*(bⱼ) は、i = j なら 1、違えば 0）"));
        let of = match &s.kind {
            Kind::Poly(t, k) => (0..=*k).map(|k| match k { 0 => "c₀".to_string(), 1 => format!("c₁{t}"), k => format!("c{}{t}{}", small(k, false), small(k, true)) }).collect::<Vec<_>>().join(" + "),
            _ => format!("({})", names.join(", ")),
        };
        out.notes.push(format!("v = {of} に対して"));
        out.notes.extend(d.iter().enumerate().map(|(k, row)| format!("b{}*(v) = {}", small(k + 1, false), form(row))));
        Ok(Some(out))
    }

    /// 基底の延長 `{extend}(v_1,v_2)`
    fn extended(&self, line: &str, rest: &str) -> Result<Shown, String> {
        let args = unwrapped_fields_by(rest, ',').ok_or("extend(v₁, v₂, …) の形で、独立なベクトルを並べてください")?;
        let s = self.space(&format!("@span({})", args.join(",")))?.ok_or("ベクトルを並べてください")?;
        if s.dim() < args.len() {
            return Err(format!("並べた {} 本は 1 次従属なので、基底に延ばせません（張る空間は {} 次元）", args.len(), s.dim()));
        }
        if s.kind.is_complex() {
            return Err("複素の空間の基底の延長は、まだ計算できません".into());
        }
        let whole = Space::whole(s.field, s.kind.clone());
        let more = big(s.span.extend(&s.field, &whole.span))?;
        let text = |v: &[Rat]| element_text(&s.kind, v);
        let mut out = self.answer(line, if more.is_empty() { format!("もう {} の基底です", kind_text(&s.kind, s.field)) } else { format!("{} の基底への延長: {} を足す", kind_text(&s.kind, s.field), more.iter().map(|v| text(v)).collect::<Vec<_>>().join("、")) });
        out.notes.push(format!("基底: {}", args.iter().map(|t| plain(t)).chain(more.iter().map(|v| text(v))).collect::<Vec<_>>().join("、")));
        let one = |v: &[Rat], label: String, answer: bool| flat(&Space { span: Span::of(&s.field, &[v.to_vec()], s.kind.dim())?, ..whole.clone() }, &label, answer);
        let mut flats: Vec<Flat> = flat(&s, "もとの張る空間", false).into_iter().collect();
        flats.extend(more.iter().filter_map(|v| one(v, text(v), true)));
        if flats.len() > 1 {
            out.picture = Some(Picture::Flats(flats));
        }
        Ok(out)
    }

    /// 表現行列・$\Lambda^kA$ だけの行。図に描ける 2 次・3 次の正方行列は、今までの行列の行で
    fn matrix_row(&self, line: &str, t: &str) -> Result<Option<Shown>, String> {
        if !(t.starts_with("{repr}") || t.starts_with("@class") || t.starts_with("{Lambda}^") || t.starts_with('[')) || t.starts_with("{Lambda}^") && self.space(t).is_ok_and(|s| s.is_some()) {
            return Ok(None);
        }
        let Some(new) = self.values(t)? else { return Ok(None) };
        let r = Reader::new(self);
        let Ok(v) = r.text(&new, &Env::new()) else { return Ok(None) };
        Ok(match v.shape {
            Shape::Mat(a, b) if a == b && a <= 3 => None,
            Shape::Vec(2 | 3) => None,
            _ => Some(self.answer(line, format!("{} = {}", matrix_name(t), value_text(&r, &v)))),
        })
    }

    /// 書き直した行（表現行列）の読み方
    pub(super) fn reading(&self, line: &str) -> Option<String> {
        let t = tidy(line);
        let at = t.find("{repr}").map(|k| k + 6).or_else(|| t.find("@class").map(|k| k + 6))?;
        let cs: Vec<char> = t[at..].chars().collect();
        let end = crate::views::matching(&cs, 0)?;
        let args: Vec<String> = split_args(&cs[1..end].iter().collect::<String>())?.into_iter().map(|a| a.text).collect();
        let x = args.first()?;
        let map = self.operator(x).ok().flatten().is_some();
        let (from, to) = (plain(args.get(1)?), plain(args.last()?));
        let x = plain(x);
        Some(if map { format!("表現行列: j 列目は、{from} の j 番目の元を {x} で写したものの、{to} での座標") } else { format!("{x} を、基底 {from} の 1 次結合で書いた係数") })
    }

    /// 多項式・行列の空間の写像の値 `D(t^3)`
    fn element_row(&self, line: &str, t: &str) -> Option<Shown> {
        if !self.odd(t) {
            return None;
        }
        let r = Reader::new(self);
        let v = r.text(t, &Env::new()).ok()?;
        Some(self.answer(line, format!("{} = {}", plain(t), value_text(&r, &v))))
    }

    /// 次元の公式と、代表の元
    fn explain_dims(&self, t: &str, s: &Space, out: &mut Shown) {
        let t = unwrapped(t).unwrap_or_else(|| t.to_string());
        let part = |mark: &[char]| -> Option<(String, Space, String, Space)> {
            let [(_, a), (_, b)] = <[_; 2]>::try_from(cuts(&t, mark)).ok()?;
            let (x, y) = (self.space(&a).ok()??, self.space(&b).ok()??);
            let (x, y) = unify(&x, &y).ok()?;
            Some((plain(&a), x, plain(&b), y))
        };
        if let Some((a, x, b, y)) = part(&['+', '⊕']).or_else(|| part(&['∩'])).filter(|(_, x, _, y)| x.plain() && y.plain()) {
            let f = x.field;
            if let (Some(sum), Some(meet)) = (x.span.sum(&f, &y.span), x.span.meet(&f, &y.span)) {
                out.notes.push(format!("dim({a} + {b}) = dim {a} + dim {b} − dim({a} ∩ {b}): {} = {} + {} − {}", sum.dim(), x.dim(), y.dim(), meet.dim()));
                if meet.dim() == 0 {
                    out.notes.push(format!("共通部分は 0 だけなので、直和 {a} ⊕ {b}"));
                }
            }
        }
        if let Some((a, x, b, y)) = part(&['/']) {
            out.notes.push(format!("dim({a}/{b}) = dim {a} − dim {b} = {} − {} = {}", x.dim(), y.dim(), s.dim()));
            if let Some(more) = s.over.as_ref().and_then(|u| u.extend(&s.field, &s.span)).filter(|m| !m.is_empty() && m.len() < 9) {
                out.notes.push(format!("商の基底の代表: {}（それぞれに {b} を足した層が、1 つの元）", more.iter().map(|v| element_text(&s.kind, v)).collect::<Vec<_>>().join("、")));
            }
        }
        if s.shift.is_none() && s.over.is_none() && !s.is_whole() && t.starts_with('@') {
            out.notes.push(format!("基底: {}", if s.span.basis.is_empty() { "なし（0 だけ）".into() } else { s.rows().iter().map(|b| element_text(&s.kind, &cleared(b, s.field))).collect::<Vec<_>>().join("、") }));
        }
    }

    /// 空間の式の図: 材料の空間と、答えの空間
    fn draw(&self, t: &str, s: &Space, out: &mut Shown) {
        let t = unwrapped(t).unwrap_or_else(|| t.to_string());
        if let Some(over) = &s.over {
            let below = Space { span: over.clone(), over: None, ..s.clone() };
            let across = over.extend(&s.field, &s.span).unwrap_or_default();
            let name = cuts(&t, &['/']).pop().map(|p| plain(&p.1)).unwrap_or_default();
            out.picture = flat(&below, &name, true).filter(|_| !across.is_empty()).map(|flat| Picture::Layers { flat, across: across.iter().map(|v| floats(v)).collect() });
            return;
        }
        if out.picture.is_some() {
            return;
        }
        let mut flats = Vec::new();
        for (_, p) in cuts(&t, &['+', '⊕', '∩']) {
            if let Ok(Some(x)) = self.space(&p) {
                if let Some(f) = unify(&x, s).ok().and_then(|(x, _)| flat(&x, &plain(&p), false)) {
                    flats.push(f);
                }
            }
        }
        if flats.len() < 2 {
            flats.clear();
        }
        flats.extend(flat(s, &plain(&t), true));
        if flats.last().is_some_and(|f| f.answer) {
            out.picture = Some(Picture::Flats(flats));
        }
    }

    /// $u\wedge v$（4 成分から。3 成分までは、外積として今までの道が答える）
    fn wedge_row(&self, line: &str, t: &str) -> Result<Option<Shown>, String> {
        let parts = cuts(t, &['∧']);
        if parts.len() < 2 {
            return Ok(None);
        }
        let r = Reader::new(self);
        let mut rows = Vec::new();
        for (_, p) in &parts {
            match r.text(p, &Env::new()).ok().and_then(|v| matches!(v.shape, Shape::Vec(n) if n > 3).then(|| v.items.iter().map(Poly::number).collect::<Option<Vec<_>>>()).flatten()) {
                Some(v) => rows.push(v),
                None => return Ok(None),
            }
        }
        let n = rows[0].len();
        if rows.iter().any(|v| v.len() != n) || n > 16 {
            return Err("∧ でつなぐベクトルは、成分の数をそろえてください".into());
        }
        if rows.len() > n {
            return Ok(Some(self.answer(line, format!("{} = 0（{n} 次元の {} 個のベクトルは、いつも従属）", plain(t), rows.len()))));
        }
        let ring = super::Checked::new(Field(None));
        let v = big(ring.done(fieldnum::exterior::product(&ring, &rows)))?;
        let mut out = String::new();
        for (at, c) in &v.terms {
            let size = if c.n < 0 { c.neg() } else { *c };
            out.push_str(match (out.is_empty(), c.n < 0) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
            if size != Rat::ONE {
                out.push_str(&number(&size));
            }
            out.push_str(&at.iter().map(|i| format!("e{}", small(i + 1, false))).collect::<Vec<_>>().join("∧"));
        }
        let mut s = self.answer(line, format!("{} = {}", plain(t), if out.is_empty() { "0（ベクトルは従属）".into() } else { out }));
        s.notes.push(format!("e_i ∧ e_j の係数は、{0} 本を並べた行列の {0} 次の小行列式", rows.len()));
        Ok(Some(s))
    }

    /// 空間・元・数の等式と包含
    /// 1 次の条件で書いた部分空間の名前どうしの和 $U+V$ か
    pub(super) fn summed(&self, t: &str) -> bool {
        let t = unwrapped(t).unwrap_or_else(|| t.to_string());
        let parts = cuts(&t, &['+']);
        parts.len() > 1 && parts.iter().all(|(_, p)| named_text(p).and_then(|n| self.constant(&n)).is_some_and(|c| c.starts_with('⦃')) && self.space(p).is_ok_and(|s| s.is_some_and(|s| s.plain())))
    }

    fn relation(&self, line: &str, sides: &[(char, String)]) -> Result<Option<Shown>, String> {
        let truth = |yes: bool, why: String| { let head = if yes { "成り立つ（真）" } else { "成り立たない（偽）" }; self.answer(line, format!("{head}: {why}")) };
        if sides.len() > 2 {
            return Ok(None);
        }
        let ((_, left), (sign, right)) = (&sides[0], &sides[1]);
        let (sign, left, right) = match sign {
            '⊇' | '⊃' => ('⊆', right, left),
            '⊋' => ('⊊', right, left),
            '∋' => ('∈', right, left),
            '⊂' => ('⊆', left, right),
            '≅' => ('≃', left, right),
            s => (*s, left, right),
        };
        let image = |t: &str| t.starts_with("Im") && matches!(self.space(t), Ok(Some(_)) | Err(_));
        let own = self.strict(left) || self.strict(right) || self.summed(left) || self.summed(right) || image(left) || image(right) || [left, right].iter().any(|t| t.contains(['⊕', '⟂', '≃']) || t.contains("{Hom}") || matches!(sign, '∈' | '∉' | '=') && t.ends_with("^(∗)") && matches!(self.space(t), Ok(Some(_))));
        if !own && sign != '≃' {
            return self.numeric(line, sign, left, right);
        }
        let read = |t: &str| -> Result<Option<Space>, String> {
            match t { "0" | "{vec_0}" => Ok(Some(Space { span: Span::zero(0), ..Space::whole(Field(None), Kind::Null) })), t => self.space(t) }
        };
        if matches!(sign, '∈' | '∉') {
            let Some(s) = self.space(right)? else { return Ok(None) };
            // φ∈V*・T∈Hom(V,W)
            let over = |k: &Kind| if s.kind.is_complex() { k.clone().complexified() } else { k.clone() };
            let ends = match s.kind.shape() { Kind::Dual(a) => Some((over(a), over(&Kind::Tuple(1)))), Kind::Hom(a, b) => Some((over(a), over(b))), _ => None };
            if let Some((from, to)) = ends {
                let (l, place) = (plain(left), format!("{} から {} への線型写像の全体", kind_text(&from, s.field), kind_text(&to, s.field)));
                let (yes, why) = match self.operator(left) {
                    Ok(Some(o)) if o.linear.from == from && o.linear.to == to && o.free() && (!s.complex || o.linear.over_c()) => (true, format!("{l} は {place} の元（線型）")),
                    Ok(Some(o)) if o.linear.from == from && o.linear.to == to && o.free() => (false, format!("{l} は ℝ の上でだけ線型で、ℂ の上では線型でない（{l}(iv) = i{l}(v) にならない）")),
                    Ok(Some(o)) => (false, format!("{l} は {} から {} への写像で、{place} の元ではない", kind_text(&o.linear.from, o.linear.field), kind_text(&o.linear.to, o.linear.field))),
                    Ok(None) => return Err(format!("{l} を、写像として読めません（{l}(x, y) = … のような行を足してください）")),
                    Err(e) if e.contains("線型写像ではありません") => (false, e),
                    Err(e) => return Err(e),
                };
                return Ok(Some(truth(yes == (sign == '∈'), why)));
            }
            // 座標 (x,y,z)∈U は、今までの集合の図
            if words(left).iter().any(|w| !self.known(w) && !self.params.contains_key(w) && !matches!(s.kind.shape(), Kind::Poly(..)) && super::element::Reader::new(self).text(w, &Env::new()).is_ok_and(|v| v.items.iter().any(|p| p.vars().iter().any(|v| *v != UNIT)))) {
                return Ok(None);
            }
            // 種類の違うものは、元でない
            let inside = match self.vector(left, &s) {
                Ok((v, s)) => big(s.has(&v))?,
                Err(e) if e.contains("別の空間") => return Ok(Some(truth(sign == '∉', format!("{} は {} の元ではない（{e}）", plain(left), kind_text(&s.kind, s.field))))),
                Err(e) => return Err(e),
            };
            let why = if inside { self.combination(left, &s).unwrap_or_else(|| format!("{} は {} の元", plain(left), plain(right))) } else { format!("{} は {} の外", plain(left), basis_text(&s)) };
            return Ok(Some(truth(inside == (sign == '∈'), why)));
        }
        let (a, b) = match (read(left), read(right)) {
            (Ok(Some(a)), Ok(Some(b))) => (a, b),
            (Ok(None), Ok(None)) => return self.numeric(line, sign, left, right),
            (Err(e), _) | (_, Err(e)) if not_direct(&e) => return Ok(Some(truth(sign == '≠', "⊕ の両側の共通部分が 0 だけではないので、直和ではない".into()))),
            (Err(e), _) | (_, Err(e)) => return Err(e),
            _ => return self.numeric(line, sign, left, right),
        };
        let (l, r) = (plain(left), plain(right));
        if sign == '≃' {
            let same = a.dim() == b.dim() && a.field == b.field && a.shift.is_none() && b.shift.is_none();
            let mut out = truth(same, format!("dim {} = {}、dim {} = {}{}", bracketed(&l), a.dim(), bracketed(&r), b.dim(), if same { "（次元が同じ空間は同型）" } else { "" }));
            if let Some(t) = self.quotient_map(left, right).filter(|_| same) {
                out.notes.push(t.0);
                out.picture = t.1;
            }
            return Ok(Some(out));
        }
        let (a, b) = match unify(&a, &b) {
            Ok(v) => v,
            // 全体の空間どうし（ℝ² と ℝ³・V* と Hom(ℝ,ℝ)）は、違う空間なら等しくない
            Err(e) if matches!(sign, '=' | '≠') && a.is_whole() && b.is_whole() => return Ok(Some(truth(sign == '≠', e))),
            Err(e) => return Err(e),
        };
        // 商空間の部分空間が {0} か
        if let (Some(q), '=' | '≠') = ([(&a, &b), (&b, &a)].into_iter().find(|(q, z)| q.over.is_some() && z.over.is_none() && z.plain() && z.span.dim() == 0).map(|x| x.0), sign) {
            let zero = q.dim() == 0;
            return Ok(Some(truth(zero == (sign == '='), if zero { "商空間の 0（分母の空間そのもの）だけ".into() } else { format!("{} 次元", q.dim()) })));
        }
        if a.over.is_some() != b.over.is_some() {
            return Err("商空間と部分空間は、= で比べられません（同型なら ≃）".into());
        }
        let inside = |x: &Space, y: &Space| -> Result<bool, String> {
            Ok(big(x.span.inside(&x.field, &y.span))? && big(y.has(x.shift.as_ref().unwrap_or(&vec![Rat::ZERO; x.kind.dim()])))?)
        };
        let equal = a.over == b.over && a.span == b.span && a.shift == b.shift;
        // 片方だけの元
        let outside = |x: &Space, y: &Space, n: &str| -> Option<String> {
            let zero = vec![Rat::ZERO; x.kind.dim()];
            let base = x.shift.clone().unwrap_or(zero);
            let all = std::iter::once(base.clone()).chain(x.span.basis.iter().filter_map(|v| v.iter().zip(&base).map(|(p, q)| x.field.add(p, q)).collect()));
            all.into_iter().find(|v| y.has(v) == Some(false)).map(|v| format!("{} は {n} だけの元", element_text(&x.kind, &v)))
        };
        let differ = outside(&a, &b, &l).or_else(|| outside(&b, &a, &r)).unwrap_or_else(|| "分母の空間が違う".into());
        let size = format!("{} 次元: {}", a.dim(), if a.is_whole() { kind_text(&a.kind, a.field) } else { basis_text(&a) });
        let mut out = match sign {
            '=' | '≠' => truth(equal == (sign == '='), if equal { format!("どちらも {size}") } else { differ }),
            '⊆' => { let yes = inside(&a, &b)?; truth(yes, if yes { format!("{l} の基底は、どれも {r} の元") } else { outside(&a, &b, &l).unwrap_or(differ) }) }
            '⊊' => { let yes = inside(&a, &b)?; truth(yes && !equal, if equal { "2 つは等しい".into() } else if yes { outside(&b, &a, &r).unwrap_or_default() } else { differ }) }
            _ => return Ok(None),
        };
        let mut flats: Vec<Flat> = Vec::new();
        for (t, s, n) in [(left, &a, &l), (right, &b, &r)] {
            let parts = cuts(t, &['+', '⊕', '∩']);
            if parts.len() > 1 {
                flats.extend(parts.iter().filter_map(|(_, p)| self.space(p).ok().flatten().and_then(|x| unify(&x, s).ok()).and_then(|(x, _)| flat(&x, &plain(p), false))));
            } else if !s.is_whole() || a.is_whole() && b.is_whole() {
                flats.extend(flat(s, n, flats.is_empty()));
            }
        }
        if a.kind.dim() > 1 && !flats.is_empty() {
            out.picture = Some(Picture::Flats(flats));
        }
        Ok(Some(out))
    }

    /// 商 V/ker T と Im T の、準同型定理の文と図
    fn quotient_map(&self, left: &str, right: &str) -> Option<(String, Option<Picture>)> {
        let (q, i) = if left.contains('/') { (left, right) } else { (right, left) };
        let (_, k) = cuts(q, &['/']).pop()?;
        let (k, i) = (unwrapped(&k).unwrap_or(k), unwrapped(i).unwrap_or_else(|| i.to_string()));
        let (t, u) = (tidy(k.strip_prefix("@ker")?), tidy(i.strip_prefix("Im")?));
        let bare = |t: &str| unwrapped(t).unwrap_or_else(|| t.to_string());
        if bare(&t) != bare(&u) {
            return None;
        }
        let o = self.operator(&t).ok()??;
        let name = plain(&bare(&t));
        Some((format!("同型は v + ker {name} ↦ {}。ker {name} に平行な層 1 枚が、像の 1 点に対応する", if self.uses_map(&t) { format!("{name}(v)") } else { format!("{name}v") }), picture_of(&if self.uses_map(&t) { format!("{name}(v)") } else { format!("{name}v") }, &o.linear)))
    }

    /// $v=c_1b_1+c_2b_2$（書いた張るベクトルで）
    fn combination(&self, v: &str, s: &Space) -> Option<String> {
        if !s.plain() || s.span.basis.is_empty() || s.span.basis.len() > 6 || s.kind.is_complex() {
            return None;
        }
        let (x, s) = self.vector(v, s).ok()?;
        let c = fieldnum::subspace::coordinates(&s.field, &s.span.basis, &x)?.ok()?;
        let mut out = String::new();
        for (c, b) in c.iter().zip(&s.span.basis).filter(|x| !x.0.is_zero()) {
            let size = if c.n < 0 { c.neg() } else { *c };
            out.push_str(match (out.is_empty(), c.n < 0) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
            let t = element_text(&s.kind, b);
            // 数の 1 が基底なら、数だけ（5·1 を 51 と書かない）
            if t == "1" {
                out.push_str(&number(&size));
                continue;
            }
            if size != Rat::ONE {
                out.push_str(&if size.d == 1 { number(&size) } else { format!("({})", number(&size)) });
            }
            out.push_str(&if t.contains([' ', '+']) && !t.starts_with(['(', '[']) { format!("({t})") } else { t });
        }
        (!out.is_empty()).then(|| format!("{} = {out}", plain(v)))
    }

    /// 次元・座標・表現行列・写像の値の等式。どちらの側も正確に計算できたときだけ
    fn numeric(&self, line: &str, sign: char, left: &str, right: &str) -> Result<Option<Shown>, String> {
        if !matches!(sign, '=' | '≠') {
            return Ok(None);
        }
        let new = [left, right].map(|t| self.values(t));
        let new = match new { [Ok(a), Ok(b)] => [a, b], [Err(e), _] | [_, Err(e)] => return Err(e) };
        let spacey = |t: &str| self.odd(t);
        if new.iter().all(Option::is_none) && !spacey(left) && !spacey(right) {
            return Ok(None);
        }
        let mut r = Reader::new(self);
        r.size.set(None);
        r.free = spacey(left) || spacey(right);
        let read = |k: usize, t: &str| r.text(new[k].as_deref().unwrap_or(t), &Env::new());
        let (Ok(a), Ok(b)) = (read(0, left), read(1, right)) else { return Ok(None) };
        let (ta, tb) = (value_text(&r, &a), value_text(&r, &b));
        let Ok(d) = a.plus(b, true) else { return Ok(None) };
        let yes = d.is_zero();
        let head = if yes == (sign == '=') { "成り立つ（真）" } else { "成り立たない（偽）" };
        let mut out = self.answer(line, format!("{head}: 左辺は {ta}、右辺は {tb}"));
        // 使った次元を 1 つずつ
        let mut dims: Vec<String> = Vec::new();
        for t in [left, right] {
            for (_, p) in cuts(t, &['+', '-']) {
                if let Some(x) = p.strip_prefix("@dim") {
                    if let Ok(Some(s)) = self.space(x) {
                        let one = format!("{} = {}{}", dim_text(&unwrapped(x).unwrap_or_else(|| x.to_string())), s.dim(), scalar_note(&s).map_or(String::new(), |t| format!("（{t}）")));
                        if !dims.contains(&one) {
                            dims.push(one);
                        }
                    }
                }
            }
        }
        if !dims.is_empty() {
            out.notes.push(dims.join("、"));
        }
        Ok(Some(out))
    }

    /// 写像の行
    fn map_row(&self, line: &str, name: &str, d: &maps::Declared) -> Result<Shown, String> {
        let n = shown_name(name);
        let Some(m) = self.map(name)? else {
            let side = |t: &str| self.space(t).ok().flatten().map_or_else(|| plain(t), |s| space_name(&s));
            let mut out = self.answer(line, format!("{n} の宣言（{} → {}）", side(&d.from), side(&d.to)));
            out.notes.push(format!("{n}(p) = … のような規則の行を書くと、行列・核・像が決まります"));
            out.defines = Some(name.into());
            return Ok(out);
        };
        let head = m.arrow();
        let mut out = match m.read_linear(self) {
            Err(Fault::Not(why)) => {
                let mut out = self.answer(line, format!("線型でない写像 {head}"));
                out.notes.push(why.clone());
                out
            }
            Err(Fault::Unknown(why)) => return Err(format!("{n}: {why}")),
            Ok(l) => self.linear_row(line, &n, &m, l, head)?,
        };
        out.defines = Some(name.into());
        Ok(out)
    }

    fn linear_row(&self, line: &str, n: &str, m: &Map, l: &super::Linear, head: String) -> Result<Shown, String> {
        let o = super::read::Operator { linear: l.clone(), domain: Some(m.from.clone()), target: Some(m.to.clone()) };
        let (kernel, image) = (big(o.kernel())?, big(o.image())?);
        let real = m.from.complex && m.to.complex && !l.over_c();
        let to = if real { m.to.real_dim() } else { m.to.dim() };
        let what = match (kernel.dim() == 0, image.dim() == to) {
            (true, true) => "全単射（同型）",
            (true, false) => "単射。全射ではない",
            (false, true) => "全射。単射ではない",
            (false, false) => "単射でも全射でもない",
        };
        let mut out = self.answer(line, format!("線型写像 {head}（階数 {}、核は {} 次元。{what}）", image.dim(), kernel.dim()));
        let class = |s: &Space| s.over.as_ref().map_or_else(|| basis_text(s), |n| format!("{} / {}", basis_text(&Space { over: None, ..s.clone() }), basis_text(&Space { span: n.clone(), over: None, ..s.clone() })));
        if m.from.over.is_some() {
            out.notes.push("値は、代表の取り方によらない（分母の空間の元を足しても変わらない）".into());
        }
        if let Some(g) = l.complex_entries().filter(|g| g.rows * g.cols <= 36) {
            let r = Reader::new(self);
            let g = Value { shape: Shape::Mat(g.rows, g.cols), items: Value::of_complex(&g).items };
            out.notes.push(format!("行列: {}", value_text(&r, &g)));
        } else if !m.from.is_whole() || !m.to.is_whole() {
            out.notes.push("始域か終域が部分空間・商なので、行列は基底を決めてから（[ ]_{C ← B}）".into());
        } else if l.matrix.rows * l.matrix.cols <= 36 {
            let rows = (0..l.matrix.rows).map(|i| l.matrix.row(i).iter().map(number).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("; ");
            let base = match &l.from { Kind::Poly(t, _) => format!("（1, {t}, {t}², … の順の基底で）"), Kind::Matrix(..) => "（成分を行の順に並べた基底で）".into(), Kind::Complex(_) => "（実部・虚部の順の基底で）".into(), _ => String::new() };
            out.notes.push(format!("行列{base}: [{rows}]"));
        }
        if kernel.dim() + image.dim() <= 12 {
            out.notes.push(format!("ker {n} = {}、Im {n} = {}", class(&kernel), class(&image)));
        }
        if l.from.is_complex() && l.to.is_complex() {
            out.notes.push(if l.over_c() { "ℂ の上でも線型（次元・階数は ℂ の上で数えています）".into() } else { format!("ℝ の上で線型。ℂ の上では線型ではない（{n}(iz) = i{n}(z) にならない）。次元・階数は ℝ の上で数えています") });
        }
        // 商 ℝ²/W から出る写像も、W に平行な層 1 枚が 1 点に写る同じ図
        out.picture = picture_of(&format!("{n}(v)"), l).filter(|_| above(&m.from).is_whole() && m.to.is_whole());
        Ok(out)
    }

    /// 1 次関係 `{relations}(v_1,v_2,v_3)`
    fn chain(&self, line: &str, args: &str) -> Result<Shown, String> {
        let r = Reader::new(self);
        let texts: Vec<String> = unwrapped_fields_by(args, ',').ok_or("relations(v₁, v₂, …) の形で、ベクトルを並べてください")?;
        let values = texts.iter().map(|t| r.text(t, &Env::new()).map_err(Halt::text)).collect::<Result<Vec<_>, _>>()?;
        let mut span = self.space(&format!("@span({})", texts.join(",")))?.ok_or("ベクトルを並べてください")?;
        let rows = values.iter().map(|v| super::read::numbers(&r, &span.kind, v)).collect::<Result<Vec<_>, _>>()?;
        let n = span.kind.dim();
        if span.kind.is_complex() {
            return Err("複素数の成分の 1 次関係は、まだ計算できません（dim span_{ℂ}{…} なら計算できます）".into());
        }
        let c = big(relations(&span.field, &rows, n))?;
        let names: Vec<String> = texts.iter().map(|t| plain(t)).collect();
        let sum = |c: &[Rat]| {
            let mut out = String::new();
            for (c, t) in c.iter().zip(&names).filter(|x| !x.0.is_zero()) {
                let size = if c.n < 0 { c.neg() } else { *c };
                out.push_str(match (out.is_empty(), c.n < 0) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
                if size != Rat::ONE {
                    out.push_str(&if size.d == 1 { number(&size) } else { format!("({})", number(&size)) });
                }
                out.push_str(t);
            }
            format!("{out} = 0")
        };
        let whole = kind_text(&Kind::Tuple(texts.len()), span.field);
        let mut out = self.answer(line, if c.dim() == 0 {
            format!("1 次関係は c = 0 だけ（{} 本は 1 次独立）", texts.len())
        } else {
            format!("1 次関係の空間 = {}（{} 次元、{whole} の中）", basis_text(&Space { kind: Kind::Tuple(texts.len()), span: c.clone(), ..Space::whole(span.field, Kind::Null) }), c.dim())
        });
        out.notes.extend(c.basis.iter().take(4).map(|b| sum(&cleared(b, span.field))));
        out.notes.push(format!("本数 {} − 関係の次元 {} = 張る空間の次元 {}", texts.len(), c.dim(), span.dim()));
        if let (Kind::Tuple(2 | 3), None) = (&span.kind, span.field.0) {
            out.picture = Some(Picture::Chain { vectors: rows.iter().map(|v| floats(v)).collect(), basis: c.basis.iter().map(|v| floats(&cleared(v, span.field))).collect() });
        }
        span.shift = None;
        Ok(out)
    }

    /// 今までの判定（実数の座標を動く文）が読めない $\forall$: 範囲が複素の空間・多項式や行列の空間の名前・$\mathbb F_p^n$ のもの。範囲と本文に分ける。
    /// 数の全体 $\mathbb C$ だけを動く文は、今までの判定（$|z|$・$\exists w$・$w\in A$ も読む）に任せる
    fn moving(&self, t: &str) -> Option<Vec<String>> {
        let mut rest = t.trim().to_string();
        let mut out = Vec::new();
        let mut odd = false;
        while let Some(r) = rest.strip_prefix("@forall") {
            let cs: Vec<char> = r.trim_start().chars().collect();
            let end = crate::views::matching(&cs, 0)?;
            let inner: String = cs[1..end].iter().collect();
            rest = cs[end + 1..].iter().collect::<String>().trim_start_matches([' ', ',']).to_string();
            let (names, range) = inner.split_once('∈')?;
            // 組 (z, w) ∈ ℂ² の成分を動く文は、1 つの元を動く文ではない
            if names.trim_start().starts_with('(') {
                return None;
            }
            let mut range = tidy(range);
            // 画面は M_2(ℂ) の (ℂ) を、範囲の外に出すことがある
            if range.starts_with("M_") && !range.ends_with(')') {
                for k in ["(ℂ)", "(ℝ)"] {
                    if let Some(r) = rest.strip_prefix(k) {
                        range.push_str(k);
                        rest = r.trim_start_matches([' ', ',']).to_string();
                        break;
                    }
                }
            }
            let s = self.space(&range).ok().flatten().filter(Space::plain)?;
            odd |= s.kind.is_complex() && s.kind.shape().dim() > 1 || s.field.0.is_some() || matches!(s.kind, Kind::Poly(..));
            out.extend([tidy(names), range]);
        }
        // ℂⁿ を動く不等式 z†Hz > 0 は、実部と虚部の文で（views/complex_sets）
        if (rest.contains(['<', '>', '≤', '≥']) || rest.contains("abs(")) && out.iter().skip(1).step_by(2).all(|r| r.starts_with('ℂ')) {
            return None;
        }
        (odd && !out.is_empty()).then(|| {
            out.push(rest);
            out
        })
    }

    /// 空間を動く文 $\forall p,q\in V\ (\text{左辺}=\text{右辺})$: 一般の元を入れた差が、座標の多項式として 0 か
    fn statement(&self, line: &str, parts: &[String]) -> Result<Shown, String> {
        let Some((body, heads)) = parts.split_last() else { return Err("∀ の文を読めません".into()) };
        let heads: Vec<&String> = heads.iter().filter(|h| !h.is_empty()).collect();
        let mut r = Reader::new(self);
        r.free = false;
        let mut env = Env::new();
        let mut count = 0u32;
        let mut field = Field(None);
        let mut spaces: Vec<(String, Space, u32)> = Vec::new();
        for pair in heads.chunks(2) {
            let [names, space] = pair else { return Err("∀ の範囲を読めません".into()) };
            let s = self.space(space)?.filter(Space::plain).ok_or_else(|| format!("∀ の範囲 {} は、ℝ[t]_{{≤ n}}・M_n(ℝ)・ℝⁿ のような空間か、その部分空間にしてください", plain(space)))?;
            if s.field.0.is_some() {
                field = s.field;
            }
            for name in split_args(names).unwrap_or_default() {
                let name = named_text(&name.text).ok_or("∀ で動く文字を読めません")?;
                // 部分空間の元は、基底の 1 次結合で
                let n = s.span.dim() as u32;
                let coords: Vec<Poly> = (0..s.kind.dim()).map(|j| (0..n).try_fold(Poly::zero(), |sum, k| sum.add(&Poly::var(COORD + count + k).scale(s.span.basis[k as usize][j])?))).collect::<Option<_>>().ok_or(super::BIG)?;
                let (value, arg) = maps::element(&r, &s.kind, &coords).ok_or("この空間を動く文は、まだ調べられません")?;
                if let Kind::Poly(t, _) = s.kind.shape() {
                    env.entry(t.clone()).or_insert(Letter { value: Value::num(Poly::var(r.var(t))), arg: None });
                }
                spaces.push((name.clone(), s.clone(), count));
                env.insert(name, Letter { value, arg });
                count += n;
            }
        }
        // 座標から、動く元の値の文
        let example = |at: &[Rat]| -> String {
            spaces.iter().map(|(n, s, from)| {
                let v = (0..s.kind.dim()).map(|j| (0..s.span.dim()).try_fold(Rat::ZERO, |sum, k| field.add(&sum, &field.mul(&at[*from as usize + k], &s.span.basis[k][j])?))).collect::<Option<Vec<_>>>().unwrap_or_default();
                format!("{} = {}", crate::expand::screen_name(n), element_text(&s.kind, &v))
            }).collect::<Vec<_>>().join("、")
        };
        if super::claims::logical(body) {
            return Ok(match super::claims::decide(body, &r, &env, count as usize, field)? {
                super::claims::Truth::Yes => {
                    let mut out = self.answer(line, "成り立つ（真）".into());
                    out.notes.push("否定を満たす元（反例）が無いことを、座標の式で確かめました（すべての元について）".into());
                    out
                }
                super::claims::Truth::No(at) => self.answer(line, format!("成り立たない（偽）: 反例 {}", example(&at))),
                super::claims::Truth::Unknown => self.answer(line, "決められません（1 次式に直せない条件があり、小さい整数の成分の元では反例が見つかりません）".into()),
            });
        }
        let sides = split_outside(body, '=').unwrap_or_default();
        let ([a, b], false) = (sides.as_slice(), body.contains(['<', '>', '≤', '≥'])) else {
            return Err("空間を動く ∀ の文は、いまは等式（=・≠）と ⇒・∧・∨・⇔ だけを調べられます".into());
        };
        let (x, y) = (r.text(&a.text, &env).map_err(Halt::text)?, r.text(&b.text, &env).map_err(Halt::text)?);
        let d = x.clone().plus(y.clone(), true).map_err(Halt::text)?;
        let fold = |p: &Poly| -> Option<Poly> { reduced(p, field) };
        let parts: Vec<Poly> = big(d.items.iter().map(fold).collect::<Option<Vec<_>>>())?;
        if parts.iter().all(Poly::is_zero) {
            let mut out = self.answer(line, "成り立つ（真）: 一般の元を入れて展開すると、両辺が同じ式になる".into());
            out.notes.push("式の計算で決まりました（すべての元について）".into());
            return Ok(out);
        }
        // 0 でない多項式は、小さい整数のどこかで 0 でない
        let bad = parts.iter().find(|p| !p.is_zero()).expect("0 でないものがある");
        let letters: Vec<u32> = bad.vars().into_iter().filter(|v| *v >= COORD).collect();
        let mut at = vec![0i128; count as usize];
        let mut left = bad.clone();
        for v in letters {
            let limit = field.0.map_or(64, |p| i128::from(p) - 1);
            let found = (0..=limit).find_map(|k| {
                let p = left.replace(&|x| (x == v).then(|| Poly::constant(Rat::int(k)))).and_then(|p| fold(&p))?;
                (!p.is_zero()).then_some((k, p))
            });
            let Some((k, p)) = found else { return Err(super::BIG.into()) };
            at[(v - COORD) as usize] = k;
            left = p;
        }
        let put = |p: &Poly| p.replace(&|x| (x >= COORD).then(|| Poly::constant(Rat::int(at[(x - COORD) as usize])))).and_then(|p| fold(&p));
        let values: Vec<String> = [&x, &y].iter().map(|v| Some(value_text(&r, &Value { shape: v.shape, items: v.items.iter().map(put).collect::<Option<_>>()? }))).collect::<Option<_>>().unwrap_or_default();
        let mut out = self.answer(line, format!("成り立たない（偽）: 反例 {}", example(&at.iter().map(|k| Rat::int(*k)).collect::<Vec<_>>())));
        out.notes.push(format!("このとき、左辺は {}、右辺は {}", values.first().cloned().unwrap_or_default(), values.get(1).cloned().unwrap_or_default()));
        Ok(out)
    }
}

/// $\mathbb F_p$ の係数にそろえ、$x^p=x$ で次数を下げる
pub(super) fn reduced(p: &Poly, f: Field) -> Option<Poly> {
    let Some(q) = f.0 else { return Some(p.clone()) };
    let mut out = Poly::zero();
    for (m, x) in &p.0 {
        let m = m.iter().map(|(v, k)| (*v, if *v >= COORD && u64::from(*k) >= q { (u64::from(*k) - 1) as u32 % (q as u32 - 1) + 1 } else { *k })).collect();
        out = out.add(&Poly([(m, f.reduce(*x)?)].into_iter().filter(|x: &(_, Rat)| !x.1.is_zero()).collect_tree()))?;
    }
    let again = out.0.values().any(|x| x.n >= i128::from(q) || x.n < 0);
    if again { reduced(&out, f) } else { Some(out) }
}

/// 1 次式 $\sum c_kx_k$ の文
pub(super) fn linear_form<S: AsRef<str>>(row: &[Rat], names: &[S]) -> String {
    let mut out = String::new();
    for (c, x) in row.iter().zip(names).filter(|x| !x.0.is_zero()) {
        let (x, size) = (x.as_ref(), if c.n < 0 { c.neg() } else { *c });
        out.push_str(match (out.is_empty(), c.n < 0) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
        out.push_str(&if size == Rat::ONE { x.to_string() } else if size.d == 1 { format!("{}{x}", number(&size)) } else { format!("({}){x}", number(&size)) });
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 複素の空間の次元を、どの体の上で数えたか
fn scalar_note(s: &Space) -> Option<String> {
    if !s.kind.is_complex() || s.real_dim() == 0 {
        return None;
    }
    Some(if s.complex { format!("ℂ の上の次元。ℝ の上では {} 次元", s.real_dim()) } else { format!("ℝ の上の次元{}", if s.turns() == Some(true) { "" } else { "（i 倍で閉じていないので、ℂ の上の部分空間ではない）" }) })
}

/// `dim U`・$\dim_{\mathbb C}U$
fn dim_text(inner: &str) -> String {
    match inner.trim().strip_prefix("{scalars}").map(|r| r.trim_start().chars().collect::<Vec<_>>()) {
        Some(cs) if cs.first() == Some(&'(') => {
            let end = crate::views::matching(&cs, 0).unwrap_or(0);
            let (k, rest): (String, String) = (cs[1..end.max(1)].iter().collect(), cs[(end + 1).min(cs.len())..].iter().collect());
            format!("dim_{} {}", plain(&k), bracketed(&plain(&unwrapped(rest.trim()).unwrap_or(rest))))
        }
        _ => format!("dim {}", bracketed(&plain(inner))),
    }
}

/// `[T]_{C ← B}`・`Λ²A`
fn matrix_name(t: &str) -> String {
    let inner = t.strip_prefix("{repr}").or_else(|| t.strip_prefix("@class")).and_then(|r| unwrapped_fields_by(r, ','));
    match inner.as_deref() {
        Some([x, b]) => format!("[{}]_{}", plain(x), plain(b)),
        Some([x, b, c]) => format!("[{}]_{{{} ← {}}}", plain(x), plain(c), plain(b)),
        _ => plain(t),
    }
}

fn bracketed(t: &str) -> String {
    if t.starts_with('{') { return t.to_string(); }
    if t.contains([' ', '+', '∩', '/', '⊕', '⊗']) && !t.starts_with('(') { format!("({t})") } else { t.to_string() }
}

/// `(a;b;c)` を `;` で分ける
fn unwrapped_fields(t: &str) -> Option<Vec<String>> {
    unwrapped_fields_by(t, ';')
}

fn unwrapped_fields_by(t: &str, by: char) -> Option<Vec<String>> {
    let cs: Vec<char> = t.trim().chars().collect();
    if cs.first() != Some(&'(') || crate::views::matching(&cs, 0) != Some(cs.len() - 1) {
        return None;
    }
    let inner: String = cs[1..cs.len() - 1].iter().collect();
    Some(split_outside(&inner, by)?.into_iter().map(|a| tidy(&a.text)).collect())
}

/// 平面・空間の間の線型写像の図の中身
fn picture_of(name: &str, l: &super::Linear) -> Option<Picture> {
    let (Kind::Tuple(from @ 1..=3), Kind::Tuple(to @ 1..=3), None) = (&l.from, &l.to, l.field.0) else { return None };
    let zero = Span::zero(l.matrix.rows).preimage(&l.field, &l.matrix)?;
    let image = Span::whole(&l.field, *from).image(&l.field, &l.matrix)?;
    Some(Picture::Map {
        name: name.into(),
        from: *from,
        to: *to,
        matrix: floats(&l.matrix.a),
        kernel: zero.basis.iter().map(|v| floats(v)).collect(),
        image: image.basis.iter().map(|v| floats(v)).collect(),
    })
}
