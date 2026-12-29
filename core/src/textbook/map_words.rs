//! 関数の性質の文 $f$ は単射・全射・全単射・偶関数・奇関数・周期関数・単調増加・下に凸・有界・連続 を、教科書の定義の文に。
//!
//! | 文 | 定義 |
//! |---|---|
//! | $f$ は単射 | $\forall a,b\in X\ (f(a)=f(b)\Rightarrow a=b)$ |
//! | $f$ は全射 | $\forall c\in Y\ \exists a\in X\ f(a)=c$ |
//! | $f$ は偶関数 | $\forall a\in X\ (-a\in X\land f(-a)=f(a))$ |
//! | $f$ は狭義単調増加 | $\forall a,b\in X\ (a<b\Rightarrow f(a)<f(b))$（「狭義」が無ければ $\le$） |
//! | $f$ は下に凸 | $\forall a,b\in X\ \forall t\in[0,1]\ f(ta+(1-t)b)\le tf(a)+(1-t)f(b)$ |
//!
//! 始域 $X$ と終域 $Y$ は、宣言 $f\colon X\to Y$ の行から（無ければ $\mathbb R$。全射は宣言が要る）。「$f$ は $[0,1]$ で単調増加」なら $X=[0,1]$。
//! 定義の文に直すだけなので、答えは定義をそのまま書いたときと同じ。

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, name_of};

#[derive(Clone, Copy, PartialEq)]
enum Word {
    Injective,
    Surjective,
    Bijective,
    Even,
    Odd,
    Periodic,
    Bounded,
    Continuous,
    /// 増えるか・狭い意味か
    Monotone(bool, bool),
    /// 下に凸か・狭い意味か
    Convex(bool, bool),
}

const WORDS: &[(&[&str], Word)] = &[
    (&["全単射", "一対一対応", "1対1対応", "bijective", "bijection", "abijection"], Word::Bijective),
    (&["単射", "一対一", "1対1", "injective", "one-to-one", "injection", "aninjection"], Word::Injective),
    (&["全射", "上への写像", "surjective", "onto", "surjection", "asurjection"], Word::Surjective),
    (&["偶関数", "偶", "even", "anevenfunction"], Word::Even),
    (&["奇関数", "奇", "odd", "anoddfunction"], Word::Odd),
    (&["周期関数", "周期的", "periodic"], Word::Periodic),
    (&["有界", "有界関数", "bounded"], Word::Bounded),
    (&["連続", "連続関数", "continuous"], Word::Continuous),
    (&["狭義単調増加", "狭義の単調増加", "増加関数", "strictlyincreasing"], Word::Monotone(true, true)),
    (&["狭義単調減少", "狭義の単調減少", "減少関数", "strictlydecreasing"], Word::Monotone(false, true)),
    (&["単調増加", "広義単調増加", "単調非減少", "単調増加関数", "increasing", "nondecreasing"], Word::Monotone(true, false)),
    (&["単調減少", "広義単調減少", "単調非増加", "単調減少関数", "decreasing", "nonincreasing"], Word::Monotone(false, false)),
    (&["狭義凸", "狭義凸関数", "strictlyconvex"], Word::Convex(true, true)),
    (&["狭義凹", "狭義凹関数", "strictlyconcave"], Word::Convex(false, true)),
    (&["凸", "下に凸", "凸関数", "convex"], Word::Convex(true, false)),
    (&["凹", "上に凸", "凹関数", "concave"], Word::Convex(false, false)),
];

/// 文 `f は [0,1] で 単調増加` の、関数の名前・範囲・性質・「ではない」か
fn sentence(line: &str) -> Option<(String, Option<String>, Word, bool)> {
    let t = line.trim();
    let (head, said) = t.split_once('は').or_else(|| t.split_once(" is"))?;
    let head = head.trim();
    // f(x) は…、f は… のどちらも
    let name = name_of(head).or_else(|| {
        let (f, x) = head.strip_suffix(')')?.split_once('(')?;
        name_of(x)?;
        name_of(f)
    })?;
    let mut said: String = said.chars().filter(|c| !c.is_whitespace()).collect();
    let mut negated = false;
    for tail in ["である", "です", "だ", "ではない", "でない", "ではありません", "."] {
        if let Some(s) = said.strip_suffix(tail) {
            negated |= tail.contains("ない") || tail.contains("せん");
            said = s.into();
        }
    }
    if let Some(s) = said.strip_prefix("not") {
        negated = true;
        said = s.into();
    }
    let (range, word) = match ["において", "の上で", "上で", "で"].iter().find_map(|m| said.split_once(m)) {
        Some((s, w)) if !s.is_empty() => (Some(s.to_string()), w.trim_start_matches(['、', ',']).to_string()),
        _ => (None, said),
    };
    let word = WORDS.iter().find(|(names, _)| names.contains(&word.as_str()))?.1;
    Some((name, range, word, negated))
}

/// 宣言 `f:X→Y` の始域と終域
fn declared(name: &str, sheet: &Sheet) -> Option<(String, String)> {
    sheet.lines.iter().find_map(|l| {
        let (f, sides) = l.split_once(':')?;
        let (x, y) = sides.split_once('→')?;
        (name_of(f)? == name && !sides.contains(['=', '↦'])).then(|| (x.trim().to_string(), y.trim().to_string()))
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('は') && !line.contains(" is") {
        return Ok(None);
    }
    let Some((f, range, word, negated)) = sentence(line) else { return Ok(None) };
    let args = sheet.lines.iter().find_map(|l| {
        let (h, _) = l.split_once('=')?;
        let (g, x) = h.trim().strip_suffix(')')?.split_once('(')?;
        (name_of(g)? == f).then(|| x.split(',').count())
    });
    match args {
        None => return Err(format!("{f} が決まっていません（{f}(x) = … の行を足してください）")),
        Some(1) => {}
        Some(_) => return Ok(None),
    }
    let given = declared(&f, sheet);
    let x = match (range, &given) {
        (Some(r), _) => r,
        (None, Some((x, _))) => x.clone(),
        (None, None) => {
            notes.push(format!("{f} の始域は ℝ と読みました（{f}: X → Y の行を足すと、その X・Y で答えます）"));
            "ℝ".into()
        }
    };
    let x = bare(&x).to_string();
    let all = |v: &str| if x == "ℝ" { format!("@forall({v}) ") } else { format!("@forall({v}∈{x}) ") };
    let some = |v: &str| if x == "ℝ" { format!("@exists({v}) ") } else { format!("@exists({v}∈{x}) ") };
    // 動かす文字（名前の決まっていないもの）
    let busy = |v: &str| v == f || sheet.params.contains_key(v) || sheet.lines.iter().any(|l| l.split_once('=').and_then(|(h, _)| name_of(h)).as_deref() == Some(v));
    let free: Vec<&str> = ["a", "b", "s", "t", "u", "v", "c", "d", "p", "q", "h", "k"].into_iter().filter(|v| !busy(v)).collect();
    let [a, b, t, ..] = free[..] else { return Ok(None) };
    let injective = || format!("{}{}({f}({a})={f}({b})⇒{a}={b})", all(a), all(b));
    let surjective = || {
        let Some((_, y)) = &given else { return Err(format!("全射かどうかは、終域で変わります。{f}: X → Y の行を足してください")) };
        let y = bare(y);
        let whole = if y == "ℝ" { format!("@forall({b}) ") } else { format!("@forall({b}∈{y}) ") };
        Ok(format!("{whole}{}{f}({a})={b}", some(a)))
    };
    // 裏返した点も始域に入るか
    let mirrored = |rest: String| if x == "ℝ" { format!("{}{rest}", all(a)) } else { format!("{}((-{a})∈{x}∧{rest})", all(a)) };
    let text = match word {
        Word::Injective => injective(),
        Word::Surjective => surjective()?,
        Word::Bijective => format!("({})∧({})", injective(), surjective()?),
        Word::Even => mirrored(format!("{f}(-{a})={f}({a})")),
        Word::Odd => mirrored(format!("{f}(-{a})=-{f}({a})")),
        Word::Periodic => format!("@exists({t}∈(0,∞)) {}{f}({a}+{t})={f}({a})", all(a)),
        Word::Bounded => format!("@exists({t}) {}abs({f}({a}))<={t}", all(a)),
        Word::Continuous => {
            let from = if x == "ℝ" || x.starts_with('(') && x.ends_with(')') { format!("@lim({t},{a})") } else { return Ok(None) };
            format!("{}{from} {f}({t})={f}({a})", all(a))
        }
        Word::Monotone(up, strict) => {
            let sign = match (up, strict) {
                (true, true) => "<",
                (true, false) => "<=",
                (false, true) => ">",
                (false, false) => ">=",
            };
            if !strict {
                notes.push("単調は、広い意味（値が同じ所があってもよい）で読みました。必ず増える・減るかは「狭義単調増加」「狭義単調減少」".into());
            }
            format!("{}{}({a}<{b}⇒{f}({a}){sign}{f}({b}))", all(a), all(b))
        }
        Word::Convex(down, strict) => {
            let (inside, chord) = (format!("{f}({t}*{a}+(1-{t})*{b})"), format!("{t}*{f}({a})+(1-{t})*{f}({b})"));
            let sign = match (down, strict) {
                (true, true) => "<",
                (true, false) => "<=",
                (false, true) => ">",
                (false, false) => ">=",
            };
            let inner = if strict { format!("({a}≠{b}⇒{inside}{sign}{chord})") } else { format!("{inside}{sign}{chord}") };
            format!("{}{}@forall({t}{}) {inner}", all(a), all(b), if strict { "∈(0,1)" } else { ",0,1" })
        }
    };
    super::depends(&text, vec![f.clone()]);
    let by = match word {
        Word::Injective => format!("∀{a}, {b} ({f}({a}) = {f}({b}) ⇒ {a} = {b})"),
        Word::Surjective => format!("∀{b} ∃{a} {f}({a}) = {b}"),
        Word::Bijective => format!("単射 ∀{a}, {b} ({f}({a}) = {f}({b}) ⇒ {a} = {b}) かつ全射 ∀{b} ∃{a} {f}({a}) = {b}"),
        Word::Even => format!("∀{a} {f}(−{a}) = {f}({a})"),
        Word::Odd => format!("∀{a} {f}(−{a}) = −{f}({a})"),
        Word::Periodic => format!("∃{t} > 0 ∀{a} {f}({a} + {t}) = {f}({a})"),
        Word::Bounded => format!("∃{t} ∀{a} |{f}({a})| ≦ {t}"),
        Word::Continuous => format!("∀{a} lim({t} → {a}) {f}({t}) = {f}({a})"),
        Word::Monotone(up, strict) => format!("∀{a}, {b} ({a} < {b} ⇒ {f}({a}) {} {f}({b}))", ["＞", "≧", "＜", "≦"][usize::from(up) * 2 + usize::from(!strict)]),
        Word::Convex(down, strict) => format!("∀{a}, {b} ∀{t} {f}({t}{a} + (1 − {t}){b}) {} {t}{f}({a}) + (1 − {t}){f}({b})", ["＞", "≧", "＜", "≦"][usize::from(down) * 2 + usize::from(!strict)]),
    };
    notes.push(format!("定義 {by} で答えます"));
    Ok(Some(if negated { format!("¬({text})") } else { text }))
}
