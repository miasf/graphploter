//! 読み方が 2 つ以上ある記号を、上の行と式の形から 1 つに決めて、ほかの段がもう読める書き方に直す段。
//!
//! | 記号 | 読み方を決めるもの | 直した書き方 |
//! |---|---|---|
//! | $(a,b)$ | 整数の文字・数で、相手が 1 つの数なら最大公約数。ベクトルの文字なら内積 | `gcd(a,b)`・`@dot(a,b)` |
//! | $[a,b]$ | 整数で、相手が 1 つの数なら最小公倍数。行列の隣なら行ベクトル | `lcm(a,b)`・`⟦a,b⟧` |
//! | $A'$・$\overline A$・$a^*$ | 決めた行 $A'=\{5,6\}$・$\overline A=U\setminus A$・$a^*=3$ があれば、その名前 | 別の名前か、その値 |
//! | $A'$ | 決めていない集合の演算・確率の中なら補集合 | `Aᶜ` |
//! | $\overline{\phantom A}$ | ∧・∨ の上なら否定、区間の名前の上なら閉包、データの上なら平均 | `¬(…)`・`@cl(…)`・平均の値 |
//! | $z^*$・$\mathbb R^*$ | 複素数の文字なら共役、数の集合なら 0 でない元（単元） | `conj(z)`・`ℝ^(×)` |
//! | $e$・$i$・$\pi$・$\Gamma$ | 数を決めた行 $e=\frac12$・$i=3$ があれば、その値 | 値 |
//! | $f^2$ | 上の行が $f^2=f\circ f$ なら合成 | `f(f(x))` |
//! | $a_k$ | 上の行で $k=4$ と決めてあれば、その番号 | `a_(4)` |
//! | $\binom12$ | 行列・大きさ・内積の中、上の数が小さい等式なら列ベクトル | `⟦1;2⟧` |
//! | $\chi(K_4)$ | 完全グラフ・閉路の名前なら彩色数 | 値 |
//! | $a\times b$ | 両側が数の文字なら積 | `a*b` |
//! | $\varphi(ab)$・$T(u+v)$・$d(x,y)$ | 「$\varphi\colon G\to H$ は準同型」「$T$ は線型写像」「$d$ は距離」の行 | （真偽を答える） |
//!
//! - **読み分けを決めるのはここだけ**。ほかの段は、直した後の書き方を読む。1 つの記号の前からある読み分け（波括弧は `textbook/braces.rs`・
//!   自分の関数 $\pi(x,y)$ は `own_letters.rs`・交換子と転置は `textbook/matrix_notations.rs`・$\log$ の底は `second_reading.rs`）には触らない
//! - 形か上の行で決まるときだけ直す。少しでも違えば、そのまま次の段へ渡す
//! - どう読んだかと、別の意味で使うときの書き方は、答えの注に書く（[`settled`]・`remarks.rs`）

use std::cell::RefCell;

use crate::equation::Plot;
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{Constant, Rel, Tok};

mod adjoint;
mod brackets;
mod columns;
mod inner;
mod linear;
mod metric;
mod names;
mod remarks;
mod signs;
mod words;

/// 一覧と、これから読む行 1 つ
pub(crate) struct Page<'a> {
    params: &'a Params,
    /// 一覧の行（自分の行は、あれば `own` 番目）
    lines: Vec<String>,
    own: Option<usize>,
    row: String,
    notes: Vec<String>,
    /// 文から消えた名前（定義の行・スライダー）
    used: Vec<String>,
}

/// 1 文字の種類（上の行で決まるもの）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Whole,
    Real,
    Complex,
    Vector,
    Matrix,
    Set,
}

impl Page<'_> {
    /// 自分の行のほかの行
    fn others(&self) -> impl Iterator<Item = &String> {
        let own = self.own;
        self.lines.iter().enumerate().filter(move |(k, _)| Some(*k) != own).map(|l| l.1)
    }

    /// 自分より上の行（自分の行が一覧に無ければ、全部）
    fn above(&self) -> &[String] {
        &self.lines[..self.own.unwrap_or(self.lines.len())]
    }

    fn note(&mut self, n: impl Into<String>) {
        let n = n.into();
        if !self.notes.contains(&n) {
            self.notes.push(n);
        }
    }

    /// 自分の行を書き直す（一覧の中の写しも）
    fn put(&mut self, text: String) {
        if let Some(k) = self.own {
            self.lines[k] = text.clone();
        }
        self.row = text;
    }

    fn answer(&mut self, kind: String) {
        let text = crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
        self.put(text);
    }

    /// 名前を決めた行 `v=…` の右辺（自分の行のほか）
    fn value(&self, v: &str) -> Option<&str> {
        self.others().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            (name(h)? == v && !r.starts_with('=')).then(|| r.trim())
        })
    }

    /// 文字の種類。決まっていなければ None
    fn kind(&self, v: &str) -> Option<Kind> {
        if let Some(x) = self.params.get(v) {
            return Some(if x.im != 0.0 { Kind::Complex } else if x.re.fract() == 0.0 { Kind::Whole } else { Kind::Real });
        }
        for l in self.others() {
            if let Some((names, ..)) = crate::textbook::whole_claims::ranged(l) {
                if names.iter().any(|n| n == v) {
                    return Some(if l.contains('ℚ') { Kind::Real } else { Kind::Whole });
                }
            }
            let Some((names, set)) = l.split_once('∈').filter(|(_, s)| !s.contains('∈')) else { continue };
            if !names.split(',').any(|n| name(n).as_deref() == Some(v)) {
                continue;
            }
            let set: String = set.chars().filter(|c| !c.is_whitespace()).collect();
            return match set.as_str() {
                "ℝ" | "ℚ" => Some(Kind::Real),
                "ℂ" => Some(Kind::Complex),
                s if s.starts_with("M_") => Some(Kind::Matrix),
                s if s.starts_with("ℝ^(") || s.starts_with("ℂ^(") || s.starts_with("[-∞,∞]×") => (!s.contains("×") || !s.starts_with('ℝ')).then_some(Kind::Vector),
                s => self.others().any(|l| l.split_once("は").is_some_and(|(n, w)| n.trim() == s && (w.contains("ベクトル空間") || w.contains("線形空間") || w.contains("線型空間") || w.contains("内積空間") || w.contains("ヒルベルト空間")))).then_some(Kind::Vector),
            };
        }
        let r = self.value(v)?;
        if r.starts_with('⟦') {
            return Some(if r.contains(',') { Kind::Matrix } else { Kind::Vector });
        }
        if r.starts_with('⦃') || r.starts_with("(⦃") {
            return Some(Kind::Set);
        }
        let s = Scan::new(r)?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() > 1).then_some(Kind::Vector)
    }

    /// 定義・宣言・スライダーのどれかがある名前か
    fn known(&self, v: &str) -> bool {
        self.params.contains_key(v)
            || self.others().any(|l| {
                let Some(s) = Scan::new(l) else { return l.contains(v) };
                let head = s.tok(0) == Some(&Tok::Var(v.into()));
                head && match s.tok(1) {
                    Some(Tok::Rel(Rel::Eq)) | Some(Tok::Sub) => true,
                    Some(Tok::LParen) => s.close(1).is_some_and(|e| s.tok(e + 1) == Some(&Tok::Rel(Rel::Eq))),
                    _ => false,
                } || l.contains('∈') && l.split_once('∈').is_some_and(|(n, _)| n.split(',').any(|n| name(n).as_deref() == Some(v)))
                    || l.split_once([':', 'は']).is_some_and(|(n, _)| n.split(',').any(|n| name(n).as_deref() == Some(v)))
            })
    }
}

/// 文が名前 1 つなら、その名前（字句の名前）
fn name(t: &str) -> Option<String> {
    let s = Scan::new(t.trim())?;
    match (s.tok(0), s.len_tokens()) {
        (Some(Tok::Var(v)), 1) => Some(v.clone()),
        _ => None,
    }
}

/// 字句の並び `spans`（始まり・終わりの次・新しい文。左から順）を入れ替えた文
fn replaced(s: &Scan, spans: &[(usize, usize, String)]) -> String {
    let (mut out, mut at) = (String::new(), 0);
    for (a, b, t) in spans {
        out += &s.chars(at, s.start(*a));
        // 前の英字の名前とくっつかないように
        if out.ends_with(|c: char| c.is_alphabetic()) && t.starts_with(|c: char| c.is_alphabetic()) {
            out.push(' ');
        }
        out += t;
        at = s.end(b - 1);
    }
    out + &s.chars(at, s.len())
}

/// 空白を除いた文
fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文字の無い数の式の値
pub(crate) fn constant(t: &str) -> Option<f64> {
    let s = Scan::new(t)?;
    let plain = (0..s.len_tokens()).all(|k| match s.tok(k) {
        Some(Tok::Num(_) | Tok::Const(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::Caret | Tok::LParen | Tok::RParen) => true,
        Some(Tok::Func(f)) => matches!(f, Func::Sqrt | Func::Exp | Func::Ln),
        _ => false,
    });
    if !plain || s.len_tokens() == 0 {
        return None;
    }
    evaluated(t, &Params::new())
}

/// 数の式の値（ほかの段の記録には触らない）。複素数なら None
fn evaluated(t: &str, params: &Params) -> Option<f64> {
    let e = crate::parser::parse(t).ok()?;
    let v = crate::discrete::letters::value(&e, params)?.0;
    (v.im.abs() < 1e-12 * (1.0 + v.re.abs()) && v.re.is_finite()).then_some(v.re)
}

type Step = fn(&mut Page);
/// 上から順に掛ける段。前の段が直した文を、後の段が読む
const STEPS: &[Step] = &[words::sheet, names::decided, names::constants, names::values, names::sets, names::points, names::hats, signs::basis, names::iterates, names::indices, signs::complements, signs::overlines, signs::conjugates, signs::units, signs::products, columns::read, signs::graphs, signs::fractions, signs::slashes, brackets::read, inner::read, metric::read, adjoint::read, words::homomorphisms, linear::read];

thread_local! {
    /// 直した後の行の文と、その注
    static TOLD: RefCell<Option<(String, Vec<String>)>> = const { RefCell::new(None) };
    /// この段の中で、ほかの段を呼んでいる間
    static BUSY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 直した行の注と、文から消えた名前
#[derive(Default)]
pub(crate) struct Meant {
    pub src: Option<String>,
    notes: Vec<String>,
    used: Vec<String>,
}

/// 一覧 `src` と、これから読む行を書き直す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Meant {
    let mut out = Meant::default();
    // 2 つ目からは、交点の相手の行（画面が一緒に渡す）
    let Some(row) = rows.first_mut() else { return out };
    if row.trim().is_empty() || BUSY.with(|b| b.get()) || crate::implicit_maps::fragment() || crate::derivatives::answered(row).is_some() {
        return out;
    }
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let own = lines.iter().rposition(|l| l == row.trim());
    // 画面は、関数の等式の行 T(u+v)=T(u)+T(v) では、自分の行を 2 回渡す。写しを、T を決める別の行と数えない
    lines.iter_mut().enumerate().filter(|(k, l)| Some(*k) != own && l.as_str() == row.trim()).for_each(|(_, l)| l.clear());
    let mut page = Page { params, lines, own, row: row.trim().to_string(), notes: Vec::new(), used: Vec::new() };
    let before = page.lines.clone();
    BUSY.with(|b| b.set(true));
    for step in STEPS {
        step(&mut page);
        if crate::derivatives::answered(&page.row).is_some() {
            break;
        }
    }
    BUSY.with(|b| b.set(false));
    if page.row != row.trim() {
        *row = page.row;
    }
    out.src = (page.lines != before).then(|| page.lines.join("\n"));
    out.notes = page.notes;
    out.used = page.used;
    out
}

/// 定義の表ができた後に、消えた名前を「使った」に入れ、注を覚える
pub(crate) fn remember(meant: Meant, row: Option<&String>, params: &Params) {
    let (sliders, defs): (Vec<String>, Vec<String>) = meant.used.into_iter().partition(|n| params.contains_key(n));
    if !sliders.is_empty() {
        crate::expand::note_params(&sliders);
    }
    if !defs.is_empty() {
        crate::generic::also(Vec::new(), defs);
    }
    TOLD.with(|t| *t.borrow_mut() = row.filter(|_| !meant.notes.is_empty()).map(|r| (r.trim().to_string(), meant.notes)));
}

/// これから読む行の注（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Vec<String>);

pub(crate) fn kept(source: &str) -> Kept {
    Kept(TOLD.with(|t| t.borrow().as_ref().filter(|t| t.0 == source.trim()).map_or(Vec::new(), |t| t.1.clone())))
}

/// 答えに、読み方の注を付ける
pub(crate) fn settled(read: Result<Plot, String>, source: &str, kept: Kept, params: &Params) -> Result<Plot, String> {
    let plot = read?;
    let kind = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
    // 読めなかった * を、数の文字と読んだ答え
    if kind.contains("∗ = ") {
        return Err("右上の * の読み方が決まりません。複素数の共役なら z ∈ ℂ の行か \\overline{z}、行列の随伴なら A ∈ M_n(ℂ) の行、別の名前なら a^* = 3 のような行を足してください".into());
    }
    let said = crate::expand::notes();
    for n in kept.0.iter().cloned().chain(remarks::read(source, &kind, &said, params)) {
        if !said.contains(&n) {
            crate::expand::add_note(&n);
        }
    }
    Ok(plot)
}

/// 定数の字句の、画面の字
fn face(c: Constant) -> Option<(&'static str, &'static str, &'static str)> {
    Some(match c {
        Constant::E => ("e", "e", "自然対数の底は exp(1)"),
        Constant::I => ("i", "i", "虚数単位は √(−1)"),
        Constant::Pi => ("pi", "π", "円周率は 4 arctan 1"),
        _ => return None,
    })
}
