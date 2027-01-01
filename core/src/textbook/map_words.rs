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
//! | $f$ は周期 $T$ の周期関数 | $\forall a\in X\ f(a+T)=f(a)$（$T$ が最小かは問わない） |
//! | $a_n$ は単調増加・有界（数列） | $\forall n\in\mathbb N\ a_n\le a_{n+1}$・$\exists M\,\forall n\ \lvert a_n\rvert\le M$ |
//! | $A$ は有界（$\mathbb R$ の部分集合） | $\exists M\,\forall a\in A\ \lvert a\rvert\le M$ |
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
    /// 一様連続
    Uniform,
    /// リプシッツ連続
    Lipschitz,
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
    (&["リプシッツ連続", "リプシッツ", "lipschitz", "lipschitzcontinuous"], Word::Lipschitz),
    (&["一様連続", "一様連続関数", "uniformlycontinuous"], Word::Uniform),
    (&["狭義単調増加", "狭義の単調増加", "増加", "増加関数", "strictlyincreasing"], Word::Monotone(true, true)),
    (&["狭義単調減少", "狭義の単調減少", "減少", "減少関数", "strictlydecreasing"], Word::Monotone(false, true)),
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

/// 1 行で決めた写像 $f:X\to Y,\ x\mapsto\dots$（`@arrow f=⦃(x,y)∣((x,y)∈X×Y)∧(y=…)⦄`。1 変数だけ）の始域と終域
fn arrow(name: &str, sheet: &Sheet) -> Option<(String, String)> {
    use crate::views::set_of_sets::{matching, split};
    sheet.lines.iter().find_map(|l| {
        let (f, set) = l.trim().strip_prefix("@arrow ")?.split_once('=')?;
        let (point, cond) = set.trim().strip_prefix('⦃')?.split_once('∣')?;
        let first = cond.trim_start().strip_prefix('(')?;
        let first = &first[..matching(cond.trim_start())? - 1];
        let (own, sets) = first.split_once('∈')?;
        let [x, y] = split(sets, |c| c == '×')[..] else { return None };
        (name_of(f)? == name && own.trim() == point.trim() && split(point.trim().strip_prefix('(')?.strip_suffix(')')?, |c| c == ',').len() == 2).then(|| (x.trim().to_string(), y.trim().to_string()))
    })
}

/// 宣言 `f:X→Y` の始域と終域
fn declared(name: &str, sheet: &Sheet) -> Option<(String, String)> {
    if let Some(d) = arrow(name, sheet) {
        return Some(d);
    }
    sheet.lines.iter().find_map(|l| {
        let (f, sides) = l.split_once(':')?;
        let (x, y) = sides.split_once('→')?;
        (name_of(f)? == name && !sides.contains(['=', '↦'])).then(|| (x.trim().to_string(), y.trim().to_string()))
    })
}

/// 数列 `a_`（行 `a_(n)=…` で決めたもの）の文。番号は 1 から（$a_0$ の行があれば 0 から）
fn sequence(a: &str, word: Word, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let n = ["n", "m", "k", "j"].into_iter().find(|v| !sheet.params.contains_key(*v))?;
    let zero = sheet.lines.iter().filter_map(|l| l.split_once('=')).any(|(h, _)| {
        let h: String = h.chars().filter(|c| !c.is_whitespace()).collect();
        h == format!("{a}(0)") || h == format!("{a}0")
    });
    let all = if zero { format!("@forall({n}∈ℤ∩[0,∞)) ") } else { format!("@forall({n}∈ℕ) ") };
    let name = a.trim_end_matches('_');
    let (text, by) = match word {
        Word::Monotone(up, strict) => {
            let (sign, shown) = match (up, strict) {
                (true, true) => ("<", "＜"),
                (true, false) => ("<=", "≦"),
                (false, true) => (">", "＞"),
                (false, false) => (">=", "≧"),
            };
            (format!("{all}{a}({n}){sign}{a}({n}+1)"), format!("∀{n} {name}_{n} {shown} {name}_{{{n}+1}}"))
        }
        Word::Bounded => {
            let t = ["t", "s", "u", "c"].into_iter().find(|v| !sheet.params.contains_key(*v))?;
            (format!("@exists({t}) {all}abs({a}({n}))<={t}"), format!("∃{t} ∀{n} |{name}_{n}| ≦ {t}"))
        }
        _ => return None,
    };
    notes.push(format!("定義 {by} で答えます（番号は {} から）", if zero { 0 } else { 1 }));
    Some(text)
}

/// 「f は周期 T の周期関数」の、f と T
fn period(line: &str) -> Option<(String, String, bool)> {
    let (head, said) = line.trim().split_once('は')?;
    let f = name_of(head.trim()).or_else(|| name_of(head.trim().strip_suffix(')')?.split_once('(')?.0))?;
    let said = said.trim();
    let (said, negated) = ["ではない", "でない"].iter().find_map(|w| said.strip_suffix(w)).map_or((said, false), |s| (s, true));
    let said = said.trim_end_matches("である").trim_end_matches("です").trim();
    // 「周期 2π の周期関数」「周期 2π を持つ」「周期 2π」
    let t = said.strip_prefix("周期")?.trim();
    let t = match t.strip_suffix("周期関数") {
        Some(t) => t.trim().strip_suffix('の')?,
        None => ["をもつ", "を持つ"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t),
    };
    let t = t.trim();
    if matches!(t, "的" | "関数") {
        return None;
    }
    (!t.is_empty()).then(|| (f, t.to_string(), negated))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('は') && !line.contains(" is") {
        return Ok(None);
    }
    if let Some((f, t, negated)) = period(line) {
        let known = sheet.lines.iter().any(|l| l.split_once('=').and_then(|(h, _)| name_of(h.trim().strip_suffix(')')?.split_once('(')?.0)).as_deref() == Some(&f));
        let Some(a) = ["a", "b", "s", "u", "v", "c"].into_iter().find(|v| *v != f && !sheet.params.contains_key(*v)).filter(|_| known) else { return Ok(None) };
        let text = format!("@forall({a}) {0}({a}+({t}))={0}({a})", crate::views::written(&f));
        super::depends(&text, vec![f.clone()]);
        notes.push(format!("定義 ∀{a} {f}({a} + T) = {f}({a}) で答えます（T が最小の周期かは調べていません）"));
        return Ok(Some(if negated { format!("¬({text})") } else { text }));
    }
    let Some((f, range, word, negated)) = sentence(line) else { return Ok(None) };
    let args = sheet.lines.iter().find_map(|l| {
        let (h, _) = l.split_once('=')?;
        let (g, x) = h.trim().strip_suffix(')')?.split_once('(')?;
        // f(A∩B)=…・f(A)=f(B)⇒… は、f の定義でなく像の文
        let image = x.contains(['∪', '∩', '∖', '△', 'ᶜ', '(', '∅']) || x.trim_start().starts_with(|c: char| c.is_ascii_uppercase()) && !l.contains('∼');
        (name_of(g)? == f && !image).then(|| x.split(',').count())
    });
    let args = args.or_else(|| arrow(&f, sheet).map(|_| 1));
    // 番号の付いた名前は数列（実数の全部で決まった関数と読むと、負の番号の反例が出る）
    if f.ends_with('_') {
        let Some(text) = args.and_then(|_| sequence(&f, word, sheet, notes)) else { return Ok(None) };
        super::depends(&text, vec![f.clone()]);
        return Ok(Some(if negated { format!("¬({text})") } else { text }));
    }
    // 集合 A の有界
    if word == Word::Bounded && args.is_none() && range.is_none() {
        let set = sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h.trim()).as_deref() == Some(&f) && r.trim_start().starts_with(['⦃', '[', '(', 'ℝ', 'ℕ', 'ℤ', 'ℚ'])));
        if set {
            let text = format!("@exists(t) @forall(a∈{}) abs(a)<=t", crate::views::written(&f));
            super::depends(&text, vec![f.clone()]);
            notes.push(format!("定義 ∃t ∀a ∈ {f} |a| ≦ t で答えます"));
            return Ok(Some(if negated { format!("¬({text})") } else { text }));
        }
    }
    match args {
        None => return Err(format!("{f} が決まっていません（{f}(x) = … の行を足してください）")),
        Some(1) => {}
        Some(_) => return Ok(None),
    }
    let given = declared(&f, sheet);
    // 文に書く名前（γ は `{gamma}`。`gamma(a)` と書くと、ガンマ関数になる）と、注に書く名前
    let name = f;
    let (f, face) = (crate::views::written(&name), crate::expand::screen_name(&name));
    let x = match (range, &given) {
        (Some(r), _) => r,
        (None, Some((x, _))) => x.clone(),
        (None, None) => {
            notes.push(format!("{face} の始域は ℝ と読みました（{face}: X → Y の行を足すと、その X・Y で答えます）"));
            "ℝ".into()
        }
    };
    let x = bare(&x).to_string();
    let all = |v: &str| if x == "ℝ" { format!("@forall({v}) ") } else { format!("@forall({v}∈{x}) ") };
    let some = |v: &str| if x == "ℝ" { format!("@exists({v}) ") } else { format!("@exists({v}∈{x}) ") };
    // 動かす文字（名前の決まっていないもの）
    let busy = |v: &str| v == name || sheet.params.contains_key(v) || sheet.lines.iter().any(|l| l.split_once('=').and_then(|(h, _)| name_of(h)).as_deref() == Some(v));
    let free: Vec<&str> = ["a", "b", "s", "t", "u", "v", "c", "d", "p", "q", "h", "k"].into_iter().filter(|v| !busy(v)).collect();
    let [a, b, t, ..] = free[..] else { return Ok(None) };
    let injective = || format!("{}{}({f}({a})={f}({b})⇒{a}={b})", all(a), all(b));
    let surjective = || {
        let Some((_, y)) = &given else { return Err(format!("全射かどうかは、終域で変わります。{face}: X → Y の行を足してください")) };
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
        Word::Uniform => format!("@forall({{varepsilon}}∈(0,∞)) @exists({{delta}}∈(0,∞)) {}{}(abs({a}-{b})<{{delta}}⇒abs({f}({a})-{f}({b}))<{{varepsilon}})", all(a), all(b)),
        Word::Lipschitz => format!("@exists({t}∈(0,∞)) {}{}abs({f}({a})-{f}({b}))<={t}*abs({a}-{b})", all(a), all(b)),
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
    super::depends(&text, vec![name]);
    let by = match word {
        Word::Injective => format!("∀{a}, {b} ({face}({a}) = {face}({b}) ⇒ {a} = {b})"),
        Word::Surjective => format!("∀{b} ∃{a} {face}({a}) = {b}"),
        Word::Bijective => format!("単射 ∀{a}, {b} ({face}({a}) = {face}({b}) ⇒ {a} = {b}) かつ全射 ∀{b} ∃{a} {face}({a}) = {b}"),
        Word::Even => format!("∀{a} {face}(−{a}) = {face}({a})"),
        Word::Odd => format!("∀{a} {face}(−{a}) = −{face}({a})"),
        Word::Periodic => format!("∃{t} > 0 ∀{a} {face}({a} + {t}) = {face}({a})"),
        Word::Bounded => format!("∃{t} ∀{a} |{face}({a})| ≦ {t}"),
        Word::Continuous => format!("∀{a} lim({t} → {a}) {face}({t}) = {face}({a})"),
        Word::Uniform => format!("∀ε > 0 ∃δ > 0 ∀{a}, {b} (|{a} − {b}| < δ ⇒ |{face}({a}) − {face}({b})| < ε)"),
        Word::Lipschitz => format!("∃{t} > 0 ∀{a}, {b} |{face}({a}) − {face}({b})| ≦ {t}|{a} − {b}|"),
        Word::Monotone(up, strict) => format!("∀{a}, {b} ({a} < {b} ⇒ {face}({a}) {} {face}({b}))", ["＞", "≧", "＜", "≦"][usize::from(up) * 2 + usize::from(!strict)]),
        Word::Convex(down, strict) => format!("∀{a}, {b} ∀{t} {face}({t}{a} + (1 − {t}){b}) {} {t}{face}({a}) + (1 − {t}){face}({b})", ["＞", "≧", "＜", "≦"][usize::from(down) * 2 + usize::from(!strict)]),
    };
    notes.push(format!("定義 {by} で答えます"));
    Ok(Some(if negated { format!("¬({text})") } else { text }))
}
