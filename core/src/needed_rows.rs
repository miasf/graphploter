//! 描く行に関係のある定義の行だけを残す（`docs/perf/load.md`）。
//!
//! 画面は、どの行を描くときも、ほかの行の定義を全部渡す。定義を入れる段（[`crate::generic::install`]）は一覧を何十回も読み直すので、
//! 1000 行の一覧では、`y=f_3(x)` の 1 行を描くのに、使わない 990 行の定義を読む時間がほとんどだった。
//!
//! 番号の付いた名前の定義の行（`f_12(x)=…`・`A_3=⦃…⦄`・`p_7=(1,2)`）は、その名前が、描く行にも、残す行にも出てこなければ、答えに関わらない。
//! それだけを外す。
//!
//! - 番号の無い名前でも、1 文字の変数の関数 `h(x)=…`（f・g・h・p・q）は、どこにも名前が出てこなければ外す。残すと、中の文字 x が「ほかの行で使っている文字」に
//!   なり、関係の無い行（テンソルの $x_ix_i$・群の元 $x$）の答えが変わった（kc26）
//! - ほかの番号の無い名前（`g`・`P`・2 変数の `h(x,y)`）の行は、いつも残す: 計量 `g`・確率 `P` のように、名前を書かずに使う機能がある。長い一覧の行は番号付きで、
//!   番号の無い名前は多くても数十
//! - 条件の行・漸化式・宣言・乱数の行など、「名前 = 式」の形でない行も、いつも残す
//! - 名前の比べ方は広めに取る: `f` だけ・`f_(k)` は `f_1`・`f_2`・… の全部、`p_12` は `p` と `p_1`（成分）も使うと見る。
//!   `P_1,…,P_9` は `P_2` なども使う。
//!   `{by_F}`・`{dX}` のような言葉の中の 1 文字も使ったと見る。字句に分けられない行は、出てくる字の全部
//! - 描く行が分からない（定義だけを入れる呼び出し）ときは、何も外さない

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use crate::parser::{written_tokens, Rel, Tok};

/// 行 1 つの、文だけで決まること
struct Fact {
    /// 使われなければ外してよい定義の行なら、その名前（`f12`）
    head: Option<String>,
    /// 出てくる名前（重なりなし。`head` も入る）
    names: Vec<String>,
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

/// 次に入れる定義を使う、行のほかの式（[`mention`]）
pub(crate) fn mentioned() -> Vec<String> {
    ASIDE.with(|a| a.borrow().clone())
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

/// 値を、中の名前だけから決める字句か（外してよい行の右辺）
fn plain(t: &Tok) -> bool {
    match t {
        Tok::Var(v) => named(v).is_some() || WORDS.contains(&v.as_str()),
        Tok::Op(o) => WORDS.contains(&o.as_str()),
        Tok::Sym(c) => "∧∨¬⇒⇐⇔∩∪∖△∈∉∋≠⊤⊥∅ℝℤℕℂℚ⦃∣⦄ᶜ⊂⊆⊃⊇".contains(*c),
        Tok::Str(_) => false,
        _ => true,
    }
}

/// 名前 `f`・`f12` の、番号の前の文字と番号。1 文字の名前だけ
fn named(name: &str) -> Option<(&str, &str)> {
    let at = name.char_indices().nth(1).map_or(name.len(), |c| c.0);
    let (head, digits) = name.split_at(at);
    (head.starts_with(char::is_alphabetic) && digits.bytes().all(|b| b.is_ascii_digit())).then_some((head, digits))
}

/// 外してよい名前: 番号の付いた英字 1 文字。座標・媒介変数（`x_1`・`t_2`）、基底 `e_1`・微分 `d`・積分定数 `C_1`・単位行列 `I_3`・零行列 `O_3` と、
/// 辺の集合 `E_1` の行が名前で探す頂点の集合 `V_1` は除く
fn droppable(name: &str) -> bool {
    named(name).is_some_and(|(h, digits)| !digits.is_empty() && h.is_ascii() && !"dDeixyzwtuvrCEIOV".contains(h)) && crate::expand::definable(name)
}

/// 字句 1 つに出てくる名前
fn names_in(t: &Tok, out: &mut Vec<String>) {
    let mut push = |s: &str| {
        if !s.is_empty() && !out.iter().any(|o| o == s) {
            out.push(s.to_string());
        }
    };
    match t {
        Tok::Var(v) if named(v).is_some() => push(v),
        // 言葉 {by_F}・{d_z}・{dX}・{cal_C}: 1 文字の部分と、d の後の 1 文字
        Tok::Var(v) => v.split('_').for_each(|part| {
            if named(part).is_some() {
                push(part);
            } else if let Some(rest) = part.strip_prefix('d').filter(|r| named(r).is_some()) {
                push(rest);
            }
        }),
        Tok::Str(s) => s.chars().filter(|c| c.is_alphabetic()).for_each(|c| push(&c.to_string())),
        _ => {}
    }
}

fn read(line: &str) -> Fact {
    let mut names = Vec::new();
    let Ok(tokens) = written_tokens(line) else {
        line.chars().filter(|c| c.is_alphabetic()).for_each(|c| names_in(&Tok::Var(c.to_string()), &mut names));
        return Fact { head: None, names };
    };
    let toks: Vec<&Tok> = tokens.iter().map(|t| &t.tok).filter(|t| **t != Tok::Eof).collect();
    toks.iter().for_each(|t| names_in(t, &mut names));
    // P_1,…,P_9 は、書いていない間の番号も使う
    if line.contains(['…', '⋯', '⋮', '⋱']) || line.contains("..") {
        let families: Vec<String> = names.iter().filter_map(|n| named(n)).map(|n| n.0.to_string()).collect();
        families.into_iter().for_each(|f| names_in(&Tok::Var(f), &mut names));
    }
    // 主値の {Log} など、ほかの行で読みの変わる名前のある行は、いつも残す
    let free = toks.iter().all(|t| plain(t)) && !crate::textbook::principal::mentioned(line);
    Fact { head: if free { head(&toks) } else { None }, names }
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
    // 自分の変数だけで書いた関数（f(z)=z^4g(z) のように、ほかの名前とつながる行は残す）
    let alone = || toks.iter().skip(at + 1).all(|t| !matches!(t, Tok::Var(v) if Some(v) != (if let Tok::Var(p) = toks[2] { Some(p) } else { None })));
    let simple = at == 4 && alone() && unnumbered(name) && matches!(toks[2], Tok::Var(v) if named(v).is_some());
    if **toks.get(at)? != Tok::Rel(Rel::Eq) || !(simple || droppable(name)) || toks.len() == at + 1 {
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

/// 関係の無い関数 h(x)=… の x が「決めた文字」に見えると答えの変わる行か: 番号で足す $x_ix_i$・群の元 $x\in G$・固有ベクトル $Ax=\lambda x$・乱数の密度・グラフの曲率。
/// ほかの行では、座標の手がかりになるので残す
fn sensitive(src: &str, rows: &[String]) -> bool {
    let index = |l: &str| ["_(i", "_(j", "_(k", "@diff(i)", "@diff(j)"].iter().any(|w| l.contains(w));
    let vector = |l: &str| l.as_bytes().windows(2).enumerate().any(|(k, w)| w[0].is_ascii_uppercase() && matches!(w[1], b'x' | b'v') && !(k > 0 && l.as_bytes()[k - 1].is_ascii_alphanumeric()));
    // グラフ z=h(x,y) の曲率 K・H と基本量 E, F, G は、2 変数の関数の行が 1 つのとき
    let surface = src.lines().any(|l| l.contains("(x,y)=")) && rows.iter().any(|r| ["K", "H", "EG"].iter().any(|n| r.trim_start().starts_with(n)));
    surface || src.lines().chain(rows.iter().map(String::as_str)).any(|l| !l.contains('⦃') && (index(l) || vector(l) || l.contains('∼') || l.trim_end().ends_with("∈G") || l.contains("{vec_")))
}

/// 1 変数の関数の、番号の無い名前か（[`head`] の `simple`）
fn unnumbered(name: &str) -> bool {
    matches!(name, "f" | "g" | "h" | "p" | "q")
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
            family.entry(named(h)?.0).or_default().push(k);
        }
    }
    let plain = !sensitive(src, rows);
    let mut keep: Vec<bool> = facts.iter().map(|f| f.head.as_deref().is_none_or(|h| plain && unnumbered(h))).collect();
    let mut open: Vec<Rc<Fact>> = rows.iter().map(|r| fact(r.trim())).chain(aside.iter().flat_map(|t| t.lines()).map(|l| fact(l.trim()))).collect();
    open.extend(facts.iter().zip(&keep).filter(|(f, k)| **k && !f.names.is_empty()).map(|(f, _)| f.clone()));
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(f) = open.pop() {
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
        let list = ["f_1(x)=ax", "f_2(x)=f_1(x)+1", "f_3(x)=x^2", "A_1=⦃(x,y)∣y>f_3(x)⦄", "q_1=(1,2)"];
        assert_eq!(left(&list, "y=f_2(x)"), ["f_1(x)=ax", "f_2(x)=f_1(x)+1"]);
        assert_eq!(left(&list, "A_1∩A_1"), ["f_3(x)=x^2", "A_1=⦃(x,y)∣y>f_3(x)⦄"]);
        // 番号を決めない使い方は、同じ文字の全部
        assert_eq!(left(&list, "@sum(k,1,3) f_(k)(x)"), ["f_1(x)=ax", "f_2(x)=f_1(x)+1", "f_3(x)=x^2"]);
        // 省略記号の間の番号
        let dots = ["p_1=(0,0)", "p_2=(3,0)", "p_3=(3,4)", "k_1=5"];
        assert_eq!(left(&dots, "⦃p_1,…,p_3⦄"), ["p_1=(0,0)", "p_2=(3,0)", "p_3=(3,4)"]);
        assert_eq!(left(&dots, "⦃p_1,p_3⦄"), ["p_1=(0,0)", "p_3=(3,4)"]);
        // 点の成分 q_11 = (q_1)_1
        assert_eq!(left(&list, "y=q_11"), ["q_1=(1,2)"]);
        // 言葉の中の名前
        assert_eq!(left(&["F_1(x)=x^2", "F_2(x)=x", "G_1=5"], "{by_F}+{dG}"), ["F_1(x)=x^2", "F_2(x)=x", "G_1=5"]);
    }

    #[test]
    fn rows_that_always_stay() {
        // 番号の無い名前・条件の行・漸化式・言葉のある行と、それらが使う行
        let list = ["a_1=(1,2)", "X∼{N}(0,b_1)", "b_1=2", "h(x,y)=x^2", "g=3", "B=@cl(A_2)", "A_2=⦃x∣x>0⦄", "A_3=⦃x∣x>1⦄", "F(0)=1", "k_(n+1)=2k_(n),k_0=1"];
        let stay: Vec<&str> = list.iter().copied().filter(|l| !["a_1=(1,2)", "A_3=⦃x∣x>1⦄"].contains(l)).collect();
        assert_eq!(left(&list, "y=x"), stay);
        // 座標・基底・単位行列・積分定数と同じ字
        let own = ["e_1=(1,0)", "x_1=2", "C_1=3", "I_2=5"];
        assert_eq!(left(&own, "y=x").len(), 4);
        // 同じ名前の 2 行は、どちらも残すか、どちらも外す
        assert_eq!(left(&["h_1(x)=x", "h_1(x)=2x", "k_1=3"], "y=h_1(x)"), ["h_1(x)=x", "h_1(x)=2x"]);
        // 名前の出てこない 1 変数の関数は、x_i などの行でだけ外す
        assert_eq!(left(&["h(x)=x^2"], "x_(i)x_(i)=1"), Vec::<String>::new());
        assert_eq!(left(&["h(x)=x^2"], "h(1)x_(i)x_(i)=1").len(), 1);
        for (def, row) in [("h(x)=x^2", "y=x"), ("h(x)=x^2", "X=(⦃x,y⦄)"), ("f(x)=x^(4)g(x)", "g(0)x_(i)x_(i)=1")] {
            assert_eq!(left(&[def], row).len(), 1, "{def}");
        }
        // 描く行が分からなければ全部
        assert!(kept(&list.join("\n"), &[]).is_none());
    }
}
