//! 空間と写像（文書 37 の LN5）: 部分空間 $U\cap W$・$U+W$・$V/U$・$T^{-1}(\{b\})$、いろいろな空間 $\mathbb R[t]_{\le n}$・$M_{m,n}(K)$・$\mathbb F_p^n$、
//! 規則で決めた写像 $T$ の核・像・表現行列 $[T]_{\mathcal C\leftarrow\mathcal B}$・$\Lambda^kT$。
//!
//! - 入口は [`open`]（`generic` の、性質だけで決めた写像を定義に替えた後）。空間の言葉が 1 つも無ければ、字の並びだけ見てすぐ帰る
//! - どの空間も「決まった基底での座標の部分空間」にそろえる（[`Space`]）。多項式・行列・複素数の違いは、元の式を座標に直す所
//!   （[`element`]）だけにあり、和・共通部分・像・逆像・商は `fieldnum::subspace` が 1 つの手順で計算する
//! - 写像は、規則に一般の元を入れて読む（[`maps`]）。値が座標の 1 次式なら線型で、行列が決まる。線型でなければ、反例を言う
//! - 値になる書き方（$\dim U$・$[T]_{\mathcal B}$・$\Lambda^2A$）は、数・行列の文に書き直して、今までの道に渡す（[`rewrite`]）。
//!   空間だけの行・空間の等式は `@space(番号)` に替え、`views/subspaces/spaces.rs` が答え（[`shown`]）と図を描く
//! - 成分は分数で正確に計算する。√2・π の入った成分は、近い値で階数を言わずに断る
//! - テストは `core/tests/spaces_and_maps.rs`（答えの表 `data/spaces_and_maps.tsv`）

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use fieldnum::elimination::{Arith, Grid};
use fieldnum::multilinear::Rat;
use fieldnum::subspace::Span;

use crate::eval::Params;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::{Expr, Tok};
use crate::views::{matching, split_args, split_outside, unwritten};

mod claims;
mod columns;
pub(crate) mod compound;
pub(crate) mod custom;
mod duals;
mod element;
mod maps;
mod read;
mod rewrite;
mod say;
mod upright;

pub(crate) use say::{Flat, Picture, Shown};

pub(crate) const BIG: &str = "計算が大きすぎて、正確に計算できません";

/// 係数の体: 有理数で計算する（ℝ・ℚ・ℂ を ℝ の上で見たもの）か、$\mathbb F_p$
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Field(pub Option<u64>);

impl Field {
    /// 分数を、この体の数に（分母が 0 になれば None）
    pub fn reduce(self, r: Rat) -> Option<Rat> {
        let Some(p) = self.0.map(i128::from) else { return Some(r) };
        let (n, d) = (r.n.rem_euclid(p), r.d.rem_euclid(p));
        if d == 0 { None } else { self.div(&Rat::int(n), &Rat::int(d)) }
    }

    fn wrap(self, r: Rat) -> Rat {
        self.0.map_or(r, |p| Rat::int(r.n.rem_euclid(i128::from(p))))
    }
}

impl Arith for Field {
    type E = Rat;
    fn zero(&self) -> Rat {
        Rat::ZERO
    }
    fn one(&self) -> Rat {
        Rat::ONE
    }
    fn add(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.add(*b).map(|r| self.wrap(r))
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        a.mul(*b).map(|r| self.wrap(r))
    }
    fn div(&self, a: &Rat, b: &Rat) -> Option<Rat> {
        match self.0 {
            None => a.mul(b.inv()?),
            Some(p) => {
                let q = fieldnum::elimination::Mod(p);
                let v = q.div(&u64::try_from(a.n).ok()?, &u64::try_from(b.n).ok()?)?;
                Some(Rat::int(i128::from(v)))
            }
        }
    }
    fn neg(&self, a: &Rat) -> Rat {
        self.wrap(a.neg())
    }
    fn is_zero(&self, a: &Rat) -> bool {
        a.is_zero()
    }
    fn weight(&self, a: &Rat) -> f64 {
        if a.n.abs() == 1 && a.d == 1 { 1.0 } else { 0.0 }
    }
}

/// 桁あふれを覚えておく、割り算の無い計算（外積代数の芯 `fieldnum::exterior` に渡す）
pub(crate) struct Checked {
    pub field: Field,
    broken: std::cell::Cell<bool>,
}

impl Checked {
    pub fn new(field: Field) -> Checked {
        Checked { field, broken: std::cell::Cell::new(false) }
    }

    fn keep(&self, r: Option<Rat>) -> Rat {
        r.unwrap_or_else(|| {
            self.broken.set(true);
            Rat::ZERO
        })
    }

    /// 答えを、あふれていなければ
    pub fn done<T>(&self, v: Option<T>) -> Option<T> {
        v.filter(|_| !self.broken.get())
    }
}

impl fieldnum::canonical::Ring for Checked {
    type E = Rat;
    fn zero(&self) -> Rat {
        Rat::ZERO
    }
    fn one(&self) -> Rat {
        Rat::ONE
    }
    fn add(&self, a: &Rat, b: &Rat) -> Rat {
        self.keep(self.field.add(a, b))
    }
    fn neg(&self, a: &Rat) -> Rat {
        Arith::neg(&self.field, a)
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Rat {
        self.keep(Arith::mul(&self.field, a, b))
    }
    fn stopped(&self) -> bool {
        self.broken.get()
    }
}

/// 元の種類
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    /// $\{0\}$（どの空間の 0 とも比べられる）
    Null,
    Tuple(usize),
    /// 変数と、次数の上の端
    Poly(String, usize),
    Matrix(usize, usize),
    /// 中の空間の座標を複素数にしたもの $\mathbb C^n$・$M_{m,n}(\mathbb C)$・$\mathbb C[t]_{\le n}$。座標は、1 つずつ実部・虚部の順に並べた実数
    /// （$\mathbb C$ の上の部分空間は、$i$ 倍で閉じた、$\mathbb R$ の上の部分空間として計算する。[`Space::complex`]）
    Complex(Box<Kind>),
    /// 元の空間と、k（$\Lambda^k$）
    Wedge(Box<Kind>, usize),
    Tensor(Box<Kind>, Box<Kind>),
    Dual(Box<Kind>),
    /// 線型写像の全体 $\operatorname{Hom}(V,W)$（W が数なら [`Kind::Dual`]）
    Hom(Box<Kind>, Box<Kind>),
}

impl Kind {
    pub fn dim(&self) -> usize {
        match self {
            Kind::Null => 0,
            Kind::Tuple(n) => *n,
            Kind::Poly(_, n) => n + 1,
            Kind::Matrix(r, c) => r * c,
            Kind::Complex(k) => 2 * k.dim(),
            Kind::Wedge(k, j) => (0..*j).fold(1, |s, i| s * k.dim().saturating_sub(i) / (i + 1)),
            Kind::Tensor(a, b) | Kind::Hom(a, b) => a.dim() * b.dim(),
            Kind::Dual(k) => k.dim(),
        }
    }

    pub fn complexified(self) -> Kind {
        if let Kind::Complex(_) = self { self } else { Kind::Complex(Box::new(self)) }
    }

    pub fn is_complex(&self) -> bool {
        matches!(self, Kind::Complex(_))
    }

    /// 座標を実数と見たときの形（$\mathbb C^n$ なら $\mathbb R^n$）
    pub fn shape(&self) -> &Kind {
        if let Kind::Complex(k) = self { k } else { self }
    }

    /// 単位行列 $I$・基本のベクトル $e_k$ の大きさ
    fn side(&self) -> usize {
        match self.shape() {
            Kind::Matrix(m, _) => *m,
            k => k.dim(),
        }
    }
}

/// 複素の座標（実部・虚部の順）を $i$ 倍
pub(crate) fn turned(v: &[Rat]) -> Vec<Rat> {
    v.chunks(2).flat_map(|c| [c[1].neg(), c[0]]).collect()
}

/// 部分空間（$x_0+S$ や、商 $S/N$ も）
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Space {
    pub field: Field,
    pub kind: Kind,
    pub span: Span<Rat>,
    /// 平行移動 $x_0$（$S$ の基底で割った余り。0 なら None）
    pub shift: Option<Vec<Rat>>,
    /// 商の分母 N
    pub over: Option<Span<Rat>>,
    /// $\mathbb C$ の上の空間として次元を数えるか（$i$ 倍で閉じているものだけ）
    pub complex: bool,
}

impl Space {
    pub fn whole(field: Field, kind: Kind) -> Space {
        let n = kind.dim();
        let complex = kind.is_complex();
        Space { field, kind, span: Span::whole(&field, n), shift: None, over: None, complex }
    }

    pub fn dim(&self) -> usize {
        self.real_dim() / if self.complex { 2 } else { 1 }
    }

    /// $\mathbb R$ の上の次元
    pub fn real_dim(&self) -> usize {
        self.span.dim() - self.over.as_ref().map_or(0, Span::dim)
    }

    /// $i$ 倍で閉じているか
    pub fn turns(&self) -> Option<bool> {
        if !self.kind.is_complex() {
            return Some(false);
        }
        for s in std::iter::once(&self.span).chain(&self.over) {
            for v in &s.basis {
                if !s.has(&self.field, &turned(v))? {
                    return Some(false);
                }
            }
        }
        Some(true)
    }

    /// 見せる基底。$\mathbb C$ の上なら、$v,iv$ の組から 1 本ずつ（簡約した階段形では、軸が実部・虚部の順に 2 つずつ並ぶ）
    pub fn rows(&self) -> Vec<Vec<Rat>> {
        self.span.basis.iter().step_by(if self.complex { 2 } else { 1 }).cloned().collect()
    }

    fn with(&self, span: Span<Rat>) -> Space {
        Space { span, shift: None, over: None, ..self.clone() }
    }

    /// 平行移動も商も無い部分空間か
    pub fn plain(&self) -> bool {
        self.shift.is_none() && self.over.is_none()
    }

    pub fn is_whole(&self) -> bool {
        self.plain() && self.span.dim() == self.kind.dim()
    }

    pub fn has(&self, v: &[Rat]) -> Option<bool> {
        let v = match &self.shift {
            None => v.to_vec(),
            Some(s) => v.iter().zip(s).map(|(a, b)| self.field.add(a, &self.field.neg(b))).collect::<Option<Vec<_>>>()?,
        };
        self.span.has(&self.field, &v)
    }
}

/// 2 つの空間を、同じ全体の中に入れる
fn unify(a: &Space, b: &Space) -> Result<(Space, Space), String> {
    let field = match (a.field.0, b.field.0) {
        (p, q) if p == q => a.field,
        (Some(p), None) | (None, Some(p)) => Field(Some(p)),
        _ => return Err("係数の体が違う空間は、比べられません".into()),
    };
    let kind = match (&a.kind, &b.kind) {
        (x, y) if x == y => x.clone(),
        (Kind::Null, k) | (k, Kind::Null) => k.clone(),
        (Kind::Poly(t, m), Kind::Poly(s, n)) if t == s => Kind::Poly(t.clone(), *m.max(n)),
        // 数だけの並び span{1} は、定数の多項式とも読める
        (Kind::Poly(t, n), Kind::Tuple(1)) | (Kind::Tuple(1), Kind::Poly(t, n)) => Kind::Poly(t.clone(), *n),
        // n×1 の行列と、n 成分の組
        (Kind::Matrix(n, 1), Kind::Tuple(m)) | (Kind::Tuple(m), Kind::Matrix(n, 1)) if n == m => Kind::Tuple(*n),
        (x, y) if x.is_complex() || y.is_complex() => match common(x.shape(), y.shape()) {
            Some(k) => k.complexified(),
            None => return Err(format!("{} と {} は、別の空間です", say::kind_text(x, a.field), say::kind_text(y, b.field))),
        },
        (x, y) => return Err(format!("{} と {} は、別の空間です", say::kind_text(x, a.field), say::kind_text(y, b.field))),
    };
    Ok((lift(a, field, &kind)?, lift(b, field, &kind)?))
}

/// 複素の空間の、中の形どうしの広い方
fn common(a: &Kind, b: &Kind) -> Option<Kind> {
    match (a, b) {
        (x, y) if x == y => Some(x.clone()),
        (Kind::Poly(t, m), Kind::Poly(s, n)) if t == s => Some(Kind::Poly(t.clone(), *m.max(n))),
        (Kind::Poly(t, n), Kind::Tuple(1)) | (Kind::Tuple(1), Kind::Poly(t, n)) => Some(Kind::Poly(t.clone(), *n)),
        (Kind::Matrix(n, 1), Kind::Tuple(m)) | (Kind::Tuple(m), Kind::Matrix(n, 1)) if n == m => Some(Kind::Tuple(*n)),
        _ => None,
    }
}

/// 座標を、広い方の空間の座標に
fn lift(s: &Space, field: Field, kind: &Kind) -> Result<Space, String> {
    let n = kind.dim();
    // ℝ の上で張った空間を、𝔽ₚ の上のものとみなさない（独立でも、余りにすると従属になる）
    if s.field != field && s.span.dim() > 0 && !s.is_whole() {
        let p = say::kind_text(&Kind::Tuple(1), field);
        return Err(format!("ℝ の上で張った空間と {p} の上の空間は、比べられません（{p} の上なら span_{{{p}}}{{…}} と書いてください）"));
    }
    let coords = |v: &Vec<Rat>| -> Result<Vec<Rat>, String> {
        let mut out = vec![Rat::ZERO; n];
        for (k, x) in v.iter().enumerate() {
            let at = if kind.is_complex() && !s.kind.is_complex() { 2 * k } else { k };
            out[at] = if s.field == field { *x } else { field.reduce(*x).ok_or("分母が 0 になる成分があります")? };
        }
        Ok(out)
    };
    let span = |x: &Span<Rat>| -> Result<Span<Rat>, String> { Span::of(&field, &x.basis.iter().map(coords).collect::<Result<Vec<_>, _>>()?, n).ok_or_else(|| BIG.into()) };
    Ok(Space { field, kind: kind.clone(), span: span(&s.span)?, shift: s.shift.as_ref().map(coords).transpose()?, over: s.over.as_ref().map(span).transpose()?, complex: s.complex || kind.is_complex() && s.span.dim() == 0 })
}

/// 線型写像: 始域・終域と、標準の座標での行列
#[derive(Debug, Clone)]
pub(crate) struct Linear {
    pub field: Field,
    pub from: Kind,
    pub to: Kind,
    pub matrix: Grid<Rat>,
}

impl Linear {
    /// 複素の空間の間の写像が、$\mathbb C$ の上でも線型か（$T(iv)=iT(v)$）
    pub fn over_c(&self) -> bool {
        self.from.is_complex()
            && self.to.is_complex()
            && Span::whole(&self.field, self.matrix.cols).basis.iter().all(|e| {
                let at = |v: &[Rat]| fieldnum::subspace::apply(&self.field, &self.matrix, v);
                at(&turned(e)).is_some_and(|x| Some(x) == at(e).map(|v| turned(&v)))
            })
    }

    /// $\mathbb C$ の上で線型な写像の、複素数の成分（実部, 虚部）
    pub fn complex_entries(&self) -> Option<Grid<(Rat, Rat)>> {
        let (r, c) = (self.matrix.rows / 2, self.matrix.cols / 2);
        self.over_c().then(|| Grid::new(r, c, (0..r * c).map(|k| (self.matrix.row(2 * (k / c))[2 * (k % c)], self.matrix.row(2 * (k / c) + 1)[2 * (k % c)])).collect()))
    }
}

/// 名前を決めた行
#[derive(Debug, Clone)]
enum Def {
    /// `N=右辺`
    Value(String),
    /// `f(a,b)=右辺`
    Function(Vec<String>, String),
}

/// 式の一覧
struct World<'a> {
    params: &'a Params,
    lines: Vec<String>,
    defs: BTreeMap<String, Def>,
    /// 写像の行（`@spacemap`・`@arrow`・`@mapdecl`）の、始域・終域・引数の文字・規則
    declared: BTreeMap<String, maps::Declared>,
    maps: RefCell<BTreeMap<String, Option<Rc<maps::Map>>>>,
    spaces: RefCell<BTreeMap<String, Option<Space>>>,
    /// 自分で決めた和 ⊕ と定数倍 ⊙
    custom: Option<custom::Ops>,
    /// 調べている途中の名前（自分自身を使う定義で止まらなくなるのを防ぐ）
    busy: RefCell<BTreeSet<String>>,
}

/// 表示用に、計算エンジンの文から飾りを外す
pub(crate) fn plain(text: &str) -> String {
    let mut out = text.replace("[-∞,∞]×[-∞,∞]×[-∞,∞]", "ℝ³").replace("[-∞,∞]×[-∞,∞]", "ℝ²").replace("[-∞,∞]", "ℝ").replace('∣', " | ").replace('⦃', "{").replace('⦄', "}").replace("^(T)", "ᵀ");
    // 係数の体を書いた {scalars}(ℂ)@span(…)・@dim{scalars}(ℂ)U
    for k in ["ℂ", "ℝ"] {
        let mark = format!("{{scalars}}({k})");
        out = out.replace(&format!("{{scalars}} ({k})"), &mark).replace(&format!("{mark} @span"), &format!("{mark}@span"));
        out = out.replace(&format!("{mark}@span"), &format!("span_{k}")).replace(&format!("@dim {mark}"), &format!("dim_{k} ")).replace(&format!("@dim{mark}"), &format!("dim_{k} "));
    }
    // 1 つの元の集合 @fracpart(b)
    while let Some((head, rest)) = out.split_once("@fracpart").map(|(a, b)| (a.to_string(), b.trim_start().to_string())) {
        let cs: Vec<char> = rest.chars().collect();
        let Some(end) = matching(&cs, 0) else { break };
        out = format!("{head}{{{}}}{}", cs[1..end].iter().collect::<String>(), cs[end + 1..].iter().collect::<String>());
    }
    out = out.replace("@ker", "ker ").replace("@dim", "dim ").replace("@span", "span").replace("{scalars}", "").replace("^(⟂)", "⊥").replace("^(∗)", "*").replace("{Lambda}", "Λ").replace("{vec_F}_", "𝔽").replace("^(-1)", "⁻¹");
    for (k, c) in "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().enumerate() {
        out = out.replace(&format!("^({k})"), &c.to_string());
    }
    if let Some(at) = out.find('𝔽') {
        let from = at + '𝔽'.len_utf8();
        let digits: String = out[from..].chars().take_while(|c| c.is_ascii_digit()).collect();
        let low: String = digits.bytes().filter_map(|b| "₀₁₂₃₄₅₆₇₈₉".chars().nth(usize::from(b - b'0'))).collect();
        out.replace_range(from..from + digits.len(), &low);
    }
    for n in ["varphi", "phi", "psi", "theta", "rho", "sigma", "tau", "lambda", "mu", "alpha", "beta", "omega"] {
        out = out.replace(&format!("{{{n}}}"), n).replace(n, &screen_name(n));
    }
    // 番号の添字 x_1
    let mut low = String::new();
    let mut sub = false;
    for c in out.chars() {
        match c.to_digit(10) {
            Some(d) if sub => low.push("₀₁₂₃₄₅₆₇₈₉".chars().nth(d as usize).unwrap_or(c)),
            _ => {
                sub = c == '_';
                low.push(c);
            }
        }
    }
    for d in "₀₁₂₃₄₅₆₇₈₉".chars() {
        low = low.replace(&format!("_{d}"), &d.to_string());
    }
    out = low;
    for c in 'A'..='Z' {
        out = out.replace(&format!("{{cal_{c}}}"), &c.to_string());
    }
    // 多項式の空間 {polys}(ℝ,t,n)
    while let Some((head, rest)) = out.split_once("{polys}").map(|(a, b)| (a.to_string(), b.trim_start().to_string())) {
        let cs: Vec<char> = rest.chars().collect();
        let Some(end) = matching(&cs, 0) else { break };
        let args = split_args(&cs[1..end].iter().collect::<String>()).unwrap_or_default();
        let [k, t, n] = args.as_slice() else { break };
        let less = n.text.strip_suffix("-1").and_then(|n| n.strip_prefix('(')).and_then(|n| n.strip_suffix(')'));
        let size = less.map_or_else(|| format!("{} 次以下", n.text), |n| format!("{n} 次未満"));
        out = format!("{head}{}[{}]（{size}）{}", k.text, t.text, cs[end + 1..].iter().collect::<String>());
    }
    out.replace("  ", " ").trim().to_string()
}

/// 空白を、名前がくっつかない所だけ外す
fn tidy(text: &str) -> String {
    let cs: Vec<char> = text.trim().chars().collect();
    let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
    let mut out = String::new();
    for (k, c) in cs.iter().enumerate() {
        if *c != ' ' {
            out.push(*c);
        } else if word(cs[..k].iter().rfind(|c| **c != ' ')) && word(cs[k..].iter().find(|c| **c != ' ')) && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    out
}

/// 空間の言葉があるか（字の並びだけの、早い見分け）
fn worded(line: &str) -> bool {
    // ker(d: Ω¹(M) → Ω²(M)) は、微分形式の空間（文書 39 の WF8）
    !["(d;", "H_(d R)", "H_(dR)", "@dim H^("].iter().any(|w| line.contains(w)) && ["@span", "@ker", "@dim", "Im", "{polys}", "@spacemap", "@spaceall", "{repr}", "{scalars}", "{Lambda}", "{vec_F}_", "{Hom}"].iter().any(|w| line.contains(w))
}

/// これから読む行だけに見る言葉（ほかの行にあるだけなら、開かない）
fn hinted(line: &str) -> bool {
    // ∈ の後ろの空白で、読む道が変わらないように（`A ∈ ℝ^(2×2)` を、値の無い文の「偽」と答えていた）
    let line = &["∈", "∉", "="].iter().fold(line.to_string(), |t, m| t.replace(&format!("{m} "), m));
    line.contains('⟂') || ["@class", "{relations}", ")∧(", "⊕", "⊙", "@det", "@tr", "@rank", "∈M_", "∉M_"].iter().any(|w| line.contains(w)) || line.starts_with("@arrow") && line.contains("M_") || bracketed(line) || line.contains("∈ℝ^(") && !line.contains("^(×)") && line.contains('×') && !line.contains(['⦃', '@']) || line.contains("^(∗)") || line.contains("{extend}") || line.starts_with("@forall(") && line.contains('ℂ') || line.contains("@rank") && line.contains('i') || line.replace("ℂ^(×)", "").contains("∈ℂ^(") || (line.contains("=ℝ^(") || line.contains("=ℂ^(")) && !line.contains('⦃')
}

/// 条件で書いた集合の名前を足した辺 $U+V=\mathbb R^3$ があるか（部分空間の和）
fn sums(line: &str, src: &str) -> bool {
    let named = |n: &str| src.lines().any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().strip_prefix('=').is_some_and(|r| r.trim_start().starts_with('⦃'))));
    line.contains('+') && line.contains(['=', '≠', '⊆', '⊂', '⊇']) && line.split(['=', '≠', '⊆', '⊂', '⊇', '∧', '∨', '⇒', '⇔']).any(|s| {
        let s = s.trim().trim_start_matches('(').trim_end_matches(')');
        s.contains('+') && s.split('+').all(|n| n.trim().len() == 1 && n.trim().starts_with(|c: char| c.is_ascii_uppercase()) && named(n.trim()))
    })
}

/// 標準の基底での行列 `[T]`・`[S∘T]`（大文字で始まり、コンマの無い角括弧）
fn bracketed(line: &str) -> bool {
    line.split('[').skip(1).any(|t| t.split_once(']').is_some_and(|(i, _)| i.trim_start().starts_with(|c: char| c.is_ascii_uppercase()) && !i.contains([',', '∣', '='])))
}

impl<'a> World<'a> {
    fn new(lines: Vec<String>, params: &'a Params) -> World<'a> {
        let mut w = World { params, lines, defs: BTreeMap::new(), declared: BTreeMap::new(), maps: RefCell::default(), spaces: RefCell::default(), custom: None, busy: RefCell::default() };
        for l in w.lines.clone() {
            if let Some((name, d)) = maps::declaration(&l) {
                w.declared.entry(name).or_insert(d);
                continue;
            }
            let Some((name, def)) = definition(&l) else { continue };
            w.defs.entry(name).or_insert(def);
        }
        // 始域・終域が、空間の名前 V=ℝ[t]_{≤2}
        let named: Vec<String> = w.declared.iter().filter(|(_, d)| [&d.from, &d.to].iter().any(|t| named_text(t).and_then(|n| w.constant(&n)).is_some_and(|c| worded_space(&c) || c.starts_with("ℝ^(")))).map(|(n, _)| n.clone()).collect();
        for n in named {
            if let Some(d) = w.declared.get_mut(&n) {
                d.own = true;
            }
        }
        w
    }

    pub fn slider(&self, name: &str) -> Option<Option<Rat>> {
        if self.defs.contains_key(name) || self.declared.contains_key(name) {
            return None;
        }
        let v = self.params.get(name)?;
        Some((v.im == 0.0).then(|| Rat::decimal(&format!("{}", v.re))).flatten())
    }

    pub fn constant(&self, name: &str) -> Option<String> {
        if let Some(Def::Value(t)) = self.defs.get(name) { Some(t.clone()) } else { None }
    }

    pub fn function(&self, name: &str) -> Option<(Vec<String>, String)> {
        if let Some(Def::Function(p, b)) = self.defs.get(name) { Some((p.clone(), b.clone())) } else { None }
    }

    /// 自分で決めた和と定数倍の、行の名前
    fn custom_names(&self) -> Vec<String> {
        let tuple = self.defs.iter().find(|(_, d)| matches!(d, Def::Value(t) if is_tuple(t))).map(|(n, _)| n.clone());
        ["⊕".to_string(), "⊙".to_string()].into_iter().chain(tuple).collect()
    }

    /// 始域と終域を書いた写像か
    pub fn is_map(&self, name: &str) -> bool {
        self.declared.contains_key(name)
    }

    fn known(&self, name: &str) -> bool {
        self.defs.contains_key(name) || self.declared.contains_key(name)
    }

    pub fn parse(&self, text: &str, env: &element::Env) -> Option<Expr> {
        // 写像の名前だけの式 D^3 では、呼び出しの名前にしない
        let called = |n: &String| { let w = crate::views::written(n); let t: String = text.chars().filter(|c| *c != ' ').collect(); t.contains(&format!("{w}(")) || t.contains(&format!("{w}'")) };
        let mut names: Vec<String> = self.defs.iter().filter(|d| matches!(d.1, Def::Function(..))).map(|d| d.0.clone()).filter(called).collect();
        names.extend(self.declared.keys().filter(|n| called(n)).cloned());
        names.extend(env.iter().filter(|l| l.1.arg.is_some()).map(|l| l.0.clone()));
        // p'（p=t^2 と決めた多項式）
        names.extend(self.defs.keys().filter(|n| text.contains(&format!("{n}'"))).cloned());
        crate::parser::parse_with(text, &names).ok()
    }

    /// 名前の途中で自分に戻らないように、中身を計算する
    fn guarded<T>(&self, name: &str, f: impl FnOnce() -> Result<Option<T>, String>) -> Result<Option<T>, String> {
        if !self.busy.borrow_mut().insert(name.into()) {
            return Ok(None);
        }
        let out = f();
        self.busy.borrow_mut().remove(name);
        out
    }

    /// 名前が写像なら、その写像
    pub fn map(&self, name: &str) -> Result<Option<Rc<maps::Map>>, String> {
        if let Some(m) = self.maps.borrow().get(name) {
            return Ok(m.clone());
        }
        let m = self.guarded(name, || maps::Map::read(self, name))?.map(Rc::new);
        self.maps.borrow_mut().insert(name.into(), m.clone());
        Ok(m)
    }

    /// 合う型の線型写像を、文から（写像の名前・行列の式・合成）
    pub(crate) fn linear(&self, text: &str) -> Result<Option<Linear>, String> {
        Ok(self.operator(text)?.map(|o| o.linear))
    }

    /// 名前が空間の定義なら、その空間
    fn named(&self, name: &str) -> Result<Option<Space>, String> {
        if let Some(s) = self.spaces.borrow().get(name) {
            return Ok(s.clone());
        }
        let Some(text) = self.constant(name) else { return Ok(None) };
        let s = self.guarded(name, || self.space(&text))?;
        self.spaces.borrow_mut().insert(name.into(), s.clone());
        Ok(s)
    }

    /// 文が使う名前（定義をたどって）
    fn reach(&self, text: &str) -> BTreeSet<String> {
        let mut seen = BTreeSet::new();
        let mut next = words(text);
        while let Some(n) = next.pop() {
            let base = n.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_').to_string();
            let n = if self.known(&n) || self.params.contains_key(&n) { n } else { base };
            if !(self.known(&n) || self.params.contains_key(&n)) || !seen.insert(n.clone()) {
                continue;
            }
            match self.defs.get(&n) {
                Some(Def::Value(t) | Def::Function(_, t)) => next.extend(words(t)),
                None => {}
            }
            if let Some(d) = self.declared.get(&n) {
                next.extend(d.texts().iter().flat_map(|t| words(t)));
            }
        }
        seen
    }

    /// 空間の言葉か、写像・空間の言葉で決めた名前を使っているか（$\{(x,y,z)\mid x+y+z=0\}$ だけの行は、今までの集合の図のまま）
    fn strict(&self, text: &str) -> bool {
        worded_space(text) || self.reach(text).iter().any(|n| self.declared.get(n).is_some_and(|d| d.spacey()) || matches!(self.defs.get(n), Some(Def::Value(t)) if worded_space(t)))
    }
}

/// 空間を作る言葉（虚部の Im は、`Im T` の T が写像か行列のときだけなので、ここでは数えない）
fn worded_space(t: &str) -> bool {
    ["@span", "@ker", "{polys}", "{scalars}", "{Lambda}", "{vec_F}_"].iter().any(|w| t.contains(w)) || t.contains("M_") && t.contains("(ℝ)") || t.split("ℝ^(").skip(1).any(|r| r.split(')').next().is_some_and(|n| n.contains('×')))
}

/// 文の中の名前
fn words(text: &str) -> Vec<String> {
    let mut out = Scan::new(text).map(|s| s.names()).unwrap_or_default();
    if out.is_empty() {
        out = text.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '{' || c == '}')).filter(|t| !t.is_empty()).map(unwritten).collect();
    }
    out
}

/// `N=右辺`・`f(a,b)=右辺` を読む
fn definition(line: &str) -> Option<(String, Def)> {
    if line.starts_with('@') {
        return None;
    }
    let sides = split_outside(line, '=')?;
    let [left, _, ..] = sides.as_slice() else { return None };
    let right = line.chars().skip(sides[1].at).collect::<String>();
    let head = tidy(&left.text);
    if head.contains(['<', '>', '≤', '≥', '∈', '⊆', '≠', '⇔']) {
        return None;
    }
    let cs: Vec<char> = head.chars().collect();
    if let Some(open) = cs.iter().position(|c| *c == '(').filter(|o| *o > 0 && cs[o - 1] != '^' && cs[o - 1] != '_') {
        if matching(&cs, open) != Some(cs.len() - 1) {
            return None;
        }
        let name = named_text(&cs[..open].iter().collect::<String>())?;
        let inner: String = cs[open + 1..cs.len() - 1].iter().collect();
        let args: Vec<String> = split_args(&inner)?.iter().map(|a| named_text(&a.text)).collect::<Option<_>>()?;
        let one = args.iter().collect::<BTreeSet<_>>().len() == args.len() && !args.is_empty();
        return one.then_some((name, Def::Function(args, tidy(&right))));
    }
    let name = named_text(&head)?;
    // 画面は M_2(ℝ)=S⊕K の左辺を M_2 にする
    if right.contains('⊕') && name.strip_prefix('M').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())) {
        return None;
    }
    (!["x", "y", "z"].contains(&name.as_str())).then(|| (name, Def::Value(tidy(&right))))
}

/// 名前 1 つの文なら、その名前
fn named_text(text: &str) -> Option<String> {
    let t = text.trim();
    let body = t.strip_prefix('{').and_then(|t| t.split_once('}')).map(|(a, b)| (a, b)).unwrap_or((t, ""));
    let ok = |s: &str| s.chars().all(|c| c.is_alphanumeric() || c == '_');
    if t.is_empty() || !ok(body.0) || !ok(body.1) || !t.trim_start_matches('{').starts_with(char::is_alphabetic) || "ℝℂℚℤℕ".contains(t.chars().next()?) {
        return None;
    }
    let s = Scan::new(t)?;
    match (s.tok(0), s.len_tokens()) {
        (Some(Tok::Var(v)), 1) => Some(v.clone()),
        _ => None,
    }
}

/// 組の行 `V=((0,∞),⊕,⊙)` か
fn is_tuple(line: &str) -> bool {
    line.contains(",⊕") || line.contains(", ⊕")
}

/// 式の一覧 `lines` の中で読んだ、空間の文（ほかの機能の口。空間でなければ None）
#[allow(dead_code)]
pub(crate) fn space_of(lines: &[String], params: &Params, text: &str) -> Result<Option<Space>, String> {
    World::new(lines.to_vec(), params).space(text)
}

/// 式の一覧 `lines` の中で読んだ、線型写像 $T:V\to W$ の文（ほかの機能の口。写像でも行列でもなければ None）
#[allow(dead_code)]
pub(crate) fn linear_of(lines: &[String], params: &Params, text: &str) -> Result<Option<Linear>, String> {
    World::new(lines.to_vec(), params).linear(text)
}

thread_local! {
    /// 両辺を空間として比べる行を読んでいるか（[`World::relation`]）
    static COMPARED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static SHOWN: RefCell<Vec<(String, Shown)>> = const { RefCell::new(Vec::new()) };
    /// 数・行列に書き直した行が、書き直した所で使った名前
    static USED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 行列・次元・部分空間の式を、数にして文に入れたか（スライダーがあるとき）
    static PUT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// 書き直した行の読み方の注
    static READING: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 書き直した行 `@space(番号)` の答え
pub(crate) fn shown(source: &str) -> Option<Shown> {
    SHOWN.with(|s| s.borrow().iter().find(|x| x.0 == source.trim()).map(|x| x.1.clone()))
}

/// 今読んでいる行が、空間の言葉で答えた `name` の定義の行か（写像 D: V → V に、数の関係の判定を重ねて出さないように）
pub(crate) fn defines(name: &str) -> bool {
    SHOWN.with(|s| s.borrow().iter().any(|x| x.1.defines.as_deref() == Some(name)))
}

/// 行の式に、スライダーで変わる数を入れたか（描く側が uniform にして、シェーダーを組み立て直さないように）
pub(crate) fn numbers_put() -> bool {
    PUT.with(|p| p.get())
}

/// 行を読んだ後に、書き直した所で使った名前を数える
pub(crate) fn explain(params: &Params) {
    USED.with(|u| note(&u.borrow(), params));
    READING.with(|n| n.borrow().iter().for_each(|n| crate::expand::add_note(n)));
}

pub(crate) fn note(names: &[String], params: &Params) {
    for n in names {
        if params.contains_key(n) {
            crate::expand::note_params(std::slice::from_ref(n));
        } else {
            crate::expand::note_used(n);
        }
    }
}

fn remember(line: &str, s: Shown) -> String {
    let n = line.bytes().chain(s.kind.bytes()).chain(s.notes.iter().flat_map(|n| n.bytes())).fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3));
    let key = format!("@space({})", n % 1_000_000_007);
    SHOWN.with(|x| x.borrow_mut().push((key.clone(), s)));
    key
}

/// 式の一覧の行 `src`（改行区切り）と、これから読む行 `rows` の、空間の言葉を開く。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    SHOWN.with(|s| s.borrow_mut().clear());
    USED.with(|s| s.borrow_mut().clear());
    PUT.with(|p| p.set(false));
    READING.with(|s| s.borrow_mut().clear());
    // 縦のベクトルで書いた写像 φ⟦x;y⟧=… は、φ(x,y)=… に
    let columns = columns::Columns::new(src.lines().map(str::trim).chain(rows.iter().map(|r| r.trim())), params);
    let turned = columns.as_ref().map(|c| src.lines().map(|l| c.rewrite(l.trim()).unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n"));
    if let Some(c) = &columns {
        for r in rows.iter_mut() {
            if let Some(t) = c.rewrite(r.trim()) {
                *r = t;
            }
        }
    }
    let turned = turned.filter(|t| t != src);
    let src = turned.as_deref().unwrap_or(src);
    // 双対基底の 1 本 b_1^*(v) を、関数に（文書 37 の LN9）
    let mut listed: Vec<String> = src.lines().map(String::from).collect();
    let duals = duals::open(&mut listed, rows, params)?;
    let turned = if duals.is_some() { Some(listed.join("\n")) } else { turned.clone() };
    let src = turned.as_deref().unwrap_or(src);
    if let Some(d) = &duals {
        USED.with(|u| u.borrow_mut().extend(d.uses.iter().cloned()));
        READING.with(|u| u.borrow_mut().extend(d.notes.iter().cloned()));
    }
    let own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    if !src.lines().chain(own.iter().map(String::as_str)).any(worded) && !own.iter().any(|l| hinted(l) || compound::integral(l) || l.contains("{invertible}") || sums(l, src)) {
        return Ok(turned);
    }
    let mut lines: Vec<String> = Vec::new();
    for l in src.lines().map(str::trim).chain(own.iter().map(String::as_str)).filter(|l| !l.is_empty()) {
        if !lines.iter().any(|x| x == l) {
            lines.push(l.to_string());
        }
    }
    let ops = custom::Ops::find(&lines, params);
    let world = World { custom: ops, ..World::new(lines, params) };
    let mut out: Vec<String> = Vec::new();
    let mut changed = false;
    for l in src.lines().map(str::trim).filter(|l| !l.is_empty()) {
        match world.listed(l) {
            None => out.push(l.to_string()),
            Some(new) => {
                changed = true;
                out.extend(new.lines().map(String::from));
            }
        }
    }
    for r in rows.iter_mut() {
        let line = r.trim().to_string();
        if line.is_empty() {
            continue;
        }
        if let Some(s) = world.operation_row(&line) {
            *r = remember(&line, s);
            continue;
        }
        let line = match world.custom.as_ref().filter(|_| !is_tuple(&line)).and_then(|o| o.rewrite(&line)) {
            Some(t) => {
                *r = t.clone();
                USED.with(|u| u.borrow_mut().extend(world.custom_names()));
                t
            }
            None => line,
        };
        // Λ を自分で決めた行列・関数の Λ^2 は、外積ではない
        if line.contains("{Lambda}") && world.lines.iter().any(|l| l.trim_start().strip_prefix("{Lambda}").is_some_and(|r| r.trim_start().starts_with(['=', '(']) && l.contains('='))) {
            continue;
        }
        // det A ≠ 0 ⇔ ker A = {0} のように、文の一部になった空間の等式（文書 37 の LN8）
        if let Some(t) = world.compound(&line) {
            USED.with(|u| u.borrow_mut().extend(world.reach(&line)));
            *r = t;
            continue;
        }
        // 代数の記号 ⊕_(K)・関係の定義 ⇔ の行は、空間の行ではない
        if line.contains("⊕_(") || line.contains('⇔') && !line.starts_with("@spaceall") && !line.starts_with("@forall") {
            continue;
        }
        // Im・ker だけの行は、数の虚部・関数の値域・群の準同型の核でもある。空間の写像を使わなければ、読めなくても今までの道へ
        let shared = world.shared(&line);
        if let Some(s) = world.row(&line).or_else(|e| if shared { Ok(None) } else { Err(e) })? {
            *r = remember(&line, s);
        } else if let Some(t) = world.values(&line).or_else(|e| if shared { Ok(None) } else { Err(e) })? {
            USED.with(|u| u.borrow_mut().extend(world.reach(&line)));
            READING.with(|u| u.borrow_mut().extend(world.reading(&line)));
            PUT.with(|p| p.set(!params.is_empty()));
            *r = t;
        }
    }
    if changed && !params.is_empty() {
        PUT.with(|p| p.set(true));
    }
    Ok(if changed { Some(out.join("\n")) } else { turned })
}

fn shown_name(name: &str) -> String {
    match name.strip_prefix("cal_") {
        Some(c) => c.to_string(),
        None => screen_name(name),
    }
}
