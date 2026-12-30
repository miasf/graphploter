//! 段で作る集合の集合（文書 34 の NS5）: 初めの段 `v_0=∅` と段の行 `v_(n+1)=v_(n)∪⦃v_(n)⦄`・`V_(n+1)={cal_P}(V_(n))` の 2 行で、
//! $v_3$・$v_k$ が集合の集合になる。右辺は自作の定義 $s(A)=A\cup\{A\}$ を通してもよい。
//!
//! - 段の行は [`of`] が見分ける: 右辺に、前の段を**要素**にする所（$\{v_n\}$・$\mathcal P(v_n)$）があるもの。数の集合の漸化式
//!   $C_{n+1}=\frac13C_n\cup\dots$ は `recursion.rs` のまま
//! - 値は下の段から 1 つずつ作り、行を読み直すまで覚える（[`Tower::level`]）
//! - $\varnothing$ から始まり $x\mapsto x\cup\{x\}$ で進む段は、**フォン・ノイマンの自然数**。$n$ 段目は数 $n$ と同じ順序を持つ
//!   （$\in$ は $<$、$\subseteq$ は $\le$、$\lvert v_n\rvert=n$）。だから、終わりの無い範囲の文 $\forall m,n\in\mathbb N_0\,(m<n\iff v_m\in v_n)$ は
//!   数の文に直して（[`sentence`]）、数の判定に渡す
//! - 全部の段の集合 $\omega$ は 3 通りに書ける: $\{v_n\mid n\in\mathbb N_0\}$・$\bigcup_{n=0}^{\infty}v_n$・いちばん小さい帰納的集合
//!   $\bigcap\{I\mid\varnothing\in I\land\forall x\in I,\ x\cup\{x\}\in I\}$（[`all`]）
//! - テストは `core/tests/set_numerals.rs`

use std::cell::RefCell;
use std::rc::Rc;

use super::read::{self, conjuncts};
use super::value::{Item, Set};
use super::{bare, braced, is_family, is_family_name, matching, name_of, outside, split, LABEL};

/// 段の行 `v_(n+s)=右辺`
#[derive(Debug)]
pub(super) struct Tower {
    pub name: String,
    letter: String,
    shift: i64,
    right: String,
    /// 初めの段の番号と、その右辺
    start: i64,
    base: String,
    /// 作った段（初めの段から）
    made: RefCell<Vec<Set>>,
}

/// 名前と添字 `v_3`・`v_(n+1)`・`{v}_(k)` に分ける
fn subscript(text: &str) -> Option<(String, &str)> {
    let t = text.trim();
    let k = t.find('_').filter(|k| t[..*k].matches('{').count() == t[..*k].matches('}').count())?;
    let (name, rest) = (name_of(&t[..k])?, t[k + 1..].trim());
    let digits = !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit());
    let whole = rest.starts_with('(') && matching(rest) == Some(rest.len() - 1);
    if digits {
        return Some((name, rest));
    }
    whole.then(|| (name, rest[1..rest.len() - 1].trim()))
}

/// 番号の文字と、足した数 `n+1`・`n`・`n-1`
fn shifted(index: &str) -> Option<(String, i64)> {
    let t: String = index.chars().filter(|c| !c.is_whitespace()).collect();
    let end = t.find(['+', '-']).unwrap_or(t.len());
    let letter = &t[..end];
    let ok = letter.chars().count() == 1 && letter.chars().all(char::is_alphabetic);
    let s = if end == t.len() { 0 } else { t[end..].parse::<i64>().ok()? };
    ok.then(|| (letter.to_string(), s))
}

/// 行の中の、段 `v_(…)` の番号の全部
fn indices<'a>(text: &'a str, name: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    for (k, _) in text.match_indices('_') {
        let head = text[..k].trim_end_matches('}');
        let own = head.ends_with(name) && !head[..head.len() - name.len()].ends_with(|c: char| c.is_alphanumeric() || c == '_');
        let rest = &text[k + 1..];
        if own && rest.starts_with('(') {
            if let Some(e) = matching(rest) {
                out.push(&rest[1..e]);
            }
        }
    }
    out
}

/// 段の行か。`lines` は式の一覧の行の全部
pub(super) fn of(line: &str, lines: &[&str]) -> Option<Tower> {
    if !line.contains("_(") {
        return None;
    }
    let (left, right) = line.split_once('=')?;
    let (name, index) = subscript(left)?;
    let (letter, shift) = shifted(index)?;
    let right = right.trim();
    let before = indices(right, &name);
    // 前の 1 段だけから決まるもの
    if before.is_empty() || before.iter().any(|i| shifted(i) != Some((letter.clone(), shift - 1))) {
        return None;
    }
    let makes = super::with_stage(&name, || is_family(right));
    if !makes {
        return None;
    }
    let starts = lines.iter().filter_map(|l| {
        let (h, r) = l.split_once('=')?;
        let (n, i) = subscript(h)?;
        (n == name).then_some(())?;
        Some((i.parse::<i64>().ok()?, r.trim().to_string()))
    });
    let (start, base) = starts.min_by_key(|s| s.0)?;
    Some(Tower { name, letter, shift, right: right.into(), start, base, made: RefCell::default() })
}

impl Tower {
    /// 説明に出す名前 $v_3$
    fn shown(&self, k: i64) -> String {
        let name = crate::expand::pretty_name(&self.name);
        if (0..10).contains(&k) { format!("{name}_{k}") } else { format!("{name}_{{{k}}}") }
    }

    /// 番号 `k` の段
    pub fn level(&self, k: i64) -> Result<Set, String> {
        crate::expand::note_used(&self.name);
        crate::expand::note_used(&format!("{}{}", self.name, self.start));
        for w in read::words(&self.right).filter(|w| *w != self.name && *w != self.letter) {
            crate::expand::note_used(&w);
        }
        if k < self.start {
            return Err(format!("{} は決まっていません（初めの段は {} です）", self.shown(k), self.shown(self.start)));
        }
        let at = (k - self.start) as usize;
        while self.made.borrow().len() <= at {
            let n = self.made.borrow().len() as i64 + self.start;
            let next = if n == self.start {
                read::set(&self.base)?
            } else {
                let last = self.made.borrow().last().cloned().unwrap_or_else(Set::empty);
                // 前の段を、番号の文字を値にした env で渡す
                read::stage(&self.right, (&self.name, last), (&self.letter, n - self.shift)).map_err(|e| format!("{} が計算できません: {e}", self.shown(n)))?
            };
            if self.made.borrow().len() as i64 + self.start == n {
                self.made.borrow_mut().push(next);
            }
        }
        Ok(self.made.borrow()[at].clone())
    }

    /// フォン・ノイマンの自然数か（$v_0=\varnothing$、$v_{n+1}=v_n\cup\{v_n\}$）
    pub fn numerals(&self) -> bool {
        self.start == 0 && bare(&self.base) == "∅" && {
            let own = |t: &str| subscript(bare(t)).is_some_and(|s| s.0 == self.name);
            successor(&self.right, &own)
        }
    }

    /// 段の行の説明
    pub fn row(&self) -> Result<crate::scene::Scene, String> {
        let name = crate::expand::pretty_name(&self.name);
        let kind = if self.numerals() { "フォン・ノイマンの自然数" } else { "集合の集合の段" };
        crate::expand::set_kind(format!("{name}_{{{}{:+}}} の定義（{kind}）", self.letter, self.shift).replace("+0", ""));
        let mut s = crate::scene::Scene::new(kind);
        let first: Vec<String> = (0..4).map_while(|j| Some(format!("{} = {}", self.shown(self.start + j), self.level(self.start + j).ok()?.text()))).collect();
        // 1 つ先の段の誤りは、行の誤り
        self.level(self.start + 1)?;
        s.note(first.join("、"));
        if self.numerals() {
            s.note(format!("{name}_n は数 n にあたる集合です（要素は n 個。{name}_m ∈ {name}_n は m < n と同じ）"));
        }
        let lines = crate::expand::current_defs();
        let lines = lines.views.lines();
        let letter = ["k", "m", "p", "q", "h", "b"].into_iter().find(|l| *l != self.letter && !lines.iter().any(|x| x.split_once('=').is_some_and(|(h, _)| h.trim() == *l)) && !crate::expand::is_slider(l));
        if let Some(l) = letter {
            let what = crate::scene::Act::AddRows(vec![format!("{l}={}", self.start + 3), format!("{}_{{{l}}}", crate::views::recursion::latex(&self.name))]);
            s.actions.push(crate::scene::Action { label: format!("{l} をスライダーにして {name}_{l} を描く"), what });
        }
        Ok(s)
    }
}

/// `x∪⦃x⦄` の形か（`own` は x の文か）
fn successor(right: &str, own: &dyn Fn(&str) -> bool) -> bool {
    let t = bare(right);
    if let [a, b] = split(t, |c| c == '∪').as_slice() {
        let one = |s: &str| braced(bare(s)).is_some_and(own);
        return own(a) && one(b) || one(a) && own(b);
    }
    // 自作の定義 s(A)=A∪⦃A⦄ を通したもの
    let Some((params, args, body)) = super::call(t) else { return false };
    let ([p], [a]) = (params.as_slice(), args.as_slice()) else { return false };
    own(a) && successor(&body, &|s| name_of(bare(s)).as_deref() == Some(p))
}

/// 引き受けた段の行
pub(super) fn tower(name: &str) -> Option<Rc<Tower>> {
    let defs = crate::expand::current_defs();
    let c = defs.views.get(name).filter(|c| c.label == LABEL)?;
    c.data.clone()?.downcast::<Tower>().ok()
}

/// 段 1 つの文 `v_3`・`v_(k)` なら、段の行と番号の文
pub(super) fn stage(text: &str) -> Option<(Rc<Tower>, &str)> {
    let (name, index) = subscript(bare(text))?;
    Some((tower(&name)?, index))
}

/// 段 1 つの文か（定義を集めている間は、今までに引き受けた名前で見る）
pub(super) fn is_stage(text: &str) -> bool {
    text.contains('_') && subscript(bare(text)).is_some_and(|(n, _)| super::FOUND.with(|f| f.borrow().contains(&n)) || tower(&n).is_some())
}

// ---------------------------------------------------------------------------
// 全部の段
// ---------------------------------------------------------------------------

/// 0 以上の整数の集合の書き方なら、いちばん小さい数（0 か 1）
fn from(text: &str) -> Option<i64> {
    let t: String = bare(text).chars().filter(|c| !c.is_whitespace()).collect();
    match t.as_str() {
        "ℕ" => Some(1),
        "ℤ∩[0,∞)" => Some(0),
        _ => None,
    }
}

/// 終わりの無い番号 `(n; 0<=n<=∞)`・`(n; n∈ℕ)` の、番号の文字と、後ろの中身
fn run(rest: &str) -> Option<(String, &str)> {
    let rest = rest.trim_start();
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let range: String = rest[1..end].chars().filter(|c| !c.is_whitespace()).collect();
    let (letter, range) = range.split_once(';')?;
    let endless = range.ends_with(&format!("{letter}<=∞")) || range.strip_prefix(&format!("{letter}∈")).is_some_and(|s| from(s).is_some());
    endless.then(|| (letter.to_string(), rest[end + 1..].trim()))
}

/// 段を終わりの無い番号で集めたものか（`@bigcup` の後ろ）
pub(super) fn endless(rest: &str) -> bool {
    run(rest).is_some_and(|(_, body)| is_stage(body))
}

/// フォン・ノイマンの自然数の全部 $\omega$ の書き方か。そうなら値
pub(super) fn all(text: &str) -> Option<Set> {
    let t = bare(text);
    // ⦃v_(n)∣n∈ℕ_0⦄
    if let Some(inner) = braced(t) {
        let sides = split(inner, |c| c == '∣');
        let [head, cond] = sides.as_slice() else { return None };
        let (tower, index) = stage(head).filter(|s| s.0.numerals())?;
        let (var, over) = bare(cond).split_once('∈')?;
        let (letter, add) = shifted(index)?;
        (name_of(var)? == letter).then_some(())?;
        let first = from(over)? + add;
        crate::expand::note_used(&tower.name);
        return (first >= 0).then(|| Set::Numerals(Rc::new((0..first).collect())));
    }
    // @bigcup(n; 0<=n<=∞) v_(n)
    if let Some((index, body)) = t.strip_prefix("@bigcup").and_then(run) {
        let (tower, i) = stage(body).filter(|s| s.0.numerals())?;
        (shifted(i)?.0 == index).then_some(())?;
        crate::expand::note_used(&tower.name);
        return Some(Set::Numerals(Rc::default()));
    }
    // いちばん小さい帰納的集合
    let (_, inner) = super::big(t).filter(|b| b.0 == '∩')?;
    let sides = split(braced(inner)?, |c| c == '∣');
    let [head, cond] = sides.as_slice() else { return None };
    let (own, over) = head.split_once(['⊆', '⊂']).map_or((*head, None), |(a, b)| (a.trim(), Some(b)));
    let own = name_of(own)?;
    // 外の集合 I は、決めてあれば ω を含むものだけ（決めていなければ、無限公理の言う帰納的集合とみなす）
    if let Some(o) = over {
        let given = name_of(o)?;
        if crate::expand::is_set_name(&given) || is_family_name(&given) {
            (Set::Numerals(Rc::default()).within(&read::set(o).ok()?) == Some(true)).then_some(())?;
        } else {
            crate::ellipsis::record_note(format!(r"{given}\ \text{{は、}}\varnothing\text{{ を含み }}x\mapsto x\cup\{{x\}}\text{{ で閉じた集合（無限公理）と読みました}}"));
        }
    }
    let is_own = |s: &str| name_of(bare(s)).as_ref() == Some(&own);
    let (mut zero, mut next) = (false, false);
    for c in conjuncts(cond) {
        let c = bare(c);
        if let Some(rest) = c.strip_prefix("@forall") {
            let rest = rest.trim_start();
            let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
            let (var, over) = rest[1..end].split_once('∈')?;
            let var = name_of(var)?;
            let body = bare(rest[end + 1..].trim_start_matches([' ', ',']));
            let (made, to) = body.split_once('∈')?;
            (is_own(over) && is_own(to) && successor(made, &|s| name_of(bare(s)).as_ref() == Some(&var))).then_some(())?;
            next = true;
        } else {
            let (a, b) = c.split_once('∈')?;
            (bare(a) == "∅" && is_own(b)).then_some(())?;
            zero = true;
        }
    }
    (zero && next).then(|| Set::Numerals(Rc::default()))
}

// ---------------------------------------------------------------------------
// 数の文に直す
// ---------------------------------------------------------------------------

/// 項の種類
enum Term {
    /// フォン・ノイマンの自然数（数の式）
    Numeral(String),
    /// 全部の集合 ω
    All,
    /// 数の式
    Number(String),
}

/// 文字と、フォン・ノイマンの自然数か
type Letters = Vec<(String, bool)>;

/// 段・$\omega$ の入った文を、数の文に直す。どれも出てこないか、直せない所があれば None
pub(super) fn sentence(text: &str) -> Option<String> {
    let mut hit = false;
    let out = formula(text, &Vec::new(), &mut hit)?;
    hit.then_some(out)
}

fn formula(text: &str, letters: &Letters, hit: &mut bool) -> Option<String> {
    let t = bare(text);
    for q in ["@forall", "@exists", "@unique"] {
        let Some(rest) = t.strip_prefix(q) else { continue };
        // 範囲は丸括弧の中（@exists⦃…⦄ は書き間違い。波括弧は 1 字でないので、中身も取り出せない）
        let rest = rest.trim_start();
        let end = matching(rest).filter(|_| rest.starts_with('('))?;
        let (var, over) = rest[1..end].split_once('∈')?;
        let name = name_of(var)?;
        let (over, numeral) = match term(over, letters, hit) {
            Some(Term::All) => ("(ℤ∩[0,∞))".to_string(), true),
            Some(Term::Numeral(n)) => (format!("(ℤ∩[0,{n}-1])"), true),
            // 自然数でない集合の集まりを動く文は、数の文に直せない
            None if is_family(over) => return None,
            _ => (over.to_string(), false),
        };
        let mut inner = letters.clone();
        inner.push((name, numeral));
        let body = formula(rest[end + 1..].trim_start_matches([' ', ',']), &inner, hit)?;
        return Some(format!("{q}({}∈{over}) ({body})", var.trim()));
    }
    for sign in ['⇔', '⇒', '∨', '∧'] {
        if let Some((k, c)) = outside(t, |c| c == sign).first() {
            return Some(format!("({}){c}({})", formula(&t[..*k], letters, hit)?, formula(&t[k + c.len_utf8()..], letters, hit)?));
        }
    }
    if let Some(rest) = t.strip_prefix('¬') {
        return Some(format!("¬({})", formula(rest, letters, hit)?));
    }
    let t = &t.replace("<=", "≤").replace(">=", "≥");
    let is = |c: char| super::RELATIONS.contains(&c) || "<>≤≥".contains(c);
    let (at, sides) = (outside(t, is), split(t, is));
    if at.is_empty() {
        return None;
    }
    let out = at.iter().enumerate().map(|(k, (_, c))| related(*c, term(sides[k], letters, hit)?, term(sides[k + 1], letters, hit)?)).collect::<Option<Vec<_>>>()?;
    Some(out.join("∧"))
}

fn related(c: char, a: Term, b: Term) -> Option<String> {
    let sure = |v: bool| Some(if v { "0=0".to_string() } else { "0=1".to_string() });
    match (a, b) {
        (Term::Numeral(a), Term::Numeral(b)) => {
            let sign = match c {
                '∈' | '⊊' => "<",
                '∋' | '⊋' => ">",
                '∉' | '⊇' | '⊃' => ">=",
                '⊆' | '⊂' => "<=",
                '⊈' | '⊄' => ">",
                '⊉' => "<",
                '=' => "=",
                '≠' => "≠",
                _ => return None,
            };
            Some(format!("{a}{sign}{b}"))
        }
        (Term::Numeral(_), Term::All) => sure(matches!(c, '∈' | '⊆' | '⊂' | '⊊' | '≠' | '⊉')),
        (Term::All, Term::Numeral(_)) => sure(matches!(c, '∋' | '⊇' | '⊃' | '⊋' | '≠' | '∉' | '⊈' | '⊄')),
        (Term::All, Term::All) => sure(matches!(c, '⊆' | '⊂' | '⊇' | '⊃' | '=' | '∉')),
        (Term::Number(a), Term::Number(b)) if "<>≤≥=≠".contains(c) => Some(format!("{a}{c}{b}")),
        // 数の集合の所属 n∈ℕ
        (Term::Number(a), Term::Number(b)) if matches!(c, '∈' | '∉') => Some(format!("{a}{c}{b}")),
        _ => None,
    }
}

fn term(text: &str, letters: &Letters, hit: &mut bool) -> Option<Term> {
    let t = bare(text);
    if t == "∅" {
        return Some(Term::Numeral("0".into()));
    }
    let own = |n: &str| letters.iter().rev().find(|l| l.0 == n).map(|l| l.1);
    if let Some(n) = name_of(t) {
        match own(&n) {
            Some(true) => return Some(Term::Numeral(format!("({t})"))),
            Some(false) => return Some(Term::Number(t.into())),
            None if is_family_name(&n) && tower(&n).is_none() => {
                *hit = true;
                return known(&read::set(t).ok()?);
            }
            None => {}
        }
    }
    if let Some((_, index)) = stage(t).filter(|s| s.0.numerals()) {
        *hit = true;
        return Some(Term::Numeral(format!("({index})")));
    }
    if let Some(s) = all(t) {
        *hit = true;
        return known(&s);
    }
    // x∪⦃x⦄ と s(x)
    let mut grown = None;
    let found = RefCell::new(None);
    let own_text = |s: &str| {
        let s = bare(s).to_string();
        let mut f = found.borrow_mut();
        match f.as_ref() {
            Some(x) => *x == s,
            None => {
                *f = Some(s);
                true
            }
        }
    };
    if (t.contains('∪') || t.ends_with(')')) && successor(t, &own_text) {
        grown = found.into_inner();
    }
    if let Some(x) = grown {
        return match term(&x, letters, hit)? {
            Term::Numeral(n) => Some(Term::Numeral(format!("({n}+1)"))),
            _ => None,
        };
    }
    for (sign, f) in [('∪', "max"), ('∩', "min")] {
        if let Some((k, c)) = outside(t, |c| c == sign).last() {
            return match (term(&t[..*k], letters, hit)?, term(&t[k + c.len_utf8()..], letters, hit)?) {
                (Term::Numeral(a), Term::Numeral(b)) => Some(Term::Numeral(format!("{f}({a},{b})"))),
                _ => None,
            };
        }
    }
    if braced(t).is_some() {
        *hit = true;
        return known(&read::set(t).ok()?);
    }
    // 数の式。中の個数 |v_n| は番号に
    let mut out = String::new();
    let mut raw = String::new();
    let mut rest = t;
    while let Some(k) = rest.find("abs(") {
        let inner = &rest[k + 3..];
        let end = matching(inner).filter(|_| inner.is_char_boundary(1))?;
        out.push_str(&rest[..k]);
        raw.push_str(&rest[..k]);
        match term(&inner[1..end], letters, hit)? {
            Term::Numeral(n) => out.push_str(&n),
            _ => out.push_str(&rest[k..k + 3 + end + 1]),
        }
        rest = &inner[end + 1..];
    }
    out.push_str(rest);
    raw.push_str(rest);
    // 集合の文字が数の式に残っていたら、直せない
    let left = read::words(&raw).any(|w| own(&w) == Some(true) || own(&w).is_none() && is_family_name(&w));
    (!left).then_some(Term::Number(out))
}

fn known(s: &Set) -> Option<Term> {
    match s {
        Set::Numerals(w) if w.is_empty() => Some(Term::All),
        s => s.numeral().map(|n| Term::Numeral(n.to_string())),
    }
}

/// 個数 `abs(v_(n))` の、番号の式
pub(super) fn size(inner: &str) -> Option<String> {
    let (tower, index) = stage(inner)?;
    tower.numerals().then(|| {
        crate::expand::note_used(&tower.name);
        format!("({index})")
    })
}

/// 段の文の中の要素の並び（ω の図に使う、はじめの `n` 個）
pub(super) fn first(n: usize, without: &[i64]) -> Vec<Item> {
    let mut all: Vec<Item> = Vec::new();
    for _ in 0..n {
        let next = Item::Set(Set::of(all.clone()));
        all.push(next);
    }
    all.into_iter().enumerate().filter(|(k, _)| !without.contains(&(*k as i64))).map(|p| p.1).collect()
}
