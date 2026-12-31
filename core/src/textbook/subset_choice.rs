//! 数の集合の部分集合を選ぶ文 $\exists U\subseteq\mathbb R\,(U\text{ は開集合}\land[0,1)=U\cap[0,2])$ を、$U$ の無い集合の文に。
//!
//! 条件が、$U$ と決まった集合から $\cup,\cap,\setminus,\triangle$ で作った集合の等式・包含と、$c\in U$・$c\notin U$ の「かつ」なら、点 $x$ ごとに
//! 「$x\in U$ のとき成り立つか」「$x\notin U$ のとき成り立つか」だけで決まる。
//!
//! - $B_1$: $x\in U$ だと崩れる点の集合（条件の $U$ を全体に替えて、両辺の違う点）
//! - $B_0$: $x\notin U$ だと崩れる点の集合（$U$ を $\varnothing$ に替えて、両辺の違う点）
//!
//! 条件を満たす $U$ は、$B_0\subseteq U$ で $U\cap B_1=\varnothing$ のもの。だから、あることは次と同じ:
//!
//! | $U$ の条件 | 同じ意味の文 |
//! |---|---|
//! | なし | $B_0\cap B_1=\varnothing$ |
//! | 開集合 | $B_0\subseteq(\mathbb R\setminus B_1)^\circ$（いちばん大きい $U$ は右辺） |
//! | 閉集合 | $B_1\subseteq(\mathbb R\setminus B_0)^\circ$（補集合が開） |
//! | 開かつ閉 | $B_0=\varnothing$ か $B_1=\varnothing$（$U$ は $\varnothing$ か $\mathbb R$） |
//!
//! $\forall U\subseteq\mathbb R$ の、条件 1 つの文は、$B_0=\varnothing$ かつ $B_1=\varnothing$（$U=\varnothing$・$U=\mathbb R$ が反例になるので、開集合・閉集合だけを動いても同じ）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::views::set_of_sets::{bare, matching, name_of, outside, split};

/// 位相の条件
#[derive(Clone, Copy, PartialEq, Default)]
struct Kind {
    open: bool,
    closed: bool,
}

/// 文の中の集合の名前 `u` を、`by` に
fn put(text: &str, u: &str, by: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(u) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(by);
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 条件 1 つの読み
enum Atom {
    Kind(Kind),
    /// (B₁, B₀) の部分
    Points(String, String),
}

fn atom(text: &str, u: &str, whole: &str) -> Option<Atom> {
    let t = bare(text.trim()).trim();
    // U は開集合・U は閉集合
    if let Some((l, r)) = t.split_once('は') {
        if name_of(l).as_deref() != Some(u) {
            return None;
        }
        return match r.trim().trim_end_matches("である").trim() {
            "開集合" | "開" => Some(Atom::Kind(Kind { open: true, closed: false })),
            "閉集合" | "閉" => Some(Atom::Kind(Kind { open: false, closed: true })),
            _ => None,
        };
    }
    let uses = |t: &str| Scan::new(t).is_some_and(|s| s.uses(u).next().is_some());
    for (sign, outside) in [('∈', false), ('∉', true)] {
        if let [c, s] = split(t, |x| x == sign)[..] {
            // c ∈ E（E は U から作った集合）は {c} ⊆ E、c ∉ E は {c} ∩ E = ∅
            if uses(c) || !uses(s) {
                return None;
            }
            let bad = |by: &str| Some(format!("(⦃{c}⦄{}({}))", if outside { "∩" } else { "∖" }, put(s, u, by)?));
            return Some(Atom::Points(bad(whole)?, bad("∅")?));
        }
    }
    // U の集合らしさは、∪・∩・∖・△・括弧だけの組み立てで（像・閉包の中の U は、点ごとに決まらない）
    let plain = |t: &str| {
        let Some(s) = Scan::new(t) else { return false };
        let ok = s.uses(u).all(|k| {
            let mut depth: i32 = 0;
            // 囲む括弧が、ただの括弧か
            (0..k).rev().all(|j| {
                use crate::parser::Tok;
                match s.tok(j) {
                    Some(Tok::RParen | Tok::RBracket) => { depth += 1; true }
                    Some(Tok::LParen) if depth == 0 => j == 0 || matches!(s.tok(j - 1), Some(Tok::LParen | Tok::Sym(_) | Tok::Rel(_))),
                    Some(Tok::LParen | Tok::LBracket) => { depth -= 1; depth >= 0 }
                    _ => true,
                }
            })
        });
        // 内包の条件の中の U は、点ごとに決まらない
        let inside = s.uses(u).any(|k| s.chars(0, s.start(k)).matches('⦃').count() != s.chars(0, s.start(k)).matches('⦄').count());
        ok && !inside || !uses(t)
    };
    for sign in ['=', '⊆', '⊂', '⊇', '⊃'] {
        let [l, r] = split(t, |x| x == sign)[..] else { continue };
        if l.is_empty() || r.is_empty() || !outside(t, |c| matches!(c, '⇒' | '⇔' | '∨' | '≠' | '<' | '>' | '×')).is_empty() || !(uses(l) || uses(r)) || !plain(l) || !plain(r) {
            return None;
        }
        let bad = |by: &str| -> Option<String> {
            let (l, r) = (put(l, u, by)?, put(r, u, by)?);
            Some(match sign {
                '=' => format!("(({l})△({r}))"),
                '⊆' | '⊂' => format!("(({l})∖({r}))"),
                _ => format!("(({r})∖({l}))"),
            })
        };
        return Some(Atom::Points(bad(whole)?, bad("∅")?));
    }
    None
}

/// 頭 `@exists(U∈{cal_P} (ℝ)) 中身` の（∃ か, U, 全体, 中身）
fn head(line: &str) -> Option<(bool, String, String, &str)> {
    let (exists, rest) = if let Some(r) = line.strip_prefix("@exists") { (true, r) } else { (false, line.strip_prefix("@forall")?) };
    let e = matching(rest).filter(|_| rest.starts_with('('))?;
    let (u, range) = rest[1..e].split_once('∈')?;
    let whole = range.trim().strip_prefix("{cal_P}")?.trim();
    let whole = bare(whole).trim();
    // 1 つずつ並べられない集合だけ（有限集合は、部分集合を並べる今までの道）
    matches!(whole, "ℝ" | "ℝ^(2)").then(|| (exists, name_of(u).unwrap_or_default(), whole.to_string(), rest[e + 1..].trim())).filter(|h| !h.1.is_empty())
}

pub(super) fn read(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    let Some((exists, u, whole, body)) = head(line) else { return Ok(None) };
    let shown = crate::expand::screen_name(&u);
    let stuck = || format!("{shown} ⊆ {whole} を動く文は、{shown} と決まった集合から ∪・∩・∖ で作った集合の等式と包含・点の所属・「{shown} は開集合」「{shown} は閉集合」を「かつ」でつないだ形だけ調べられます", whole = whole.replace("^(2)", "²"));
    let mut body = bare(body).trim();
    let mut limited = false;
    // ∀U (U は開集合 ⇒ …)
    if !exists {
        if let [a, b] = split(body, |c| c == '⇒')[..] {
            match atom(a, &u, &whole) {
                Some(Atom::Kind(_)) => (body, limited) = (bare(b), true),
                _ => return Err(stuck()),
            }
        }
    }
    let (mut kind, mut in1, mut in0) = (Kind::default(), Vec::new(), Vec::new());
    for part in split(body, |c| matches!(c, '∧' | ',')) {
        match atom(part, &u, &whole) {
            Some(Atom::Kind(k)) => kind = Kind { open: kind.open || k.open, closed: kind.closed || k.closed },
            Some(Atom::Points(a, b)) => {
                in1.push(a);
                in0.push(b);
            }
            None => return Err(stuck()),
        }
    }
    let all = |v: Vec<String>| if v.is_empty() { "∅".to_string() } else if v.len() == 1 { v[0].clone() } else { format!("({})", v.join("∪")) };
    let none = in1.is_empty();
    let (b1, b0) = (all(in1), all(in0));
    let text = if exists {
        match (kind.open, kind.closed) {
            _ if none => "0=0".to_string(),
            (false, false) => format!("{b0}∩{b1}=∅"),
            (true, false) => format!("{b0}⊆ @interior ({whole}∖{b1})"),
            (false, true) => format!("{b1}⊆ @interior ({whole}∖{b0})"),
            (true, true) => format!("{b0}=∅∨{b1}=∅"),
        }
    } else {
        // 「どの U も開集合」は偽（1 点の集合は閉、開いた区間は開で、どちらでもないものがある）
        if kind.open || kind.closed {
            if limited || !none {
                return Err(stuck());
            }
            "0=1".to_string()
        } else {
            format!("{b0}∪{b1}=∅")
        }
    };
    notes.push(match (exists, kind.open, kind.closed) {
        (true, false, false) => format!("{shown} に入れなければならない点と、入れてはいけない点に重なりが無いかで決めました"),
        (true, true, false) => format!("{shown} に入れてはいけない点の、補集合の内部（いちばん大きい開集合）に、入れなければならない点が全部入るかで決めました"),
        (true, false, true) => format!("{shown} の補集合を開集合として選べるかで決めました"),
        (true, true, true) => format!("開かつ閉の集合は、空集合と全体だけです"),
        _ => format!("点ごとに、{shown} に入るときと入らないときの両方で調べました"),
    });
    Ok(Some(text))
}
