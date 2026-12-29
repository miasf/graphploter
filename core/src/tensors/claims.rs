//! 番号を ∀・∃ で動かした主張と、成分ごとの不等式。
//!
//! | 書き方 | |
//! |---|---|
//! | $\forall i,j,k\in\{1,2\}\ T_{ijk}=u_iv_jw_k$・$\exists i,j,k\ T_{ijk}=6$ | 番号の組を 1 つずつ調べる |
//! | $T_{ijk}>0$・$0\le T_{ijk}\le S_{ijk}$ | 残る番号の全部で（等式の行と同じ） |
//! | $\forall i\in\{1,2\}\ (T_{i11}>0\Rightarrow T_{i12}>0)$ | ∧ ∨ ¬ ⇒ ⇔ も |
//! | $\forall a,b\in\mathbb R\ T(ap+bq,v,w)=\dots$ | 番号でない文字の ∀ は外して、文字のままの等式にする |
//!
//! 成り立たない ∀ には番号を 1 組、成り立つ ∃ にも 1 組を添える。決まらない組があれば、真とも偽とも言わない

use std::cell::Cell;
use std::collections::BTreeMap;

use super::calc::Env;
use super::text::{is_index, own, single};
use super::value::{described, Tensor};
use super::{compile, index_rows, Page, Shown};
use crate::exact::term::{self, Term};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::views::set_of_sets::split;

/// 比べる記号
#[derive(Clone, Copy, PartialEq, Debug)]
enum Sign {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

/// 主張
enum Claim {
    /// ∀（`all`）か ∃。番号の値の並びは、行の中の名前で引く
    Each { all: bool, letter: String, members: Vec<i64>, body: Box<Claim> },
    Not(Box<Claim>),
    And(Vec<Claim>),
    Or(Vec<Claim>),
    Implies(Box<Claim>, Box<Claim>),
    Iff(Box<Claim>, Box<Claim>),
    Row { sides: Vec<Expr>, signs: Vec<Sign> },
}

/// 1 つの主張の答え。`at` は、そう決めた番号の組
struct Verdict {
    value: Option<bool>,
    why: String,
    at: Vec<(String, i64)>,
}

impl Verdict {
    fn new(value: Option<bool>, why: impl Into<String>) -> Verdict {
        Verdict { value, why: why.into(), at: Vec::new() }
    }
}

/// 量化の頭 1 つ `@forall(i∈⦃1,2⦄)`
struct Head {
    all: bool,
    letter: String,
    /// `∈` の右（無ければ None）
    set: Option<String>,
}

fn sign_of(t: Option<&Tok>) -> Option<Sign> {
    Some(match t? {
        Tok::Rel(Rel::Eq) => Sign::Eq,
        Tok::Rel(Rel::Lt) => Sign::Lt,
        Tok::Rel(Rel::Le) => Sign::Le,
        Tok::Rel(Rel::Gt) => Sign::Gt,
        Tok::Rel(Rel::Ge) => Sign::Ge,
        Tok::Sym('≠') => Sign::Ne,
        _ => return None,
    })
}

fn quantifier(t: Option<&Tok>) -> Option<bool> {
    match t? {
        Tok::Op(o) if o == "forall" => Some(true),
        Tok::Op(o) if o == "exists" => Some(false),
        _ => None,
    }
}

/// ここで読む形か（量化があるか、不等式）
pub(super) fn looks(m: &str) -> bool {
    let Some(s) = Scan::new(m) else { return false };
    let quantified = (0..s.len_tokens()).any(|k| quantifier(s.tok(k)).is_some() && s.around(k).iter().all(|&a| s.tok(a) == Some(&Tok::LParen)));
    let unequal = |k: usize| s.around(k).is_empty() && sign_of(s.tok(k)).is_some_and(|x| !matches!(x, Sign::Eq | Sign::Ne));
    let limited = s.outside(|t| *t == Tok::Comma) && s.outside(|t| matches!(t, Tok::Rel(Rel::Eq) | Tok::Sym('≠')));
    (quantified || limited || (0..s.len_tokens()).any(unequal)) && !s.outside(|t| matches!(t, Tok::Semi | Tok::Sym('∈' | '∉' | '⊆' | '⊂' | '↦' | '→' | '∣')))
}

/// 頭の量化を 1 つ外す
fn first(m: &str) -> Option<(Head, String)> {
    let s = Scan::new(m)?;
    let all = quantifier(s.tok(0))?;
    let end = s.close(1)?;
    let inner = s.chars(s.start(2), s.start(end));
    let (letter, set) = match inner.split_once('∈') {
        Some((v, set)) => (single(v)?, Some(set.trim().to_string())),
        None => (single(&inner)?, None),
    };
    let rest = s.from(end + 1);
    Some((Head { all, letter, set }, rest.trim().trim_start_matches([',', ':']).trim().to_string()))
}

/// 後ろに書いた量化 `T=S (@forall(i) @forall(j))` を、前に
fn fronted(m: &str) -> String {
    let Some(s) = Scan::new(m) else { return m.into() };
    // 終わりの括弧の中か、終わりの並びが、量化の頭だけ
    let only = |t: &str| {
        let mut t = t.trim().to_string();
        while let Some((_, rest)) = first(&t) {
            t = rest;
        }
        t.is_empty()
    };
    for k in 1..s.len_tokens() {
        if !s.around(k).is_empty() {
            continue;
        }
        let head = if s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| e + 1 == s.len_tokens()) && quantifier(s.tok(k + 1)).is_some() {
            s.chars(s.start(k + 1), s.start(s.len_tokens() - 1))
        } else if quantifier(s.tok(k)).is_some() {
            s.from(k)
        } else {
            continue;
        };
        if only(&head) {
            return format!("{head} ({})", s.chars(0, s.start(k)).trim().trim_end_matches(','));
        }
    }
    m.into()
}

/// 全体を囲む括弧を外す（中が主張のとき）
fn bare(m: &str) -> String {
    let mut m = m.trim().to_string();
    while let Some(s) = Scan::new(&m) {
        let whole = s.tok(0) == Some(&Tok::LParen) && s.close(0).is_some_and(|e| e + 1 == s.len_tokens());
        if !whole || !(1..s.len_tokens()).any(|k| s.around(k).len() == 1 && (sign_of(s.tok(k)).is_some() || quantifier(s.tok(k)).is_some())) {
            break;
        }
        m = s.chars(s.start(1), s.start(s.len_tokens() - 1)).trim().to_string();
    }
    m
}

/// 番号の文字の動く値
enum Moves {
    Over(Vec<i64>),
    /// 番号ではない（実数の文字・決めていないベクトル）
    Free,
}

/// 空間の全部 `[-∞,∞]×[-∞,∞]`・`ℝ^(3)` の次元
fn whole_space(set: &str) -> Option<usize> {
    if let Some(n) = set.strip_prefix("ℝ^") {
        return n.trim_matches(['(', ')']).parse().ok();
    }
    let set = set.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(set);
    let parts = split(set, |c| c == '×');
    parts.iter().all(|p| p.trim() == "[-∞,∞]").then_some(parts.len())
}

struct Reader<'a, 'b> {
    page: &'a Page<'b>,
    letters: Vec<String>,
}

type Read = Result<Option<Claim>, String>;

impl Reader<'_, '_> {
    fn claim(&mut self, m: &str) -> Read {
        let m = bare(m);
        let Some(s) = Scan::new(&m) else { return Ok(None) };
        if s.len_tokens() == 0 {
            return Ok(None);
        }
        if quantifier(s.tok(0)).is_some() {
            return self.quantified(&m);
        }
        // 量化の後ろは、その中身
        let end = (0..s.len_tokens()).find(|&k| s.around(k).is_empty() && quantifier(s.tok(k)).is_some()).unwrap_or(s.len_tokens());
        let cuts = |c: char| (0..end).filter(|&k| s.around(k).is_empty() && s.tok(k) == Some(&Tok::Sym(c))).collect::<Vec<_>>();
        let piece = |a: usize, b: usize| if a >= b { String::new() } else { s.chars(s.start(a), if b < s.len_tokens() { s.start(b) } else { s.len() }) };
        for c in ['⇔', '⇒', '∨', '∧'] {
            let at = cuts(c);
            let Some(&k) = at.first() else { continue };
            if matches!(c, '⇔' | '⇒') {
                let (Some(a), Some(b)) = (self.claim(&piece(0, k))?, self.claim(&piece(k + 1, s.len_tokens()))?) else { return Ok(None) };
                return Ok(Some(if c == '⇔' { Claim::Iff(Box::new(a), Box::new(b)) } else { Claim::Implies(Box::new(a), Box::new(b)) }));
            }
            let mut parts = Vec::new();
            let mut from = 0;
            for k in at.into_iter().chain([s.len_tokens()]) {
                let Some(p) = self.claim(&piece(from, k))? else { return Ok(None) };
                parts.push(p);
                from = k + 1;
            }
            return Ok(Some(if c == '∨' { Claim::Or(parts) } else { Claim::And(parts) }));
        }
        if s.tok(0) == Some(&Tok::Sym('¬')) {
            return Ok(self.claim(&piece(1, s.len_tokens()))?.map(|c| Claim::Not(Box::new(c))));
        }
        let at: Vec<usize> = (0..s.len_tokens()).filter(|&k| s.around(k).is_empty() && sign_of(s.tok(k)).is_some()).collect();
        if at.is_empty() {
            return Ok(None);
        }
        let mut sides = Vec::new();
        let mut from = 0;
        for k in at.iter().copied().chain([s.len_tokens()]) {
            sides.push(compile(&self.page.sheet, &piece(from, k), &self.letters)?);
            from = k + 1;
        }
        Ok(Some(Claim::Row { sides, signs: at.iter().filter_map(|&k| sign_of(s.tok(k))).collect() }))
    }

    fn quantified(&mut self, m: &str) -> Read {
        let Some((head, rest)) = first(m) else { return Ok(None) };
        match self.moves(&head, &rest)? {
            Some(Moves::Over(members)) => {
                let letter = own(&head.letter);
                self.letters.push(head.letter.clone());
                let body = self.claim(&rest)?;
                self.letters.pop();
                Ok(body.map(|b| Claim::Each { all: head.all, letter, members, body: Box::new(b) }))
            }
            // ∀a∈ℝ の a は、文字のままで恒等式を調べる
            Some(Moves::Free) if head.all => {
                let sheet = &self.page.sheet;
                if !sheet.generic.borrow().contains_key(&head.letter) {
                    sheet.scalars.borrow_mut().insert(head.letter.clone());
                }
                self.claim(&rest)
            }
            _ => Ok(None),
        }
    }

    /// 番号の文字の動く値。番号でも、文字のまま調べられるものでもなければ None
    fn moves(&self, head: &Head, rest: &str) -> Result<Option<Moves>, String> {
        let v = &head.letter;
        let sheet = &self.page.sheet;
        let numbered = !matches!(head.set.as_deref(), Some(s) if s.starts_with('ℝ') || s.starts_with('ℂ')) && is_index(v);
        if numbered {
            if let Some(set) = head.set.as_deref().filter(|s| !matches!(*s, "ℤ" | "ℕ")) {
                return Ok(super::members(set, sheet).map(Moves::Over));
            }
            // 範囲の無い番号は、テンソルの大きさから
            let mut letters = self.letters.clone();
            letters.push(v.clone());
            for part in sides(rest) {
                if !index_rows::has_letter(&part, v) {
                    continue;
                }
                let e = compile(sheet, &part, &letters)?;
                if let Some(n) = sheet.extent(&e, &own(v)).map_err(|e| e.text())? {
                    return Ok(Some(Moves::Over((1..=n as i64).collect())));
                }
            }
            if let Some(n) = sheet.ranges.get(&own(v)) {
                return Ok(Some(Moves::Over((1..=*n as i64).collect())));
            }
            if head.set.is_some() {
                return Ok(None);
            }
        }
        // 別の行で決めた名前は、ここの文字と違うものを指す
        let real = head.set.as_deref().is_none_or(|s| s == "ℝ" || whole_space(s).is_some_and(|n| sheet.generic.borrow().get(v) == Some(&n)));
        if real && head.all && sheet.known(v) && !self.page.params.contains_key(v) {
            return Err(format!("{0} は別の行で決めてあります。∀ で動かす文字には、別の名前を付けてください", crate::expand::screen_name(v)));
        }
        Ok((real && !self.page.params.contains_key(v) && (!sheet.known(v) || sheet.generic.borrow().contains_key(v))).then_some(Moves::Free))
    }
}

/// 主張の中の、式 1 つずつの文
fn sides(m: &str) -> Vec<String> {
    let Some(s) = Scan::new(m) else { return Vec::new() };
    let mut out = Vec::new();
    let (mut depth, mut from) = (0usize, 0usize);
    let mut k = 0;
    let push = |a: usize, b: usize, out: &mut Vec<String>| {
        if a < b {
            out.push(s.chars(s.start(a), s.end(b - 1)));
        }
    };
    let logic = |k: usize| sign_of(s.tok(k)).is_some() || matches!(s.tok(k), Some(Tok::Sym('∧' | '∨' | '⇒' | '⇔' | '¬')));
    while k < s.len_tokens() {
        if quantifier(s.tok(k)).is_some() {
            push(from, k, &mut out);
            k = s.close(k + 1).unwrap_or(k) + 1;
            from = k;
            continue;
        }
        // 主張を囲む括弧は、式ではない
        let group = s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| (k + 1..e).any(|j| s.around(j).len() == s.around(k).len() + 1 && logic(j)));
        if group {
            push(from, k, &mut out);
            depth += 1;
            from = k + 1;
        } else if s.around(k).len() == depth && logic(k) {
            push(from, k, &mut out);
            from = k + 1;
        } else if s.tok(k) == Some(&Tok::RParen) && depth > 0 && s.around(k).len() < depth {
            push(from, k, &mut out);
            depth -= 1;
            from = k + 1;
        }
        k += 1;
    }
    push(from, s.len_tokens(), &mut out);
    out
}

struct Judge<'a, 'b> {
    page: &'a Page<'b>,
    job: crate::timing::Job,
    count: Cell<usize>,
    /// スライダーの今の値を使った
    now: Cell<bool>,
}

impl Judge<'_, '_> {
    fn judge(&self, c: &Claim, env: &mut Env) -> Result<Verdict, String> {
        Ok(match c {
            Claim::Each { all, letter, members, body } => {
                let mut open: Option<Verdict> = None;
                for &i in members {
                    self.count.set(self.count.get() + 1);
                    if self.count.get() % 64 == 63 && self.job.out_of_time() {
                        crate::timing::note_unfinished(&format!("番号の組 {} 個まで", crate::timing::count_text(self.count.get() as f64)));
                        return Ok(Verdict::new(None, "真か偽か、まだ決められません（調べた番号の組では決まりません）"));
                    }
                    let Ok(at) = usize::try_from(i) else { return Err("番号は 0 以上の整数にしてください".into()) };
                    env.push((letter.clone(), at));
                    let v = self.judge(body, env);
                    env.pop();
                    let mut v = v?;
                    if v.value == Some(!all) {
                        v.at.insert(0, (letter.clone(), i));
                        return Ok(v);
                    }
                    if v.value.is_none() && open.is_none() {
                        v.at.insert(0, (letter.clone(), i));
                        open = Some(v);
                    }
                }
                open.unwrap_or_else(|| Verdict::new(Some(*all), if *all { EVERY } else { "どの番号でも成り立ちません" }))
            }
            Claim::Not(a) => {
                let v = self.judge(a, env)?;
                Verdict { value: v.value.map(|x| !x), ..v }
            }
            Claim::And(list) | Claim::Or(list) => {
                let all = matches!(c, Claim::And(_));
                let mut open = None;
                let mut last = None;
                for a in list {
                    let v = self.judge(a, env)?;
                    match v.value {
                        Some(x) if x != all => return Ok(v),
                        Some(_) => last = Some(v),
                        None => {
                            open.get_or_insert(v);
                        }
                    }
                }
                open.or(last).unwrap_or_else(|| Verdict::new(Some(all), ""))
            }
            Claim::Implies(a, b) => {
                let a = self.judge(a, env)?;
                if a.value == Some(false) {
                    return Ok(Verdict::new(Some(true), "「ならば」の左が成り立たないので"));
                }
                let b = self.judge(b, env)?;
                match (a.value, b.value) {
                    (_, Some(true)) => b,
                    (Some(true), _) => b,
                    _ => a,
                }
            }
            Claim::Iff(a, b) => {
                let (a, b) = (self.judge(a, env)?, self.judge(b, env)?);
                match (a.value, b.value) {
                    (Some(x), Some(y)) if x == y => Verdict::new(Some(true), if x { "両側とも成り立ちます" } else { "両側とも成り立ちません" }),
                    (Some(x), Some(_)) => Verdict::new(Some(false), format!("左は{}、右は{}", truth(x), truth(!x))),
                    (None, _) => Verdict { value: None, ..a },
                    _ => Verdict { value: None, ..b },
                }
            }
            Claim::Row { sides, signs } => self.row(sides, signs, env)?,
        })
    }

    fn row(&self, sides: &[Expr], signs: &[Sign], env: &Env) -> Result<Verdict, String> {
        let values = match sides.iter().map(|e| self.page.sheet.value(e, env)).collect::<Result<Vec<Tensor>, _>>() {
            Ok(v) => v,
            Err(e) if e.text().contains("未定") => return Ok(Verdict::new(None, e.text())),
            Err(e) => return Err(e.text()),
        };
        let mut open = None;
        let mut fine = None;
        for (k, sign) in signs.iter().enumerate() {
            let v = self.pair(&values[k], &values[k + 1], *sign)?;
            match v.value {
                Some(false) => return Ok(v),
                Some(true) => {
                    fine.get_or_insert(v);
                }
                None => {
                    open.get_or_insert(v);
                }
            }
        }
        Ok(open.or(fine).unwrap_or_else(|| Verdict::new(Some(true), "")))
    }

    fn pair(&self, a: &Tensor, b: &Tensor, sign: Sign) -> Result<Verdict, String> {
        let whole = matches!(sign, Sign::Eq | Sign::Ne);
        if a.axes() > 0 || b.axes() > 0 {
            if !whole {
                return Err(format!("大小を比べられるのは、番号が全部決まった成分どうしです（{} と {} があります）", described(a.shape()), described(b.shape())));
            }
            if a.shape() != b.shape() {
                return Ok(Verdict::new(Some(sign == Sign::Ne), format!("形が違います（{} と {}）", described(a.shape()), described(b.shape()))));
            }
            let (same, why) = self.page.pair(a, b, &[]);
            return Ok(Verdict::new(same.map(|x| x == (sign == Sign::Eq)), why));
        }
        let (x, y) = (a.at(&[]).map_err(|e| e.text())?, b.at(&[]).map_err(|e| e.text())?);
        let both = format!("左が {}、右が {}", self.page.valued_now(&x), self.page.valued_now(&y));
        let d = term::sub(x, y);
        if whole {
            return Ok(match vanish::decide(&d, &Default::default(), &[], self.page.params) {
                Zero::Always(by) => {
                    self.now.set(self.now.get() || by);
                    Verdict::new(Some(sign == Sign::Eq), both)
                }
                Zero::Never(p, v) => {
                    // 文字の残る ≠ は、外れる点が 1 つあるだけでは決まらない
                    let value = if p.is_empty() { Some(sign == Sign::Ne) } else { (sign == Sign::Eq).then_some(false) };
                    let when = if p.is_empty() { String::new() } else { format!("（{} のとき、差は {}）", super::lowered(&vanish::point_text(&p)), crate::critical::num_text(v)) };
                    Verdict::new(value, both + &when)
                }
                Zero::Unknown => Verdict::new(None, format!("{both}。差が 0 かどうかを示せません")),
            });
        }
        let order = order(&d, self.page.params);
        if d != vanish::at_sliders(&d, self.page.params).unwrap_or_else(|| d.clone()) {
            self.now.set(true);
        }
        Ok(match order {
            Some(o) => {
                let ok = match sign {
                    Sign::Lt => o < 0,
                    Sign::Le => o <= 0,
                    Sign::Gt => o > 0,
                    _ => o >= 0,
                };
                Verdict::new(Some(ok), both)
            }
            None => Verdict::new(None, format!("{both}。大小を比べられません")),
        })
    }
}

fn truth(x: bool) -> &'static str {
    if x { "成り立ち" } else { "成り立たず" }
}

/// 実数の値の符号（スライダーは今の値。文字が残る・実数でないなら None）
pub(super) fn order(d: &Term, params: &crate::eval::Params) -> Option<i32> {
    let d = vanish::at_sliders(d, params)?;
    if vanish::vanishes(&d) {
        return Some(0);
    }
    if !d.is_number() {
        return None;
    }
    crate::views::matrix_order::sign(&d)
}

/// ∀ が全部の番号で成り立った印
const EVERY: &str = "動かした番号すべてで";

/// 頭に続く ∀ の、番号の組の数
fn combinations(c: &Claim) -> usize {
    match c {
        Claim::Each { all: true, members, body, .. } => members.len() * combinations(body),
        _ => 1,
    }
}

fn uses_quantifier(c: &Claim) -> bool {
    match c {
        Claim::Each { .. } => true,
        Claim::Not(a) => uses_quantifier(a),
        Claim::And(v) | Claim::Or(v) => v.iter().any(uses_quantifier),
        Claim::Implies(a, b) | Claim::Iff(a, b) => uses_quantifier(a) || uses_quantifier(b),
        Claim::Row { .. } => false,
    }
}

impl Page<'_> {
    /// 番号を動かす主張の答え。ここで読む形でなければ None
    pub(super) fn claimed(&self, m: &str) -> Result<Option<Shown>, String> {
        let m = fronted(m);
        // 後ろに書いた番号の範囲 `T_{ijk}=…, 1≤i≤2`
        let (m, tail) = {
            let parts = split(&m, |c| c == ',');
            (parts[0].to_string(), parts[1..].iter().map(|p| p.to_string()).collect::<Vec<_>>())
        };
        let m = m.as_str();
        // 残る番号は、全部で
        let free: Vec<String> = {
            let bound: Vec<String> = Scan::new(m).map_or_else(Vec::new, |s| (0..s.len_tokens()).filter(|&k| quantifier(s.tok(k)).is_some()).filter_map(|k| first(&s.from(k))).map(|h| h.0.letter).collect());
            self.free(m).into_iter().filter(|v| !bound.contains(v)).collect()
        };
        let mut reader = Reader { page: self, letters: free.clone() };
        let Some(mut claim) = reader.claim(m)? else { return Ok(None) };
        // `k=1` と書いた番号は、その 1 つだけ
        let single_value = |t: &String| {
            let (v, i) = t.split_once('=').filter(|(v, _)| !v.ends_with(['<', '>']))?;
            let v = single(v.trim()).filter(|v| free.contains(v))?;
            let e = compile(&self.sheet, i, &[]).ok()?;
            Some((v, vec![self.sheet.whole(&e, &Env::new()).ok()?]))
        };
        let (fixed, tail): (Vec<_>, Vec<_>) = tail.into_iter().map(|t| (single_value(&t), t)).partition(|x| x.0.is_some());
        let tail: Vec<String> = tail.into_iter().map(|x| x.1).collect();
        let Some(mut written) = super::spans(&tail, &free, &self.sheet) else { return Ok(None) };
        written.extend(fixed.into_iter().filter_map(|x| x.0));
        let rest: Vec<String> = free.iter().filter(|v| !written.contains_key(*v)).cloned().collect();
        let ranges: BTreeMap<String, usize> = self.extents(&sides(m), &rest)?;
        for v in free.iter().rev() {
            let members = match (written.get(v), ranges.get(&own(v))) {
                (Some(list), _) => list.clone(),
                (None, Some(n)) => (1..=*n as i64).collect(),
                _ => return Ok(None),
            };
            claim = Claim::Each { all: true, letter: own(v), members, body: Box::new(claim) };
        }
        // 番号の無い T(u,v,w)>0 は、数の行として今までの道で
        if !uses_quantifier(&claim) && !crate::generic::Scan::new(m).is_some_and(|s| quantifier(s.tok(0)).is_some()) {
            return Ok(None);
        }
        let judge = Judge { page: self, job: crate::timing::job(), count: Cell::new(0), now: Cell::new(false) };
        let v = judge.judge(&claim, &mut Env::new())?;
        let spot = match v.at.as_slice() {
            [] => String::new(),
            [(n, i)] => format!("{} = {i} のとき、", shown_letter(n)),
            list => format!("({}) = ({}) のとき、", list.iter().map(|x| shown_letter(&x.0)).collect::<Vec<_>>().join(", "), list.iter().map(|x| x.1.to_string()).collect::<Vec<_>>().join(", ")),
        };
        let by = if judge.now.get() { "スライダーの今の値で、" } else { "" };
        let kind = match v.value {
            Some(true) if v.why == EVERY => match combinations(&claim) {
                0 => "成り立つ（真）。動かす番号が 1 つもないので".into(),
                n => format!("成り立つ（真）。{by}{n} 個の番号の組すべてで"),
            },
            Some(true) => format!("成り立つ（真）。{by}{spot}{}", v.why),
            Some(false) => format!("成り立たない（偽）。{by}{spot}{}", v.why),
            None if v.why.starts_with("真か偽か") => v.why,
            None => format!("真か偽か決められません。{spot}{}", v.why),
        };
        Ok(Some(Shown { kind, ..Default::default() }))
    }
}

fn shown_letter(v: &str) -> String {
    crate::expand::screen_name(super::plain(v).unwrap_or(v))
}
