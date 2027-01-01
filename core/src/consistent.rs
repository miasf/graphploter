//! 論理でつないだ文の真偽を、部分だけの行の答えと合わせる段（壊す検査の 2 巡目。`core/scripts/fuzz/truth.mjs` で見つけた）。
//!
//! 1 つだけの行 $-4=(1+i)^k$・$[0,\sqrt8]=[0,2\sqrt2]$・$A_{ij}A_{ji}=29$ は、書き方ごとの段（添字の和・分数の合同・区間の端・行列の極限など）が正しく読む。
//! 同じ文を $\lnot(\cdots)$・$\ne$・$\land$ の中に置くと、その段を通らずに、ふつうの数の式として比べ、元の文も否定も「真」と答えることがあった。
//!
//! そこで、つないだ文が真か偽と言い切ったときだけ、部分をそれぞれ 1 つの行として読み、次と合わなければ部分の側で決め直す。
//! 文字の残る文の「真」は「どの値でも成り立つ」、「偽」は「成り立たない値がある」なので、その読みのまま言えることだけを使う。
//!
//! | 文 | 部分から言えること |
//! |---|---|
//! | $\lnot P$・$l\ne r$ | $P$（$l=r$）が真なら偽 |
//! | $P\land Q$ | どちらも真なら真。どちらかが偽なら偽 |
//! | $P\lor Q$ | どちらかが真なら真 |
//! | $P\Rightarrow Q$ | $Q$ が真なら真。$P$ が真で $Q$ が偽なら偽 |
//! | $P\Leftrightarrow Q$ | どちらも真なら真。片方だけ真なら偽 |
//!
//! $P$ が偽でも、$\lnot P$ が真とは言わない（$x=1$ はいつも成り立つ式ではないが、$\lnot(x=1)$ もそう）。
//! 部分が決まらない行・図になる行（$x>0\land y>0$）では、何もしない

use crate::equation::{Plot, Space};
use crate::eval::Params;
use std::cell::{Cell, RefCell};

/// 中の部分の入れ子をたどる深さ
const DEPTH: usize = 3;

/// 読んでいる行: 一覧の行・書いたままの文・書き直した後の文
struct Given {
    src: String,
    row: String,
    read: String,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    /// 部分を読んでいる間（この段は 1 回だけ通る）
    static INSIDE: Cell<bool> = const { Cell::new(false) };
    /// 部分を読んでいる間の、つないだままの行
    static WHOLE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// 部分を読んでいる間の、つないだままの行 `line` か。この行は、名前の種類の手がかりにはなるが、条件（上の行）ではない:
/// $n^2\equiv0\land n^2\equiv1\pmod3$ の部分を、この行を条件にして読むと、どの部分も真になる
pub(crate) fn whole(line: &str) -> bool {
    WHOLE.with(|w| w.borrow().as_deref().is_some_and(|w| w == line.trim()))
}

/// 一覧を入れた後に、書いたままの文を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<String>, read: Option<&String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    let given = row.zip(read).filter(|(r, _)| plan(r).is_some()).map(|(row, read)| Given { src: src.into(), row, read: read.clone() });
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// つないだ文の形
#[derive(Debug, PartialEq)]
enum Plan {
    /// 中の文と同じ（全体を括弧でくくった文）
    Whole(String),
    /// 中の文が真なら偽
    Not(String),
    And(Vec<String>),
    Or(Vec<String>),
    Then(String, String),
    Same(String, String),
}

/// 文の、いちばん外の形。量化・並べた文・定義のあるものは、どこまでが 1 つの文かが決まらないので見ない
fn plan(text: &str) -> Option<Plan> {
    let t = crate::views::set_of_sets::bare(text);
    let wrapped = t.len() < text.trim().len();
    if let Some(inner) = t.strip_prefix('¬').map(str::trim_start).filter(|r| r.starts_with('(') && crate::views::set_of_sets::round(r) == Some(r.len() - 1)) {
        return Some(Plan::Not(inner[1..inner.len() - 1].trim().into()));
    }
    let mut depth = 0i32;
    let mut at: Vec<(usize, char)> = Vec::new();
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '⦃' | '⟦' | '{' | '⟨' => depth += 1,
            ')' | ']' | '⦄' | '⟧' | '}' | '⟩' => depth -= 1,
            _ if depth != 0 => {}
            ',' | ';' | ':' | '∣' | '→' | '↦' | '⇐' | '⊕' | '⊻' | '⊨' | '⊢' | '⊭' | '⊬' | '⊩' => return None,
            '@' if ["@forall", "@exists", "@unique"].iter().any(|q| t[k..].starts_with(q)) => return None,
            '⇔' | '⇒' | '∨' | '∧' | '≠' | '=' | '<' | '>' | '≤' | '≥' | '∈' | '∉' | '⊆' | '⊂' | '∼' | '≡' | '≈' => at.push((k, c)),
            _ => {}
        }
    }
    if depth != 0 {
        return None;
    }
    let of = |sign: char| -> Vec<usize> { at.iter().filter(|a| a.1 == sign).map(|a| a.0).collect() };
    let cut = |sign: char| -> Vec<String> {
        let (mut from, mut out) = (0, Vec::new());
        for k in of(sign) {
            out.push(t[from..k].trim().to_string());
            from = k + sign.len_utf8();
        }
        out.push(t[from..].trim().to_string());
        out
    };
    let whole = |v: Vec<String>| v.iter().all(|p| !p.is_empty()).then_some(v);
    let two = |sign: char| whole(cut(sign)).and_then(|v| <[String; 2]>::try_from(v).ok());
    // 弱いつなぎから: ⇔・⇒・∨・∧
    if !of('⇔').is_empty() {
        return two('⇔').map(|[a, b]| Plan::Same(a, b));
    }
    if !of('⇒').is_empty() {
        return two('⇒').map(|[a, b]| Plan::Then(a, b));
    }
    if !of('∨').is_empty() {
        // 空間の ∨ は一点和（S¹ ∨ S¹ ≅ S¹）: 同相・同値の行で、比べの記号の無い部分があれば、論理の「または」ではない
        let space = |c: char| matches!(c, '≅' | '≃' | '≄' | '≇');
        let parts = whole(cut('∨'))?;
        if t.contains(space) && !parts.iter().all(|p| p.contains(space) || p.contains(['=', '≠', '<', '>', '≤', '≥', '∈', '∉', '⊆', '⊂', '¬'])) {
            return None;
        }
        return Some(Plan::Or(parts));
    }
    if !of('∧').is_empty() {
        // 成分のある所の ∧ は外積: 部分のどれかに比べの記号が無ければ、論理の「かつ」ではない
        let compared = |p: &String| p.contains(['=', '≠', '<', '>', '≤', '≥', '∈', '∉', '⊆', '⊂', '¬', '∼', '≡']);
        return whole(cut('∧')).filter(|v| v.iter().all(compared)).map(Plan::And);
    }
    match at.as_slice() {
        [(_, '≠')] => two('≠').map(|[a, b]| Plan::Not(format!("{a}={b}"))),
        [_, ..] if wrapped => Some(Plan::Whole(t.into())),
        _ => None,
    }
}

/// 種類の文が言い切っている真偽
pub(crate) fn verdict(kind: &str) -> Option<bool> {
    let head: String = kind.chars().take(60).collect();
    if ["調べた", "見積もり", "近似"].iter().any(|w| head.contains(w)) {
        return None;
    }
    // もう決めた数列の項・名前の行 a_0 = 1 は「式で決まる a_0 と同じ: 成り立つ（真）」
    if head.starts_with("成り立つ（真）") || head.contains("と同じ: 成り立つ（真）") {
        Some(true)
    } else if head.starts_with("成り立たない（偽）") || head.starts_with("一般には成り立たない（偽）") || head.starts_with("いつでも成り立つ式ではありません（偽）") || head.contains("なので、成り立たない（偽）") {
        Some(false)
    } else {
        None
    }
}

/// 文字 2 つの `b≠c` だけの文か
fn letters_apart(text: &str) -> bool {
    let letter = |t: &str| {
        let t = crate::views::set_of_sets::bare(t);
        t.chars().count() == 1 && t.chars().all(char::is_alphabetic)
    };
    text.split_once('≠').is_some_and(|(a, b)| letter(a) && letter(b))
}

/// 部分の答えから言える真偽と、その理由
fn derived(p: &Plan, of: &mut dyn FnMut(&str) -> Option<bool>) -> Option<(bool, &'static str)> {
    match p {
        Plan::Whole(a) => of(a).map(|v| (v, "括弧の中の文と同じ")),
        Plan::Not(a) => (of(a) == Some(true)).then_some((false, "否定する前の文が真")),
        Plan::And(v) => {
            let mut all = true;
            for a in v {
                match of(a) {
                    Some(true) => {}
                    Some(false) => return Some((false, "「かつ」でつないだ文に、偽のものがある")),
                    None => all = false,
                }
            }
            all.then_some((true, "「かつ」でつないだ文がどれも真"))
        }
        Plan::Or(v) => v.iter().any(|a| of(a) == Some(true)).then_some((true, "「または」でつないだ文に、真のものがある")),
        // $\{a,b\}=\{a,c\}\Rightarrow b\ne c$: 集合の元の文字は、1 つの行では別々の元と読むが、仮定のある文では等しいこともある
        Plan::Then(_, b) if letters_apart(b) => None,
        Plan::Then(a, b) => match of(b) {
            Some(true) => Some((true, "⇒ の右の文が真")),
            Some(false) => (of(a) == Some(true)).then_some((false, "⇒ の左の文が真で、右の文が偽")),
            None => None,
        },
        Plan::Same(a, b) => match (of(a), of(b)) {
            (Some(true), Some(true)) => Some((true, "⇔ の左右の文がどちらも真")),
            (Some(true), Some(false)) | (Some(false), Some(true)) => Some((false, "⇔ の左右の文の片方だけが真")),
            _ => None,
        },
    }
}

/// 部分 1 つを、1 つだけの行として読んだ真偽
fn part(text: &str, src: &str, params: &Params, space: &Space, depth: usize) -> Option<bool> {
    // `(文)` は、括弧の無い文と同じ（括弧の付いたままでは、行として読めない）
    let text = crate::views::set_of_sets::bare(text);
    if depth < DEPTH {
        if let Some((v, _)) = plan(text).and_then(|p| derived(&p, &mut |t| part(t, src, params, space, depth + 1))) {
            return Some(v);
        }
    }
    if crate::timing::overtime() {
        return None;
    }
    crate::expand::isolated(|| {
        let mut own = [text.to_string()];
        let _defs = crate::generic::install(src, &mut own, params).ok()?;
        let plot = crate::equation::compile_one(&own[0], params, space).ok()?;
        // もう決めた数列の項の行 a_0 = 1 の真偽は、注に書いてある
        // 省いた「どの正の数でも」を補って決めた真偽は、つないだ文（$a<0\Rightarrow\sqrt{a^2}=a$）の部分には使えない
        if crate::expand::notes().iter().any(|n| n.contains("どの正の数") || n.contains("分母が 0 になる値は除きます")) {
            return None;
        }
        let told = crate::expand::notes().into_iter().find(|n| n.starts_with("式で決まる ")).and_then(|n| verdict(&n));
        told.or_else(|| verdict(&crate::expand::kind_label().unwrap_or_else(|| plot.kind_label())))
    })
}

/// 読み終わった行の真偽が、部分の答えと合わなければ決め直す。つないだままでは読めない行も、部分から決まれば答える
pub(crate) fn settled(read: Result<Plot, String>, source: &str, params: &Params, space: &Space) -> Result<Plot, String> {
    if INSIDE.with(Cell::get) {
        return read;
    }
    let now = match &read {
        Ok(plot) => match verdict(&crate::expand::kind_label().unwrap_or_else(|| plot.kind_label())) {
            Some(v) => Some(v),
            None => return read,
        },
        Err(_) => None,
    };
    // 順序数の 1+ω ≠ ω+1 は、否定する前の文だけを読むと、数の文字 ω の等式になる
    if now.is_some() && source.contains("{omega}") && crate::views::unbounded::owns(source, params, &crate::expand::current_defs().views.lines()) {
        return read;
    }
    let Some(given) = GIVEN.with(|g| g.borrow_mut().take().filter(|g| g.read == source)) else { return read };
    INSIDE.with(|i| i.set(true));
    let shape = plan(&given.row);
    // 一覧に、つないだままの行も入れておく: (|I_2|=2)∧(3∈I_2) の I_2 が集合だと分かるのは、同じ行の後ろの文から。
    // ⇔ の行は入れない: `invertible(S) ⇔ det S=0` が、左の述語の定義になってしまう
    let mut lines: Vec<&str> = given.src.lines().filter(|l| l.trim() != given.row.trim()).collect();
    // 微分の入った行も入れない: $y'+ay=f(x)\land y(0)=0$ の y(0)=0 が、値の文でなく初期値の条件になってしまう
    if !given.row.contains(['⇔', '\'']) && !given.row.contains("@diff(") {
        lines.push(&given.row);
    }
    let src = lines.join("\n");
    // 使った定義・スライダーの記録は、部分を読む間に消える
    let (found, ..) = crate::expand::recorded(|| {
        WHOLE.with(|w| *w.borrow_mut() = Some(given.row.trim().to_string()));
        let found = shape.and_then(|p| derived(&p, &mut |t| part(t, &src, params, space, 0)));
        WHOLE.with(|w| w.borrow_mut().take());
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&given.src, &mut own, params)));
        found
    });
    INSIDE.with(|i| i.set(false));
    let out = match found {
        Some((v, why)) if now != Some(v) => {
            crate::expand::clear_notes();
            crate::expand::set_kind(format!("{}（{why}）", if v { "成り立つ（真）" } else { "成り立たない（偽）" }));
            Ok(Plot::Multi(Vec::new()))
        }
        _ => read,
    };
    GIVEN.with(|g| *g.borrow_mut() = Some(given));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_outermost_shape() {
        let s = String::from;
        assert_eq!(plan("¬(a=b)"), Some(Plan::Not(s("a=b"))));
        assert_eq!(plan("(a≠b)"), Some(Plan::Not(s("a=b"))));
        assert_eq!(plan("(a=b)"), Some(Plan::Whole(s("a=b"))));
        assert_eq!(plan("a=1∧b=2∨c=3"), Some(Plan::Or(vec![s("a=1∧b=2"), s("c=3")])));
        assert_eq!(plan("a=1∧b=2⇒c=3"), Some(Plan::Then(s("a=1∧b=2"), s("c=3"))));
        assert_eq!(plan("¬(a=1)∧b=2"), Some(Plan::And(vec![s("¬(a=1)"), s("b=2")])));
        assert_eq!(plan("¬a∧b=1"), Some(Plan::And(vec![s("¬a"), s("b=1")])));
        // 量化の範囲・並べた条件・外積・鎖は見ない
        for t in ["B⊭x∨¬x", "@forall(x∈ℝ) x=1∧x=2", "a=1, b≠2", "dx∧dy≠0", "a≠b≠c", "a=b≠c", "R(x):⇔x≠1", "a=b", "¬(a=b", "⇒a=1"] {
            assert_eq!(plan(t), None, "{t}");
        }
    }

    #[test]
    fn only_what_follows_for_every_value() {
        let say = |t: &str, known: &[(&str, bool)]| derived(&plan(t).unwrap(), &mut |p| known.iter().find(|k| k.0 == p).map(|k| k.1)).map(|d| d.0);
        assert_eq!(say("¬(P=1)", &[("P=1", true)]), Some(false));
        assert_eq!(say("¬(P=1)", &[("P=1", false)]), None);
        assert_eq!(say("P=1∧Q=1", &[("P=1", true), ("Q=1", true)]), Some(true));
        assert_eq!(say("P=1∧Q=1", &[("Q=1", false)]), Some(false));
        assert_eq!(say("P=1∧Q=1", &[("P=1", true)]), None);
        assert_eq!(say("P=1∨Q=1", &[("P=1", false), ("Q=1", false)]), None);
        assert_eq!(say("P=1⇒Q=1", &[("P=1", true), ("Q=1", false)]), Some(false));
        assert_eq!(say("P=1⇒Q=1", &[("P=1", false), ("Q=1", false)]), None);
        assert_eq!(say("P=1⇒b≠c", &[("b≠c", true), ("P=1", true)]), None);
        assert_eq!(say("P=1⇒(b)≠(c)", &[("(b)≠(c)", true), ("P=1", true)]), None);
        assert_eq!(say("P=1⇔Q=1", &[("P=1", false), ("Q=1", false)]), None);
        assert_eq!(say("P=1⇔Q=1", &[("P=1", true), ("Q=1", false)]), Some(false));
    }
}
