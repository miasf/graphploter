//! 集合の漸化式（文書 26 の SN17）: 初めの段 `C_0=[0,1]` と段の行 `C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))` の 2 行で、
//! $C_3$・$C_k$（$k$ はスライダー）が集合になる。
//!
//! - 段の行は `families.rs` が族の定義として引き受け（[`of`]）、段の 1 つは族の 1 つと同じ道で集合になる（[`member`]）。だから ∈・∪・∖・⊆・
//!   $\lambda(C_k)$・∫ は、右辺を直に書いたときと同じ道で計算する。初めの段の行は、今までどおり名前 `C0` の集合の行
//! - 段は下から 1 つずつ計算して覚える（[`level`]）。右辺は、番号の文字に数を入れた文を `setmath` が読む（倍・ずらし・和）。数直線は区間と点の並び
//!   （端は有理数なら正確）、平面は太らせた凸多角形の並びに直し、1 次式の写像の像 $\{f(p)\mid p\in C_n\}$・$f(C_n)$ も形のまま写す。
//!   形に直せない集合（条件だけの領域など）は、書き直した集合のまま次の段へ渡す
//! - 番号に束縛の文字がある $\bigcup_{n=0}^{3}C_n$・$\lambda(C_n)$ の $n$ は、値が入るまで [`SetE::Class`] の形で運ぶ（[`carrier`]。中の番号は
//!   ほかの式と同じに書き換えられ、値が決まった所で [`landed`] が段の集合に替える）
//! - 段の数に上限は無い。時間で区切り、続きは同じ頼みがもう一度来たときに進める。部品が記憶に入らないほど増える段は、そう言って止める
//! - テストは `core/tests/set_limits.rs`

use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::setmath::convex::{Body, Num, P2};
use super::setmath::shape::{self, Seg};
use super::{measure, Row, Shaped};
use crate::expand::Defs;
use crate::parser::{Expr, Formula, SetE, Tok, Token};
use crate::scene::{Act, Action, Scene};

pub(crate) mod limit;
mod picture;

/// 1 つの段の、区間・多角形の数の限り。これより多い段は、記憶に入らないので計算しない（区間 1 つが 500 バイト、多角形はその数倍）
const SPANS: usize = 300_000;
const BODIES: usize = 80_000;
/// 式で持つ端（√2 など）の長さの限り。段ごとに伸びるので、これより長ければ値だけにする
const LONG: usize = 60;
/// 番号の値を待つ段の、[`SetE::Class`] の名前の頭（利用者は書けない文字）。次の 1 字は、番号の文字が束縛でないか（[`FREE`]）
const MARK: char = '\u{2}';
/// 時間で区切ったときの文（使う行は「計算の途中」と描く）
const PAUSED: &str = "計算の途中です";

/// 段の行 `C_(n+s)=右辺`
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Recursion {
    name: String,
    /// 番号の文字
    letter: String,
    /// 左辺の番号 n + s の s
    shift: i64,
    right: String,
}

// ---------------------------------------------------------------------------
// 行を読む
// ---------------------------------------------------------------------------

fn is_letter(t: &Tok, letter: &str) -> bool {
    match t {
        Tok::Var(v) => v == letter,
        Tok::Const(crate::parser::Constant::I) => letter == "i",
        _ => false,
    }
}

fn tokens(text: &str) -> Option<Vec<Token>> {
    let mut t = crate::parser::tokenize(text).ok()?;
    t.pop_if(|t| t.tok == Tok::Eof);
    Some(t)
}

/// 字句 `(n+s)`・`(n)`（`k` は開き括弧の位置）の、番号の文字と s と、閉じ括弧の次の位置
fn index(toks: &[Token], k: usize) -> Option<(String, i64, usize)> {
    let at = |j: usize| toks.get(j).map(|t| &t.tok);
    if at(k) != Some(&Tok::LParen) {
        return None;
    }
    let letter = match at(k + 1)? {
        Tok::Var(v) if v.chars().count() == 1 => v.clone(),
        Tok::Const(crate::parser::Constant::I) => "i".into(),
        _ => return None,
    };
    let sign = match at(k + 2)? {
        Tok::RParen => return Some((letter, 0, k + 3)),
        Tok::Plus => 1,
        Tok::Minus => -1,
        _ => return None,
    };
    match (at(k + 3)?, at(k + 4)?) {
        (Tok::Num(v), Tok::RParen) if v.fract() == 0.0 && *v < 1e9 => Some((letter, sign * *v as i64, k + 5)),
        _ => None,
    }
}

/// 名前 `C0` の頭と番号
fn numbered(name: &str) -> Option<(&str, i64)> {
    crate::expand::split_subscript(name).and_then(|(h, d)| Some((h, d.parse().ok()?)))
}

/// 初めの段の行 `C_0=…` の、番号と右辺
fn starts<'a>(name: &str, lines: &[&'a str]) -> BTreeMap<i64, &'a str> {
    let mut out = BTreeMap::new();
    for l in lines {
        let Some((left, right)) = l.split_once('=') else { continue };
        if let Some((h, k)) = numbered(&crate::expand::set_def_name(left)) {
            if h == name {
                out.entry(k).or_insert(right.trim());
            }
        }
    }
    out
}

/// 右辺が、書き方だけで集合と分かるか（ベクトルの漸化式 `a_(n+1)=2a_(n)`・`a_0=[0,1]` と間違えない）
fn surely(text: &str) -> bool {
    let joined = text.contains(['∪', '∩', '∖', '△', '∅', '∣']) && !measure::value_row(text);
    joined || text.starts_with("(⦃") || super::families::half(text) || super::families::unmarked(text).is_some()
}

/// 行が集合の漸化式の段の行か。`lines` は式の一覧の行の全部（初めの段を見る）
pub(crate) fn of(line: &str, lines: &[&str]) -> Option<Recursion> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    if !left.contains("_(") || !right.contains("_(") || super::lines::related(right) {
        return None;
    }
    let toks = tokens(left)?;
    let (Some(Tok::Var(name)), Some(Tok::Sub)) = (toks.first().map(|t| &t.tok), toks.get(1).map(|t| &t.tok)) else { return None };
    let (letter, shift, end) = index(&toks, 2)?;
    if end != toks.len() {
        return None;
    }
    // 右辺の、自分の前の段
    let toks = tokens(right)?;
    let mut before = false;
    for k in 0..toks.len() {
        if toks[k].tok == Tok::Var(name.clone()) && toks.get(k + 1).is_some_and(|t| t.tok == Tok::Sub) {
            if let Some((l, s, _)) = index(&toks, k + 2) {
                if l != letter || s >= shift {
                    return None;
                }
                before = true;
            }
        }
    }
    let set = surely(right) || starts(name, lines).values().any(|r| surely(r));
    (before && set).then(|| Recursion { name: name.clone(), letter, shift, right: right.into() })
}

impl Recursion {
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    pub(super) fn letter(&self) -> &str {
        &self.letter
    }

    pub(super) fn right(&self) -> &str {
        &self.right
    }

    /// 初めの段が 1 つだけなら、その番号
    pub(super) fn first(&self) -> Option<i64> {
        let defs = crate::expand::current_defs();
        let lines = defs.views.lines();
        let first = starts(&self.name, &lines);
        (first.len() == 1).then(|| first.keys().next().copied()).flatten()
    }

    /// 段 `k` の右辺を ∪ で分け、前の段の名前を集合 `last` の文に替えたもの（前の 1 段だけの合併でなければ誤り）
    pub(super) fn parts(&self, k: i64, last: &str) -> Result<Vec<String>, String> {
        const OTHER: &str = "前の段の像を ∪ で合わせた漸化式だけ、道をたどれます";
        let text = self.at(k - self.shift);
        let chars: Vec<char> = text.chars().collect();
        let toks = tokens(&text).ok_or(OTHER)?;
        let (mut out, mut now, mut from, mut depth) = (Vec::new(), String::new(), 0, 0i32);
        let mut j = 0;
        while j < toks.len() {
            match &toks[j].tok {
                Tok::LParen | Tok::LBracket | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::Sym('⦄') => depth -= 1,
                Tok::Sym('∖' | '∩' | '△' | 'ᶜ') => return Err(OTHER.into()),
                Tok::Sym('∪') if depth == 0 => {
                    now.extend(&chars[from..toks[j].pos]);
                    out.push(std::mem::take(&mut now));
                    from = toks[j].pos + 1;
                }
                // `X_((2))`
                Tok::Var(v) if *v == self.name && toks.get(j + 1).map(|t| &t.tok) == Some(&Tok::Sub) => {
                    let open = j + 2;
                    let mut level = 0;
                    let end = (open..toks.len()).find(|&i| {
                        level += i32::from(toks[i].tok == Tok::LParen) - i32::from(toks[i].tok == Tok::RParen);
                        level == 0
                    }).ok_or(OTHER)?;
                    let index: String = chars[toks[open].pos..=toks[end].pos].iter().collect();
                    let index = crate::parser::parse_with(&index, &[]).ok().and_then(|e| index_value(&e)).and_then(Result::ok);
                    if index != Some(k - 1) {
                        return Err(OTHER.into());
                    }
                    now.extend(&chars[from..toks[j].pos]);
                    now.push_str(last);
                    from = toks[end].pos + 1;
                    j = end;
                }
                _ => {}
            }
            j += 1;
        }
        now.extend(&chars[from.min(chars.len())..]);
        out.push(now);
        Ok(out)
    }

    /// 初めの段が 1 つで、右辺が前の 1 段だけから、番号によらず、包含の向きを保って決まるなら、初めの段の番号
    /// （$C_1\subseteq C_0$ なら、どの段も前の段に含まれる。$\setminus$・補集合・条件の中では保たれない）
    pub(super) fn steady_from(&self) -> Option<i64> {
        if self.right.contains(['∖', '△', '∁', 'ᶜ', '⦃', '∉', '¬', '⇒', '⇔', '@', '#']) {
            return None;
        }
        let toks = tokens(&self.right)?;
        let mut at = Vec::new();
        for k in 0..toks.len() {
            if toks[k].tok == Tok::Var(self.name.clone()) {
                let (_, s, _) = index(&toks, k + 2)?;
                (s == self.shift - 1).then_some(())?;
                at.push(k + 3);
            }
        }
        // 番号の文字は、段の名前の添字にだけ
        if (0..toks.len()).any(|k| is_letter(&toks[k].tok, &self.letter) && !at.contains(&k)) {
            return None;
        }
        let defs = crate::expand::current_defs();
        let lines = defs.views.lines();
        let first = starts(&self.name, &lines);
        (first.len() == 1).then(|| first.keys().next().copied()).flatten()
    }

    /// 説明に出す名前 $C_3$
    fn shown(&self, k: i64) -> String {
        let name = crate::expand::pretty_name(&self.name);
        if (0..10).contains(&k) { format!("{name}_{k}") } else { format!("{name}_{{{k}}}") }
    }

    /// 段の行の左辺 $C_{n+1}$
    fn head(&self) -> String {
        let (name, l) = (crate::expand::pretty_name(&self.name), &self.letter);
        match self.shift {
            0 => format!("{name}_{l}"),
            s if s > 0 => format!("{name}_{{{l}+{s}}}"),
            s => format!("{name}_{{{l}−{}}}", -s),
        }
    }

    /// 番号の文字に `n` を入れた右辺の文
    fn at(&self, n: i64) -> String {
        let chars: Vec<char> = self.right.chars().collect();
        let mut out = String::new();
        let mut from = 0;
        for t in tokens(&self.right).unwrap_or_default().iter().filter(|t| is_letter(&t.tok, &self.letter)) {
            // `{n}` と書いた名前も
            let braces = chars.get(t.pos) == Some(&'{');
            out.extend(&chars[from..t.pos]);
            out.push_str(&format!("({n})"));
            from = t.pos + if braces { 3 } else { 1 };
        }
        out.extend(&chars[from.min(chars.len())..]);
        out
    }
}

// ---------------------------------------------------------------------------
// 段の計算
// ---------------------------------------------------------------------------

/// 段の形
#[derive(Debug, Clone)]
pub(super) enum Pieces {
    /// 数直線の区間と点（小さい順。重なりなし）
    Line(Rc<Vec<Seg>>),
    /// 平面の、太らせた凸多角形・線分・点（重なってもよい）
    Plane(Rc<Vec<Body>>),
    /// 形に直せない集合（条件だけの領域など）
    Other,
}

/// 計算した段 1 つ
struct Level {
    set: SetE,
    pieces: Pieces,
    /// 使った定義・スライダー・注記（覚えた段を使う行にも数える）
    used: Vec<String>,
    params: Vec<String>,
    notes: Vec<String>,
}

/// 覚えた段（定義とスライダーが同じ間だけ使える）
#[derive(Default)]
struct Memo {
    defs: Option<Rc<Defs>>,
    /// 定義の表の中身の要約。表を作り直しても中身が同じなら、覚えた段から続ける
    digest: String,
    levels: BTreeMap<(String, i64), Rc<Level>>,
}

thread_local! {
    static MEMO: RefCell<Memo> = RefCell::new(Memo::default());
    /// 今計算している段（自分を使う定義で終わらなくなるのを止める）
    static OPEN: RefCell<Vec<(String, i64)>> = const { RefCell::new(Vec::new()) };
    /// 今読んでいる番号の文字が、束縛でないか（`+`）・束縛か（`-`）・分からないか（`?`。[`reading`]）
    static FREE: Cell<char> = const { Cell::new('?') };
    /// 束縛でない番号のスライダーを、値にしてよいか（[`settled`]）
    static SETTLE: Cell<bool> = const { Cell::new(false) };
}

/// 覚えた段を、今の定義の表のものにする
fn refresh() {
    let defs = crate::expand::current_defs();
    MEMO.with(|m| {
        let mut m = m.borrow_mut();
        if m.defs.as_ref().is_some_and(|d| Rc::ptr_eq(d, &defs)) {
            return;
        }
        let digest = crate::timing::digest(&[&"recursion", &defs, &defs.views.lines()]);
        if digest != m.digest {
            *m = Memo { digest, ..Default::default() };
        }
        m.defs = Some(defs);
    });
}

fn known(name: &str, k: i64) -> Option<Rc<Level>> {
    MEMO.with(|m| m.borrow().levels.get(&(name.to_string(), k)).cloned())
}

/// `k` 番目の段（下から順に計算して覚える）
fn level(r: &Recursion, k: i64) -> Result<Rc<Level>, String> {
    refresh();
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    let first = starts(&r.name, &lines);
    crate::expand::note_used(&r.name);
    let Some(&lowest) = first.keys().next() else { return Err(no_start(r)) };
    first.keys().for_each(|k| crate::expand::note_used(&format!("{}{k}", r.name)));
    if k < lowest {
        return Err(format!("{} は決まっていません（初めの段は {} です）", r.shown(k), r.shown(lowest)));
    }
    let job = crate::timing::job();
    // 覚えていない、いちばん下の段から
    let mut from = k;
    while from > lowest && known(&r.name, from).is_none() {
        from -= 1;
    }
    for j in from..=k {
        if known(&r.name, j).is_some() {
            continue;
        }
        if j > from + 1 && job.out_of_time() {
            crate::timing::note_unfinished(&format!("{} まで", r.shown(j - 1)));
            return Err(format!("{} は{PAUSED}（{} まで計算しました）", r.shown(k), r.shown(j - 1)));
        }
        let id = (r.name.clone(), j);
        if OPEN.with(|o| o.borrow().contains(&id)) {
            return Err(format!("{0} を決めるのに、{0} 自身が使われています。右辺の番号は、左辺より小さくしてください", r.shown(j)));
        }
        if let Some(before) = known(&r.name, j - 1).filter(|_| !first.contains_key(&j)) {
            // 次の段は、前の 2 段と同じ割合で増えるとみて、多すぎれば計算を始めない
            let n = before.pieces.count();
            let rate = known(&r.name, j - 2).map_or(1.0, |b| n as f64 / b.pieces.count().max(1) as f64);
            if n as f64 * rate.max(1.0) > before.pieces.most() as f64 {
                return Err(too_many(r, j - 1, n));
            }
        }
        OPEN.with(|o| o.borrow_mut().push(id.clone()));
        let before = crate::expand::notes();
        let (made, used, params) = crate::expand::recorded(|| {
            let text = first.get(&j).map_or_else(|| r.at(j - r.shift), |t| super::families::unmarked(t).unwrap_or(t).to_string());
            super::setmath::read(&text).and_then(shaped)
        });
        OPEN.with(|o| o.borrow_mut().pop());
        let (set, pieces) = made.map_err(|e| if e.contains(PAUSED) || e.contains("多すぎる") { e } else { format!("{} が計算できません: {e}", r.shown(j)) })?;
        let notes = crate::expand::notes().into_iter().filter(|n| !before.contains(n)).collect();
        MEMO.with(|m| m.borrow_mut().levels.insert(id, Rc::new(Level { set, pieces, used, params, notes })));
    }
    let out = known(&r.name, k).ok_or("内部エラー: 漸化式の段")?;
    // 途中の段が使った定義・スライダーも
    for l in (lowest..=k).filter_map(|j| known(&r.name, j)) {
        l.used.iter().for_each(|n| crate::expand::note_used(n));
        crate::expand::note_params(&l.params);
        l.notes.iter().for_each(|n| crate::expand::add_note(n));
    }
    Ok(out)
}

fn no_start(r: &Recursion) -> String {
    format!("初めの段がありません（{} = [0, 1] のような行を足してください）", r.shown(0))
}

fn too_many(r: &Recursion, k: i64, n: usize) -> String {
    format!("{} の部品が {n} 個あり、次の段からは多すぎるので計算できません（{} までは使えます）", r.shown(k), r.shown(k))
}

impl Pieces {
    fn count(&self) -> usize {
        match self {
            Pieces::Line(v) => v.len(),
            Pieces::Plane(v) => v.len(),
            Pieces::Other => 1,
        }
    }

    /// 計算してよい数の限り
    fn most(&self) -> usize {
        if matches!(self, Pieces::Plane(_)) { BODIES } else { SPANS }
    }
}

/// 集合を、形の分かるもの（区間の並び・多角形の並び）に直す
fn shaped(s: SetE) -> Result<(SetE, Pieces), String> {
    let k = crate::logic::arity(&s, &crate::expand::set_def)?;
    if k <= 1 {
        if let Some(v) = spans(&s, 0) {
            let v: Vec<Seg> = shape::merged(v).into_iter().map(Seg::short).collect();
            return Ok((shape::line_set(v.clone()), Pieces::Line(Rc::new(v))));
        }
    }
    if k == 2 {
        if let Some(v) = bodies(&s, 0) {
            let v: Vec<Body> = distinct(v.into_iter().map(|b| Body { v: b.v.into_iter().map(|p| p.map(short)).collect(), r: short(b.r), ..b }).collect());
            return Ok((shape::plane_set(v.clone()), Pieces::Plane(Rc::new(v))));
        }
    }
    follow(&s, &mut Vec::new())?;
    Ok((s, Pieces::Other))
}

/// 集合を閉じた形（区間・多角形の並び）に直したもの（直せなければ None）
pub(super) fn closed(s: &SetE) -> Option<SetE> {
    shaped(s.clone()).ok().filter(|(_, p)| !matches!(p, Pieces::Other)).map(|(s, _)| s)
}

/// 形に直せない集合の中の名前をたどって、今計算している段に戻る定義・読めない定義があれば、その理由（覚えた後だと、終わらない）
fn follow(s: &SetE, seen: &mut Vec<String>) -> Result<(), String> {
    for n in crate::expand::cycles::names_in_set(s) {
        if let Some(why) = crate::expand::cycles::broken_reason(&n) {
            return Err(why.to_string());
        }
        if !seen.contains(&n) {
            seen.push(n.clone());
            if let Some(s) = crate::expand::set_def(&n) {
                follow(&s, seen)?;
            }
        }
    }
    Ok(())
}

/// 同じ場所の同じ形を 1 つに（写しが重なる図形で、段ごとに増え続けないように）
fn distinct(v: Vec<Body>) -> Vec<Body> {
    let near = |x: f64| (x * 1e9).round() as i64;
    let mut seen: std::collections::HashMap<(usize, i64, i64), Vec<usize>> = Default::default();
    let mut out: Vec<Body> = Vec::with_capacity(v.len());
    for b in v {
        let same = |a: &Num, b: &Num| a.cmp(b) == Ordering::Equal;
        let id = (b.v.len(), near(b.v[0][0].v), near(b.v[0][1].v));
        let list = seen.entry(id).or_default();
        let twin = list.iter().any(|&k: &usize| {
            let a: &Body = &out[k];
            same(&a.r, &b.r) && a.rim == b.rim && a.vin == b.vin && a.ein == b.ein && a.v.iter().zip(&b.v).all(|(p, q)| same(&p[0], &q[0]) && same(&p[1], &q[1]))
        });
        if !twin {
            list.push(out.len());
            out.push(b);
        }
    }
    out
}

/// 式の節の数（`left` まで）
fn size(e: &Expr, left: usize) -> usize {
    match e {
        _ if left == 0 => 0,
        Expr::Neg(a) => 1 + size(a, left - 1),
        Expr::Bin(_, a, b) => {
            let n = 1 + size(a, left - 1);
            n + size(b, left.saturating_sub(n))
        }
        Expr::Call(_, v) => v.iter().fold(1, |n, a| n + size(a, left.saturating_sub(n))),
        _ => 1,
    }
}

/// 伸びた式の数を、値だけにする
fn short(n: Num) -> Num {
    if n.q.is_none() && size(&n.expr(), LONG) >= LONG { Num::new(Expr::Num(n.v), n.v, None) } else { n }
}

impl Seg {
    fn short(self) -> Seg {
        Seg { lo: self.lo.map(|(v, o)| (short(v), o)), hi: self.hi.map(|(v, o)| (short(v), o)) }
    }
}

const DEEP: usize = 64;

/// 1 次式の像 $\{f(p)\mid p\in S\}$・$f(S)$ なら、値の式（成分ごと）と、点の文字と、もとの集合
fn image(s: &SetE) -> Option<(Vec<Expr>, Vec<String>, SetE)> {
    let sliders = crate::expand::sliders();
    let open = |e: &Expr| crate::expand::expand(e, &sliders).ok();
    match s {
        SetE::Builder { point, cond } => {
            let Formula::In(p, from) = &**cond else { return None };
            let names: Vec<String> = crate::bound::distinct_names(p)?.into_iter().map(String::from).collect();
            if p == point {
                return None;
            }
            Some((crate::logic::components(point).iter().map(open).collect::<Option<_>>()?, names, from.clone()))
        }
        SetE::Image(f, a) => {
            let (k, _) = crate::expand::function_sides(f)?;
            crate::expand::note_used(f);
            let at = crate::logic::components(&crate::logic::standard_point(k).ok()?);
            let value = open(&Expr::Apply { name: f.clone(), primes: 0, args: at.clone() })?;
            let names = at.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
            Some((crate::logic::components(&value), names, (**a).clone()))
        }
        _ => None,
    }
}

/// 数直線の集合を、区間の並びに（読めなければ None）
fn spans(s: &SetE, depth: usize) -> Option<Vec<Seg>> {
    if depth > DEEP {
        return None;
    }
    let two = |a: &SetE, b: &SetE| Some((spans(a, depth + 1)?, spans(b, depth + 1)?));
    let meet = |a: &[Seg], b: &[Seg]| shape::common(a, b);
    Some(match s {
        SetE::Union(a, b) => {
            let (mut a, b) = two(a, b)?;
            a.extend(b);
            a
        }
        SetE::Inter(a, b) => two(a, b).map(|(a, b)| meet(&a, &b))?,
        SetE::Diff(a, b) => two(a, b).map(|(a, b)| meet(&a, &shape::complement(b)))?,
        SetE::SymDiff(a, b) => {
            let (a, b) = two(a, b)?;
            let mut out = meet(&a, &shape::complement(b.clone()));
            out.extend(meet(&b, &shape::complement(a)));
            out
        }
        SetE::Complement(a) => shape::complement(spans(a, depth + 1)?),
        SetE::Named(n) => spans(&crate::expand::set_def(n)?, depth + 1)?,
        s => {
            if let Some(v) = shape::segments(s) {
                return Some(v);
            }
            let (value, names, from) = image(s)?;
            let ([value], [v]) = (value.as_slice(), names.as_slice()) else { return None };
            let [b, a, _, rest @ ..] = shape::poly(value, [v, ""])?;
            if !rest.iter().all(Num::is_zero) {
                return None;
            }
            let from = spans(&from, depth + 1)?;
            if a.is_zero() {
                return Some(if from.is_empty() { Vec::new() } else { vec![Seg::point(b)] });
            }
            from.iter().map(|s| s.moved(&a, &b)).collect()
        }
    })
}

/// 平面の集合を、太らせた凸多角形の並びに（読めなければ None）
fn bodies(s: &SetE, depth: usize) -> Option<Vec<Body>> {
    if depth > DEEP {
        return None;
    }
    match s {
        SetE::Union(a, b) => {
            let mut v = bodies(a, depth + 1)?;
            v.extend(bodies(b, depth + 1)?);
            Some(v)
        }
        SetE::Named(n) => bodies(&crate::expand::set_def(n)?, depth + 1),
        s => {
            if let Some(v) = shape::bodies(s) {
                return Some(v);
            }
            let (value, names, from) = image(s)?;
            let ([p, q], [x, y]) = (value.as_slice(), names.as_slice()) else { return None };
            let row = |e: &Expr| {
                let [c, a, b, rest @ ..] = shape::poly(e, [x, y])?;
                rest.iter().all(Num::is_zero).then_some([a, b, c])
            };
            let map = [row(p)?, row(q)?];
            bodies(&from, depth + 1)?.iter().map(|b| mapped(b, &map)).collect()
        }
    }
}

/// 形を 1 次の写像 $p\mapsto Mp+c$ で写す（つぶれる写像と、円板を楕円にする写像は None）
fn mapped(b: &Body, m: &[[Num; 3]; 2]) -> Option<Body> {
    let at = |p: &P2| -> P2 { [0, 1].map(|k: usize| m[k][0].mul(&p[0]).add(&m[k][1].mul(&p[1])).add(&m[k][2])) };
    let (ad, bc) = (m[0][0].mul(&m[1][1]), m[0][1].mul(&m[1][0]));
    let turn = ad.sub(&bc).sign_at(ad.v.abs().max(bc.v.abs()));
    if turn == Ordering::Equal {
        return None;
    }
    let r = if b.r.is_zero() {
        b.r.clone()
    } else {
        // 相似の写像だけ: 2 つの列が直交して、同じ長さ
        let dot = |i: usize, j: usize| m[0][i].mul(&m[0][j]).add(&m[1][i].mul(&m[1][j]));
        let (p, q, skew) = (dot(0, 0), dot(1, 1), dot(0, 1));
        if p.cmp(&q) != Ordering::Equal || skew.sign_at(p.v) != Ordering::Equal {
            return None;
        }
        b.r.mul(&p.sqrt())
    };
    let mut out = Body { v: b.v.iter().map(at).collect(), r, ..b.clone() };
    // 裏返す写像は、頂点の回る向きを直す（辺 k は頂点 k から k + 1）
    if turn == Ordering::Less && out.v.len() > 2 {
        out.v.reverse();
        out.vin.reverse();
        out.ein.reverse();
        out.ein.rotate_left(1);
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 段の 1 つ・番号の値を待つ段
// ---------------------------------------------------------------------------

/// 番号の文字が束縛でないと分かっているか（`free`）を置いて、段の 1 つを読む（解析器の `parser/notation.rs` から）
pub(crate) fn reading<T>(free: bool, f: impl FnOnce() -> T) -> T {
    let before = FREE.with(|c| c.replace(if free { '+' } else { '-' }));
    let out = f();
    FREE.with(|c| c.set(before));
    out
}

/// 番号の式の値（整数に丸める。値の決まらない文字があれば None）
fn index_value(e: &Expr) -> Option<Result<i64, String>> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if !vars.iter().all(|v| crate::expand::is_slider(v)) {
        return None;
    }
    Some(match super::setmath::number(e) {
        Some(n) if n.v.abs() < 1e15 => {
            let k = n.v.round();
            if (n.v - k).abs() > 1e-9 {
                crate::expand::add_note(&format!("番号 {} を {k} に丸めました", super::table::number_text(n.v)));
            }
            Ok(k as i64)
        }
        _ => Err("集合の番号は、整数にしてください".into()),
    })
}

/// 漸化式の段 1 つ（`families.rs` の族の 1 つから）。番号の値がまだ決まらなければ、番号を持って待つ
pub(super) fn member(r: &Recursion, args: &[Expr]) -> Result<SetE, String> {
    let [index] = args else { return Err(format!("{} の番号は 1 つです", crate::expand::pretty_name(&r.name))) };
    let mut vars = Vec::new();
    index.collect_vars(&mut vars);
    let free = FREE.with(Cell::get);
    if !super::families::in_scope() && (vars.is_empty() || free == '+') {
        if let Some(k) = index_value(index) {
            return k.and_then(|k| level(r, k)).map(|l| l.set.clone());
        }
    }
    let free = if vars.is_empty() { '+' } else { free };
    Ok(SetE::Class(Box::new(index.clone()), format!("{MARK}{free}{}", r.name)))
}

/// 番号の値を待つ段か（[`SetE::Class`] の名前から）
pub(crate) fn carrier(name: &str) -> bool {
    name.starts_with(MARK)
}

fn held(name: &str) -> Option<Rc<Recursion>> {
    super::families::recursion(name.strip_prefix(MARK)?.get(1..)?)
}

/// 番号の値が決まっていれば、その段の集合に
fn opened(index: &Expr, name: &str) -> Option<Result<SetE, String>> {
    let r = held(name)?;
    Some(index_value(index)?.and_then(|k| level(&r, k)).map(|l| l.set.clone()))
}

fn or_reason(s: Result<SetE, String>) -> SetE {
    s.unwrap_or_else(|e| crate::expand::cycles::broken(&e))
}

/// 番号を書き換えた後の段: 数になっていれば、その段の集合に（`logic::substitute`・`SetE::rewrite_exprs` から）
pub(crate) fn landed(s: SetE) -> SetE {
    let SetE::Class(index, name) = &s else { return s };
    if !carrier(name) || super::families::in_scope() {
        return s;
    }
    let mut vars = Vec::new();
    index.collect_vars(&mut vars);
    let ready = vars.is_empty() || name.starts_with(MARK) && name[1..].starts_with('+') && SETTLE.with(Cell::get);
    match ready.then(|| opened(index, name)).flatten() {
        Some(out) => or_reason(out),
        None => s,
    }
}

/// 使う所まで来た段（もう束縛は残っていないので、スライダーの番号も値にする）
pub(crate) fn last(index: &Expr, name: &str) -> Result<SetE, String> {
    let mut vars = Vec::new();
    index.collect_vars(&mut vars);
    // 束縛した番号（Σ_n の n）は、同じ名前のスライダーがあっても、その値ではない
    let bound = !vars.is_empty() && name.starts_with(MARK) && name[1..].starts_with('-');
    let found = if bound { None } else { opened(index, name) };
    found.unwrap_or_else(|| {
        vars.retain(|v| bound || !crate::expand::is_slider(v));
        // 決めていない文字なら、その文字の誤り（画面が「スライダーを追加」を出す）
        if let Some(e) = crate::eval::param_error_in(index, &[], &crate::expand::sliders()).filter(|_| !bound && !vars.iter().any(|v| v.starts_with(['#', ' ']))) {
            return Err(e);
        }
        let shown = name.strip_prefix(MARK).and_then(|n| n.get(1..)).map(crate::expand::pretty_name).unwrap_or_default();
        Err(format!("{shown} の番号 {} の値が決まっていないので、どの段か決められません（番号は、整数かスライダーか、有限個の範囲にしてください）", vars.iter().map(|v| crate::expand::pretty_name(v)).collect::<Vec<_>>().join(", ")))
    })
}

/// 集合の成分の数（番号が決まっていなければ、初めの段の）
pub(crate) fn arity(index: &Expr, name: &str) -> Result<usize, String> {
    let s = match last(index, name) {
        Ok(s) => s,
        Err(_) => {
            let r = held(name).ok_or("内部エラー: 漸化式の名前")?;
            let first = starts(&r.name, &crate::expand::current_defs().views.lines()).keys().next().copied();
            level(&r, first.ok_or_else(|| no_start(&r))?)?.set.clone()
        }
    };
    crate::logic::arity(&s, &crate::expand::set_def)
}

/// 定義を集めている間に読んだ集合の、束縛でない番号のスライダーを値にする（[`crate::expand::set_def`] から）
pub(crate) fn settled(s: SetE) -> SetE {
    if !super::families::any_recursion() {
        return s;
    }
    let before = SETTLE.with(|c| c.replace(true));
    let out = crate::logic::substitute(&Formula::Set(s.clone()), &|_| None);
    SETTLE.with(|c| c.set(before));
    if let Formula::Set(s) = out { s } else { s }
}

/// 番号 `n`（`from` から `step` ずつ）の終わりの無い ⋃（`or`）・⋂ への点の所属を、段を並べて調べる（`limits.rs` から）。`test` は段 1 つに
/// 入るか。答えが出なければ、どの段まで調べたか
pub(crate) fn along(or: bool, n: &str, from: i64, step: i64, set: &SetE, test: &mut dyn FnMut(&SetE) -> Option<bool>) -> Option<Result<bool, String>> {
    /// 調べる段の、区間・多角形の数と時間 [ms] の限り
    const SEEN: usize = 5_000;
    const TIME: f64 = 200.0;
    let SetE::Class(index, name) = set else { return None };
    if !carrier(name) || **index != Expr::Var(n.into()) {
        return None;
    }
    let r = held(name)?;
    let start = crate::timing::now_ms();
    let mut last = None;
    for k in (0..).map(|j| from + step * j) {
        let l = match level(&r, k) {
            Ok(l) => l,
            Err(e) if last.is_none() => return Some(Err(e)),
            Err(_) => break,
        };
        match test(&l.set) {
            Some(b) if b == or => return Some(Ok(or)),
            Some(_) => {}
            None => return Some(Err(format!("{} に入るかが、数値では決められません", r.shown(k)))),
        }
        last = Some(k);
        // 段が変わらなくなる列もあるので、数だけでなく時間でも止める
        let late = if crate::mesh::fixed_timing() { k - from > 200 } else { crate::timing::now_ms() - start > TIME };
        if l.pieces.count() > SEEN || late {
            break;
        }
    }
    let upto = r.shown(last?);
    Some(Err(if or { format!("{upto} までには入っていません。その先は、段を並べるだけでは決まりません") } else { format!("{upto} までは入っています。その先は、段を並べるだけでは決まりません") }))
}

/// 漸化式の段そのものの集合なら、長さ・面積でなく長さの合計（どの端も有理数のときだけ正確）
pub(super) fn length(s: &SetE) -> Option<Num> {
    if !super::families::any_recursion() {
        return None;
    }
    // 段の終わりの無い ⋂ は、段の写像から（文書 42 の ST9）
    if let Some(n) = limit::size_of(s) {
        return Some(n);
    }
    let s = match s {
        SetE::Builder { point: Expr::Var(v), cond } => match &**cond {
            Formula::In(Expr::Var(w), s) if v == w => s,
            _ => return None,
        },
        s => s,
    };
    MEMO.with(|m| {
        let m = m.borrow();
        let l = m.levels.values().find(|l| matches!(l.pieces, Pieces::Line(_)) && l.set == *s)?;
        total(&l.pieces)
    })
}

/// 漸化式で決めた段が、式の一覧にあるか
pub(super) fn in_use() -> bool {
    super::families::any_recursion()
}

/// 終わりの無い ⋂・⋃ だけの行の図（`unbounded/stages.rs` から）
pub(super) fn endless_row(row: &Row) -> Result<Shaped, String> {
    picture::row(row)
}

/// 区間の長さの合計（有界で、端がどれも有理数のとき）
fn total(p: &Pieces) -> Option<Num> {
    let Pieces::Line(v) = p else { return None };
    v.iter().try_fold(Num::whole(0), |sum, s| {
        let (lo, hi) = (&s.lo.as_ref()?.0, &s.hi.as_ref()?.0);
        (lo.q.is_some() && hi.q.is_some()).then(|| sum.add(&hi.sub(lo)))
    })
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 段の行・段 1 つだけの行・計算の途中の段を使う行（`families.rs` の `row` から）
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    if let Some(r) = of(text, &lines).filter(|r| !row.params.contains_key(&r.name)) {
        return definition(&r, &lines);
    }
    if !super::families::any_recursion() {
        return Ok(Shaped::No);
    }
    // 時間で区切った段を（ほかの行を通っても）使う行は、続きを待つ
    if let Some(what) = paused(text, &lines) {
        let mut s = Scene::new("集合の漸化式（計算の途中）");
        s.note(what);
        return Ok(Shaped::Scene(s));
    }
    picture::row(row)
}

/// 字句 k から始まる段 1 つ（`C_3`・`C_(k)`）の、漸化式と番号の式と、次の位置
fn term(toks: &[Token], k: usize) -> Option<(Rc<Recursion>, Expr, usize)> {
    if let Tok::Var(v) = &toks[k].tok {
        // 初めの段の行が名前 `C0` の集合でも、C_0 は段の 1 つ
        let own = numbered(v).and_then(|(h, d)| Some((super::families::recursion(h)?, d)));
        if let Some((r, d)) = own {
            return Some((r, Expr::Num(d as f64), k + 1));
        }
    }
    let (name, style, end) = super::families::member_at(toks, k)?;
    let r = super::families::recursion(&name).filter(|_| style == super::families::Style::Sub)?;
    let inner = |t: &Token| match &t.tok {
        Tok::Var(v) => Some(v.clone()),
        Tok::Num(n) => Some(format!("{n}")),
        Tok::Plus => Some("+".into()),
        Tok::Minus => Some("-".into()),
        _ => None,
    };
    let text: String = toks.get(k + 3..end - 1)?.iter().map(inner).collect::<Option<Vec<_>>>()?.join("");
    Some((r, crate::parser::parse(&text).ok()?, end))
}

/// 行と、行が使うほかの行の中の段を計算してみて、時間で区切ったものがあれば、その文
fn paused(text: &str, lines: &[&str]) -> Option<String> {
    let mut seen: Vec<&str> = Vec::new();
    let mut todo = vec![text];
    while let Some(t) = todo.pop() {
        let Some(toks) = tokens(t) else { continue };
        for k in 0..toks.len() {
            if let Some((r, index, _)) = term(&toks, k) {
                let (out, _, _) = crate::expand::recorded(|| crate::expand::isolated(|| index_value(&index).map(|k| k.and_then(|k| level(&r, k)))));
                if let Some(Err(e)) = out {
                    if e.contains(PAUSED) {
                        return Some(e);
                    }
                }
            }
            let Tok::Var(v) = &toks[k].tok else { continue };
            for l in lines.iter().filter(|l| l.split_once('=').is_some_and(|(h, _)| crate::expand::set_def_name(h) == *v)) {
                if !seen.contains(l) {
                    seen.push(l);
                    todo.push(l.split_once('=').map_or("", |s| s.1));
                }
            }
        }
    }
    None
}

/// 段の行: 図は描かずに、使い方を言う
fn definition(r: &Recursion, lines: &[&str]) -> Result<Shaped, String> {
    let shown = r.head();
    crate::expand::set_kind(format!("{shown} の定義（集合の漸化式）"));
    let mut s = Scene::new("集合の漸化式");
    let first = starts(&r.name, lines);
    let Some((&k, _)) = first.iter().next() else {
        let zero = super::written(&format!("{}0", r.name));
        s.problem = Some(no_start(r));
        s.actions.push(Action { label: format!("{} = [0, 1] を足す", r.shown(0)), what: Act::AddRows(vec![format!("{}=\\left[0,1\\right]", latex(&zero))]) });
        return Ok(Shaped::Scene(s));
    };
    first.keys().for_each(|k| crate::expand::note_used(&format!("{}{k}", r.name)));
    // 次の段が計算できるか、ここで見る（右辺が使うスライダーも数える）
    if let Err(e) = level(r, (k..).find(|k| !first.contains_key(k)).unwrap_or(k)) {
        if !e.contains(PAUSED) {
            return Err(e);
        }
    }
    let name = crate::expand::pretty_name(&r.name);
    s.note(format!("初めの段は {}。{name} に番号を付けた {} などが、1 つの集合です（ほかの行で使えます）", r.shown(k), r.shown(k + 3)));
    let letter = ["k", "m", "p", "q", "h", "b"].into_iter().find(|l| *l != r.letter && !lines.iter().any(|x| x.split_once('=').is_some_and(|(h, _)| h.trim() == *l)) && !crate::expand::is_slider(l));
    if let Some(l) = letter {
        let one = format!("{}_{{{l}}}", latex(&r.name));
        s.actions.push(Action { label: format!("{l} をスライダーにして {name}_{l} を描く"), what: Act::AddRows(vec![format!("{l}={}", k + 3), one]) });
    }
    Ok(Shaped::Scene(s))
}

/// 名前の LaTeX（`C`・`C_0`・`{alpha}`）
pub(in crate::views) fn latex(name: &str) -> String {
    let (base, rest) = name.split_once('_').map_or((name, String::new()), |(b, r)| (b, format!("_{r}")));
    let base = base.trim_matches(['{', '}']);
    if base.chars().count() > 1 { format!("\\{base}{rest}") } else { format!("{base}{rest}") }
}

/// 段の並べ方 `table(C,5)` の、`k` 番目の段の区間の並び（`table.rs` から）
pub(super) fn stage(r: &Recursion, k: i64) -> Result<Rc<Vec<Seg>>, String> {
    match &level(r, k)?.pieces {
        Pieces::Line(v) => Ok(v.clone()),
        Pieces::Plane(_) => Err(format!("table に使えるのは、数直線の集合の漸化式だけです（平面の {} は、番号をスライダーにして描いてください）", crate::expand::pretty_name(&r.name))),
        Pieces::Other => Err(format!("{} を、区間の並びに直せません", r.shown(k))),
    }
}

/// 初めの段の番号
pub(super) fn first(r: &Recursion) -> i64 {
    starts(&r.name, &crate::expand::current_defs().views.lines()).keys().next().copied().unwrap_or(0)
}

/// 計算の途中で止めた誤りか
pub(super) fn is_paused(e: &str) -> bool {
    e.contains(PAUSED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_lines() {
        let lines = ["C_0=[0,1]"];
        let r = of("C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))", &lines).unwrap();
        assert_eq!((r.name.as_str(), r.letter.as_str(), r.shift), ("C", "n", 1));
        assert_eq!(r.at(2), "((1)/(3))C_((2))∪(((2)/(3))+((1)/(3))C_((2)))");
        assert!(of("C_(k)=((1)/(3))C_(k-1)∪C_(k-2)", &lines).is_some());
        // ベクトル・数の漸化式と、同じ番号を使う行は違う
        assert!(of("C_(n+1)=2C_(n)", &lines).is_none());
        assert!(of("C_(n+1)=2C_(n)", &["C_0=⦃x∣x∈([0,1])⦄"]).is_some());
        assert!(of("C_(n)=C_(n)∪[0,1]", &lines).is_none());
        assert!(of("C_(n)=[0,n)", &lines).is_none());
        assert_eq!(starts("C", &["C_0=[0,1]", "C_1=[2,3]", "B_0=[0,1]"]).len(), 2);
    }

    #[test]
    fn long_expressions_become_numbers() {
        use crate::parser::BinOp;
        let mut n = Num::new(Expr::Call(crate::functions::Func::Sqrt, vec![Expr::Num(2.0)]), 2f64.sqrt(), None);
        for _ in 0..40 {
            n = Num::new(Expr::Bin(BinOp::Add, Box::new(n.expr()), Box::new(Expr::Num(1.0))), n.v + 1.0, None);
        }
        assert!(matches!(short(n).expr(), Expr::Num(_)));
    }
}
