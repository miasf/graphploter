//! 分解の行の書き方（文書 37 の LN6）。
//!
//! - [`parts`]: `(Q,R)={qr}(A)` を、名前ごとの定義 `Q={qr}_(1)(A)`・`R={qr}_(2)(A)` に分ける（[`super::claim`] が使う）
//! - [`open`]: 関数の並びの直交化 `{gramschmidt_H}(1,x,x^(2))`（$H(f,g)=\int f(x)g(x)\,dx$ と決めたとき）を、内積の表を全部書いた命令
//!   `@gramfunctions(1,3,x, 1,x,x^(2), H((x↦1),(x↦1)),…)` にする。$H$ は関数か点を受け取る一般の定義（文書 29）なので、
//!   それを具体化する前（[`crate::textbook::open`] の前）に文のまま書き直す

use super::values::Op;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 名前を付ける行の、命令と名前と引数の文
pub(crate) struct Parts {
    pub op: Op,
    /// 計算エンジンの名前（`{Sigma}` は `Sigma`）
    pub names: Vec<String>,
    /// `{qr}(A)` の `(A)`
    pub args: String,
    /// `{qr}(A)`
    pub call: String,
}

/// いくつかの行列に分ける命令が、行の文にあるか
pub(crate) fn splits(text: &str) -> bool {
    ["{qr}", "{svd}", "{polar}"].iter().any(|w| text.contains(w))
}

/// 名前を文に書く形
fn written(name: &str) -> String {
    let mut c = name.chars();
    match (c.next(), c.as_str()) {
        (Some(_), "") => name.into(),
        _ => format!("{{{name}}}"),
    }
}

/// `(Q,R)={qr}(A)` の行か
pub(crate) fn parts(line: &str) -> Option<Parts> {
    let line = line.trim();
    if !line.starts_with('(') || !splits(line) {
        return None;
    }
    let scan = Scan::new(line)?;
    let close = scan.close(0)?;
    let (Some(Tok::Rel(Rel::Eq)), Some(Tok::Var(name)), Some(Tok::LParen)) = (scan.tok(close + 1), scan.tok(close + 2), scan.tok(close + 3)) else { return None };
    let op = Op::of(if name == "polar" { "polardec" } else { name })?;
    let end = scan.close(close + 3)?;
    if end + 1 != scan.len_tokens() || close != 2 * op.parts().len() {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    for k in (1..close).step_by(2) {
        let (Some(Tok::Var(n)), Some(Tok::Comma | Tok::RParen)) = (scan.tok(k), scan.tok(k + 1)) else { return None };
        if names.contains(n) || !crate::expand::callable(n) {
            return None;
        }
        names.push(n.clone());
    }
    let args = scan.from(close + 3);
    Some(Parts { op, names, call: format!("{{{}}}{args}", op.name()), args })
}

/// 関数の並びに名前を付けた行 `P=@gramfunctions(…)`（書き直した後）の、名前と右辺
pub(crate) fn listed(line: &str) -> Option<(String, String)> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    if !right.starts_with(&format!("@{}(", super::values::FUNCTIONS)) {
        return None;
    }
    let (l, r) = (Scan::new(left.trim())?, Scan::new(right)?);
    let Some(Tok::Var(n)) = l.tok(0).filter(|_| l.len_tokens() == 1) else { return None };
    let whole = r.close(1) == Some(r.len_tokens() - 1);
    (whole && crate::expand::callable(n) && crate::equation::coord_index(n).is_none()).then(|| (n.clone(), right.to_string()))
}

impl Parts {
    /// 名前ごとの定義の行
    pub fn lines(&self) -> String {
        let one = |(k, n): (usize, &String)| format!("{}={{{}}}_({}){}", written(n), self.op.name(), k + 1, self.args);
        self.names.iter().enumerate().map(one).collect::<Vec<_>>().join("\n")
    }
}

/// 2 変数の定義 $H$ の引数の使われ方
enum Taking {
    /// 積分・和の中で `f(x)` と呼ぶ
    Functions,
    /// 点の成分 `x_1`・`x_(k)`（番号が数だけなら、いちばん大きい番号）
    Points(Option<usize>),
}

fn taking(lines: &[&str], h: &str) -> Option<Taking> {
    lines.iter().find_map(|l| {
        let (name, args) = crate::parser::definition_head(l).map(|d| (d.0, d.1))?;
        if name != h || args.len() != 2 {
            return None;
        }
        let scan = l.split_once('=').and_then(|(_, r)| Scan::new(r))?;
        let called = args.iter().any(|a| scan.uses(a).any(|k| scan.tok(scan.after_primes(k)) == Some(&Tok::LParen)));
        if called && (l.contains("@int") || l.contains("@sum")) {
            return Some(Taking::Functions);
        }
        if args.iter().any(|a| scan.uses(a).any(|k| scan.tok(k + 1) == Some(&Tok::Sub) && !matches!(scan.tok(k + 3), Some(Tok::Num(_))))) {
            return Some(Taking::Points(None));
        }
        args.iter().filter_map(|a| scan.components(a)).max().map(|n| Taking::Points(Some(n)))
    })
}

/// 引数の文のベクトルの成分の数: 組 `(1,0,2)` か、そう決めた名前
fn dimension(args: &[String], lines: &[&str]) -> Option<usize> {
    let tuple = |t: &str| {
        let s = Scan::new(t.trim())?;
        (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1)).then(|| s.arguments(0, s.len_tokens() - 1).len()).filter(|n| *n > 1)
    };
    args.iter().find_map(|a| {
        tuple(a).or_else(|| lines.iter().find_map(|l| l.split_once('=').filter(|(n, _)| n.trim() == a.trim()).and_then(|(_, r)| tuple(r))))
    })
}

/// 内積の表の大きさ: 使っている番号と、渡したベクトルの成分の数の大きい方（$H(x,y)=x_1y_1$ に平面の点を渡せば 2）
fn size(used: Option<usize>, args: &[String], lines: &[&str]) -> Option<usize> {
    used.into_iter().chain(dimension(args, lines)).max()
}

/// 点の成分で決めた内積の表の文（[`super::values::TABLE`]）
fn point_table(h: &str, n: usize) -> String {
    let tuple = |v: &[i64]| format!("({})", v.iter().map(|c| if *c < 0 { format!("0{c}") } else { c.to_string() }).collect::<Vec<_>>().join(","));
    let unit = |k: usize| tuple(&(0..n).map(|j| i64::from(j == k)).collect::<Vec<_>>());
    let h = written(h);
    let mut all: Vec<String> = (0..n * n).map(|k| format!("{h}({},{})", unit(k / n), unit(k % n))).collect();
    all.extend((0..super::values::PROBES).map(|k| {
        let (x, y) = super::values::probe(k, n);
        format!("{h}({},{})", tuple(&x), tuple(&y))
    }));
    format!("@{}({n},{})", super::values::TABLE, all.join(","))
}

/// 式の一覧で決めた関数か（1 変数）
fn function_name(lines: &[&str], text: &str) -> bool {
    lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|d| d.1.len() == 1 && Scan::new(text).is_some_and(|s| s.len_tokens() == 1 && s.tok(0) == Some(&Tok::Var(d.0.clone())))))
}

/// 文 1 つの書き直し
fn rewrite(text: &str, lines: &[&str], params: &Params) -> Option<String> {
    let scan = Scan::new(text)?;
    for k in 0..scan.len_tokens() {
        let Some(Tok::Var(v)) = scan.tok(k) else { continue };
        // proj_v(u, H)・lstsq(A, b, H) の終わりの引数
        if v.starts_with("proj") || v == "lstsq" {
            let Some(open) = (k + 1..scan.len_tokens()).find(|&j| scan.tok(j) == Some(&Tok::LParen) && scan.tok(j - 1) != Some(&Tok::Sub)) else { continue };
            let Some(close) = scan.close(open) else { continue };
            let args = scan.arguments(open, close);
            let Some((Tok::Var(h), last)) = scan.tok(close - 1).cloned().zip(args.last()) else { continue };
            if args.len() < 2 || Scan::new(last).is_none_or(|s| s.len_tokens() != 1) {
                continue;
            }
            let Some(Taking::Points(n)) = taking(lines, &h) else { continue };
            let Some(n) = size(n, &args, lines) else { continue };
            let done = format!("{}{}{}", scan.until(close - 1), point_table(&h, n), scan.from(close));
            return Some(rewrite(&done, lines, params).unwrap_or(done));
        }
        let Some((code, rest)) = [("gramschmidt", 1), ("orthogonalize", 2)].iter().find_map(|(n, c)| v.strip_prefix(n).map(|r| (*c, r))) else { continue };
        // {gramschmidt_H}(…) か {gramschmidt}_(H)(…)
        let (h, open) = match rest.strip_prefix('_') {
            Some(h) if !h.is_empty() => (h.to_string(), k + 1),
            None if rest.is_empty() => match (scan.tok(k + 1), scan.tok(k + 2), scan.tok(k + 3), scan.tok(k + 4)) {
                (Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(h)), Some(Tok::RParen)) => (h.clone(), k + 5),
                _ => continue,
            },
            _ => continue,
        };
        if scan.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let Some(close) = scan.close(open) else { continue };
        let args = scan.arguments(open, close);
        match taking(lines, &h) {
            Some(Taking::Functions) => {}
            Some(Taking::Points(n)) => {
                let Some(n) = size(n, &args, lines) else { continue };
                let name = if code == 1 { "gramschmidt" } else { "orthogonalize" };
                let done = format!("{} {{{name}}}_({}){}", scan.until(k), point_table(&h, n), scan.from(open));
                return Some(rewrite(&done, lines, params).unwrap_or(done));
            }
            None => continue,
        }
        // 並び [1, x, x²] 1 つでもよい
        let args = match args.as_slice() {
            [one] if one.trim().starts_with('[') => match Scan::new(one.trim()) {
                Some(s) if s.close(0) == Some(s.len_tokens() - 1) => s.arguments(0, s.len_tokens() - 1),
                _ => args,
            },
            _ => args,
        };
        // 変数は、式に出る文字のうち、スライダーでも式の一覧の名前でもないもの
        let defined = |n: &str| params.contains_key(n) || lines.iter().any(|l| crate::parser::definition_head(l).is_some_and(|d| d.0 == n) || l.trim_start().starts_with(&format!("{n}=")));
        let named: Vec<bool> = args.iter().map(|a| function_name(lines, a)).collect();
        let mut letter: Option<String> = None;
        for (a, _) in args.iter().zip(&named).filter(|(_, n)| !**n) {
            for n in Scan::new(a).map(|s| s.names()).unwrap_or_default() {
                if !defined(&n) && letter.is_none() {
                    letter = Some(n);
                }
            }
        }
        let x = letter.unwrap_or_else(|| "x".into());
        let maps: Vec<String> = args.iter().zip(&named).map(|(a, n)| if *n { a.trim().to_string() } else { format!("{x}↦{a}") }).collect();
        let shown: Vec<String> = args.iter().zip(&named).map(|(a, n)| if *n { format!("{}({x})", a.trim()) } else { format!("({a})") }).collect();
        let h = written(&h);
        let table: Vec<String> = maps.iter().flat_map(|f| maps.iter().map(move |g| (f, g))).map(|(f, g)| format!("{h}({f},{g})")).collect();
        let call = format!("@{}({code},{},{x},{},{})", super::values::FUNCTIONS, args.len(), shown.join(","), table.join(","));
        let done = format!("{} {call} {}", scan.until(k), scan.from(close + 1));
        // 残りにもあれば
        return Some(rewrite(&done, lines, params).unwrap_or(done));
    }
    None
}

/// 式の一覧 `src` と、これから読む行 `rows` を書き直す。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let mine = |t: &str| ["gramschmidt", "{orthogonalize", "{proj", "{lstsq}"].iter().any(|w| t.contains(w));
    if !mine(src) && !rows.iter().any(|r| mine(r)) {
        return None;
    }
    let lines: Vec<&str> = src.lines().collect();
    for r in rows.iter_mut() {
        if let Some(t) = rewrite(r, &lines, params) {
            *r = t;
        }
    }
    let out: Vec<Option<String>> = lines.iter().map(|l| rewrite(l, &lines, params)).collect();
    out.iter().any(Option::is_some).then(|| lines.iter().zip(out).map(|(l, o)| o.unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n"))
}
