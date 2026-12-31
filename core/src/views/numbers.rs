//! 数の集合だけの行（文書 26 の SN5a）: ℝ は x 軸、ℝ²・ℂ は xy 平面、ℝ³ は空間、ℤ・ℕ は軸の上の点、ℚ は分母の小さい点とその閉包。積は形の積。
//!
//! - 届く文: `ℝ`・`ℝ^(2)`・`ℤ×ℝ`・`(0,∞)`（ℝ_{>0}）・`(ℤ∩[0,∞))`（ℤ_{≥0}・ℕ₀）・`(ℝ×ℤ)×ℝ`・`A=ℤ^(2)`・名前だけの `A`
//! - 因子を左から x, y, z の軸に置く（ℂ は実部・虚部の 2 本）。余った軸は 0。4 本以上は誤りの文
//! - 今までも描けた行（ℝ・ℂ・ℤ・ℕ と 1 つの略記）は、新しい行の印（⚙ の値 `line`）がある行だけここで描く。保存した行の図は変えない
//! - 積・略記の定義 `A=ℤ×ℝ` は [`claim`] が引き受けて、今までの道が読める集合 `A=⦃(x,y)∣(x,y)∈ℤ×ℝ⦄` にする（`(1,2)∈A`・`A∩⦃…⦄` に使える）
//! - 点の数に上限は付けない。間隔が画面の 2 画素より詰まる・点が画素より多いときだけ、点の代わりに薄く塗る
//!   （点の数は画素の数で抑えられるので、時間で区切る所は無い）
//! - ⚙: `q`（ℚ の分母の上限）・`closure`（ℚ の閉包を重ねる）。画面が送る `px` は 1 画素の幅（元の座標）
//! - 伸ばしてずらした集合 2ℤ・3ℤ+1・ℤ+iℤ と、それを使う行（文書 27 の NQ5）は `numbers/scaled.rs`
//! - テストは `core/tests/view_numbers.rs`・`core/tests/number_sets.rs`

use std::rc::Rc;

use super::table::number_text;
use super::{split_outside, unwritten, Claim, Known, Row, Shaped};
use crate::parser::{Expr, SetE};
use crate::scene::{Layer, Role, Scene, BREAK, P3};

pub(crate) mod grow;
pub(crate) mod elements;
pub(crate) mod extensions;
pub(super) mod scaled;
mod strips;
pub(crate) use scaled::{opened_sets as opened, plane_lattice, relations};

/// 根号の数の文の厳密値（複素数も）。根号と有理数だけで書けなければ None
pub(crate) fn radical(text: &str, params: &crate::eval::Params) -> Option<crate::exact::radical_field::Rad> {
    extensions::value(text, params).ok().flatten()
}

const NAMES: [&str; 3] = ["x", "y", "z"];
/// 点の印（8 px）どうしが近すぎる間隔 [px]。これより詰まった点は、点の集まりの小さい印に、線は細くする
const CROWDED: f64 = 14.0;
/// 画面（`flatDots.ts` の DENSE_DOTS）が小さい印にする点の数
const CLOUD: usize = 1000;

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

/// 因子 1 つ（端は、値を求める前の式と、含まないか）
#[derive(Debug, Clone)]
struct Part {
    text: String,
    /// ℝ ℂ ℤ ℕ ℚ
    letter: char,
    lo: Option<(Expr, bool)>,
    hi: Option<(Expr, bool)>,
}

/// 数の集合の積
#[derive(Debug, Clone)]
struct Product {
    /// 因子と、続けて並ぶ数（[`Product::MOST`] まで。軸の数を数えるには `axes`）
    parts: Vec<(Part, u64)>,
    /// 書いてある因子の数・実数の軸の数
    factors: u64,
    axes: u64,
    /// 今までの道にも絵がある行（ℝ・ℤ・1 つの略記だけ）
    plain: bool,
    /// 自然数でない冪
    bad: bool,
}

impl Product {
    const MOST: usize = 64;

    fn add(&mut self, part: &Part, times: u64) {
        let room = self.parts.len() < Product::MOST;
        match self.parts.last_mut() {
            Some((p, n)) if p.text == part.text => *n = n.saturating_add(times),
            _ if room => self.parts.push((part.clone(), times)),
            _ => {}
        }
        self.factors = self.factors.saturating_add(times);
        self.axes = self.axes.saturating_add(times.saturating_mul(if part.letter == 'ℂ' { 2 } else { 1 }));
    }

    /// 因子の文を 1 つずつ並べたもの
    fn texts(&self) -> Vec<&str> {
        self.parts.iter().flat_map(|(p, n)| std::iter::repeat_n(p.text.as_str(), *n as usize)).collect()
    }
}

/// 数の集合だけの文か（全部の行で呼ばれるので、字の並びで早く返す）
fn quick(text: &str) -> bool {
    text.contains(['ℝ', 'ℤ', 'ℕ', 'ℂ', 'ℚ', '∞']) && !text.contains(['⦃', '∣', '∈', '∉', '∪', '∖', '△', '=', '<', '>', '≤', '≥', '∧', '∨', '⇔', '⇒', '@', ';', '→', '↦', '⊆'])
}

fn read(text: &str) -> Option<Product> {
    if !quick(text) {
        return None;
    }
    let mut out = Product { parts: Vec::new(), factors: 0, axes: 0, plain: false, bad: false };
    product(text, &mut out)?;
    out.plain = out.factors == 1 && !text.contains(['×', '^']);
    Some(out)
}

/// 端の無い数の集合の積の、因子の文字（`ℝ^(2)×ℤ` → ℝ, ℝ, ℤ）。数の集合だけの文でなければ `None`（商の左側。`quotient.rs`）
pub(super) fn letters(text: &str) -> Option<Vec<char>> {
    let p = read(text).filter(|p| !p.bad && p.parts.iter().all(|(p, _)| p.lo.is_none() && p.hi.is_none()))?;
    // ℂ^{1000000007} の文字を 1 つずつ並べない（何千次元もの商は、どのみち描けない）
    (p.parts.iter().fold(0u64, |s, (_, n)| s.saturating_add(*n as u64)) <= 4096).then_some(())?;
    Some(p.parts.iter().flat_map(|(p, n)| std::iter::repeat_n(p.letter, *n as usize)).collect())
}

fn product(text: &str, out: &mut Product) -> Option<()> {
    let parts = split_outside(text, '×')?;
    if parts.is_empty() {
        return None;
    }
    for p in parts {
        let (base, times) = power(&p.text)?;
        let times = times.unwrap_or_else(|| {
            out.bad = true;
            1
        });
        match part(base) {
            Some(p) => out.add(&p, times),
            // 括弧でくくった積 (ℝ×ℤ)
            None => {
                let mut inner = Product { parts: Vec::new(), ..out.clone() };
                (inner.factors, inner.axes) = (0, 0);
                product(base.strip_prefix('(')?.strip_suffix(')')?, &mut inner)?;
                out.bad |= inner.bad;
                let (factors, axes) = (out.factors, out.axes);
                for _ in 0..times.min(Product::MOST as u64) {
                    inner.parts.iter().for_each(|(p, n)| out.add(p, *n));
                }
                out.factors = factors.saturating_add(inner.factors.saturating_mul(times));
                out.axes = axes.saturating_add(inner.axes.saturating_mul(times));
            }
        }
    }
    Some(())
}

/// 冪 `S^(3)` の底と指数（冪が無ければ 1、自然数でない名前・数なら `None`）。ほかの上付き（`ℝ^(×)`）は数の集合の冪ではない
fn power(text: &str) -> Option<(&str, Option<u64>)> {
    let Some((base, up)) = text.rsplit_once('^') else { return Some((text, Some(1))) };
    // `(ℝ^(2)×ℤ)`: 最後の ^ は括弧の中
    if split_outside(base, '×').is_none() {
        return Some((text, Some(1)));
    }
    let up = up.trim();
    let up = up.strip_prefix('(').and_then(|u| u.strip_suffix(')')).unwrap_or(up).trim();
    if up.is_empty() || !up.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_' | ' ')) {
        return None;
    }
    Some((base.trim(), up.parse().ok().filter(|n| *n > 0)))
}

/// 因子 1 つ: 数の集合・片方の端が ∞ の区間・整数か有理数との共通部分
fn part(text: &str) -> Option<Part> {
    let of = |letter, set: Option<&SetE>| {
        let (lo, hi) = match set {
            Some(s) => half_line(s)?,
            None => (None, None),
        };
        Some(Part { text: text.into(), letter, lo, hi })
    };
    match crate::parser::parse_set(text, &crate::expand::names()).ok()? {
        SetE::Numbers(c) => of(c, None),
        s @ SetE::Interval { .. } => of('ℝ', Some(&s)),
        // 略記は括弧つきで届く。書いたままの ℤ∩[0,∞) は集合の演算
        SetE::Inter(a, b) if text.starts_with('(') => match *a {
            SetE::Numbers(c @ ('ℤ' | 'ℕ' | 'ℚ')) => of(c, Some(&b)),
            _ => None,
        },
        _ => None,
    }
}

type End = Option<(Expr, bool)>;

/// どちらかの端が ∞ の区間の、有限の端
fn half_line(s: &SetE) -> Option<(End, End)> {
    let SetE::Interval { lo, hi, lo_open, hi_open } = s else { return None };
    let sign = |e: &Expr| match e {
        Expr::Num(v) if v.is_infinite() => v.signum(),
        Expr::Neg(a) if matches!(**a, Expr::Num(v) if v == f64::INFINITY) => -1.0,
        _ => 0.0,
    };
    let (a, b) = (sign(lo), sign(hi));
    if a > 0.0 || b < 0.0 || (a == 0.0 && b == 0.0) {
        return None;
    }
    Some(((a == 0.0).then(|| (lo.clone(), *lo_open)), (b == 0.0).then(|| (hi.clone(), *hi_open))))
}

/// 定義の行 `A=ℤ×ℝ` の名前と右辺
fn definition(text: &str) -> Option<(String, &str)> {
    let (left, right) = text.split_once('=')?;
    let name = crate::expand::set_def_name(left);
    (quick(right) && !quick(left) && crate::expand::definable(&name) && crate::expand::set_name_form(&name)).then(|| (name, right.trim()))
}

/// 積・略記の定義の行と、伸ばした集合の定義 `A=2ℤ` を引き受ける
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    product_claim(line, known).or_else(|| extensions::claim(line, known)).or_else(|| elements::claim(line, known)).or_else(|| strips::claim(line, known)).or_else(|| scaled::claim(line, known))
}

/// 複素数の集合 ℝ+iℝ の和か
pub(super) fn is_strip(text: &str) -> bool {
    strips::opened(text).is_some()
}

/// 積・略記の定義の行を引き受ける（ℝ・ℤ・ℚ だけの定義は、今までの道がそのまま読む）
fn product_claim(line: &str, known: &Known) -> Option<Claim> {
    let (name, right) = definition(line)?;
    let set = read(right)?;
    let bare = |p: &Part| p.lo.is_none() && p.hi.is_none();
    if known.params.contains_key(&name) || set.bad || set.factors > 4 || (set.plain && set.parts.iter().all(|(p, _)| bare(p))) {
        return None;
    }
    let texts = set.texts();
    let point = ["x", "y", "z", "w"][..texts.len()].join(",");
    let point = if texts.len() > 1 { format!("({point})") } else { point };
    let mut c = Claim::new("数の集合", line, &[&name]);
    c.instead = Some(format!("{}=⦃{point}∣{point}∈{}⦄", line.split_once('=')?.0, texts.join("×")));
    c.data = Some(Rc::new(set));
    Some(c)
}

/// 数の集合だけの行・その定義の行・その名前だけの行
pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(s) = extensions::row(row)?.or_else(|| elements::row(row)) {
        return Ok(s);
    }
    let marked = row.settings.on("line", false);
    let mut by_name = false;
    // ほかの行で決めた集合の A = ℂ は、ℂ の図でなく主張（文書 34 の NS4）
    if row.source.contains('ℂ') && crate::claim::is_set_equality(row.source, row.params) {
        return Ok(Shaped::No);
    }
    // ℝ+iℝ は、複素数の式の集合。{a + bi ∣ a, b ∈ ℚ} の図は ℚ×ℚ（文書 34 の NS4）
    let strip = strips::opened(row.source);
    let written = strips::product(strip.as_deref().unwrap_or(row.source));
    let complex = written.is_some();
    let row = &match (&written, strip) {
        (Some(t), _) => Row { source: t, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings },
        (None, Some(t)) => return Ok(Shaped::Rewrite(t)),
        (None, None) => Row { source: row.source, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings },
    };
    let (name, set, marked) = if let Some(set) = read(row.source) {
        (None, set, marked)
    } else if let Some((name, right)) = definition(row.source) {
        let Some(set) = read(right) else { return scaled::row(row) };
        (Some(name), set, marked)
    } else if let Some((name, set)) = named(row) {
        // 名前だけの行は、定義の行の印に従う
        by_name = true;
        (None, set, marked || row.settings_of(&name).on("line", false))
    } else {
        return scaled::row(row);
    };
    // 今までも描けた行は、新しい行の印があるときだけ（保存した図は変えない。文書 26 の D1）
    if set.plain && !marked && set.parts.iter().all(|(p, _)| p.letter != 'ℚ') {
        // 保存した `A=(0,∞)` と `A` の行は、∞ を座標にした点（何も見えない）だった。A は集合になったが、行の様子は変えない
        let point = set.parts.iter().all(|(p, _)| p.letter == 'ℝ' && p.lo.iter().chain(&p.hi).any(|e| e.1));
        return Ok(match (point, by_name) {
            (true, true) => Shaped::Scene(Scene::new("点")),
            (true, false) if name.is_some() => Shaped::Scene(Scene::default()),
            _ => Shaped::No,
        });
    }
    if set.bad {
        return Err("数の集合の冪は、ℝ^2・ℝ^3 のように自然数 1, 2, 3, … の数で書いてください".into());
    }
    let parts = set.parts.iter().map(|(p, n)| Ok((Seen::new(row, p)?, *n))).collect::<Result<Vec<_>, String>>()?;
    let label = label(&parts);
    if set.axes > 3 {
        let complex = if set.parts.iter().any(|(p, _)| p.letter == 'ℂ') { "（ℂ は実部と虚部の 2 本の軸）" } else { "" };
        return Err(format!(
            "{label} は {} 次元なので、そのままは描けません{complex}。ℝ^3・ℂ×ℝ のように 3 次元までの積にするか、{{(x, y, z) | 条件}} の形で切り口を書いてください",
            set.axes
        ));
    }
    let axes: Vec<Axis> = parts.iter().flat_map(|(s, n)| s.axes().repeat(*n as usize)).collect();
    let mut s = Scene::new(format!("{label}（{}）", describe(&axes)));
    if row.draw {
        let has = |c: char| set.parts.iter().any(|(p, _)| p.letter == c);
        if has('ℕ') {
            s.note("ℕ は 1 から（0 も入れるなら ℕ₀）");
        }
        if (has('ℂ') || complex) && axes.len() == 2 {
            s.note("x 軸が実部、y 軸が虚部");
        }
        draw(row, &axes, &mut s);
    }
    if let Some(name) = name {
        crate::expand::mark_def_line(&name, Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// 名前だけの行 `A` の、数の集合の定義
fn named(row: &Row) -> Option<(String, Product)> {
    if row.source.is_empty() || !row.source.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}')) {
        return None;
    }
    let name = unwritten(row.source);
    if row.params.contains_key(&name) {
        return None;
    }
    let defs = crate::expand::current_defs();
    if let Some(set) = defs.views.get(&name).and_then(|c| c.data.as_ref()?.downcast_ref::<Product>()) {
        row.claim(&name);
        return Some((name, set.clone()));
    }
    if !crate::expand::is_set_name(&name) {
        return None;
    }
    match crate::expand::set_def(&name)? {
        SetE::Numbers(c) => read(&c.to_string()).map(|s| (name, s)),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 軸
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Class {
    Real,
    Whole,
    Rational,
}

/// 端の値を求めた因子
struct Seen {
    letter: char,
    lo: Option<(f64, bool)>,
    hi: Option<(f64, bool)>,
}

impl Seen {
    fn new(row: &Row, p: &Part) -> Result<Seen, String> {
        let value = |e: &End| -> Result<Option<(f64, bool)>, String> {
            let Some((e, open)) = e else { return Ok(None) };
            let e = row.expanded(e)?;
            let [e] = e.as_slice() else { return Err("区間の端は、数 1 つにしてください".into()) };
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            row.compile(e, &[])?.eval_batch(&[], &mut out);
            let v = crate::eval::as_real(out[0]);
            if v.is_finite() { Ok(Some((v, *open))) } else { Err("区間の端は、有限の実数にしてください".into()) }
        };
        Ok(Seen { letter: p.letter, lo: value(&p.lo)?, hi: value(&p.hi)? })
    }

    fn axes(&self) -> Vec<Axis> {
        let (class, lo) = match self.letter {
            'ℤ' => (Class::Whole, self.lo),
            // 1 からの整数
            'ℕ' => (Class::Whole, Some(self.lo.filter(|(v, _)| *v >= 1.0).unwrap_or((1.0, false)))),
            'ℚ' => (Class::Rational, self.lo),
            _ => (Class::Real, self.lo),
        };
        let axis = Axis { class, lo, hi: self.hi };
        vec![axis; if self.letter == 'ℂ' { 2 } else { 1 }]
    }

    fn text(&self) -> String {
        let interval = format!(
            "{}, {}",
            self.lo.map_or("(−∞".into(), |(v, open)| format!("{}{}", if open { '(' } else { '[' }, number_text(v))),
            self.hi.map_or("∞)".into(), |(v, open)| format!("{}{}", number_text(v), if open { ')' } else { ']' }))
        );
        match (self.lo.is_none() && self.hi.is_none(), self.letter) {
            (true, c) => c.to_string(),
            (_, 'ℝ') => interval,
            (_, c) => format!("{c}∩{interval}"),
        }
    }
}

/// ℝ²×ℤ のような書き方
fn label(parts: &[(Seen, u64)]) -> String {
    let up = |n: u64| -> String { if n == 1 { String::new() } else { n.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect() } };
    let texts = parts.iter().map(|(p, n)| match p.text() {
        t if parts.len() > 1 || *n > 1 => if t.contains('∩') { format!("({t}){}", up(*n)) } else { format!("{t}{}", up(*n)) },
        t => t,
    });
    texts.collect::<Vec<_>>().join("×")
}

/// 実数の軸 1 本の集合（端は、値と、含まないか）
#[derive(Debug, Clone, Copy)]
struct Axis {
    class: Class,
    lo: Option<(f64, bool)>,
    hi: Option<(f64, bool)>,
}

impl Axis {
    const ZERO: Axis = Axis { class: Class::Whole, lo: Some((0.0, false)), hi: Some((0.0, false)) };

    fn whole(&self) -> bool {
        self.lo.is_none() && self.hi.is_none()
    }

    fn has(&self, v: f64) -> bool {
        self.lo.is_none_or(|(a, open)| if open { a < v } else { a <= v })
            && self.hi.is_none_or(|(b, open)| if open { v < b } else { v <= b })
            && (self.class != Class::Whole || v.fract() == 0.0)
    }

    /// [lo, hi] の中の部分の両端と、その中にある集合の端（空なら `None`）
    fn within(&self, lo: f64, hi: f64) -> Option<(f64, f64, Vec<(f64, bool)>)> {
        let (a, b) = (self.lo.map_or(lo, |e| e.0.max(lo)), self.hi.map_or(hi, |e| e.0.min(hi)));
        let ends: Vec<(f64, bool)> = self.lo.iter().chain(&self.hi).copied().filter(|(v, _)| (lo..=hi).contains(v)).collect();
        (a < b || (a == b && self.has(a))).then_some((a, b, ends))
    }
}

/// 種類の文の、形の説明
fn describe(axes: &[Axis]) -> String {
    let real: Vec<usize> = (0..axes.len()).filter(|&k| axes[k].class == Class::Real).collect();
    let all = axes.iter().all(Axis::whole);
    let part = |all_text: &str, some: &str| if all { all_text.to_string() } else { some.to_string() };
    match (axes.len(), real.as_slice()) {
        (1, [_]) => part("x 軸の全体", "x 軸の上の半直線"),
        (1, []) => "x 軸の上の点".into(),
        (2, [_, _]) => part("xy 平面の全体", "xy 平面の一部"),
        (3, [_, _, _]) => part("空間の全体", "空間の一部"),
        (2, [0]) => "水平の線の列".into(),
        (2, [_]) => "垂直の線の列".into(),
        (3, [k]) => format!("{} 軸に平行な線の列", NAMES[*k]),
        (3, [_, _]) => "平行な面の列".into(),
        _ if axes.iter().any(|a| a.class == Class::Rational) => "座標が有理数の点".into(),
        _ => "格子の点".into(),
    }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 座標 1 つの、描くもの
#[derive(Debug, Clone)]
pub(super) enum Slot {
    /// 決まった値（余った軸の 0・2D の切り口）
    At(f64),
    /// 区間と、その中にある集合の端
    Span { lo: f64, hi: f64, ends: Vec<(f64, bool)> },
    /// 並んだ値。`span` は値のある範囲
    List { values: Vec<f64>, rational: bool, span: (f64, f64), ends: Vec<(f64, bool)> },
}

/// 層の見た目
pub(super) struct Look {
    pub(super) fill: Role,
    pub(super) line: Role,
    pub(super) name: String,
    /// 端の印・縁を描くか
    pub(super) ends: bool,
}

/// 座標ごとの範囲。2D 表示で固定されている座標は、その値
pub(super) enum Reach {
    Range(f64, f64),
    Slice(f64),
}

pub(super) fn reaches(row: &Row) -> [Reach; 3] {
    let rows = row.space.view_rows();
    // 画面の軸 a がそのまま表す座標（回していれば `None`）
    let shows = |a: usize| {
        let (c, k) = &rows[a];
        let mut on = k.iter().enumerate().filter(|(_, v)| **v != 0.0);
        match (on.next(), on.next()) {
            (Some((b, v)), None) if *c == 0.0 && *v == 1.0 => Some(b),
            _ => None,
        }
    };
    let straight = shows(0).is_some() && shows(1).is_some();
    let v = &row.view;
    let far = (0..3).map(|a| v[2 * a].abs().max(v[2 * a + 1].abs()).powi(2)).sum::<f64>().sqrt() + 2.0 * row.space.center.iter().map(|c| c.abs()).sum::<f64>();
    [0, 1, 2].map(|k| match (0..3).find(|&a| shows(a) == Some(k)) {
        Some(2) if row.flat => Reach::Slice(row.space.flat_pos),
        // 平面だけの図（次元 2）の z
        None if row.flat && k == 2 && row.space.dims == 2 => Reach::Slice(0.0),
        Some(a) if straight => Reach::Range(v[2 * a], v[2 * a + 1]),
        _ => Reach::Range(-far, far),
    })
}

/// 1 画素の幅。画面が知らせなければ、図の幅を 900 画素（2D。計算する範囲は画面の 1.5 倍）・400 画素（3D の箱の辺。遠近と傾きで縮む分も）とみなす
pub(super) fn pixel(row: &Row) -> f64 {
    let view = &row.view;
    let wide = |a: usize| view[2 * a + 1] - view[2 * a];
    let px = row.settings.number("px", 0.0);
    if px > 0.0 {
        px
    } else if row.flat {
        wide(0) / 1350.0
    } else {
        wide(0).max(wide(1)).max(wide(2)) / 400.0
    }
}

fn draw(row: &Row, axes: &[Axis], s: &mut Scene) {
    let view = &row.view;
    let wide = |a: usize| view[2 * a + 1] - view[2 * a];
    let largest = wide(0).max(wide(1)).max(wide(2));
    let px = pixel(row);
    let pixels = if row.flat { wide(0) / px * (wide(1) / px) } else { (largest / px).powi(2) };
    let rationals = axes.iter().filter(|a| a.class == Class::Rational).count();
    // はじめの分母: 分母 q 以下の分数の間隔は平均 π²/(3q²)。奥に重なるほど広くあける（軸の上の点は 5 画素、平面の点は 9 画素、線は 12 画素、面と空間の点は 20 画素ほど）
    let lines = axes.iter().any(|a| a.class == Class::Real);
    let gap = match axes.len() {
        1 => 5.0,
        3 if !row.flat => 20.0,
        _ if lines => 12.0,
        _ => 9.0,
    };
    let auto = (3.29 / (gap * px)).sqrt();
    let q = row.settings.number("q", 0.0);
    let q = if q >= 1.0 { q } else { auto }.clamp(1.0, 9e15) as i64;

    let mut dense = false;
    let mut slots: Vec<Slot> = Vec::new();
    for (k, reach) in reaches(row).into_iter().enumerate() {
        let axis = axes.get(k).copied().unwrap_or(Axis::ZERO);
        let (lo, hi) = match reach {
            Reach::Slice(v) if axis.has(v) => {
                slots.push(Slot::At(v));
                continue;
            }
            Reach::Slice(v) => return s.note(format!("2D 表示の切り口 {} = {} には、この集合の点がありません", NAMES[k], number_text(v))),
            _ if k >= axes.len() => {
                slots.push(Slot::At(0.0));
                continue;
            }
            Reach::Range(lo, hi) => (lo, hi),
        };
        let slot = axis.within(lo, hi).and_then(|(a, b, ends)| match axis.class {
            Class::Real => Some(Slot::Span { lo: a, hi: b, ends }),
            _ => {
                let most = (b - a) / (2.0 * px) + 1.0;
                let (span, values) = if axis.class == Class::Whole {
                    let (a, b) = (a.ceil(), b.floor());
                    let n = b - a + 1.0;
                    ((a, b), (n <= most.max(2.0)).then(|| (0..n.max(0.0) as usize).map(|i| a + i as f64).collect()))
                } else {
                    ((a, b), fractions(a, b, q, most.max(3.0) as usize))
                };
                let Some(mut values) = values else {
                    dense = true;
                    return Some(Slot::Span { lo: span.0, hi: span.1, ends: Vec::new() });
                };
                values.retain(|v| axis.has(*v));
                (!values.is_empty() || axis.class == Class::Rational).then_some(Slot::List { values, rational: axis.class == Class::Rational, span, ends })
            }
        });
        match slot {
            Some(slot) => slots.push(slot),
            None => return s.note("表示範囲には、この集合の点がありません"),
        }
    }
    let count = |slots: &[Slot]| slots.iter().map(|s| if let Slot::List { values, .. } = s { values.len() as f64 } else { 1.0 }).product::<f64>();
    let spread = |slot: &Slot| match slot {
        Slot::List { span: (lo, hi), .. } => Slot::Span { lo: *lo, hi: *hi, ends: Vec::new() },
        s => s.clone(),
    };
    // 1 本の軸の間隔は広くても、点が画素より多ければ見分けられない（ℤ³ の広い箱）
    if count(&slots) > pixels {
        dense = true;
        slots = slots.iter().map(spread).collect();
    }
    let drawn = count(&slots) as usize;
    let spans = slots.iter().filter(|s| matches!(s, Slot::Span { .. })).count();
    let fractional = slots.iter().any(|s| matches!(s, Slot::List { rational: true, .. }));

    // ℚ の後ろに、詰まっていく先（閉包）
    if fractional && row.settings.on("closure", true) {
        let closed: Vec<Slot> = slots.iter().map(|s| if matches!(s, Slot::List { rational: true, .. }) { spread(s) } else { s.clone() }).collect();
        paint(row, s, &closed, px, &Look { fill: Role::Faint, line: Role::Faint, name: "閉包".into(), ends: false });
    }
    let look = match (dense, spans) {
        // 詰まった ℤ の線は、細いと軸の線に紛れる
        (true, 1) => Look { fill: Role::Faint, line: Role::Main, name: String::new(), ends: true },
        (true, _) => Look { fill: Role::Faint, line: Role::Aux, name: String::new(), ends: true },
        (_, 3) => Look { fill: Role::Faint, line: Role::Main, name: String::new(), ends: true },
        _ => Look { fill: Role::Aux, line: Role::Main, name: if fractional { format!("分母 {q} 以下") } else { String::new() }, ends: true },
    };
    paint(row, s, &slots, px, &look);

    if rationals > 0 {
        let unit = ["個", "本", "枚"][spans.min(2)];
        s.note("有理数は、どの区間にも詰まっています");
        if fractional {
            s.note(format!("描いたのは、分母 {q} 以下の {drawn} {unit}{}", if row.flat { "（画面の少し外も数えて）" } else { "" }));
        }
    }
    if dense {
        s.note("間隔が画面より細かいので、1 つずつ描く代わりに塗りつぶしました（拡大すると分かれます）");
    }
    if let Some(k) = (0..axes.len()).find(|&k| matches!(slots[k], Slot::At(_))) {
        let shape = match (spans, axes.iter().all(Axis::whole)) {
            (2, true) => "平面の全体",
            (2, false) => "平面の一部",
            (1, _) => "線",
            _ => "点",
        };
        s.note(format!("2D 表示では、切り口 {} = {} だけ（{shape}）", NAMES[k], number_text(row.space.flat_pos)));
    }
}

/// 形の積を描く
pub(super) fn paint(row: &Row, s: &mut Scene, slots: &[Slot], px: f64, look: &Look) {
    let spans: Vec<(usize, f64, f64, &[(f64, bool)])> =
        slots.iter().enumerate().filter_map(|(k, s)| if let Slot::Span { lo, hi, ends } = s { Some((k, *lo, *hi, ends.as_slice())) } else { None }).collect();
    // 線・面でない座標の、値の組すべて
    let mut bases: Vec<P3> = vec![[0.0; 3]];
    for (k, slot) in slots.iter().enumerate() {
        match slot {
            Slot::At(v) => bases.iter_mut().for_each(|p| p[k] = *v),
            Slot::Span { .. } => {}
            Slot::List { values, .. } => {
                bases = values.iter().flat_map(|v| bases.iter().map(move |p| with(*p, &[(k, *v)]))).collect();
            }
        }
    }
    let put = |points: Vec<P3>| points.iter().map(|p| if p[0].is_nan() { BREAK } else { row.place(p) }).collect::<Vec<P3>>();
    let mut marks: Vec<(P3, bool)> = Vec::new();
    let mut edges: Vec<P3> = Vec::new();
    match spans.as_slice() {
        [] => {
            // 端が ∞ でない ℚ（ℚ_{>0}）の、含まない端（0 は、いくらでも近くに点がある）
            for (k, slot) in slots.iter().enumerate() {
                if let Slot::List { values, rational: true, ends, .. } = slot {
                    let rest = values.first().map(|v| bases.iter().filter(move |p| p[k] == *v)).into_iter().flatten();
                    let open: Vec<f64> = ends.iter().filter(|e| e.1).map(|e| e.0).collect();
                    marks.extend(rest.flat_map(|p| open.iter().map(move |v| (with(*p, &[(k, *v)]), true))));
                }
            }
            // 画面は、CLOUD 個以上の層の点を小さい印にする（層に大きさの欄が無い）。詰まった点・奥まで重なる格子は、
            // 描かれない点を足して小さい印に。間隔の広い点は、層を分けて大きい印に
            let deep = slots.iter().filter(|s| matches!(s, Slot::List { values, .. } if values.len() > 1)).count() > 2;
            let mut points = put(bases);
            if deep || crowded(slots, px) {
                points.resize(points.len().max(CLOUD), BREAK);
                s.point(Layer::new(look_point(look), &points).named(&look.name));
            } else {
                points.chunks(CLOUD - 1).enumerate().for_each(|(k, p)| {
                    s.point(Layer::new(look_point(look), p).named(if k == 0 { &look.name } else { "" }));
                });
            }
        }
        [(k, lo, hi, ends)] => {
            let points = bases.iter().flat_map(|p| [with(*p, &[(*k, *lo)]), with(*p, &[(*k, *hi)]), BREAK]).collect();
            // 詰まった線・奥まで並ぶ線（ℤ²×ℝ）は細く
            let many = slots.iter().filter(|s| matches!(s, Slot::List { values, .. } if values.len() > 1)).count() > 1;
            let role = if look.line == Role::Main && (many || crowded(slots, px)) { Role::Aux } else { look.line };
            s.line(Layer::new(role, &put(points)).named(&look.name));
            marks.extend(bases.iter().flat_map(|p| ends.iter().map(|(v, open)| (with(*p, &[(*k, *v)]), *open))));
        }
        [a, b] => {
            let corners = bases.iter().flat_map(|p| rect(*p, a, b)).collect();
            s.fill(Layer::new(look.fill, &put(corners)).named(&look.name).sheets(bases.len()));
            // 面が並ぶときは 1 枚が薄いので、表示範囲で切れた所を細い線で囲んで、面の 1 枚ずつが見えるようにする
            if bases.len() > 1 && look.ends {
                let frame = bases.iter().flat_map(|p| {
                    let at = |u: f64, w: f64| with(*p, &[(a.0, u), (b.0, w)]);
                    [at(a.1, b.1), at(a.2, b.1), at(a.2, b.2), at(a.1, b.2), at(a.1, b.1), BREAK]
                });
                s.line(Layer::new(Role::Faint, &put(frame.collect())));
            }
            for p in bases.iter().filter(|_| look.ends) {
                for (side, along) in [(a, b), (b, a)] {
                    for (v, open) in side.3 {
                        edge(&mut edges, with(*p, &[(side.0, *v)]), along, *open, px);
                    }
                }
            }
        }
        [a, b, c] => {
            // 全体なら、回した図でも表示範囲の箱そのもの
            let all = [a, b, c].iter().all(|s| s.3.is_empty());
            let v = &row.view;
            let shown = [(0, v[0], v[1], a.3), (1, v[2], v[3], b.3), (2, v[4], v[5], c.3)];
            let full = [a, b, c].map(|s| if all && look.line == Role::Main { shown[s.0] } else { *s });
            let [a, b, c] = &full;
            let mut faces = Vec::new();
            let mut borders = Vec::new();
            for (n, u, w) in [(a, b, c), (b, a, c), (c, a, b)] {
                faces.extend([n.1, n.2].iter().flat_map(|v| rect(with([0.0; 3], &[(n.0, *v)]), u, w)));
                borders.extend(n.3.iter().flat_map(|(v, _)| rect(with([0.0; 3], &[(n.0, *v)]), u, w)));
            }
            s.fill(Layer::new(look.fill, &if all && look.line == Role::Main { faces } else { put(faces) }).named(&look.name));
            if !borders.is_empty() {
                s.fill(Layer::new(Role::Aux, &put(borders)).named("境目の面"));
            }
            for (u, w, along) in [(a, b, c), (a, c, b), (b, c, a)] {
                for (v, open) in u.3 {
                    for (t, other) in w.3 {
                        edge(&mut edges, with([0.0; 3], &[(u.0, *v), (w.0, *t)]), along, *open || *other, px);
                    }
                }
            }
        }
        _ => {}
    }
    if !look.ends {
        return;
    }
    if !edges.is_empty() {
        s.line(Layer::new(Role::Main, &put(edges)));
    }
    if spans.len() > 1 && spans.iter().any(|s| s.3.iter().any(|e| e.1)) {
        s.note("破線の縁は、集合に入りません");
    }
    for (role, open) in [(Role::Closed, false), (Role::Open, true)] {
        let points: Vec<P3> = marks.iter().filter(|m| m.1 == open).map(|m| m.0).collect();
        if !points.is_empty() {
            s.point(Layer::new(role, &put(points)));
        }
    }
}

/// 並んだ値の間隔が、印の大きさに近いか
fn crowded(slots: &[Slot], px: f64) -> bool {
    slots.iter().any(|s| matches!(s, Slot::List { values, span: (lo, hi), .. } if values.len() > 1 && (hi - lo) / (values.len() - 1) as f64 <= CROWDED * px))
}

fn look_point(look: &Look) -> Role {
    if look.line == Role::Faint { Role::Faint } else { Role::Main }
}

/// 点 p の、書いた座標だけを替えたもの
fn with(mut p: P3, set: &[(usize, f64)]) -> P3 {
    for (k, v) in set {
        p[*k] = *v;
    }
    p
}

type Side<'a> = (usize, f64, f64, &'a [(f64, bool)]);

/// 点 p を通る長方形（三角形 2 つ）
fn rect(p: P3, u: &Side, w: &Side) -> [P3; 6] {
    let at = |a: f64, b: f64| with(p, &[(u.0, a), (w.0, b)]);
    [at(u.1, w.1), at(u.2, w.1), at(u.2, w.2), at(u.1, w.1), at(u.2, w.2), at(u.1, w.2)]
}

/// 点 p を通る縁の線。含まない縁は破線（8 画素の線と 6 画素のすき間）
fn edge(out: &mut Vec<P3>, p: P3, along: &Side, open: bool, px: f64) {
    let (k, lo, hi, _) = *along;
    let step = 14.0 * px;
    let dashes = if open { ((hi - lo) / step).ceil().clamp(1.0, 1e5) as usize } else { 1 };
    for i in 0..dashes {
        let (from, to) = if open { (lo + i as f64 * step, (lo + i as f64 * step + 8.0 * px).min(hi)) } else { (lo, hi) };
        out.extend([with(p, &[(k, from)]), with(p, &[(k, to)]), BREAK]);
    }
}

// ---------------------------------------------------------------------------
// 分母 q 以下の分数
// ---------------------------------------------------------------------------

/// [lo, hi] の、分母が q 以下の既約分数を小さい順に（`most` 個より多ければ `None`）。隣り合う分数 a/b < c/d の次は (kc − a)/(kd − b)、
/// k = ⌊(q + b)/d⌋（ファレイ数列）。個数に比例する時間なので、深く拡大して分母が大きくなっても遅くならない
pub(super) fn fractions(lo: f64, hi: f64, q: i64, most: usize) -> Option<Vec<f64>> {
    // 整数の部分 n を外して、[0, 1) の中で始まりを探す
    let n = lo.floor();
    // 比べるのは丸めた値（端の 0.4 は 2/5 よりわずかに大きい数だが、2/5 を入れる）。丸めても大小の順は変わらない
    let value = |c: i128, d: i128| (n * d as f64 + c as f64) / d as f64;
    let ((mut a, mut b), (mut c, mut d)) = around(|p, d| value(p, d) >= lo, i128::from(q));
    let mut out = Vec::new();
    while value(c, d) <= hi {
        if out.len() == most {
            return None;
        }
        out.push(value(c, d));
        let k = (i128::from(q) + b) / d;
        (a, b, c, d) = (c, d, k * c - a, k * d - b);
    }
    Some(out)
}

/// 0 以上 1 以下の分母 q 以下の分数で、`above`（小さい方が偽・大きい方が真）が偽の最大と、真の最小（0/1 の前は −1/q）
fn around(above: impl Fn(i128, i128) -> bool, q: i128) -> ((i128, i128), (i128, i128)) {
    if above(0, 1) {
        return ((-1, q), (0, 1));
    }
    let (mut l, mut r) = ((0, 1), (1, 1));
    loop {
        // 同じ向きに続けて動ける回数を、2 倍ずつ伸ばしてから縮めて決める（スターン・ブロコット木）
        let run = |from: (i128, i128), by: (i128, i128), side: bool| {
            let ok = |k: i128| {
                let (p, d) = (from.0 + k * by.0, from.1 + k * by.1);
                d <= q && above(p, d) == side
            };
            let mut k = 0;
            let mut step = 1;
            while ok(k + step) {
                k += step;
                step *= 2;
            }
            while step > 0 {
                if ok(k + step) {
                    k += step;
                }
                step /= 2;
            }
            (from.0 + k * by.0, from.1 + k * by.1)
        };
        let before = (l, r);
        r = run(r, l, true);
        l = run(l, r, false);
        if (l, r) == before {
            return (l, r);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 分母を 1 つずつ試した答えと比べる
    #[test]
    fn fractions_match_a_plain_search() {
        for (lo, hi) in [(0.0, 1.0), (-1.3, 2.7), (0.4, 0.75), (1.0 / 3.0, 0.5), (-0.001, 0.001), (2.0, 2.0), (1e-9, 0.2), (99.95, 100.05)] {
            for q in [1, 2, 3, 7, 30] {
                let mut want: Vec<f64> = (1..=q).flat_map(|d| ((lo * d as f64).floor() as i64 - 1..=(hi * d as f64).ceil() as i64 + 1).map(move |p| p as f64 / d as f64)).filter(|v| (lo..=hi).contains(v)).collect();
                want.sort_by(f64::total_cmp);
                want.dedup();
                want.iter_mut().for_each(|v| *v += 0.0);
                assert_eq!(fractions(lo, hi, q, usize::MAX).unwrap(), want, "{lo} {hi} {q}");
            }
        }
        assert_eq!(fractions(0.0, 1.0, 8, 23).unwrap().len(), 23);
        assert!(fractions(0.0, 1.0, 8, 22).is_none());
    }

    #[test]
    fn products_are_read() {
        let axes = |t: &str| read(t).map(|p| (p.factors, p.axes, p.plain));
        assert_eq!(axes("ℝ"), Some((1, 1, true)));
        assert_eq!(axes("(ℤ∩[0,∞))"), Some((1, 1, true)));
        assert_eq!(axes("ℝ^(1)"), Some((1, 1, false)));
        assert_eq!(axes("ℝ^(2)×ℤ"), Some((3, 3, false)));
        assert_eq!(axes("ℂ×ℝ"), Some((2, 3, false)));
        assert_eq!(axes("(ℝ×ℤ)^(2)"), Some((4, 4, false)));
        assert_eq!(axes("(ℝ^(2)×ℤ)"), Some((3, 3, false)));
        assert_eq!(axes("(0,∞)^(2)"), Some((2, 2, false)));
        for no in ["ℝ/ℤ", "ℝ^(2)/ℤ×ℤ", "ℤ∩[0,∞)", "ℝ×(0,1)", "(0,1)", "ℝ^(×)", "ℝ∖ℤ", "x", "", "(1,∞)×A"] {
            assert_eq!(axes(no), None, "{no}");
        }
        assert!(read("ℝ^(n)").unwrap().bad && read("ℝ^(0)").unwrap().bad && read("ℝ^(1.5)").unwrap().bad);
    }
}
