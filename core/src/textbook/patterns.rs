//! 引数を組で書いた関数 $M((a,b),(c,d))=(ac+bd,\,ad+bc)$（文書 34 の NS6 の C）を、点の引数の関数 $M(p,q)$ に直す: 右辺の a・b は
//! 点 p の成分 `p_(1)`・`p_(2)`。点の引数は一般の定義（[`crate::generic`]。文書 29）がもう受けるので、$M((1,3),(2,5))$・点の名前 $M(p,q)$・
//! 重ねた $M(M(p,q),r)$・∀ の中の $P((a,b),(c,d))$ が、どれも同じ道で読める。
//!
//! 引数の数は組の数のまま（2 つ）なので、成分で開いた $M(a,b,c,d)$ とは混ざらない: $M(1,3,2,5)$ は、ここで誤りにする

use super::{Read, Sheet};
use crate::parser::Tok;
use crate::textbook::classes::tuple;
use crate::views::set_of_sets::{matching, name_of, split};

/// 組の引数の定義 1 つ
struct Pattern<'a> {
    name: String,
    /// 頭の名前の文と、引数の文
    head: &'a str,
    args: Vec<&'a str>,
    /// 定義の記号（`=` か `:⇔`）と右辺
    sign: &'a str,
    right: &'a str,
}

/// 定義の行 `名前((a,b),(c,d),r)=右辺`・`名前((a,b)):⇔文`（引数は文字か、文字の組。どれかが組）
fn pattern(line: &str) -> Option<Pattern<'_>> {
    let open = line.find('(')?;
    let head = line[..open].trim();
    let name = name_of(head).filter(|n| crate::expand::callable(n))?;
    let close = open + matching(&line[open..])?;
    let rest = line[close + 1..].trim_start();
    let sign = [":⇔", "="].into_iter().find(|s| rest.starts_with(s))?;
    let args = split(&line[open + 1..close], |c| c == ',');
    let mut letters: Vec<String> = Vec::new();
    for a in &args {
        let parts = if tuple(a).is_some() { split(&a[1..a.len() - 1], |c| c == ',') } else { vec![*a] };
        for p in parts {
            letters.push(name_of(p).filter(|n| !letters.contains(n))?);
        }
    }
    let some = args.iter().any(|a| tuple(a).is_some());
    let right = rest[sign.len()..].trim();
    (some && !right.is_empty() && (sign != "=" || !right.starts_with('='))).then_some(Pattern { name, head, args, sign, right })
}

/// 前の行 `{omega}=…`・`g(a)=…` がもう決めている名前と、微分形式の $dx$・$df$ の $\omega((x,y))=0$ は、定義でなく値の主張
fn settled<S: AsRef<str>>(name: &str, before: &[S]) -> bool {
    let own = |n: &str| {
        before.iter().map(AsRef::as_ref).filter(|l| pattern(l).is_none()).any(|l| {
            l.split_once('=').is_some_and(|(h, _)| {
                let h = h.trim().trim_end_matches(':');
                name_of(h).as_deref() == Some(n) || crate::parser::definition_head(&format!("{h}=0")).is_some_and(|d| d.0 == n)
            })
        })
    };
    own(name) || name.strip_prefix('d').is_some_and(|v| matches!(v, "x" | "y" | "z" | "t" | "r" | "s" | "u" | "v" | "theta" | "phi") || !v.is_empty() && own(v))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let called = |p: &Pattern| line.contains(&format!("{}(", p.head)) || line.contains(&format!("{} (", p.head));
    let rows = sheet.lines.iter().enumerate().filter(|(_, l)| l.contains("((") || l.contains(",("));
    let known: Vec<Pattern> = rows.filter_map(|(k, l)| pattern(l).filter(|p| !sheet.params.contains_key(&p.name) && !settled(&p.name, &sheet.lines[..k]))).collect();
    if known.is_empty() {
        return Ok(None);
    }
    if let Some(own) = pattern(line).filter(|p| known.iter().any(|k| k.name == p.name)) {
        return definition(&own, line, sheet).map(|t| {
            notes.push(format!("{} は、組（点）を取る関数です", crate::expand::pretty_name(&own.name)));
            Some(t)
        });
    }
    for p in known.iter().filter(|p| called(p)) {
        check(line, p)?;
    }
    Ok(None)
}

/// 点の引数に直した定義の行
fn definition(p: &Pattern, line: &str, sheet: &Sheet) -> Result<String, String> {
    let taken = |n: &str| line.contains(n) || sheet.params.contains_key(n);
    let mut free = ["p", "q", "r", "s", "m", "n", "P", "Q", "A", "B", "C", "D", "k", "l", "j"].into_iter().filter(|n| !taken(n));
    let mut params: Vec<String> = Vec::new();
    // 文字 → 替える文
    let mut put: Vec<(String, String)> = Vec::new();
    for a in &p.args {
        match tuple(a) {
            Some(n) => {
                if n > 3 {
                    return Err(format!("{} の引数の組 {a} の成分は 3 つまでです", p.head));
                }
                let own = free.next().ok_or("組の引数に付ける文字が足りません（名前を減らしてください）")?;
                for (k, part) in split(&a[1..a.len() - 1], |c| c == ',').into_iter().enumerate() {
                    put.push((name_of(part).unwrap_or_default(), format!("{own}_({})", k + 1)));
                }
                params.push(own.to_string());
            }
            None => params.push(a.to_string()),
        }
    }
    let right = replaced(p.right, &put).ok_or_else(|| format!("{} の定義の右辺を読めません", p.head))?;
    Ok(format!("{}({}){}{right}", p.head, params.join(","), p.sign))
}

/// 文の中の文字を、括弧で囲った文に替える
fn replaced(text: &str, put: &[(String, String)]) -> Option<String> {
    let scan = crate::generic::Scan::new(text)?;
    let mut out = String::new();
    let mut from = 0;
    for k in 0..scan.len_tokens() {
        let Some(Tok::Var(v)) = scan.tok(k) else { continue };
        let Some((_, new)) = put.iter().find(|p| p.0 == *v) else { continue };
        out.push_str(&scan.chars(from, scan.start(k)));
        out.push_str(&format!("({new})"));
        from = scan.end(k);
    }
    out.push_str(&scan.chars(from, scan.len()));
    Some(out)
}

/// 呼び出しの引数の数と、組の所に数を書いていないか
fn check(line: &str, p: &Pattern) -> Result<(), String> {
    let mut at = 0;
    while let Some(k) = line[at..].find(p.head).map(|k| k + at) {
        at = k + p.head.len();
        let rest = line[at..].trim_start();
        // 長い名前の終わりの字
        if line[..k].ends_with(|c: char| c.is_alphanumeric() || c == '_') || !rest.starts_with('(') {
            continue;
        }
        let Some(end) = matching(rest) else { continue };
        let args = split(&rest[1..end], |c| c == ',');
        let shape = format!("{}({})", p.head, p.args.join(","));
        if args.len() != p.args.len() {
            return Err(format!("{0} の引数は {1} 個です（{2} 個あります）。{shape} の形で書いてください", p.head, p.args.len(), args.len()));
        }
        for (a, own) in args.iter().zip(&p.args) {
            let (have, want) = (tuple(a), tuple(own));
            let number = !a.is_empty() && a.chars().all(|c| c.is_ascii_digit() || ".-".contains(c));
            if want.is_some() && (have.is_some() && have != want || number) || want.is_none() && have.is_some() {
                return Err(format!("{} の引数 {own} に {a} は渡せません。{shape} の形で書いてください", p.head));
            }
        }
    }
    Ok(())
}
