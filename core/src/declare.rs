//! 変数の属する所の宣言 $(z,w)\in\mathbb C^2$・$(x,y,z,w)\in\mathbb R^4$・$(z,t)\in\mathbb C\times\mathbb R$・$z\in\mathbb C$
//! （docs/plan-complex-nd.md の CN6）。
//!
//! - 中身がどこでも決まっていない文字だけの所属の行を、宣言と読む。数・スライダー・定義した名前が 1 つでもあれば、今までどおり所属の文
//! - 複素数と宣言した文字を使う等式・不等式の行を、実の座標の式に書き直す: 宣言の順に、複素数は 2 つ（実部・虚部）、実数は 1 つの座標を使う。
//!   $(z,w)\in\mathbb C^2$ なら x = Re z, y = Im z, z = Re w, w = Im w。書き直した文は、今までの道がそのまま描く（断面・回転・不等式・点）
//! - 宣言の文字が全部実数で、座標の名前（x, y, z, w, …）なら、書き直さない（今までの読みがその読み）
//! - 整数・自然数の文字のある組 $(n,x)\in\mathbb Z\times\mathbb R$ は、使う行を集合 $\{(x,n)\in\mathbb R\times\mathbb Z\mid\dots\}$ に書き直す
//!   （n を実数として塗らない）。有理数の組は、図では実数と見分けられないので、理由を書いて描かない。
//!   座標だけの組 $(x,y)\in\mathbb Z^2$ は、今までどおり格子点の図
//! - 宣言の無い一覧の読みは、1 つも変えない
//!
//! 画面は、行ごとに使う宣言の行を選んで定義の行と一緒に渡す（web/src/lib/declarations.ts）。まとまりを選んだときは、
//! `@declared(まとまりの名前)` を頭に付ける。渡された宣言どうしが食い違えば、選ばずに誤りにする

mod domain;
pub(crate) mod joint;
mod parts;
pub(crate) mod source;
mod vectors;

use crate::equation::{coord_index, coord_name};
use crate::eval::{Params, Program};
use crate::expand::Def;
use crate::generic::body::{written, Scan};
use crate::numbered::{shown, subscript, MAX_DIMS};
use crate::parser::{Constant, Expr, Rel, Tok};
use parts::{Pair, Poly, Splitter};
use std::cell::RefCell;

/// まとまりを選んだ宣言の行の頭
const MARK: &str = "@declared(";
/// 前に使っていた宣言が消えた行に、画面が付ける行の頭: `@undeclared(今あるほかのまとまり)消えた宣言`
const LOST: &str = "@undeclared(";
/// 宣言した実数の座標の範囲を書いた別の行: `@within(t)0≤t≤2π`。t を使う行に、条件として掛ける
const WITHIN: &str = "@within(";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Field {
    Real,
    Complex,
    Integer,
    Natural,
    Rational,
}

impl Field {
    /// 実の座標をいくつ使うか
    fn size(self) -> usize {
        if self == Field::Complex { 2 } else { 1 }
    }

    /// 実数の一部だけの集合か
    fn sparse(self) -> bool {
        matches!(self, Field::Integer | Field::Natural | Field::Rational)
    }

    fn letter(self) -> &'static str {
        match self {
            Field::Real => "ℝ",
            Field::Complex => "ℂ",
            Field::Integer => "ℤ",
            Field::Natural => "ℕ",
            Field::Rational => "ℚ",
        }
    }
}

/// 宣言 1 つ
#[derive(Debug, Clone)]
struct Declaration {
    items: Vec<(String, Field)>,
    /// 組 (z, w) ∈ … で書いたか（`t ∈ ℝ`・`z, w ∈ ℂ` なら偽）
    tuple: bool,
    /// 「(z, w) ∈ ℂ²」
    label: String,
    /// まとまりの名前（画面が選んだとき）
    place: Option<String>,
    /// 成分の数が合わないなど
    wrong: Option<String>,
}

/// 書き直した行・宣言の行の覚え（[`rewrite`] が書き、[`row`] が読む）
#[derive(Debug, Clone)]
struct Reading {
    text: String,
    what: What,
}

#[derive(Debug, Clone)]
enum What {
    /// 宣言の行。種類の文
    Declared(String),
    /// 書き直した行。要る座標の数と、足りないときの誤り・説明に足す文・散らした点のどれでも成り立つ不等式か
    Drawn { dims: usize, small: String, notes: Vec<String>, always: bool },
    /// 散らした点のどれでも成り立つ不等式（$\lvert z+w\rvert\le\lvert z\rvert+\lvert w\rvert$）。元の文のまま今までの判定に聞き、「真」でなければ、この書き直した文を描く
    Asked(String),
    /// ∫・Σ のある等式: 文字を座標でない字に替えた文を今までの判定に聞き、「真」でなければ、書き直した行を描く（聞く文・替えた字・元の字）
    Renamed { ask: String, letter: String, face: String, reading: Box<What> },
    /// 実数と宣言した座標 w を使う行。元の読みのままだが、次元が足りないときは、w を複素数の文字と読まず、この誤りにする（要る座標の数・文）
    Real(usize, String),
    /// 論理の記号・≠ のある文: 図は無い。真偽の段（complex_given.rs）が答えなければ、この誤り
    Claimed(String),
    /// 複素数を媒介変数にした図形（source.rs）
    Image(Box<source::Source>),
}

thread_local! {
    /// 複素数を媒介変数にした図形の、書き直した文と、書いてあった文（[`original_line`]）
    static WRITTEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    /// どの行も、読む前の文と、書き直した文
    static GIVEN: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
    static READING: RefCell<Vec<Reading>> = const { RefCell::new(Vec::new()) };
    /// 描く行の一覧で宣言している文字（[`names`]）
    static NAMED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// いま開いている一覧の宣言（[`relation`]。[`within`] の間だけ）
    static OPENING: RefCell<Vec<Declaration>> = const { RefCell::new(Vec::new()) };
}

fn squeezed(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 括弧の外の `by` で分ける
fn split_at(text: &str, by: char) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0i32, 0);
    for (k, c) in text.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟧' => depth -= 1,
            _ if c == by && depth == 0 => {
                out.push(&text[from..k]);
                from = k + c.len_utf8();
            }
            _ => {}
        }
    }
    out.push(&text[from..]);
    out
}

/// 文の全体を囲む丸括弧を外す
fn unwrapped(text: &str) -> Option<&str> {
    let inner = text.strip_prefix('(')?.strip_suffix(')')?;
    let mut depth = 0i32;
    inner.chars().all(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        depth >= 0
    })
    .then_some(inner)
}

/// 台 `ℂ^(2)`・`ℂ×ℝ`・`[-∞,∞]×[-∞,∞]×ℂ`・`(ℂ×ℂ)` の、成分ごとの種類。ほかの集合なら None
fn base(text: &str, params: &Params) -> Option<Vec<Field>> {
    let factors = split_at(text, '×');
    if factors.len() > 1 {
        return factors.iter().map(|f| base(f, params)).collect::<Option<Vec<_>>>().map(|v| v.concat());
    }
    match text {
        "ℝ" | "[-∞,∞]" => return Some(vec![Field::Real]),
        "ℂ" => return Some(vec![Field::Complex]),
        "ℤ" => return Some(vec![Field::Integer]),
        "ℕ" => return Some(vec![Field::Natural]),
        "ℚ" => return Some(vec![Field::Rational]),
        _ => {}
    }
    if let Some(inner) = unwrapped(text) {
        return base(inner, params);
    }
    let (set, power) = text.rsplit_once('^')?;
    let n = whole(unwrapped(power).unwrap_or(power), params).filter(|n| (1..=100).contains(n))?;
    let one = base(set, params)?;
    Some(std::iter::repeat_n(one, n).flatten().collect())
}

/// 数か、整数の値のスライダー
fn whole(text: &str, params: &Params) -> Option<usize> {
    let v = text.parse::<f64>().ok().or_else(|| params.get(text).filter(|c| c.im == 0.0).map(|c| c.re))?;
    (v.fract() == 0.0 && (0.0..1e6).contains(&v)).then_some(v as usize)
}

/// 名前 1 つの文 `z`・`z_1`・`{zeta}` の名前
fn letter(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, Tok::Var(v)) => Some(v.clone()),
        _ => None,
    }
}

/// 台を短く: ℂ²・ℝ² × ℂ
fn base_label(fields: &[Field]) -> String {
    let mut out: Vec<(Field, usize)> = Vec::new();
    for f in fields {
        match out.last_mut() {
            Some((g, n)) if g == f => *n += 1,
            _ => out.push((*f, 1)),
        }
    }
    let up = |n: usize| if n == 1 { String::new() } else { n.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize]).collect() };
    out.iter().map(|(f, n)| format!("{}{}", f.letter(), up(*n))).collect::<Vec<_>>().join(" × ")
}

/// 画面に出す文字（z₁・ζ）
pub(crate) fn face(name: &str) -> String {
    let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && digits < name.len() && !name.contains('_') {
        let (head, n) = name.split_at(name.len() - digits);
        return format!("{}{}", crate::expand::screen_name(head), n.parse().map_or_else(|_| n.to_string(), subscript));
    }
    crate::expand::screen_name(name)
}

fn listed(names: &[&str]) -> String {
    if names.len() > 12 {
        return format!("{}, {}, …, {}", face(names[0]), face(names[1]), face(names[names.len() - 1]));
    }
    names.iter().map(|n| face(n)).collect::<Vec<_>>().join(", ")
}

/// 宣言の形の行を読む（文字が決まっているかは見ない）。形が違えば空
fn shape(line: &str, place: Option<&str>, params: &Params) -> Vec<Declaration> {
    let t = squeezed(line);
    if !t.contains('∈') || t.contains(|c| "=<>≠≤≥⦃⦄∣∧∨¬⇒⇐⇔∉;'@\"".contains(c)) {
        return Vec::new();
    }
    let read = || -> Option<Vec<Declaration>> {
        let (mut out, mut waiting) = (Vec::new(), Vec::new());
        for part in split_at(&t, ',') {
            let Some((left, right)) = part.split_once('∈') else {
                waiting.push(letter(part)?);
                continue;
            };
            let fields = base(right, params)?;
            let tuple = unwrapped(left);
            let names: Vec<String> = match tuple {
                Some(inner) if waiting.is_empty() => split_at(inner, ',').into_iter().map(letter).collect::<Option<_>>()?,
                Some(_) => return None,
                None => {
                    // z, w ∈ ℂ は 1 つずつ。x ∈ ℝ⁵ はベクトル（numbered.rs）
                    if fields.len() != 1 {
                        return None;
                    }
                    waiting.push(letter(left)?);
                    std::mem::take(&mut waiting)
                }
            };
            // 1 文字の n ∈ ℤ・座標だけの組 (x, y) ∈ ℤ² は、宣言でなく、今までの条件・格子点の図
            if fields.iter().any(|f| f.sparse()) && (tuple.is_none() || names.iter().all(|n| coord_index(n).is_some())) {
                return None;
            }
            let set = base_label(&fields);
            let face = listed(&names.iter().map(String::as_str).collect::<Vec<_>>());
            let label = if tuple.is_some() { format!("({face}) ∈ {set}") } else { format!("{face} ∈ {set}") };
            let fields = if tuple.is_some() { fields } else { vec![fields[0]; names.len()] };
            let size: usize = fields.iter().map(|f| f.size()).sum();
            let wrong = if names.len() != fields.len() {
                Some(format!("{label} は、文字が {} 個、台の成分が {} 個で合いません", names.len(), fields.len()))
            } else if size > MAX_DIMS {
                Some(format!("{label} は実の座標が {size} 個要るので描けません（次元は {MAX_DIMS} まで）"))
            } else {
                None
            };
            let numbered = names.iter().all(|n| n.strip_prefix('x').is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit())));
            let real = fields.iter().all(|f| *f == Field::Real);
            let mut once = names.clone();
            once.sort_unstable();
            once.dedup();
            // (x₁, …, xₙ) ∈ ℝⁿ は番号の座標（numbered.rs）
            if once.len() != names.len() || names.is_empty() || real && numbered && tuple.is_some() {
                return None;
            }
            let items = names.into_iter().zip(fields.into_iter().chain(std::iter::repeat(Field::Real))).collect();
            out.push(Declaration { items, tuple: tuple.is_some(), label, place: place.map(String::from), wrong });
        }
        waiting.is_empty().then_some(out)
    };
    read().unwrap_or_default()
}

/// 行の頭の `@declared(まとまり)` を外す
fn unmarked(line: &str) -> (Option<&str>, &str) {
    match line.trim_start().strip_prefix(MARK).and_then(|r| r.split_once(')')) {
        Some((place, rest)) => (Some(place), rest),
        None => (None, line),
    }
}

impl Declaration {
    fn has(&self, name: &str) -> bool {
        self.items.iter().any(|(n, _)| n == name)
    }

    fn all_real(&self) -> bool {
        self.items.iter().all(|(_, f)| *f == Field::Real)
    }

    /// 自分の行を宣言と読むか。`t ∈ ℝ`・`x, y ∈ ℝ` の行の見せ方は変えない（ほかの行の文字の種類には使う）
    fn speaks(&self) -> bool {
        self.tuple || !self.all_real()
    }

    /// 「(z, w) ∈ ℂ²（「楕円曲線」のまとまり）」
    fn cited(&self) -> String {
        match self.place.as_deref().filter(|p| !p.is_empty()) {
            Some(p) => format!("{}（「{p}」のまとまり）", self.label),
            None => self.label.clone(),
        }
    }

    /// 「z, w は複素数、t は実数」
    fn told(&self) -> String {
        let of = |f: Field| self.items.iter().filter(|i| i.1 == f).map(|i| i.0.as_str()).collect::<Vec<_>>();
        [(Field::Complex, "複素数"), (Field::Integer, "整数"), (Field::Natural, "自然数"), (Field::Rational, "有理数"), (Field::Real, "実数")]
            .iter()
            .filter_map(|(f, what)| Some(of(*f)).filter(|v| !v.is_empty()).map(|v| format!("{} は{what}", listed(&v))))
            .collect::<Vec<_>>()
            .join("、")
    }
}

/// 一覧の宣言。文字のどれかが決まっている（スライダー・定義）ものは除く
fn collect(lines: &[&str], params: &Params) -> Vec<Declaration> {
    let shapes = lines.iter().flat_map(|l| {
        let (place, line) = unmarked(l);
        shape(line, place, params)
    });
    // 名前 1 つの a ∈ ℝ は「元を 1 つ選ぶ」行（views/choice.rs）。座標と媒介変数の文字だけを、種類の宣言に数える
    let free = |d: &Declaration| d.speaks() || d.items.iter().all(|(n, _)| coord_index(n).is_some() || crate::equation::is_param_var(n));
    shapes.filter(|d| free(d) && d.items.iter().all(|(n, _)| !settled(n, d, lines, params))).collect()
}

/// 名前 `n` を、スライダー・ほかの行が決めているか。座標の名前の行 $z=1+i$ と、同じ宣言の文字の間の等式 $\zeta=z^2$ は、決めた行でなく方程式
fn settled(n: &str, d: &Declaration, lines: &[&str], params: &Params) -> bool {
    params.contains_key(n) || coord_index(n).is_none() && lines.iter().any(|l| crate::generic::left_name(l).is_some_and(|h| h == n) && !relates(l, n, d))
}

/// 行 `n = …` の右辺に、同じ宣言のほかの文字があるか
fn relates(line: &str, n: &str, d: &Declaration) -> bool {
    Scan::new(line).is_some_and(|s| s.names().iter().any(|v| v != n && d.has(v)))
}

fn lines_of(src: &str) -> Vec<&str> {
    src.lines().filter(|l| !l.trim().is_empty()).collect()
}

/// 一覧 `src` の宣言を覚えたまま `run` を呼ぶ（終わったら、前の覚えに戻す）
pub(crate) fn within<T>(src: &str, params: &Params, run: impl FnOnce() -> T) -> T {
    let known = if src.contains('∈') { collect(&lines_of(src), params) } else { Vec::new() };
    let before = OPENING.with(|o| o.replace(known));
    let out = run();
    OPENING.with(|o| *o.borrow_mut() = before);
    out
}

/// 行が、宣言した文字の間の等式か: 宣言 $(z,u)\in\mathbb C\times\mathbb R$ の下の $u=\lvert z\rvert^2$ は、関数 $u(z)$ の定義ではない（[`within`] の間）
pub(crate) fn relation(line: &str) -> bool {
    OPENING.with(|o| {
        let known = o.borrow();
        !known.is_empty() && crate::generic::left_name(line).is_some_and(|h| known.iter().any(|d| d.has(&h) && relates(line, &h, d)))
    })
}

/// 定義の表に入れる前に外す行: 画面が付けた印の行と、宣言した文字の間の等式 $\zeta=z^2$（ζ の定義ではない）。外す行が無ければ None
pub(crate) fn strip(src: &str, params: &Params) -> Option<String> {
    if !src.contains('∈') {
        return None;
    }
    let lines = lines_of(src);
    let known = collect(&lines, params);
    let drop = |l: &str| {
        [MARK, LOST, WITHIN].iter().any(|m| l.trim_start().starts_with(m)) || crate::generic::left_name(l).is_some_and(|h| coord_index(&h).is_none() && known.iter().any(|d| d.has(&h) && relates(l, &h, d)))
    };
    lines.iter().any(|l| drop(l)).then(|| lines.iter().filter(|l| !drop(l)).copied().collect::<Vec<_>>().join("\n"))
}

/// 一覧 `src` の宣言で、行 `rows` を書き直す（定義の表を入れた後に呼ぶ）。`given` は、ほかの書き直しの前の行。
/// 誤りになるのは 1 つ目の行（描く行）だけで、ほかの行（交点の相手）は、読めなければそのまま
pub(crate) fn rewrite(src: &str, given: &[String], rows: &mut [String], params: &Params) -> Result<(), String> {
    READING.with(|r| r.borrow_mut().clear());
    WRITTEN.with(|w| w.borrow_mut().clear());
    GIVEN.with(|g| g.borrow_mut().clear());
    source::clear();
    NAMED.with(|n| n.borrow_mut().clear());
    if !src.contains('∈') && !given.iter().any(|r| r.contains('∈')) {
        return Ok(());
    }
    let opened = vectors::open(src, given, rows, params);
    let (src, given) = opened.as_ref().map_or((src, given), |(s, g)| (s.as_str(), g.as_slice()));
    let (spans, listed): (Vec<&str>, Vec<&str>) = lines_of(src).into_iter().partition(|l| l.trim_start().starts_with(WITHIN));
    let spans: Vec<(&str, &str)> = spans.iter().filter_map(|l| l.trim_start().strip_prefix(WITHIN)?.split_once(')')).collect();
    for (place, line) in listed.iter().filter_map(|l| l.trim_start().strip_prefix(LOST)?.split_once(')')) {
        for d in shape(line, None, params) {
            crate::expand::add_note(&format!("使っていた宣言 {} が無くなったので、元の読みに戻しました。「{place}」のまとまりの宣言は使っていません。使うなら、この行のまとまりにも宣言を書いてください", d.label));
        }
    }
    for (k, row) in rows.iter_mut().enumerate() {
        let own = squeezed(&given[k]);
        // 自分の行は、一覧に入っていないことがある
        let mut lines = listed.clone();
        if !lines.iter().any(|l| squeezed(unmarked(l).1) == own) {
            lines.push(&given[k]);
        }
        let known = collect(&lines, params);
        if let Some(system) = fibre(row, &lines, &known) {
            crate::expand::add_note("写像の値がこの値になるすべての点（成分ごとの等式を同時に満たす所）");
            *row = system;
        }
        match source::drawn(row, &given[k], &lines, &known, &spans, params) {
            Some(Ok((text, what))) => {
                WRITTEN.with(|w| w.borrow_mut().push((text.clone(), given[k].clone())));
                READING.with(|r| r.borrow_mut().push(Reading { text: text.clone(), what }));
                *row = text;
                continue;
            }
            Some(Err(e)) if k == 0 => return Err(e),
            Some(Err(_)) => continue,
            None => {}
        }
        if known.is_empty() {
            continue;
        }
        if k == 0 {
            NAMED.with(|n| *n.borrow_mut() = known.iter().flat_map(|d| d.items.iter().map(|i| i.0.clone())).collect());
        }
        let done = match declared(&given[k], &lines, &known, params) {
            Some(r) => r.map(|kind| Some((row.clone(), What::Declared(kind)))),
            None => {
                let heads: Vec<String> = listed.iter().filter(|l| squeezed(l) != own).filter_map(|l| crate::generic::left_name(l)).collect();
                drawn(row, &heads, &known, &spans, params)
            }
        };
        match done {
            Ok(Some((text, what))) => {
                let asked = matches!(&what, What::Drawn { always: true, .. });
                READING.with(|r| r.borrow_mut().push(Reading { text: text.clone(), what }));
                if asked {
                    READING.with(|r| r.borrow_mut().push(Reading { text: row.clone(), what: What::Asked(text) }));
                } else {
                    *row = text;
                    GIVEN.with(|g| g.borrow_mut().push((row.clone(), given[k].clone())));
                }
            }
            Err(e) if k == 0 => return Err(e),
            _ => {}
        }
    }
    Ok(())
}

/// 別の行で決めた写像の、値の等式 $F(a,b)=(1,i)$（引数は宣言した文字のまま）を、成分ごとの等式 $a+b=1,\ b+c=i$ に
fn fibre(row: &str, lines: &[&str], known: &[Declaration]) -> Option<String> {
    let (head, value) = row.split_once('=')?;
    let (own, head) = (squeezed(row), squeezed(head));
    let (_, args) = head.strip_suffix(')')?.split_once('(')?;
    let args: Vec<&str> = split_at(args, ',');
    args.iter().all(|a| known.iter().any(|d| d.has(a) && !d.all_real())).then_some(())?;
    let used = Scan::new(value)?.names();
    (!value.contains(['=', '<', '>', '≤', '≥']) && !used.iter().any(|n| args.contains(&n.as_str()))).then_some(())?;
    let body = lines.iter().filter(|l| squeezed(l) != own).find_map(|l| l.split_once('=').filter(|(h, _)| squeezed(h) == head).map(|x| squeezed(x.1)))?;
    let value = squeezed(value);
    match (unwrapped(&body), unwrapped(&value)) {
        (Some(b), Some(v)) => {
            let (b, v) = (split_at(b, ','), split_at(v, ','));
            (b.len() == v.len() && b.len() > 1).then(|| b.iter().zip(v).map(|(b, v)| format!("{b}={v}")).collect::<Vec<_>>().join(","))
        }
        _ => (split_at(&body, ',').len() == 1 && split_at(&value, ',').len() == 1).then(|| format!("{body}={value}")),
    }
}

/// 複素数を媒介変数にした図形 $S(\zeta)=\dots$ の、書き直す前の文
pub(crate) fn original_line(source: &str) -> Option<String> {
    WRITTEN.with(|w| w.borrow().iter().find(|x| x.0 == source).map(|x| x.1.clone()))
}

/// 宣言の行 `A,B∈ℝ`・`A∈M_2(ℝ),c∈ℝ` が、文字 `n` を数の集合の文字と宣言しているか
pub(crate) fn mentions(line: &str, n: &str) -> bool {
    if line.contains(['@', '⦃', '=', '⇒']) {
        return false;
    }
    let parts: Vec<&str> = line.split('∈').collect();
    parts.windows(2).any(|w| {
        // `M_n(ℝ),c` の M_n(ℝ) は前の宣言の集合
        let set = w[1].trim();
        let number = set.starts_with(['ℝ', 'ℂ', 'ℚ', 'ℤ', 'ℕ', '[', '(']) && !set.starts_with("ℝ^") && !set.starts_with("ℂ^");
        number && w[0].split(',').any(|v| v.trim() == n)
    })
}

/// 書き直した行の、画面が渡した文（[`everywhere`](crate::equation) が ∀ の文にするとき）
pub(crate) fn given_line(source: &str) -> Option<String> {
    GIVEN.with(|g| g.borrow().iter().find(|x| x.0 == source).map(|x| x.1.clone()))
}

/// 書き直した行・宣言の行の読み。宣言に関わらない行なら None
pub(crate) fn row(source: &str, space: &crate::equation::Space) -> Option<Result<crate::equation::Plot, String>> {
    let found = READING.with(|r| r.borrow().iter().find(|r| r.text == source).cloned())?;
    match found.what {
        What::Renamed { reading, .. } => described(*reading, space),
        what => described(what, space),
    }
}

fn described(what: What, space: &crate::equation::Space) -> Option<Result<crate::equation::Plot, String>> {
    match what {
        What::Declared(kind) => {
            crate::expand::set_kind(kind);
            Some(Ok(crate::equation::Plot::Multi(Vec::new())))
        }
        What::Drawn { dims, small, .. } if dims > space.dims => Some(Err(small)),
        What::Drawn { notes, .. } => {
            notes.iter().for_each(|n| crate::expand::add_note(n));
            None
        }
        What::Claimed(why) => Some(Err(why)),
        What::Image(s) => s.start(space),
        What::Asked(_) | What::Real(..) | What::Renamed { .. } => None,
    }
}

/// 実数と宣言した座標 w が、今の次元に無いときの誤り。いつも成り立つ式かは、呼ぶ側が先に確かめる
pub(crate) fn beyond(source: &str, space: &crate::equation::Space) -> Option<String> {
    READING.with(|r| r.borrow().iter().find_map(|r| match &r.what {
        What::Real(dims, small) if r.text == source && *dims > space.dims => Some(small.clone()),
        _ => None,
    }))
}

/// 先に今までの判定に聞く行なら、「真」でなかったときに描く文
pub(crate) fn asked(source: &str) -> Option<String> {
    READING.with(|r| r.borrow().iter().find_map(|r| match &r.what {
        What::Asked(text) if r.text == source => Some(text.clone()),
        _ => None,
    }))
}

/// ∫・Σ のある等式の、座標でない字に替えた文と、判定の文の字を戻す組
pub(crate) fn renamed(source: &str) -> Option<(String, String, String)> {
    READING.with(|r| r.borrow().iter().find_map(|r| match &r.what {
        What::Renamed { ask, letter, face, .. } if r.text == source => Some((ask.clone(), letter.clone(), face.clone())),
        _ => None,
    }))
}

/// 書き直した行の誤り「解がありません」は、表示していない座標を止めた断面に点が無いだけのことがある（$z=2,\ w=i$ の Im w = 0 の断面）。
/// 空の図にして、そう書く（文は core/src/section_point.rs と同じ）
pub(crate) fn sliced(source: &str, err: String, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    let drawn = READING.with(|r| r.borrow().iter().any(|r| r.text == source && matches!(&r.what, What::Drawn { .. } | What::Renamed { .. })));
    if !drawn || space.dims < 4 || !err.contains("解がありません") {
        return Err(err);
    }
    crate::expand::set_kind("連立方程式の点（この断面は、表示範囲の中では空です）".into());
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 行 `source` が、宣言の行か、宣言で書き直した行か（厳密値の道は、数の方程式として解かない）
pub(crate) fn reads(source: &str) -> bool {
    READING.with(|r| r.borrow().iter().any(|r| r.text == source && !matches!(r.what, What::Asked(_) | What::Real(..))))
}

/// 描く行の一覧で、文字 `letter` を宣言しているか
pub(crate) fn names(letter: &str) -> bool {
    NAMED.with(|n| n.borrow().iter().any(|v| v == letter))
}

/// 食い違う宣言の誤り（`letters` のどれかが、2 つの宣言で種類が違う）
fn clash(letters: &[&str], known: &[Declaration]) -> Result<(), String> {
    for n in letters {
        let mut of = known.iter().filter_map(|d| d.items.iter().find(|(m, _)| m == n).map(|(_, f)| (d, *f)));
        let Some((first, field)) = of.next() else { continue };
        if let Some((other, _)) = of.find(|(_, f)| *f != field) {
            return Err(format!("{} の宣言が食い違っています: {} と {}。どちらかを消すか、間にメモの行を入れて、まとまりを分けてください", face(n), first.cited(), other.cited()));
        }
    }
    Ok(())
}

/// 宣言の行なら、その種類の文
fn declared(line: &str, lines: &[&str], known: &[Declaration], params: &Params) -> Option<Result<String, String>> {
    let own: Vec<Declaration> = shape(line, None, params);
    if own.is_empty() || !own.iter().any(Declaration::speaks) || own.iter().flat_map(|d| d.items.iter().map(move |i| (d, i))).any(|(d, (n, _))| settled(n, d, lines, params)) {
        return None;
    }
    if let Some(e) = own.iter().find_map(|d| d.wrong.clone()) {
        return Some(Err(e));
    }
    let letters: Vec<&str> = own.iter().flat_map(|d| d.items.iter().map(|i| i.0.as_str())).collect();
    if let Err(e) = clash(&letters, known) {
        return Some(Err(e));
    }
    let chosen = lines.iter().any(|l| matches!(unmarked(l), (Some(_), rest) if squeezed(rest) == squeezed(line)));
    let told: Vec<String> = own.iter().map(Declaration::told).collect();
    Some(Ok(format!("{}。{}の行で使います", told.join("、"), if chosen { "このまとまり" } else { "この一覧" })))
}

/// 図のある空間: 使う宣言の文字を、並びの順に実の座標へ割り当てたもの
struct Ambient {
    /// 文字・種類・1 つ目の座標
    items: Vec<(String, Field, usize)>,
    dims: usize,
    cited: String,
}

impl Ambient {
    /// 行の使う文字 `letters` から。文字を全部含む宣言が 1 つあればそれを、無ければ文字を持つ宣言を並べて使う
    fn of(letters: &[&str], known: &[Declaration]) -> Result<Ambient, String> {
        clash(letters, known)?;
        let touching: Vec<&Declaration> = known.iter().filter(|d| letters.iter().any(|n| d.has(n))).collect();
        let covers = |d: &&&Declaration| letters.iter().all(|n| d.has(n));
        // 組で書いた宣言を、z ∈ ℂ のような 1 つずつの宣言より先に
        let whole = [true, false].iter().find_map(|t| {
            let v: Vec<&Declaration> = touching.iter().filter(covers).filter(|d| d.tuple == *t).copied().collect();
            (!v.is_empty()).then_some(v)
        });
        let used = match whole {
            Some(v) => {
                if let Some(other) = v.iter().find(|d| d.items != v[0].items) {
                    if v[0].tuple {
                        return Err(format!("{} の図をどちらの空間に描くかが決まりません: {} と {}。メモの行でまとまりを分けてください", listed(letters), v[0].cited(), other.cited()));
                    }
                }
                // z, w ∈ ℂ は 1 つずつの宣言なので、使う文字だけ
                vec![v[0]]
            }
            None => touching,
        };
        if let Some(e) = used.iter().find_map(|d| d.wrong.clone()) {
            return Err(e);
        }
        let mut fields: Vec<(String, Field)> = Vec::new();
        for (n, f) in used.iter().flat_map(|d| d.items.iter().filter(|(n, _)| d.tuple || letters.contains(&n.as_str()))) {
            if !fields.iter().any(|(m, _)| m == n) {
                fields.push((n.clone(), *f));
            }
        }
        let cited = used.iter().map(|d| d.cited()).collect::<Vec<_>>().join("、");
        // 全部実数なら、座標の名前は自分の軸のまま、ほかは空いた軸へ
        if fields.iter().all(|(_, f)| f.size() == 1) {
            let taken: Vec<usize> = fields.iter().filter_map(|(n, _)| coord_index(n)).collect();
            let mut open = (0..).filter(|k| !taken.contains(k));
            let items: Vec<(String, Field, usize)> = fields.into_iter().map(|(n, f)| { let k = coord_index(&n).or_else(|| open.next()).unwrap_or(0); (n, f, k) }).collect();
            let dims = items.iter().map(|i| i.2 + 1).max().unwrap_or(0);
            return Ok(Ambient { items, dims, cited });
        }
        let mut at = 0;
        let items = fields
            .into_iter()
            .map(|(n, f)| {
                let k = at;
                at += f.size();
                (n, f, k)
            })
            .collect();
        if at > MAX_DIMS {
            return Err(format!("{cited} は実の座標が {at} 個要るので描けません（次元は {MAX_DIMS} まで）"));
        }
        Ok(Ambient { items, dims: at, cited })
    }

    fn complex(&self) -> bool {
        self.items.iter().any(|i| i.1 == Field::Complex)
    }

    /// 座標の名前のままの実数だけか（書き直さない）
    fn plain(&self) -> bool {
        self.items.iter().all(|(n, f, k)| *f == Field::Real && coord_index(n) == Some(*k))
    }

    /// 「x = Re z, y = Im z, z = t」
    fn assignment(&self) -> String {
        self.items
            .iter()
            .flat_map(|(n, f, k)| match f {
                Field::Complex => vec![format!("{} = Re {}", shown(*k), face(n)), format!("{} = Im {}", shown(k + 1), face(n))],
                _ => vec![format!("{} = {}", shown(*k), face(n))],
            })
            .collect::<Vec<_>>()
            .join(", ")
    }
}

/// 行 `row` の、宣言した複素数の文字を、座標に割り当てた順に（実数の文字が混ざる宣言・複素数の無い行は None）
pub(crate) fn complex_letters(row: &str, lines: &[String], params: &Params) -> Option<Vec<String>> {
    let lines: Vec<&str> = lines.iter().map(String::as_str).filter(|l| !l.trim_start().starts_with(WITHIN) && !l.trim_start().starts_with(LOST)).collect();
    let known = collect(&lines, params);
    let used = letters(&Scan::new(row)?, &known, params);
    let ambient = Ambient::of(&used.iter().map(String::as_str).collect::<Vec<_>>(), &known).ok()?;
    let all = !ambient.items.is_empty() && ambient.items.iter().enumerate().all(|(k, i)| i.1 == Field::Complex && i.2 == 2 * k);
    all.then(|| ambient.items.into_iter().map(|i| i.0).collect())
}

/// 行の使う文字: 束縛されていない名前と、値の定義の中の座標
fn letters(s: &Scan, known: &[Declaration], params: &Params) -> Vec<String> {
    let bound = s.bound(&|_| false);
    let mut out: Vec<String> = s.names().into_iter().filter(|n| !bound.contains(n)).collect();
    let defs = crate::expand::current_defs();
    for n in out.clone() {
        if let (Some(Def::Value(_)), Ok(e)) = (defs.get(&n), crate::expand::expand(&Expr::Var(n.clone()), params)) {
            e.collect_vars(&mut out);
        }
    }
    let mut seen = Vec::new();
    out.retain(|n| {
        let new = known.iter().any(|d| d.has(n)) && !seen.contains(n);
        seen.push(n.clone());
        new
    });
    out
}

/// 定義の行 `f(z) = …`・`P = …` か（ほかの行の決めた名前 `heads` の f なら、方程式 $f(z)=w$）
fn defines(s: &Scan, heads: &[String], known: &[Declaration], params: &Params) -> bool {
    let Some(Tok::Var(head)) = s.tok(0) else { return false };
    if known.iter().any(|d| d.has(head)) || params.contains_key(head) || coord_index(head).is_some() {
        return false;
    }
    let end = if s.tok(1) == Some(&Tok::LParen) { s.close(1).map_or(1, |e| e + 1) } else { 1 };
    // 命題の定義 P(z) :⇔ … も
    let sign = s.tok(end) == Some(&Tok::Rel(Rel::Eq)) || s.from(end.min(s.len_tokens())).trim_start().starts_with(':');
    sign && !heads.contains(head)
}

/// 宣言した複素数を使う等式・不等式の行を、実の座標の式に。書き直さなくてよい行は None
/// （`spans` は、宣言した実数の座標の範囲を書いた別の行: 文字と条件）
fn drawn(row: &str, heads: &[String], known: &[Declaration], spans: &[(&str, &str)], params: &Params) -> Result<Option<(String, What)>, String> {
    // 命題の定義の `:` などで字句に分けられない行は、今までの道へ
    let Some(s) = Scan::new(row).filter(|s| s.len_tokens() > 0) else { return Ok(None) };
    let used = letters(&s, known, params);
    let used: Vec<&str> = used.iter().map(String::as_str).collect();
    let touched = |d: &&Declaration| d.speaks() && used.iter().any(|n| d.has(n));
    // 図も文も元の読みのままの行
    let plain = || {
        let far = used.iter().filter(|n| known.iter().flat_map(|d| &d.items).filter(|i| i.0 == **n).all(|i| i.1 == Field::Real)).filter_map(|n| coord_index(n)).max();
        far.filter(|k| *k >= 3 && s.outside(|t| matches!(t, Tok::Rel(_)))).map(|k| (row.to_string(), What::Real(k + 1, format!("{} を使うには、次元を {} 以上にしてください", shown(k), k + 1))))
    };
    if !known.iter().any(|d| touched(&d)) && !defines(&s, heads, known, params) {
        return Ok(plain());
    }
    // 微分方程式・定義・写像の行は、宣言と関わらない
    if !known.iter().any(|d| touched(&d)) || defines(&s, heads, known, params) || (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Prime | Tok::Sym('↦')))) {
        return Ok(None);
    }
    let logic = s.outside(|t| matches!(t, Tok::Sym(c) if "∈∉∋≠∨¬⇒⇐⇔⊕⊼⊽".contains(*c)));
    if !logic && !s.outside(|t| matches!(t, Tok::Rel(_))) && !row.contains('∧') {
        return Ok(None);
    }
    let ambient = Ambient::of(&used, known)?;
    if ambient.plain() {
        // 図は元の読みのまま。まとまりを選んだときは、どの宣言かを言う
        if ambient.cited.contains("のまとまり") {
            crate::expand::add_note(&format!("宣言 {}", ambient.cited));
        }
        return Ok(plain());
    }
    if ambient.items.iter().any(|i| i.1.sparse()) {
        return lattice(row, &s, &ambient, spans, params);
    }
    let because = |why: &str| format!("{why}（宣言 {} の {}）", ambient.cited, ambient.items.iter().map(|i| face(&i.0)).collect::<Vec<_>>().join(", "));
    let refuse = |why: &str| Err(because(why));
    if logic {
        // 実数だけの名前替えなら、今までの誤り・読みのまま。宣言した文字だけの「ならば」・≠ は、どの値でもの主張
        let others = s.names().iter().any(|n| !used.contains(&n.as_str()) && !params.contains_key(n) && coord_index(n).is_some() && crate::letter_kinds::declared(n).is_none());
        if ambient.complex() && !others && s.outside(|t| matches!(t, Tok::Sym('⇒' | '⇔' | '≠' | '∨'))) && !row.contains(['∈', '∋', '∉', '@', '⦃']) {
            return Ok(Some((row.to_string(), What::Claimed(because("この文が、宣言した複素数のどの値でも成り立つかは、まだ決められません")))));
        }
        return if ambient.complex() { refuse("この形の行は、宣言した複素数のままではまだ描けません。= と < の式だけで書いてください") } else { Ok(None) };
    }
    // かつ ∧ は、並べて書いた条件と同じ
    let mut texts: Vec<String> = Vec::new();
    for part in split_at(row, '∧') {
        let t = part.trim();
        let t = if row.contains('∧') { unwrapped(t).unwrap_or(t) } else { t };
        texts.push(t.to_string());
    }
    let names = crate::expand::names();
    let mut chains = Vec::new();
    for t in &texts {
        chains.extend(crate::parser::parse_system_with(t, &names).map_err(|e| e.to_string())?);
    }
    if chains.iter().any(|c| c.rels.is_empty()) {
        return refuse("行ごとに = か不等号を付けてください");
    }
    let own = chains.len();
    let spans: Vec<&(&str, &str)> = spans.iter().filter(|(n, _)| used.contains(n) && ambient.items.iter().any(|i| i.0 == *n && i.1 == Field::Real)).collect();
    for (_, t) in &spans {
        chains.extend(crate::parser::parse_system_with(t, &names).map_err(|e| e.to_string())?);
    }

    let mut split = Splitter::default();
    split.complex = params.iter().filter(|(n, c)| c.im != 0.0 || crate::eval::is_complex_param(n)).map(|(n, _)| n.clone()).collect();
    for (n, f, k) in &ambient.items {
        let re = split.coordinate(*k);
        let im = if *f == Field::Complex { split.coordinate(k + 1) } else { Poly::default() };
        split.letters.insert(n.clone(), (re, im));
    }
    let mut out = Out::default();
    let (mut whole, mut entire) = (false, true);
    for (at, chain) in chains.iter().enumerate() {
        // どの点でも成り立つ等式は、別の行の範囲があっても、今までの道が答える
        if at == own && out.parts.is_empty() {
            return Ok(None);
        }
        let mut sides: Vec<Vec<Pair>> = Vec::new();
        for (side, e) in chain.exprs.iter().enumerate() {
            entire &= used.iter().all(|n| holomorphic(e, n, 0));
            let e = crate::expand::expand(e, params)?;
            let mut vars = Vec::new();
            e.collect_vars(&mut vars);
            if let Some(v) = vars.iter().find(|v| coord_index(v).is_some() && !params.contains_key(*v) && !split.letters.contains_key(*v)) {
                if !ambient.complex() {
                    return Ok(None);
                }
                // 整数 z と複素数 w の混ざった文は、図は無いが、どの値でも成り立つかは答えられる
                if crate::letter_kinds::declared(v).is_some() {
                    return Ok(Some((row.to_string(), What::Claimed(because("整数と複素数の混ざったこの文が、どの値でも成り立つかは、まだ決められません")))));
                }
                return Err(format!("{0} は宣言 {1} に入っていません。{0} も使うなら、宣言に足してください（例: ({2}, {0}) ∈ …）", face(v), ambient.cited, ambient.items.iter().map(|i| face(&i.0)).collect::<Vec<_>>().join(", ")));
            }
            let parts: Vec<&Expr> = if let Expr::Tuple(v) = &e { v.iter().collect() } else { vec![&e] };
            let parts: Result<Vec<Pair>, String> = parts.into_iter().map(|p| split.split(p)).collect();
            sides.push(match parts {
                Ok(p) => p,
                // ∫・Σ は、式の全体の実部・虚部のまま（積分の変数 r は実数）
                Err(why) => match written_side(row, chains.len(), side).filter(|_| ambient.complex() && !matches!(e, Expr::Tuple(_))) {
                    Some(text) => {
                        whole = true;
                        vec![split.opaque(&placed(text, &ambient), &[])]
                    }
                    None => return refuse(&why),
                },
            });
        }
        for (k, rel) in chain.rels.iter().enumerate() {
            let (l, r) = (&sides[k], &sides[k + 1]);
            if l.len() != r.len() || l.len() > 1 && *rel != Rel::Eq {
                return refuse("組の成分の数が合いません");
            }
            for (p, q) in l.iter().zip(r) {
                if *rel == Rel::Eq {
                    out.equal(&split, p, q, params)?;
                } else {
                    out.order(&split, p, *rel, q, params).map_err(|why| because(&why))?;
                }
            }
        }
    }
    // ∫・Σ のある等式がどの点でも成り立つかは、座標と同じ字のままでは確かめられないので、ほかの字に替えて聞く。
    // その判定は字を実数と読むので、両辺が正則で、実数で成り立てば複素数でも成り立つとき（一致の定理）だけ
    let renamed = |text: String, what: What| match (whole && entire, used.as_slice()) {
        (true, [n]) => match placed_letter(&s, n, params) {
            Some((ask, letter)) => (text, What::Renamed { ask, letter, face: face(n), reading: Box::new(what) }),
            None => (text, what),
        },
        _ => (text, what),
    };
    // どの点でも成り立つ等式は、恒等式を確かめる今までの道が答える
    if out.parts.is_empty() {
        if whole {
            let told = "両辺は、調べた点のどれでも同じ値です（式では確かめられていません）".to_string();
            return Ok(Some(renamed(row.to_string(), What::Declared(told))));
        }
        return Ok(None);
    }
    if out.parts.iter().any(|p| p == "1=0") {
        out.parts = vec!["1=0".into()];
    }
    // ℂ だけの図は、空間では xy 平面の上に置く（柱にしない）
    let flat = ambient.dims == 2 && ambient.complex() && !crate::equation::flat_view();
    if flat && out.parts != ["1=0"] {
        out.parts.push("z=0".into());
    }
    let (n, m) = (ambient.dims, out.equations);
    let size = match m {
        0 => "不等式だけなので、ふつう".to_string() + &format!(" {n} 次元の図形"),
        _ if m < n => format!("実の等式 {m} つなので、ふつう {} 次元の図形", n - m),
        _ => format!("実の等式 {m} つなので、ふつう点"),
    };
    let mut notes = vec![format!("宣言 {}: {}。{size}", ambient.cited, ambient.assignment())];
    if !spans.is_empty() {
        notes.push(format!("範囲の行 {} の中だけ", spans.iter().map(|(n, t)| t.replace(*n, &face(n)).replace("<=", " ≤ ").replace(">=", " ≥ ").replace(" pi", "π")).collect::<Vec<_>>().join("、")));
    }
    if out.guessed {
        notes.push("虚部がいつも 0 のことは、いくつかの点の値で確かめました".into());
    }
    let small = format!("宣言 {} の図は、{n} つの実の座標（{}）の中にあります。次元を {n} 以上にしてください", ambient.cited, ambient.assignment());
    Ok(Some(renamed(out.parts.join(","), What::Drawn { dims: n.max(3), small, notes, always: m == 0 && !out.breaks })))
}

/// 等式 1 つだけの行の、∫・Σ のある `k` 番目の辺の文
fn written_side(row: &str, chains: usize, k: usize) -> Option<&str> {
    let sides = split_at(row, '=');
    (chains == 1 && sides.len() == 2 && !row.contains(['<', '>'])).then(|| sides[k].trim()).filter(|t| t.contains("@int(") || t.contains("@sum(") || t.contains('('))
}

/// 展開の前の式が、文字 `n` の、枝分かれの無い正則な式（四則・整数乗・e^z・sin z などと、その ∫・Σ・定義した関数）と、形から分かるか
fn holomorphic(e: &Expr, n: &str, depth: usize) -> bool {
    use crate::functions::Func;
    use crate::parser::BinOp;
    let on = |e: &Expr| holomorphic(e, n, depth);
    match e {
        Expr::Apply { name, primes: 0, args } if depth < 8 => match crate::expand::current_defs().get(name) {
            Some(Def::Function { args: ps, body }) if ps.len() == args.len() => ps.iter().zip(args).all(|(p, a)| !a.uses_var(n) || on(a) && holomorphic(body, p, depth + 1)),
            _ => !e.uses_var(n),
        },
        _ if !e.uses_var(n) => true,
        Expr::Var(_) => true,
        Expr::Neg(a) => on(a),
        Expr::Bin(BinOp::Pow, a, k) => match (&**a, &**k) {
            (a, Expr::Num(k)) if k.fract() == 0.0 => on(a),
            (Expr::Const(Constant::E), k) => on(k),
            _ => false,
        },
        Expr::Bin(_, a, b) => on(a) && on(b),
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.iter().all(on),
        Expr::Binder { op, args, body, .. } if op == "int" || op == "sum" => args.iter().all(on) && on(body),
        _ => false,
    }
}

/// 行の文字 `n` を、行にもスライダーにも無い、座標でない字に替えた文と、その字
fn placed_letter(s: &Scan, n: &str, params: &Params) -> Option<(String, String)> {
    let busy = s.names();
    let defined = crate::expand::names();
    let free = ["q", "p", "c", "s", "k", "h"].into_iter().find(|l| !busy.iter().any(|b| b == l) && !defined.iter().any(|b| b == l) && !params.contains_key(*l))?;
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(n) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!(" {free} "));
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    // h(q) = … のままだと、2 つ目の定義の行に読める
    if let ([l, r], Some(Tok::LParen)) = (split_at(&out, '=').as_slice(), s.tok(1)) {
        out = format!("{r}={l}");
    }
    Some((out, free.to_string()))
}

/// 宣言した文字に、実の座標での値を入れた文
fn placed(text: &str, ambient: &Ambient) -> String {
    ambient.items.iter().fold(text.to_string(), |t, (n, f, k)| {
        let at = |k: usize| written(&coord_name(k));
        format!("@at({t},{},({}))", written(n), if *f == Field::Complex { format!("{}+i*{}", at(*k), at(k + 1)) } else { at(*k) })
    })
}

/// 整数・自然数と宣言した文字のある行を、その集合 $\{(x,n)\in\mathbb R\times\mathbb Z\mid\dots\}$ に
fn lattice(row: &str, s: &Scan, ambient: &Ambient, spans: &[(&str, &str)], params: &Params) -> Result<Option<(String, What)>, String> {
    let bound = s.bound(&|_| false);
    let used = s.names();
    let has = |n: &str| ambient.items.iter().any(|i| i.0 == n);
    let sparse = ambient.items.iter().any(|i| i.1.sparse() && used.contains(&i.0));
    if let Some(v) = used.iter().find(|v| coord_index(v).is_some() && !bound.contains(*v) && !params.contains_key(*v) && !has(v)) {
        // 整数の文字を使わない y = x² は、この宣言の空間の図ではない
        if !sparse {
            return Ok(None);
        }
        return Err(format!("{0} は宣言 {1} に入っていません。{0} も使うなら、宣言に足してください（例: ({2}, {0}) ∈ …）", face(v), ambient.cited, ambient.items.iter().map(|i| face(&i.0)).collect::<Vec<_>>().join(", ")));
    }
    if let Some(q) = ambient.items.iter().find(|i| i.1 == Field::Rational) {
        return Err(format!("{0} は有理数です。有理数の点はどこにでも詰まっているので、絵では {0} が実数の図と見分けられません。塗ると宣言と違う図になるので描いていません（宣言 {1}）。実数の図でよければ、ℚ を ℝ にしてください", face(&q.0), ambient.cited));
    }
    if ambient.complex() {
        return Err(format!("複素数と整数を一緒に宣言した図は、まだ描けません（宣言 {}）", ambient.cited));
    }
    if ambient.dims > 3 {
        return Err(format!("整数の文字のある図は、文字 3 つ（空間）までしか描けません（宣言 {}）", ambient.cited));
    }
    // 使わない軸（(n, z) の y）は、実数を自由に動く
    let mut axes: Vec<(String, Field)> = (0..ambient.dims).map(|k| (coord_name(k), Field::Real)).collect();
    for (n, f, k) in &ambient.items {
        axes[*k] = (if n.chars().count() > 1 && n.chars().all(char::is_alphabetic) { format!("{{{n}}}") } else { n.clone() }, *f);
    }
    let names = axes.iter().map(|a| a.0.as_str()).collect::<Vec<_>>().join(",");
    let sets = axes.iter().map(|a| a.1.letter()).collect::<Vec<_>>().join("×");
    let ranges: Vec<&(&str, &str)> = spans.iter().filter(|(n, _)| has(n.trim_matches(['{', '}']))).collect();
    let parts: Vec<String> = split_at(row, ',').into_iter().chain(ranges.iter().map(|r| r.1)).map(|p| format!("({})", p.trim())).collect();
    crate::expand::add_note(&format!("宣言 {}: {}", ambient.cited, ambient.assignment()));
    let text = if axes.len() == 1 { format!("⦃{names}∣({names}∈{sets})∧{}⦄", parts.join("∧")) } else { format!("⦃({names})∣(({names})∈{sets})∧{}⦄", parts.join("∧")) };
    Ok(Some((text, What::Drawn { dims: ambient.dims, small: String::new(), notes: Vec::new(), always: false })))
}

/// 書き直した行の、集まった条件
#[derive(Default)]
struct Out {
    parts: Vec<String>,
    equations: usize,
    /// 式の上では示せず、値で 0 と見た部分がある
    guessed: bool,
    /// 成り立たない点の見つかった不等式がある
    breaks: bool,
}

impl Out {
    /// p = q: 実部どうし・虚部どうし。いつも成り立つ部分は書かない
    fn equal(&mut self, s: &Splitter, p: &Pair, q: &Pair, params: &Params) -> Result<(), String> {
        let diffs = [(&p.0, &q.0), (&p.1, &q.1)];
        let live: Vec<_> = diffs.iter().filter(|(a, b)| !self.vanishes(s, &a.sub(b), params)).collect();
        if let [(a, b)] = live.as_slice() {
            // 等式 1 本なら、左右のまま（z = f(x, y) の形が残る）
            let d = a.sub(b);
            self.put(if d.as_constant().is_some() { "1=0".into() } else { format!("{}={}", s.text(a), s.text(b)) }, true);
            return Ok(());
        }
        for (a, b) in live {
            let d = a.sub(b);
            self.put(if d.as_constant().is_some() { "1=0".into() } else { format!("{}=0", s.text(&d)) }, true);
        }
        Ok(())
    }

    fn put(&mut self, text: String, equation: bool) {
        if !self.parts.contains(&text) {
            self.parts.push(text);
            self.equations += usize::from(equation);
        }
    }

    /// p < q など: 両辺が実数のときだけ
    fn order(&mut self, s: &Splitter, p: &Pair, rel: Rel, q: &Pair, params: &Params) -> Result<(), String> {
        for v in [p, q] {
            if !self.vanishes(s, &v.1, params) {
                return Err("複素数には大小がありません。|z| や Re z で書いてください".into());
            }
        }
        let sign = match rel {
            Rel::Lt => "<",
            Rel::Le => "<=",
            Rel::Gt => ">",
            _ => ">=",
        };
        let gap = if matches!(rel, Rel::Lt | Rel::Le) { p.0.sub(&q.0) } else { q.0.sub(&p.0) };
        // 大きさを変えた点でも（|z| ≤ 100 を、いつも成り立つと見ない）
        self.breaks |= [1e-3, 1.0, 1e4, 1e9].iter().any(|size| values(&s.text(&gap), params, *size).is_none_or(|v| v.is_empty() || v.iter().any(|(d, at)| *d > 1e-9 * at)));
        self.put(format!("{}{sign}{}", s.text(&p.0), s.text(&q.0)), false);
        Ok(())
    }

    /// 多項式 `d` がどの点でも 0 か。式の上で 0 でなければ、散らした点の値で見る（式で決まらないことは注に書く）
    fn vanishes(&mut self, s: &Splitter, d: &Poly, params: &Params) -> bool {
        if d.is_zero() {
            return true;
        }
        if d.as_constant().is_some() {
            return false;
        }
        let zero = small_everywhere(&s.text(d), params);
        self.guessed |= zero && s.moves(d);
        zero
    }
}

/// 実の座標の文 `text` の値が、散らした点のどれでも（丸め誤差の中で）0 か。値の決まる点が少なければ、0 とは言わない
fn small_everywhere(text: &str, params: &Params) -> bool {
    values(text, params, 1.0).is_some_and(|v| v.len() >= POINTS / 4 && v.iter().all(|(v, _)| v.abs() < 1e-9))
}

const POINTS: usize = 48;

/// 散らした点（どの座標も [-2 size, 2 size]）での値と、点の大きさ。値の決まらない点は除く。計算できない文なら None
fn values(text: &str, params: &Params, size: f64) -> Option<Vec<(f64, f64)>> {
    let names: Vec<String> = (0..MAX_DIMS).map(coord_name).filter(|n| !params.contains_key(n)).collect();
    let vars: Vec<&str> = names.iter().map(String::as_str).collect();
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    // ∫・Σ のある辺（[`written_side`]）は、計算の形に開いてから
    let e = if text.contains('@') { crate::expand::expand(&e, params).ok()? } else { e };
    let f = Program::compile_with(&e, &vars, params).ok()?;
    // 規則のない点（無理数の倍数の小数部分の並び）
    let at = |k: usize, j: usize| ((j + 1) as f64 * ((k + 2) as f64 * 1.618_033_988_749_895).sqrt()).fract() * 4.0 - 2.0;
    let columns: Vec<Vec<f64>> = (0..vars.len()).map(|k| (0..POINTS).map(|j| at(k, j) * size).collect()).collect();
    let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); POINTS];
    f.eval_batch(&inputs, &mut out);
    let far = |j: usize| columns.iter().map(|c| c[j].abs()).fold(0.0, f64::max);
    Some(out.iter().enumerate().filter(|(_, v)| v.re.is_finite() && v.im.is_finite()).map(|(j, v)| (if v.im.abs() < 1e-9 { v.re } else { v.norm() }, far(j).max(far(j).powi(2)))).collect())
}
