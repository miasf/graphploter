//! $\{0,1\}^n$ の元を 1 つの文字で受ける定義を、成分ごとの引数の定義に開く（文書 32 の BA12）。
//!
//! - $L(v)=\sum_{i=1}^3(f(v)-f(v\oplus e_i))$ → `L(v_1,v_2,v_3)=…`。成分の数は、`v` を渡している関数 $f$ の引数の数から決まる
//! - $d(u,v)=\sum_{i=1}^3(u_i\oplus v_i)$ → `d(u_1,u_2,u_3,v_1,v_2,v_3)=…`。成分の数は、番号を動かす範囲から決まる
//!
//! 使う側は、組をそのまま書いた $d((1,0,1),(0,0,1))$ と、値が組の名前だけを、ここで成分に開く。$v\in\{0,1\}^3$ の $v$ は [`super::vectors`] が開く。
//! 2 つの点の間の値 $e(p,q)=\varphi(p)\oplus\varphi(q)$（格子の図。`generic/edges.rs`）と、$\varphi(p)$ だけの 2 成分の定義は、今までの道のまま

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use super::vectors::{component, named_basis, open_range, Scan, Vector, BASIS};
use super::Names;
use crate::eval::Params;
use crate::parser::{Rel, Tok};

/// 定義の行の頭 `名前(文字, …)=` の、名前・引数・右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, Vec<String>, usize)> {
    let (Some(Tok::Var(name)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) else { return None };
    let end = s.close[1];
    let mut args = Vec::new();
    for k in 2..end {
        match (s.tok(k), k % 2 == 0) {
            (Some(Tok::Var(v)), true) if !args.contains(v) => args.push(v.clone()),
            (Some(Tok::Comma), false) => {}
            _ => return None,
        }
    }
    (s.tok(end + 1) == Some(&Tok::Rel(Rel::Eq)) && !args.is_empty()).then(|| (name.clone(), args, end + 2))
}

/// 式の一覧の、関数の引数の数と、値が数の組の名前の成分の数
struct Known {
    arity: BTreeMap<String, usize>,
    tuples: BTreeMap<String, usize>,
}

impl Known {
    fn read<'a>(lines: impl Iterator<Item = &'a str>) -> Known {
        let mut out = Known { arity: BTreeMap::new(), tuples: BTreeMap::new() };
        for l in lines {
            let Some(s) = Scan::new(l) else { continue };
            if let Some((name, args, _)) = head(&s) {
                out.arity.entry(name).or_insert(args.len());
            } else if let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq)), Some(Tok::LParen)) = (s.tok(0), s.tok(1), s.tok(2)) {
                let n = s.components(2).len();
                if n > 1 && s.close[2] + 2 == s.toks.len() {
                    out.tuples.entry(name.clone()).or_insert(n);
                }
            }
        }
        out
    }
}

/// 値が数の組の名前と、成分の数
pub(super) fn tuples(lines: &[&str]) -> BTreeMap<String, usize> {
    if lines.iter().any(|l| l.contains("=(") || l.contains("= (")) { Known::read(lines.iter().copied()).tuples } else { BTreeMap::new() }
}

/// 右辺 `from..` の中での使われ方から分かる、引数 `p` の成分の数
fn size(s: &Scan, from: usize, p: &str, params: &[String], known: &Known) -> Option<usize> {
    let last = s.toks.len() - 1;
    let logic = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∧' | '∨' | '⊕' | '¬')));
    let mut found = None;
    for k in from..last {
        // f(p)・f(p⊕e_1): f の引数の数。2 成分の f(p) だけなら、今までの道
        if let (Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) {
            let end = s.close[k + 1];
            // 組 (x,y,z)⊕e_1 の中の x は、組の成分
            let alone = |j: usize| (k + 1..j).filter(|&o| s.close[o] > j).all(|o| s.components(o).len() == 1);
            let whole = (k + 2..end).any(|j| s.tok(j) == Some(&Tok::Var(p.to_string())) && s.tok(j + 1) != Some(&Tok::Sub) && alone(j));
            let n = known.arity.get(f).copied().filter(|n| *n > 1 && !params.contains(f) && s.components(k + 1).len() == 1 && whole);
            let shifted = (k + 2..end).any(|j| logic(s.tok(j)));
            if let Some(n) = n.filter(|n| shifted || *n > 2) {
                found = Some(n);
            }
        }
        // Σ_{i=1}^3 の中の、論理の演算の p_(i)
        if let (Some(Tok::Op(o)), Some(Tok::LParen), Some(i @ (Tok::Var(_) | Tok::Const(_))), Some(Tok::Comma), Some(Tok::Num(a)), Some(Tok::Comma), Some(Tok::Num(n))) =
            (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4), s.tok(k + 5), s.tok(k + 6))
        {
            let numbered = |j: usize| s.tok(j) == Some(&Tok::Var(p.to_string())) && s.tok(j + 1) == Some(&Tok::Sub) && s.tok(j + 3) == Some(i) && s.tok(j + 4) == Some(&Tok::RParen);
            let beside = |j: usize| logic(s.tok(j - 1)) || logic(s.tok(j + 5));
            if matches!(o.as_str(), "sum" | "prod") && *a == 1.0 && n.fract() == 0.0 && (2.0..=24.0).contains(n) && (k + 7..last).any(|j| numbered(j) && beside(j)) {
                found = found.or(Some(*n as usize));
            }
        }
    }
    found
}

/// 開いた定義: 引数ごとの成分の数（数のままの引数は 1）
type Layout = BTreeMap<String, Vec<usize>>;

/// 定義の行 1 つを開く
fn definition(line: &str, known: &Known, names: &Names) -> Option<(String, String, Vec<usize>)> {
    let text = named_basis(line);
    let s = Scan::new(&text)?;
    let (name, args, from) = head(&s)?;
    let sizes: Vec<Option<usize>> = args.iter().map(|p| size(&s, from, p, &args, known)).collect();
    let n = sizes.iter().flatten().copied().next()?;
    // 2 つの点の間の値（格子の辺の図）は、そのまま
    let outside = (from..s.toks.len() - 1).any(|k| matches!(s.tok(k), Some(Tok::Sym('∧' | '∨' | '⊕' | '¬'))) && s.around(k).is_none());
    if sizes.iter().flatten().any(|m| *m != n) || args.len() == 2 && n == 2 && outside {
        return None;
    }
    let vectors: Vec<&String> = args.iter().zip(&sizes).filter(|x| x.1.is_some()).map(|x| x.0).collect();
    let mut body = s.text(from, s.toks.len() - 1);
    for p in &vectors {
        let s = Scan::new(&body)?;
        let v = Vector { name: p.to_string(), n, others: vectors.iter().filter(|o| o != &p).map(|o| o.to_string()).collect() };
        body = open_range(&s, 0, s.toks.len() - 1, &v, None, names);
    }
    if body.contains(BASIS) {
        return None;
    }
    let list: Vec<String> = args.iter().zip(&sizes).flat_map(|(p, n)| n.map_or_else(|| vec![crate::views::written(p)], |n| (1..=n).map(|j| component(p, j)).collect())).collect();
    Some((name, format!("{}({})={body}", s.text(0, 1).trim(), list.join(",")), sizes.iter().map(|n| n.unwrap_or(1)).collect()))
}

/// 開いた定義の呼び出しの、組をそのまま書いた引数と、値が組の名前を、成分に
fn calls(line: &str, layout: &Layout, known: &Known) -> Option<String> {
    let s = Scan::new(line)?;
    let last = s.toks.len() - 1;
    let mut out = String::new();
    let mut done = 0;
    let mut k = 0;
    while k < last {
        let sizes = match (s.tok(k), s.tok(k + 1)) {
            (Some(Tok::Var(f)), Some(Tok::LParen)) => layout.get(f),
            _ => None,
        };
        let Some(sizes) = sizes else {
            k += 1;
            continue;
        };
        let parts = s.components(k + 1);
        if parts.len() == sizes.len() {
            for ((a, b), n) in parts.into_iter().zip(sizes).filter(|x| *x.1 > 1) {
                let new = match s.tok(a) {
                    Some(Tok::LParen) if s.close[a] + 1 == b && s.components(a).len() == *n => s.text(a + 1, b - 1),
                    Some(Tok::Var(w)) if b == a + 1 && known.tuples.get(w) == Some(n) => (1..=*n).map(|j| format!("{}_({j})", crate::views::written(w))).collect::<Vec<_>>().join(","),
                    _ => continue,
                };
                out += &s.text(done, a);
                out += &new;
                done = b;
            }
        }
        k += 2;
        while k < done {
            k += 1;
        }
    }
    (done > 0).then(|| out + &s.text(done, last))
}

/// 式の一覧と、これから読む行の、{0,1}^n の元を受ける定義を開く（無ければ None）
pub(crate) fn flatten(src: &str, rows: &mut [String], _params: &Params) -> Option<String> {
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    let maybe = |l: &str| l.split_once('=').is_some_and(|(h, _)| h.trim_end().ends_with(')') && h.contains('(') && !h.contains(['@', '⦃', '∈']));
    if !all().any(maybe) {
        return None;
    }
    let known = Known::read(all());
    let names = Names { functions: known.arity.keys().map(|n| (n.clone(), Vec::new())).collect_tree(), tuples: known.tuples.clone(), ..Names::default() };
    let mut layout = Layout::new();
    let mut opened: BTreeMap<String, String> = BTreeMap::new();
    for l in all().filter(|l| maybe(l)) {
        if let Some((name, text, sizes)) = definition(l, &known, &names) {
            if !layout.contains_key(&name) {
                layout.insert(name, sizes);
                opened.insert(l.to_string(), text);
            }
        }
    }
    if layout.is_empty() {
        return None;
    }
    let put = |l: &str| {
        let l = opened.get(l.trim()).map_or(l, String::as_str);
        calls(l, &layout, &known).unwrap_or_else(|| l.to_string())
    };
    let new = src.lines().map(put).collect::<Vec<_>>().join("\n");
    let own: Vec<String> = rows.iter().map(|r| put(r)).collect();
    rows.clone_from_slice(&own);
    Some(new)
}

/// 部分集合を引数に取って数を返す定義 $d(A,B)=|A\triangle B|$ を、部分集合の全部を動く ∀・∃ の行（`{cal_P}` のある行）の中へ入れる。
/// 部分集合を動く文は、集合の式だけを読むため（`views/set_of_sets`）。返すのは、使った定義の名前
pub(crate) fn counting(src: &str, rows: &mut [String]) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    if !rows.iter().any(|r| r.contains("{cal_P}") && (r.contains("@forall") || r.contains("@exists") || r.contains('⦃'))) {
        return used;
    }
    let sizes: Vec<(String, Vec<String>, String)> = src
        .lines()
        .filter_map(|l| {
            let s = Scan::new(l.trim())?;
            let (name, args, from) = head(&s)?;
            let body = s.text(from, s.toks.len() - 1);
            let counts = body.contains("abs(") || body.contains("{count}");
            // どの引数も、集合の演算か、大きさの中で使っている
            let set = |p: &String| {
                (from..s.toks.len() - 1).filter(|&k| s.tok(k) == Some(&Tok::Var(p.clone()))).all(|k| {
                    let sign = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∪' | '∩' | '∖' | '△' | 'ᶜ' | '∁')));
                    let sized = s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k + 1) == Some(&Tok::RParen);
                    sign(s.tok(k - 1)) || sign(s.tok(k + 1)) || sized
                })
            };
            (counts && args.iter().all(|a| a.starts_with(char::is_uppercase) && set(a))).then_some((name, args, body))
        })
        .collect();
    for r in rows.iter_mut().filter(|r| r.contains("{cal_P}")) {
        // 入れた右辺の中に、ほかの定義があってもよい
        for _ in 0..16 {
            let Some(s) = Scan::new(r) else { break };
            let last = s.toks.len() - 1;
            let call = (0..last).find_map(|k| {
                let (Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { return None };
                let def = sizes.iter().find(|d| d.0 == *f)?;
                (s.components(k + 1).len() == def.1.len()).then_some((k, def))
            });
            let Some((k, (name, args, body))) = call else { break };
            let given: Vec<String> = s.components(k + 1).into_iter().map(|(a, b)| s.text(a, b).trim().to_string()).collect();
            let Some(inner) = Scan::new(body) else { break };
            let mut text = String::new();
            for j in 0..inner.toks.len() - 1 {
                match inner.tok(j) {
                    Some(Tok::Var(v)) if args.contains(v) => {
                        let g = &given[args.iter().position(|a| a == v).unwrap_or(0)];
                        text += &if g.chars().all(char::is_alphanumeric) { g.clone() } else { format!("({g})") };
                    }
                    _ => text += &inner.text(j, j + 1),
                }
            }
            // 1 つの大きさ |A△B| だけなら括弧は要らない（括弧のある辺は、集合の式と読まれる）
            let one = matches!(inner.tok(1), Some(Tok::LParen)) && inner.close[1] + 2 == inner.toks.len();
            let text = if one { text } else { format!("({text})") };
            *r = format!("{}{text}{}", s.text(0, k), s.text(s.close[k + 1] + 1, last));
            if !used.contains(name) {
                used.push(name.clone());
            }
        }
    }
    used
}
