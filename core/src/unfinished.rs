//! 書き終えていない行・打ち間違えた名前を、図や真偽を答える前に断る（文だけの段。読めている行は変えない）。
//!
//! | 行 | 前 | 今 |
//! |---|---|---|
//! | $\rho_t+(\rho(3-\rho))_x=$ | 右辺が無いまま時間発展の図 | 途中で終わっていると言う |
//! | `f(x =x^2`（かっこが 1 つ無い） | 「性質だけでは決まりません」 | 閉じ括弧が要ると言う |
//! | `{dett}(A)=3`（det の打ち間違い） | 数の文字 dett と読んで「偽」 | dett が決まっていないことと、近い名前 |
//! | $\tau(u+v)=\tau(u)+\tau$（$\tau$ は上の行の関数） | τ = 0 を入れて「偽」 | 引数が無いことを言う |
//!
//! 名前は、決めた行があれば（関数・集合・文・スライダー）見ない。組み込みの名前の 1 字違いで、後ろに引数のあるものだけ

use crate::eval::Params;
use crate::expand::{screen_name, Def};

/// 打ち間違いの相手にする、組み込みの名前（前のものほど先に勧める）
const TARGETS: &[&str] = &[
    "sin", "cos", "tan", "exp", "log", "max", "min", "sqrt", "abs", "det", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan", "gcd", "lcm", "mod", "rank", "dim", "ker", "span", "sign", "floor", "ceil",
    "round", "sec", "csc", "cot", "sech", "csch", "coth", "asin", "acos", "atan", "arsinh", "arcosh", "artanh", "arcsinh", "arccosh", "arctanh", "sinc", "cbrt", "erf", "erfc", "erfi", "gamma", "beta", "zeta", "binomial", "conj", "arg",
    "besselJ", "besselY", "besselI", "besselK", "airyAi", "airyBi", "legendreP", "hermiteH", "laguerreL", "chebyshevT", "chebyshevU", "ellipticK", "ellipticE", "lambertW", "polylog", "digamma", "isprime", "totient", "stirling", "primepi", "cantor", "dirac", "heaviside",
    "table", "orbit", "escape", "newton", "converge", "cobweb", "bifurcation", "orbitpoints", "recurrence", "ifs", "lsystem", "menger", "mandelbulb", "partition", "minterms", "maxterms", "hasse", "walsh", "bezier", "spline", "fourier", "taylor", "epicycles",
    "gramschmidt", "eigenvalues", "minpoly", "jordan", "gershgorin", "svd", "lowrank", "network", "schmidt", "powersum", "descent", "fit", "interp", "quantile", "median", "mean", "entropy", "viterbi", "voronoi", "delaunay", "hull", "width", "diam", "conv", "dist",
    "surface", "tube", "tiling", "hangle", "hline", "apollonius", "orthocenter", "centroid", "circumcenter", "incenter", "envelope", "locus", "geodesic", "weierstrass", "amoeba", "places", "detour", "cells", "crit", "diag", "invertible", "nullity", "trace", "area",
];

/// 相手の名前に近いが、計算エンジンか画面の変換が別の意味で使う名前（`tests/unfinished.rs` が、`src/` の中の名前が漏れていないかを見る）
const KNOWN: &[&str] = &[
    "abc", "adj", "aff", "alt", "and", "anf", "angle", "arc", "args", "arr", "atom", "atoms", "aut", "bad", "bdd", "big", "both", "bound", "cell", "chi", "closed", "col", "cols", "comp", "cond", "conds", "cosec", "cost", "cov", "cube", "curl", "cut", "cuts", "def", "deg", "den", "dense", "dep", "der",
    "dft", "dir", "dims", "disc", "div", "divided", "dom", "dot", "dual", "eid", "eig", "end", "ends", "eng", "eps", "eta", "even", "expr", "ext", "fft", "form", "fov", "frame", "free", "full", "fsm", "gen", "gens", "geo", "got", "group", "hint", "hit", "hom", "home", "how", "hypo", "idft", "iint", "ind", "inf", "int",
    "inv", "ket", "key", "kind", "lag", "lan", "len", "lim", "line", "list", "lod", "logs", "long", "low", "main", "maj", "map", "mesh", "mle", "mode", "mon", "ndim", "neg", "next", "not", "null", "odd", "one", "ones", "ord", "osc", "out", "outs", "part", "parts", "pauli", "phi", "pin", "pinv", "place", "plus", "polar", "polygon",
    "pos", "prime", "proj", "psi", "rad", "ran", "range", "raw", "relation", "relations", "res", "rev", "rho", "rim", "ring", "root", "rot", "run", "secs", "sep", "set", "sets", "sgn", "sig", "sing", "size", "src", "std", "sub", "such", "sum", "sup", "supp", "surd", "sure", "sym", "tag", "tap", "tau", "text", "tor", "unif", "unit",
    "val", "var", "vec", "vol", "walks", "widths", "wind", "with", "word", "yes",
];

/// 1 字の足し・消し・変え・隣どうしの入れ替えで同じになるか
fn close(a: &str, b: &str) -> bool {
    let (a, b) = if a.len() > b.len() { (b.as_bytes(), a.as_bytes()) } else { (a.as_bytes(), b.as_bytes()) };
    if a == b || b.len() - a.len() > 1 {
        return false;
    }
    let same = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    if a.len() < b.len() {
        return a[same..] == b[same + 1..];
    }
    a[same + 1..] == b[same + 1..] || same + 1 < a.len() && a[same] == b[same + 1] && a[same + 1] == b[same] && a[same + 2..] == b[same + 2..]
}

/// 打ち間違いらしい名前の、近い組み込みの名前
pub fn nearest(name: &str) -> Option<&'static str> {
    // 2 字の名前は、よく使う関数の字が 1 つ落ちたものだけ
    if let Some((_, t)) = [("cs", "cos"), ("tn", "tan"), ("mx", "max"), ("mn", "min"), ("nl", "ln"), ("lnn", "ln")].into_iter().find(|(n, _)| *n == name) {
        return Some(t);
    }
    if name.len() < 3 || KNOWN.contains(&name) || TARGETS.contains(&name) || name.starts_with(|c: char| c.is_uppercase()) {
        return None;
    }
    // 終わりの字を重ねた maxx・入れ替えた cso は、ほかの 1 字違いより先に
    let twice = |t: &&&str| name.len() == t.len() + 1 && name.starts_with(**t) && name.as_bytes()[t.len()] == t.as_bytes()[t.len() - 1];
    let turned = |t: &&&str| name.len() == t.len() && close(name, t) && { let (mut a, mut b) = (name.as_bytes().to_vec(), t.as_bytes().to_vec()); a.sort_unstable(); b.sort_unstable(); a == b };
    TARGETS.iter().find(twice).or_else(|| TARGETS.iter().find(turned)).or_else(|| TARGETS.iter().find(|t| close(name, t))).copied()
}

/// `{名前}` の次の字から、引数があるか（括弧・番号・文字・行列）
fn applied(rest: &str) -> bool {
    rest.trim_start().starts_with(|c: char| matches!(c, '(' | '_' | '[' | '{' | '⦃') || c.is_alphanumeric())
}

/// 行の頭の `{名前}(a, b) = …`・`{名前}(a) ⇔ …`: その名前を決める行
fn defines(source: &str, name: &str) -> bool {
    let Some(rest) = source.trim_start().strip_prefix(&format!("{{{name}}}")) else { return false };
    let rest = rest.trim_start();
    let Some(inner) = rest.strip_prefix('(') else { return rest.starts_with(['=', ':', '⇔']) };
    let Some(end) = inner.find(')') else { return false };
    let letters = inner[..end].split(',').all(|a| { let a = a.trim(); a.starts_with(char::is_alphabetic) && (a.chars().count() == 1 || a.contains('_')) || a.starts_with('{') });
    letters && inner[end + 1..].trim_start().starts_with(['=', ':', '⇔'])
}

/// 決めた行の無い、組み込みの名前の打ち間違い
fn misspelt(source: &str, params: &Params) -> Option<(String, &'static str)> {
    let mut at = 0;
    while let Some(k) = source[at..].find('{') {
        let from = at + k + 1;
        let Some(len) = source[from..].find('}') else { break };
        at = from;
        let name = &source[from..from + len];
        if !name.bytes().all(|b| b.is_ascii_alphabetic()) || !applied(&source[from + len + 1..]) {
            continue;
        }
        let Some(t) = nearest(name) else { continue };
        let own = params.contains_key(name) || crate::expand::is_defined(name) || crate::expand::names().iter().any(|n| n == name) || crate::expand::seq_def(name).is_some()
            || crate::expand::relation_names().iter().any(|n| n == name) || crate::views::families::is_family(name) || defines(source, name);
        if !own {
            return Some((name.to_string(), t));
        }
    }
    None
}

/// 丸・角の括弧の数が合わないとき、そのわけ。区間 [0,1)・(0,1] は組と見る。]0,1[ の書き方のある行は見ない
fn brackets(source: &str) -> Option<String> {
    if source.contains(['"', '⟦']) {
        return None;
    }
    let mut open: Vec<char> = Vec::new();
    for c in source.chars() {
        match c {
            '(' | '[' | '⦃' => open.push(c),
            ')' | ']' | '⦄' => match open.pop() {
                None if c == ']' => return None,
                None => return Some(format!("「{}」が無いのに、閉じる「{}」があります", if c == ')' { '(' } else { '{' }, if c == ')' { ')' } else { '}' })),
                _ => {}
            },
            _ => {}
        }
    }
    let shut = match open.last()? {
        '(' => ')',
        '[' => return None,
        _ => '}',
    };
    Some(format!("閉じ括弧 '{shut}' が必要です"))
}

/// 読む前に断る行なら、そのわけ
pub(crate) fn refused(source: &str, params: &Params) -> Option<String> {
    let s = source.trim_end();
    if s.chars().nth(1).is_some() && s.ends_with(['=', '∈', '∉', '≤', '≥', '≠']) {
        return Some("式が途中で終わっています".into());
    }
    if let Some(why) = brackets(s) {
        return Some(why);
    }
    let (name, near) = misspelt(s, params)?;
    // 頭の文は、画面がボタン（定義の行を足す）に使う
    Some(format!("変数 '{name}' はここでは使えません（{near} の書き間違いなら直してください。自分で決める名前なら、{name}(x) = … の行を足してください）"))
}

/// 反例に「τ = 0」と書いた答えの τ が、決めた関数なら、引数が無いという誤り
pub(crate) fn bare_function(source: &str, kind: &str) -> Option<String> {
    let given = kind.strip_prefix("成り立たない（偽）")?.split_once("反例: ")?.1;
    let defs = crate::expand::current_defs();
    given.split(['、', ',']).filter_map(|p| p.split_once(" = ")).find_map(|(n, v)| {
        let n = n.trim();
        let number = v.trim_start().starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '−'));
        let name = crate::expand::names().into_iter().find(|k| screen_name(k) == n && matches!(defs.get(k), Some(Def::Function { .. })))?;
        let own = crate::views::written(&name);
        let own = own.trim();
        (number && source.contains(&format!("{own}("))).then(|| format!("{n} は関数です。{n}(x) のように引数を書いてください"))
    })
}
