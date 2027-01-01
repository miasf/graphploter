//! 中身を決めていない文字の文。行で決めていない $A$・$f$・$P$・$R$ を「どの集合（写像・述語・関係）でも」と読み、どれでも成り立つかを答える。
//!
//! | ファイル | 文 |
//! |---|---|
//! | [`topology`] | 閉包・内部・境界: $\overline{A\cup B}=\overline A\cup\overline B$・$\partial(\partial A)\subseteq\partial A$ |
//! | [`maps`] | 像と逆像: $f(A\cap B)\subseteq f(A)\cap f(B)$・$f^{-1}(Y\setminus B)=X\setminus f^{-1}(B)$ |
//! | [`predicates`] | 述語と量化の順番: $\exists y\forall x\,P(x,y)\Rightarrow\forall x\exists y\,P(x,y)$ |
//! | [`relations`] | 関係の合成と逆: $(S\circ R)^{-1}=R^{-1}\circ S^{-1}$ |
//! | [`premises`] | 上の行を条件にした文: $A\subset B$ の下の $A\cap B=A$ |
//! | [`continuous`] | 連続写像の像・逆像と閉包: $f(\overline A)\subset\overline{f(A)}$ |
//! | [`bounds`] | 上限・下限: $\sup(A\cup B)=\max(\sup A,\sup B)$ |
//!
//! - 真は証明（場合が有限個になる形にして全部調べる）、偽は反例つき。どちらも言えなければ、決められないと答える
//! - 行で決めた名前が 1 つでもあれば、ここでは見ない（今までの道）。∪・∩・⊆ だけの文は `unnamed_sets.rs`
//! - 判定の芯は文字列だけを受ける。[`row`] は行の全部で呼ばれるので、記号を見て先に帰る
//! - テストは `core/tests/sets_logic_topology.rs`

use super::{Row, Shaped};
use crate::scene::Scene;

mod bounds;
mod continuous;
mod maps;
mod predicates;
pub(crate) mod premises;
mod relations;
mod topology;
mod words;

/// 答え
struct Found {
    truth: Option<bool>,
    /// 「どの集合 A, B でも」
    every: String,
    notes: Vec<String>,
}

/// 写像の宣言 `f:X→Y`・`@groupmap(phi;S;T)` の、名前と両側
fn declaration(line: &str) -> Option<(String, String, String)> {
    let (f, x, y) = if let Some(r) = line.strip_prefix("@groupmap(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<&str> = r.split(';').collect();
        let [f, x, y] = v[..] else { return None };
        (f, x, y)
    } else {
        let (f, r) = line.split_once(':')?;
        let (x, y) = r.split_once('→')?;
        (f, x, y)
    };
    let one = |t: &str| words::tokens(t).filter(|v| matches!(v[..], [words::T::Name(_)])).is_some();
    (one(f) && one(x) && one(y)).then(|| (f.trim().into(), x.trim().into(), y.trim().into()))
}

pub(crate) use premises::remember;

/// 言葉の入った文の答え。集合の言葉を数直線の集合・決めた関数の言葉と読む段より先に聞く:
/// 「$U$ は開集合 $\Rightarrow f^{-1}(U)$ は開集合」（$f$ は連続）・「$A$ は開集合 $\Leftrightarrow A^\circ=A$」・「$A$ は閉集合」の行の下の $\overline B\subset A$・$f(X)=Y\Leftrightarrow f$ は全射
pub(crate) fn worded(line: &str, sheet: &crate::textbook::Sheet, notes: &mut Vec<String>) -> crate::textbook::Read {
    let line = line.trim();
    let open = |l: &str| l.contains("開集合") || l.contains("閉集合");
    let onto = line.contains("射") && line.contains(['⇒', '⇔']) && line.contains('(');
    if !onto && !open(line) && !sheet.lines.iter().any(|l| open(l)) || line.contains("@arrow") {
        return Ok(None);
    }
    let Some(t) = words::tokens(line) else { return Ok(None) };
    let declared: Vec<_> = sheet.lines.iter().filter_map(|l| declaration(l)).collect();
    let known = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().any(|l| l.trim() != line && declaration(l).is_none() && super::unnamed_sets::settles(l, n));
    let above: Vec<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line).collect();
    let mut found = None;
    if open(line) && line.contains('(') && (line.contains("連続") || above.iter().any(|l| l.contains("連続"))) {
        let said: Vec<String> = above.iter().filter_map(|l| match &words::tokens(l)?[..] {
            [words::T::Name(n), words::T::Word("連続")] => Some(n.clone()),
            _ => None,
        }).collect();
        found = continuous::answer(&t, &known, &said, &declared);
    }
    if found.is_none() && onto {
        found = maps::answer(&t, &maps::Given { known: &known, declared: declared.clone(), words: above.iter().filter_map(|l| word(l)).collect() });
    }
    // 開集合・閉集合の言葉と、上の行の条件
    if found.is_none() && !line.contains("f(") {
        let end = sheet.lines.iter().position(|l| l.trim() == line).unwrap_or(sheet.lines.len());
        let rows: Vec<String> = sheet.lines[..end].iter().map(|l| l.trim().to_string()).collect();
        let (text, count) = premises::worded(line, &rows, &|n| known(n));
        if open(&text) {
            let room = |n: &str| !known(n) && n == "X";
            found = words::tokens(&text).and_then(|t| topology::answer(&t, &known, &room));
            // 条件のつもりかもしれない短い行は、真のときだけ
            if premises::short(line) || premises::single_word(line) {
                found = found.filter(|f| f.truth == Some(true));
            }
            if let Some(f) = found.as_mut().filter(|_| count > 0) {
                f.notes.insert(0, if count == 1 { "上の行を条件にしました".into() } else { format!("上の {count} 行を条件にしました") });
            }
        }
    }
    // 連結・コンパクトなどの条件は、ここでは使えない（textbook/spaces.rs が読む）。見ないで偽とも、決められないとも言わない
    let unused = |l: &&str| ["コンパクト", "連結", "ハウスドルフ"].iter().any(|w| l.contains(w)) && !l.contains(['⇒', '⇔']);
    if found.as_ref().is_some_and(|f| f.truth != Some(true)) && above.iter().any(unused) {
        return Ok(None);
    }
    Ok(found.map(|found| {
        let kind = match found.truth {
            Some(true) => format!("成り立つ（真）。{}成り立ちます", found.every),
            Some(false) => "成り立たない（偽）".to_string(),
            None => "真か偽か、この方法では決められません".to_string(),
        };
        notes.extend(found.notes);
        crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() })
    }))
}

/// 「f は単射」だけの行
fn word(line: &str) -> Option<(String, maps::Word)> {
    let t = words::tokens(line)?;
    let [words::T::Name(n), words::T::Word(w)] = &t[..] else { return None };
    Some((n.clone(), match *w {
        "単射" => maps::Word::Injective,
        "全射" => maps::Word::Surjective,
        "全単射" => maps::Word::Bijective,
        _ => return None,
    }))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(told) = premises::row(row)? {
        return Ok(told);
    }
    free(row)
}

/// 上の行を見ない答え
fn free(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    let any = |w: &[&str]| w.iter().any(|w| s.contains(w));
    // 大文字の名前か ∅（決めていない関数だけの文は、上限の文のときだけ）
    if !s.contains(|c: char| c.is_ascii_uppercase() || c == '∅') && !any(&["@sup(", "@inf(", "@max(", "@min("]) {
        return Ok(Shaped::No);
    }
    // べき集合の等式の「ならば」は、集合の集合の行と読む道より先に、区画の判定へ
    if s.contains("{cal_P}") && any(&["⇒", "⇔"]) {
        return super::unnamed_sets::row(row);
    }
    let topology = any(&["conj(", "@cl", "{cl}", "{int}", "@interior", "@ext", "∂", "°"]);
    let predicates = any(&["@forall", "@exists", "@unique"]) && any(&["⇒", "⇔", "¬", "∧", "∨"]);
    let bounds = any(&["@supof", "@infof", "@maxof", "@minof", "@sup(", "@inf(", "@max(", "@min(", "max", "min"]);
    let relations = any(&["∘", "^(-1)"]);
    let maps = s.contains('(') && any(&["=", "⊆", "⊂", "⊇", "⊃", "≠"]);
    let defs = crate::expand::current_defs();
    let smooth = s.contains('(') && (s.contains("連続") || defs.views.lines().iter().any(|l| l.contains("連続")));
    if !(topology || predicates || bounds || relations || maps || smooth) {
        return Ok(Shaped::No);
    }
    let Some(t) = words::tokens(s) else { return Ok(Shaped::No) };
    let lines = defs.views.lines();
    let declared: Vec<(String, String, String)> = lines.iter().filter_map(|l| declaration(l)).collect();
    let said: Vec<(String, maps::Word)> = lines.iter().filter(|l| **l != s).filter_map(|l| word(l)).collect();
    let known = |n: &str| {
        let undecided = declared.iter().any(|d| d.0 == n || d.1 == n || d.2 == n);
        let settled = lines.iter().any(|l| *l != s && declaration(l).is_none() && super::unnamed_sets::settles(l, n));
        row.params.contains_key(n) || matches!(n, "e" | "i") || settled || !undecided && (crate::expand::is_defined(n) || defs.views.get(n).is_some())
    };
    let whole = lines.iter().copied().filter_map(super::unnamed_sets::declared).map(|d| d.1).last();
    let room = |n: &str| !known(n) && (whole.as_deref() == Some(n) || n == "X");
    let mut found = None;
    if smooth {
        let said: Vec<String> = lines.iter().filter(|l| **l != s).filter_map(|l| match &words::tokens(l)?[..] {
            [words::T::Name(n), words::T::Word("連続")] => Some(n.clone()),
            _ => None,
        }).collect();
        found = continuous::answer(&t, &known, &said, &declared);
    }
    // 連続を使わずに決まる文は、写像の道で
    let open = found.take_if(|f| f.truth.is_none());
    if predicates {
        found = found.or_else(|| predicates::answer(&t, &known));
    }
    if topology {
        found = found.or_else(|| topology::answer(&t, &known, &room));
    }
    if bounds {
        found = found.or_else(|| bounds::answer(&t, &known));
    }
    if relations {
        found = found.or_else(|| relations::answer(&t, &known));
    }
    if maps {
        found = found.or_else(|| maps::answer(&t, &maps::Given { known: &known, declared: declared.clone(), words: said }));
    }
    let Some(found) = found.or(open) else { return Ok(Shaped::No) };
    let mut out = Scene::new(match found.truth {
        Some(true) => format!("成り立つ（真）。{}成り立ちます", found.every),
        Some(false) => "成り立たない（偽）".to_string(),
        None => "真か偽か、この方法では決められません".to_string(),
    });
    found.notes.into_iter().for_each(|n| out.note(n));
    Ok(Shaped::Scene(out))
}
