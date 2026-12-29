//! 描く行に関係のある定義の行だけを残す（`docs/perf/load.md`）。
//!
//! 画面は、どの行を描くときも、ほかの行の定義を全部渡す。定義を入れる段（[`crate::generic::install`]）は一覧を何十回も読み直すので、
//! 1000 行の一覧では、`y=f_3(x)` の 1 行を描くのに、使わない 990 行の定義を読む時間がほとんどだった。
//!
//! 名前だけで意味の決まる行（`f_12(x)=…`・`A=⦃…⦄`・`p_3=(1,2)`）は、その名前が、描く行にも、描く行から順にたどれる行にも出てこなければ、
//! 答えに関わらない。それだけを外す。次のときは何も外さない:
//!
//! - 名前を書かずに使う機能の印（`∇`・`X∼N(0,1)`・計量・波括弧の言葉など）が、残す行のどれかにある。[`plain`] に無い字句は全部そう見る
//! - 描く行が分からない（定義だけを入れる呼び出し）
//!
//! 名前の比べ方は広めに取る: `f` だけ・`f_(k)` は `f_1`・`f_2`・… の全部、`p_12` は `p` と `p_1`（成分）も使うと見る

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::parser::{is_greek_letter, written_tokens, Rel, Tok};

/// 行 1 つの、文だけで決まること
struct Fact {
    /// 名前だけで意味の決まる定義の行なら、その名前（`f12`）
    head: Option<String>,
    /// 出てくる名前（重なりなし。`head` も入る）
    names: Vec<String>,
    /// [`plain`] の字句だけでできている
    plain: bool,
}

/// 覚えておく行の数。超えたら忘れて、また読む（答えは変わらない）
const KEEP: usize = 16384;

thread_local! {
    static FACTS: RefCell<HashMap<String, Rc<Fact>>> = RefCell::new(HashMap::new());
    /// 次の呼び出しで、行のほかに計算する式（⚙ の値・初期値・座標系の式など）
    static ASIDE: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 次に入れる定義を、`text` の中の式も使う（⚙ の値・初期値の欄など、行の文に出ない式）
pub(crate) fn mention(text: &str) {
    if !text.trim().is_empty() {
        ASIDE.with(|a| a.borrow_mut().push(text.to_string()));
    }
}

/// 外さずに全部の行を読む（外しても同じ答えかを比べるテスト用）
#[doc(hidden)]
pub fn set_whole(on: bool) {
    OFF.with(|o| o.set(on));
}

/// 値・点・集合・関数を、中の名前だけから決める命令と言葉
const WORDS: &[&str] = &[
    "sum", "prod", "sumset", "prodset", "bigcup", "bigcap", "cases", "matrixof", "tupleof", "nodes", "det", "tr", "inv", "transpose", "rank", "eig", "norm", "dot", "int", "diff", "lim", "exists", "forall",
    "evaldiff", "conv", "count", "fit", "interp", "spline", "bezier",
];

/// 名前を書かずにほかの行を使うことのない字句か
fn plain(t: &Tok) -> bool {
    match t {
        Tok::Var(v) => named(v).is_some() || WORDS.contains(&v.as_str()),
        Tok::Op(o) => WORDS.contains(&o.as_str()),
        Tok::Sym(c) => "∧∨¬⇒⇐⇔∩∪∖△∈∉∋≠⊤⊥∅ℝℤℕℂℚ⦃∣⦄ᶜ⊂⊆⊃⊇".contains(*c),
        Tok::Str(_) => false,
        _ => true,
    }
}

/// 名前 `f`・`f12`・`omega0` の、添字の前の文字。1 文字かギリシャ文字のものだけ
fn named(name: &str) -> Option<&str> {
    let head = name.trim_end_matches(|c: char| c.is_ascii_digit());
    (head.chars().count() == 1 && head.chars().all(char::is_alphabetic) || is_greek_letter(head)).then_some(head)
}

/// 外してよい名前: 座標・媒介変数・定数・微分の d・番号と同じ字でないもの
fn droppable(name: &str) -> bool {
    let Some(head) = named(name) else { return false };
    crate::expand::definable(name)
        && crate::expand::definable(head)
        && !matches!(head, "d" | "D" | "e" | "i" | "g" | "x" | "y" | "z" | "w" | "t" | "u" | "v" | "r" | "n" | "I" | "J" | "O" | "P" | "E" | "V" | "G" | "pi" | "theta" | "phi" | "rho" | "Gamma" | "delta" | "nabla" | "partial" | "epsilon" | "varepsilon")
}

fn read(line: &str) -> Fact {
    let nothing = Fact { head: None, names: Vec::new(), plain: false };
    // 主値の {Log} など、ほかの行で読みの変わる名前
    if crate::textbook::principal::mentioned(line) {
        return nothing;
    }
    let Ok(tokens) = written_tokens(line) else { return nothing };
    let toks: Vec<&Tok> = tokens.iter().map(|t| &t.tok).filter(|t| **t != Tok::Eof).collect();
    let mut names: Vec<String> = Vec::new();
    for t in &toks {
        if let Tok::Var(v) = t {
            if !names.contains(v) {
                names.push(v.clone());
            }
        }
    }
    let plain = toks.iter().all(|t| plain(t));
    Fact { head: if plain { head(&toks) } else { None }, names, plain }
}

/// 定義の行 `名前=…`・`名前(文字,…)=…` の名前。1 行に 2 つ以上の式を並べたもの・漸化式・値の行 `f(0)=1` は None
fn head(toks: &[&Tok]) -> Option<String> {
    let Tok::Var(name) = toks.first()? else { return None };
    let mut at = 1;
    if *toks.get(1)? == &Tok::LParen {
        loop {
            let Tok::Var(p) = toks.get(at + 1)? else { return None };
            if p == name {
                return None;
            }
            at += 2;
            match toks.get(at)? {
                Tok::Comma => {}
                Tok::RParen => break,
                _ => return None,
            }
        }
        at += 1;
    }
    if **toks.get(at)? != Tok::Rel(Rel::Eq) || !droppable(name) || toks.len() == at + 1 {
        return None;
    }
    let mut depth = 0i32;
    for t in &toks[at + 1..] {
        match t {
            Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sub | Tok::Sym('⦃') => depth += 1,
            Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => depth -= 1,
            Tok::Comma | Tok::Semi | Tok::Rel(_) | Tok::Sym('∈' | '⇔' | '⇒' | '⇐' | '∧' | '∨' | '∣') if depth == 0 => return None,
            // 自分の名前を使う行（A = A ∪ B）は、決め方が 1 つでない
            Tok::Var(v) if v == name => return None,
            _ => {}
        }
    }
    (depth == 0).then(|| name.clone())
}

fn fact(line: &str) -> Rc<Fact> {
    if let Some(f) = FACTS.with(|f| f.borrow().get(line).cloned()) {
        return f;
    }
    let new = Rc::new(read(line));
    FACTS.with(|f| {
        let mut f = f.borrow_mut();
        if f.len() >= KEEP {
            f.clear();
        }
        f.insert(line.to_string(), new.clone());
    });
    new
}

/// 定義の一覧 `src` から、描く行 `rows` に関係のある行だけを、元の順に。外す行が無ければ None
pub(crate) fn kept(src: &str, rows: &[String]) -> Option<String> {
    let aside = ASIDE.with(|a| std::mem::take(&mut *a.borrow_mut()));
    if OFF.with(std::cell::Cell::get) || rows.is_empty() {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    let facts: Vec<Rc<Fact>> = lines.iter().map(|l| fact(l.trim())).collect();
    if !facts.iter().any(|f| f.head.is_some()) {
        return None;
    }
    // 名前 → その定義の行。`f` だけの使い方のために、添字の前の文字 → 行も
    let mut exact: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut family: HashMap<&str, Vec<usize>> = HashMap::new();
    for (k, f) in facts.iter().enumerate() {
        if let Some(h) = &f.head {
            exact.entry(h).or_default().push(k);
            family.entry(named(h)?).or_default().push(k);
        }
    }
    let mut keep: Vec<bool> = facts.iter().map(|f| f.head.is_none()).collect();
    let mut open: Vec<Rc<Fact>> = rows.iter().map(|r| fact(r.trim())).chain(aside.iter().flat_map(|t| t.lines()).map(|l| fact(l.trim()))).collect();
    open.extend(facts.iter().filter(|f| f.head.is_none() && !f.names.is_empty()).cloned());
    if facts.iter().zip(&lines).any(|(f, l)| f.head.is_none() && !f.plain && !l.trim().is_empty()) {
        return None;
    }
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(f) = open.pop() {
        if !f.plain {
            return None;
        }
        for name in &f.names {
            if !seen.insert(name.clone()) {
                continue;
            }
            // `f`・`f_(k)` は同じ文字の全部、`f_12` は f_12・f_1（の成分）・f
            let all = family.get(name.as_str()).into_iter().flatten();
            let ends = name.char_indices().map(|(at, c)| at + c.len_utf8());
            let own = ends.filter_map(|end| exact.get(&name[..end])).flatten();
            for &k in all.chain(own) {
                if !std::mem::replace(&mut keep[k], true) {
                    open.push(facts[k].clone());
                }
            }
        }
    }
    if keep.iter().all(|k| *k) {
        return None;
    }
    Some(lines.iter().zip(&keep).filter(|(_, k)| **k).map(|(l, _)| *l).collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn left(src: &[&str], row: &str) -> Vec<String> {
        kept(&src.join("\n"), &[row.to_string()]).map_or_else(|| src.iter().map(|s| s.to_string()).collect(), |t| t.lines().map(String::from).collect())
    }

    #[test]
    fn only_the_rows_that_are_named() {
        let list = ["f_1(x)=ax", "f_2(x)=f_1(x)+1", "f_3(x)=x^2", "A=⦃(x,y)∣y>f_3(x)⦄", "q_1=(1,2)"];
        assert_eq!(left(&list, "y=f_2(x)"), ["f_1(x)=ax", "f_2(x)=f_1(x)+1"]);
        assert_eq!(left(&list, "A∩A"), ["f_3(x)=x^2", "A=⦃(x,y)∣y>f_3(x)⦄"]);
        // 番号を決めない使い方は、同じ文字の全部
        assert_eq!(left(&list, "@sum(k,1,3) f_(k)(x)"), ["f_1(x)=ax", "f_2(x)=f_1(x)+1", "f_3(x)=x^2"]);
        // 点の成分 q_11 = (q_1)_1
        assert_eq!(left(&list, "y=q_11"), ["q_1=(1,2)"]);
    }

    #[test]
    fn whole_when_a_row_may_use_others_unnamed() {
        let list = ["a_1=(1,2)", "X∼{N}(0,1)", "h(x)=x^2"];
        assert_eq!(left(&list, "y=x").len(), 3);
        // 条件の行・漸化式・名前の無い等式は、いつも残す
        assert_eq!(left(&["F(0)=1", "F(x)=x+C", "h(x)=x^2", "b_(k+1)=2b_(k),b_0=1"], "y=x"), ["F(0)=1", "F(x)=x+C", "b_(k+1)=2b_(k),b_0=1"]);
        // 同じ名前の 2 行は、どちらも残すか、どちらも外す
        assert_eq!(left(&["h(x)=x", "h(x)=2x", "k_1=3"], "y=h(x)"), ["h(x)=x", "h(x)=2x"]);
    }
}
