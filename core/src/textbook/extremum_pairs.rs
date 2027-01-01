//! 決めていない関数の最小・最大の等式と不等式: $\max_x(f(x)+g(x))\le\max_xf(x)+\max_xg(x)$・
//! $\max_y\min_xf(x,y)\le\min_x\max_yf(x,y)$・$\max_x2f(x)=2\max_xf(x)$。
//!
//! 真は、最大・最小の定義だけから出す: $\max_xA\le B$ は「どの $x$ でも $A\le B$」、$A\le\max_xB$ は「ある $x$ で $A\le B$」。
//! 偽は、動く文字がどれも 2 つの点だけを動くときの関数の値の表から、反例を探す。どちらも無ければ読まない

use std::collections::BTreeMap;

use super::open_letters::{formula, guarded};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr};
use crate::views::set_of_sets::{bare, matching, outside};

const HEADS: [(&str, bool); 8] = [("@choicemin(", false), ("@choicemax(", true), ("@choiceinf(", false), ("@choicesup(", true), ("@min(", false), ("@max(", true), ("@inf(", false), ("@sup(", true)];

#[derive(Clone, Debug)]
enum Node {
    Num(Rat),
    /// 関数の値 $f(x,y)$
    Value(String, Vec<String>),
    /// 最大（`true`）か最小・範囲の名前・動く文字・中身
    Best(bool, String, String, Box<Node>),
    Sum(Vec<Node>),
    Product(Box<Node>, Box<Node>),
    Abs(Box<Node>),
}

/// 頭の位置（括弧の外）
fn head(t: &str) -> Option<(usize, &'static str, bool)> {
    let ats = outside(t, |c| c == '@');
    ats.iter().find_map(|(k, _)| HEADS.iter().find(|h| t[*k..].starts_with(h.0)).map(|h| (*k, h.0, h.1)))
}

/// `(x∈X)` の、動く文字と範囲の名前
fn over(t: &str) -> Option<(String, String)> {
    let t: String = t.chars().filter(|c| !c.is_whitespace()).collect();
    let word = |s: &str| !s.is_empty() && s.chars().all(char::is_alphanumeric);
    let (v, set) = t.split_once('∈').unwrap_or((&t, &t));
    (word(v) && word(set)).then(|| (v.to_string(), set.to_string()))
}

fn sum(t: &str, names: &[String]) -> Option<Node> {
    let t = bare(t.trim());
    // 項に切る。頭の付いた項の後ろの、動く文字を使う項（$\max_xf(x)+g(x)$ の $g(x)$）は、中身の続き
    let mut cuts: Vec<usize> = Vec::new();
    for (k, _) in outside(t, |c| matches!(c, '+' | '-')) {
        let before = t[..k].trim_end();
        if before.is_empty() || before.ends_with(['+', '-', '*', '/']) {
            continue;
        }
        let from = cuts.last().copied().unwrap_or(0);
        // 直前の頭の動く文字
        let moving = head(&t[from..k]).and_then(|(at, h, _)| {
            let open = from + at + h.len() - 1;
            over(&t[open + 1..open + matching(&t[open..])?])
        });
        let end = outside(&t[k + 1..], |c| matches!(c, '+' | '-')).first().map_or(t.len(), |x| k + 1 + x.0);
        let piece = &t[k + 1..end];
        let inside = moving.is_some_and(|(v, _)| head(piece).is_none() && Scan::new(piece).is_some_and(|s| s.names().contains(&v)));
        if !inside {
            cuts.push(k);
        }
    }
    let mut out = Vec::new();
    let mut from = 0;
    for end in cuts.iter().copied().chain([t.len()]) {
        let piece = t[from..end].trim();
        from = end;
        let (minus, piece) = match piece.strip_prefix('-') {
            Some(p) => (true, p),
            None => (false, piece.strip_prefix('+').unwrap_or(piece)),
        };
        let node = term(piece.trim(), names)?;
        out.push(if minus { Node::Product(Box::new(Node::Num(-Rat::ONE)), Box::new(node)) } else { node });
    }
    Some(if out.len() == 1 { out.pop()? } else { Node::Sum(out) })
}

fn term(t: &str, names: &[String]) -> Option<Node> {
    if t.is_empty() {
        return None;
    }
    let inner = bare(t);
    if inner != t {
        return sum(inner, names);
    }
    if let Some(r) = t.strip_prefix("abs").map(str::trim_start).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) {
        return Some(Node::Abs(Box::new(sum(&r[1..r.len() - 1], names)?)));
    }
    let Some((k, h, most)) = head(t) else {
        return if t.contains('@') { None } else { plain(&crate::parser::parse_with(t, names).ok()?) };
    };
    if k > 0 {
        let factor = t[..k].trim().trim_end_matches('*');
        return Some(Node::Product(Box::new(term(factor.trim(), names)?), Box::new(term(&t[k..], names)?)));
    }
    let end = h.len() - 1 + matching(&t[h.len() - 1..])?;
    let (v, set) = over(&t[h.len()..end])?;
    let body = t[end + 1..].trim();
    // 中身の後ろに、別の頭の付いた因子
    if let Some((j, ..)) = head(body).filter(|x| x.0 > 0) {
        let first = Node::Best(most, set, v, Box::new(sum(&body[..j], names)?));
        return Some(Node::Product(Box::new(first), Box::new(term(&body[j..], names)?)));
    }
    Some(Node::Best(most, set, v, Box::new(sum(body, names)?)))
}

/// 頭の無い式
fn plain(e: &Expr) -> Option<Node> {
    let two = |a: &Expr, b: &Expr| Some((Box::new(plain(a)?), Box::new(plain(b)?)));
    let minus = |n: Box<Node>| Node::Product(Box::new(Node::Num(-Rat::ONE)), n);
    Some(match e {
        Expr::Num(v) => Node::Num(rat_of_literal(*v)?),
        Expr::Apply { name, primes: 0, args } => Node::Value(name.clone(), args.iter().map(|a| if let Expr::Var(v) = a { Some(v.clone()) } else { None }).collect::<Option<_>>()?),
        Expr::Neg(a) => minus(Box::new(plain(a)?)),
        Expr::Bin(BinOp::Add, a, b) => two(a, b).map(|(a, b)| Node::Sum(vec![*a, *b]))?,
        Expr::Bin(BinOp::Sub, a, b) => two(a, b).map(|(a, b)| Node::Sum(vec![*a, minus(b)]))?,
        Expr::Bin(BinOp::Mul, a, b) => two(a, b).map(|(a, b)| Node::Product(a, b))?,
        Expr::Call(Func::Abs, a) => Node::Abs(Box::new(plain(a.first()?)?)),
        _ => return None,
    })
}

/// 和の項: 係数と関数の値、係数（0 でない）の掛かった最大・最小
#[derive(Clone, Debug)]
enum Atom {
    Value(Rat, String, Vec<String>),
    Best(bool, String, String, Vec<Atom>),
}

/// 関数の値と最大・最小の 1 次式に（最大・最小の前の数は中へ。負の数は最大と最小を入れ替える）。定数は引数の無い `1`
fn atoms(n: &Node, by: &Rat) -> Option<Vec<Atom>> {
    if *by == Rat::ZERO {
        return Some(Vec::new());
    }
    Some(match n {
        Node::Num(k) => vec![Atom::Value(k.clone() * by.clone(), "1".into(), Vec::new())],
        Node::Value(f, a) => vec![Atom::Value(by.clone(), f.clone(), a.clone())],
        Node::Best(most, set, v, body) => vec![Atom::Best(*most == (*by > Rat::ZERO), set.clone(), v.clone(), atoms(body, by)?)],
        Node::Sum(v) => v.iter().map(|x| atoms(x, by)).collect::<Option<Vec<_>>>()?.concat(),
        Node::Product(a, b) => match (number(a), number(b)) {
            (Some(k), _) => atoms(b, &(k * by.clone()))?,
            (_, Some(k)) => atoms(a, &(k * by.clone()))?,
            _ => return None,
        },
        Node::Abs(_) => return None,
    })
}

fn number(n: &Node) -> Option<Rat> {
    match n {
        Node::Num(k) => Some(k.clone()),
        Node::Product(a, b) => Some(number(a)? * number(b)?),
        _ => None,
    }
}

fn put(v: &[Atom], x: &str, by: &str) -> Vec<Atom> {
    v.iter()
        .map(|a| match a {
            Atom::Value(k, f, args) => Atom::Value(k.clone(), f.clone(), args.iter().map(|a| if a == x { by.to_string() } else { a.clone() }).collect()),
            Atom::Best(m, s, v, body) => Atom::Best(*m, s.clone(), v.clone(), if v == x { body.clone() } else { put(body, x, by) }),
        })
        .collect()
}

/// 最大・最小の定義だけから $\sum a\le0$ が出るか。`points` は、範囲ごとの、取ってある点
fn below(a: &[Atom], points: &[(String, String)]) -> bool {
    let without = |k: usize, body: Vec<Atom>| -> Vec<Atom> { a.iter().enumerate().filter(|x| x.0 != k).map(|x| x.1.clone()).chain(body).collect() };
    // 最大は、どの点でも
    if let Some((k, Atom::Best(_, set, v, body))) = a.iter().enumerate().find(|x| matches!(x.1, Atom::Best(true, ..))) {
        let c = format!("#{}", points.len());
        let next = without(k, put(body, v, &c));
        let points: Vec<(String, String)> = points.iter().cloned().chain([(set.clone(), c)]).collect();
        return below(&next, &points);
    }
    // 最小は、ある点で
    let least: Vec<(usize, &String, &String, &Vec<Atom>)> = a.iter().enumerate().filter_map(|(k, x)| if let Atom::Best(false, s, v, b) = x { Some((k, s, v, b)) } else { None }).collect();
    if let Some((_, set, ..)) = least.iter().find(|x| !points.iter().any(|p| p.0 == *x.1)) {
        // 範囲は空でない
        let c = format!("#{}", points.len());
        let points: Vec<(String, String)> = points.iter().cloned().chain([((*set).clone(), c)]).collect();
        return below(a, &points);
    }
    if !least.is_empty() {
        return least.iter().any(|(k, set, v, body)| points.iter().filter(|p| p.0 == **set).any(|p| below(&without(*k, put(body, v, &p.1)), points)));
    }
    let mut total: BTreeMap<(String, Vec<String>), Rat> = BTreeMap::new();
    for x in a {
        let Atom::Value(k, f, args) = x else { return false };
        let now = total.entry((f.clone(), args.clone())).or_insert(Rat::ZERO);
        *now = now.clone() + k.clone();
    }
    total.iter().all(|((f, _), k)| *k == Rat::ZERO || f == "1" && *k < Rat::ZERO)
}

/// 2 つの点 0・1 の上の値
fn value(n: &Node, at: &[(String, usize)], table: &dyn Fn(&str, usize) -> i64) -> Option<Rat> {
    let go = |n: &Node| value(n, at, table);
    Some(match n {
        Node::Num(k) => k.clone(),
        Node::Value(f, args) => {
            let mut code = 0;
            for a in args {
                code = code * 2 + at.iter().rev().find(|x| x.0 == *a)?.1;
            }
            table(f, code).into()
        }
        Node::Best(most, _, v, body) => {
            let one = |p: usize| value(body, &at.iter().cloned().chain([(v.clone(), p)]).collect::<Vec<_>>(), table);
            let (a, b) = (one(0)?, one(1)?);
            if (a > b) == *most { a } else { b }
        }
        Node::Sum(v) => v.iter().map(go).collect::<Option<Vec<_>>>()?.into_iter().fold(Rat::ZERO, |s, x| s + x),
        Node::Product(a, b) => go(a)? * go(b)?,
        Node::Abs(a) => {
            let v = go(a)?;
            if v < Rat::ZERO { -v } else { v }
        }
    })
}

/// 使う関数と、引数の数
fn functions(n: &Node, out: &mut BTreeMap<String, usize>) -> Option<()> {
    match n {
        Node::Num(_) => {}
        Node::Value(f, a) => {
            (*out.entry(f.clone()).or_insert(a.len()) == a.len()).then_some(())?;
        }
        Node::Best(.., b) | Node::Abs(b) => functions(b, out)?,
        Node::Sum(v) => v.iter().try_for_each(|x| functions(x, out))?,
        Node::Product(a, b) => {
            functions(a, out)?;
            functions(b, out)?;
        }
    }
    Some(())
}

fn sets(n: &Node, out: &mut Vec<(String, String)>) {
    match n {
        Node::Num(_) | Node::Value(..) => {}
        Node::Best(_, s, v, b) => {
            out.push((s.clone(), v.clone()));
            sets(b, out);
        }
        Node::Abs(b) => sets(b, out),
        Node::Sum(v) => v.iter().for_each(|x| sets(x, out)),
        Node::Product(a, b) => {
            sets(a, out);
            sets(b, out);
        }
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    Ok(guarded(told(t, sheet, notes), t, sheet, &|l| formula(told(l, sheet, &mut Vec::new()))))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !HEADS.iter().any(|h| t.contains(h.0)) || t.contains(['⇒', '⇔', '⟦', '⦃', '∧', '∨', ';', '≠']) {
        return None;
    }
    let text = t.replace('≤', "<=").replace('≥', ">=");
    let cuts = outside(&text, |c| "=<>≠,;⇒⇔∧∨".contains(c));
    let (l, r, sign) = match cuts.as_slice() {
        [(k, '=')] => (&text[..*k], &text[k + 1..], '='),
        [(k, '<'), (j, '=')] if *j == k + 1 => (&text[..*k], &text[k + 2..], '<'),
        [(k, '>'), (j, '=')] if *j == k + 1 => (&text[..*k], &text[k + 2..], '>'),
        _ => return None,
    };
    let usual: Vec<String> = ["f", "g", "h", "F", "G", "L", "J", "u", "phi"].iter().map(|s| (*s).to_string()).filter(|n| !crate::derivatives::taken(sheet, n)).collect();
    let (left, right) = (sum(l, &usual)?, sum(r, &usual)?);
    let mut used = BTreeMap::new();
    functions(&left, &mut used)?;
    let one = used.len();
    let mut other = BTreeMap::new();
    functions(&right, &mut other)?;
    // $\max_xf(x)=3$ は条件
    if sign == '=' && (one == 0 || other.is_empty()) {
        return None;
    }
    for (f, k) in other {
        (*used.entry(f).or_insert(k) == k).then_some(())?;
    }
    (!used.is_empty() && used.keys().all(|f| usual.contains(f))).then_some(())?;
    let mut over = Vec::new();
    sets(&left, &mut over);
    sets(&right, &mut over);
    // 決めてある集合・文字は、ほかの段が読む
    if over.is_empty() || over.iter().any(|(s, v)| crate::derivatives::taken(sheet, s) || sheet.params.contains_key(v)) {
        return None;
    }
    let names = used.keys().map(|f| crate::expand::screen_name(f)).collect::<Vec<_>>().join("・");
    let gap = |a: &Node, b: &Node| -> Option<Vec<Atom>> { Some([atoms(a, &Rat::ONE)?, atoms(b, &-Rat::ONE)?].concat()) };
    let held = |a: &Node, b: &Node| gap(a, b).is_some_and(|g| below(&g, &[]));
    let proved = match sign {
        '<' => held(&left, &right),
        '>' => held(&right, &left),
        _ => held(&left, &right) && held(&right, &left),
    };
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    let note = format!("{names} は、空でない範囲で最小・最大を取るどの関数でもと読みました");
    if proved {
        notes.push(note);
        return done("成り立つ（真）（最大は「どの点の値以上で、ある点の値」、最小はその逆、という定義だけから出ます）".into());
    }
    // 反例: どの文字も 2 つの点 0・1 だけを動くときの、値の表
    let mut slots: Vec<(String, usize)> = Vec::new();
    for (f, k) in &used {
        slots.extend((0..1usize << (*k).min(4)).map(|c| (f.clone(), c)));
    }
    let values: &[i64] = if slots.len() <= 4 { &[0, 1, 2, -1] } else { &[0, 1] };
    (slots.len() <= 12).then_some(())?;
    for code in 0..values.len().pow(slots.len() as u32) {
        let of = |k: usize| values[code / values.len().pow(k as u32) % values.len()];
        let table = |f: &str, c: usize| slots.iter().position(|s| s.0 == f && s.1 == c).map_or(0, of);
        let (a, b) = (value(&left, &[], &table)?, value(&right, &[], &table)?);
        let broken = match sign {
            '<' => a > b,
            '>' => a < b,
            _ => a != b,
        };
        if broken {
            notes.push(note);
            let point = |f: &str, c: usize| (0..used[f]).rev().map(|j| (c >> j & 1).to_string()).collect::<Vec<_>>().join(", ");
            let shown = slots.iter().enumerate().map(|(k, (f, c))| format!("{}({}) = {}", crate::expand::screen_name(f), point(f, *c), of(k))).collect::<Vec<_>>().join("、");
            return done(format!("成り立たない（偽）。反例: 2 つの点 0・1 の上で {shown} のとき、左辺 {a}・右辺 {b}"));
        }
    }
    None
}
