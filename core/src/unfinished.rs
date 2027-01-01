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
use crate::expand::screen_name;

/// 打ち間違いの相手にする、組み込みの名前（前のものほど先に勧める）
const TARGETS: &[&str] = &[
    "sin", "cos", "tan", "exp", "log", "max", "min", "sqrt", "abs", "det", "sinh", "cosh", "tanh", "arcsin", "arccos", "arctan", "gcd", "lcm", "mod", "rank", "dim", "ker", "span", "sign", "floor", "ceil",
    "round", "sec", "csc", "cot", "sech", "csch", "coth", "asin", "acos", "atan", "arsinh", "arcosh", "artanh", "arcsinh", "arccosh", "arctanh", "sinc", "cbrt", "erf", "erfc", "erfi", "gamma", "beta", "zeta", "binomial", "conj", "arg",
    "besselJ", "besselY", "besselI", "besselK", "airyAi", "airyBi", "legendreP", "hermiteH", "laguerreL", "chebyshevT", "chebyshevU", "ellipticK", "ellipticE", "lambertW", "polylog", "digamma", "isprime", "totient", "stirling", "primepi", "cantor", "dirac", "heaviside",
    "table", "orbit", "escape", "newton", "converge", "cobweb", "bifurcation", "orbitpoints", "recurrence", "ifs", "lsystem", "menger", "mandelbulb", "partition", "minterms", "maxterms", "hasse", "walsh", "bezier", "spline", "fourier", "taylor", "epicycles",
    "gramschmidt", "eig", "bdd", "eigenvalues", "minpoly", "jordan", "gershgorin", "svd", "lowrank", "network", "schmidt", "powersum", "descent", "fit", "interp", "quantile", "median", "mean", "entropy", "viterbi", "voronoi", "delaunay", "hull", "width", "diam", "conv", "dist",
    "surface", "tube", "tiling", "hangle", "hline", "apollonius", "orthocenter", "centroid", "circumcenter", "incenter", "envelope", "locus", "geodesic", "weierstrass", "amoeba", "places", "detour", "cells", "crit", "diag", "invertible", "nullity", "trace", "area",
];

/// 相手の名前に近いが、計算エンジンか画面の変換が別の意味で使う名前（`tests/unfinished.rs` が、`src/` の中の名前が漏れていないかを見る）
const KNOWN: &[&str] = &[
    "abc", "adj", "aff", "alt", "and", "anf", "angle", "arc", "args", "arr", "atom", "atoms", "aut", "bad", "bdd", "big", "both", "bound", "cell", "chi", "closed", "col", "cols", "comp", "cond", "conds", "cosec", "cost", "cov", "cube", "curl", "cut", "cuts", "def", "deg", "den", "dense", "dep", "der",
    "dft", "dir", "dims", "disc", "div", "divided", "dom", "dot", "dual", "eid", "eig", "end", "ends", "eng", "eps", "eta", "even", "expr", "ext", "fft", "form", "found", "fov", "frame", "free", "full", "fsm", "gen", "gens", "geo", "got", "group", "hermite", "hint", "hit", "hom", "home", "how", "hypo", "idft", "iint", "ind", "inf", "int",
    "inv", "ket", "key", "kind", "lag", "lan", "len", "lim", "line", "list", "lod", "logs", "long", "low", "main", "maj", "map", "mesh", "mle", "mode", "mon", "ndim", "neg", "next", "not", "null", "odd", "one", "ones", "ord", "osc", "out", "outs", "part", "parts", "pauli", "phi", "pin", "pinv", "place", "plus", "polar", "polygon",
    "pos", "prime", "proj", "psi", "rad", "ran", "range", "raw", "relation", "relations", "res", "rev", "rho", "rim", "ring", "root", "rot", "rounds", "run", "secs", "sep", "set", "sets", "sgn", "sig", "sing", "size", "src", "std", "sub", "such", "sum", "sup", "supp", "surd", "sure", "sym", "tag", "tap", "tau", "text", "tor", "unif", "unit",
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
    rest.trim_start().starts_with(|c: char| matches!(c, '(' | '_' | '[' | '{' | '⦃' | '⟦') || c.is_alphanumeric())
}

/// 行の頭の `{名前}(a, b) = …`・`{名前}(a) ⇔ …`: その名前を決める行。引数が、一覧 `src` で決めた行列・集合 A なら、値の等式
fn defines(src: &str, source: &str, name: &str) -> bool {
    let Some(rest) = source.trim_start().strip_prefix(&format!("{{{name}}}")) else { return false };
    let rest = rest.trim_start();
    let Some(inner) = rest.strip_prefix('(') else { return rest.starts_with(['=', ':', '⇔']) };
    let Some(end) = inner.find(')') else { return false };
    let letters = inner[..end].split(',').all(|a| { let a = a.trim(); a.starts_with(char::is_alphabetic) && (a.chars().count() == 1 || a.contains('_')) || a.starts_with('{') });
    let given = |a: &str| a.starts_with(|c: char| c.is_ascii_uppercase()) && src.lines().any(|l| l.trim_start().strip_prefix(a).is_some_and(|r| r.trim_start().starts_with('=')));
    letters && !inner[..end].split(',').any(|a| given(a.trim())) && inner[end + 1..].trim_start().starts_with(['=', ':', '⇔'])
}

/// 決めた行の無い、組み込みの名前の打ち間違い
fn misspelt(src: &str, source: &str, params: &Params) -> Option<(String, &'static str)> {
    let mut at = 0;
    while let Some(k) = source[at..].find('{') {
        let from = at + k + 1;
        let Some(len) = source[from..].find('}') else { break };
        at = from;
        let name = &source[from..from + len];
        if !name.bytes().all(|b| b.is_ascii_alphabetic()) || !applied(&source[from + len + 1..]) {
            continue;
        }
        let Some(t) = nearest(name).filter(|_| !crate::views::has(name)) else { continue };
        // cs(u, m) は、ヤコビの楕円関数 cn/sn
        if name == "cs" && (source[from..].split(')').next().is_some_and(|a| a.contains(',')) || source.contains("jacobi")) {
            continue;
        }
        let own = params.contains_key(name) || crate::expand::is_defined(name) || crate::expand::names().iter().any(|n| n == name) || crate::expand::seq_def(name).is_some()
            || crate::expand::relation_names().iter().any(|n| n == name) || crate::views::families::is_family(name) || defines(src, source, name);
        if !own {
            return Some((name.to_string(), t));
        }
    }
    None
}

/// 丸・角の括弧の数が合わないとき、そのわけ。区間 [0,1)・(0,1] は組と見る。]0,1[ の書き方のある行は見ない
fn brackets(source: &str) -> Option<String> {
    // 絶対値・ノルムの開きの印（abs(*）のある行は、字の数が合わない。分布 X∼N(0,1 には、専用の案内がある
    if source.contains(['"', '⟦', '∼']) || source.contains("(*") || source.contains("(* ") {
        return None;
    }
    let mut open: Vec<char> = Vec::new();
    // 位置は、ほかの読みの誤りと同じく、1 から数えた字の番号（閉じ忘れは行の終わり）
    for (k, c) in source.chars().enumerate() {
        match c {
            '(' | '[' | '⦃' => open.push(c),
            ')' | ']' | '⦄' => match open.pop() {
                None if c == ']' => return None,
                None => return Some(format!("「{}」が無いのに、閉じる「{}」があります（{}文字目）", if c == ')' { '(' } else { '{' }, if c == ')' { ')' } else { '}' }, k + 1)),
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
    Some(format!("閉じ括弧 '{shut}' が必要です（{}文字目）", source.chars().count() + 1))
}

/// 読む前に断る行なら、そのわけ
pub(crate) fn refused(source: &str, params: &Params) -> Option<String> {
    crate::depth::check(source).ok()?;
    let s = source.trim_end();
    cut_off(s).or_else(|| brackets(s)).or_else(|| misspelt("", s, params).map(|(name, near)| unknown(&name, near)))
}

/// 等号・不等号・∈ の後ろがまだ無い行
fn cut_off(s: &str) -> Option<String> {
    // 空の分子・分母（画面の空の枠）。定義の行は、使うまで中身を読まないので、ここで
    if s.contains("(()/(") || s.contains(")/())") {
        return Some("ここに値が必要です（分子か分母が空です）".into());
    }
    // 連立の微分方程式 q'=p,p'= には、どの式が足りないかを言う専用の案内がある
    if s.contains('\'') {
        return None;
    }
    (s.chars().nth(1).is_some() && s.ends_with(['=', '∈', '∉', '≤', '≥', '≠'])).then(|| "式が途中で終わっています".into())
}

/// 頭の文は、画面がボタン（定義の行を足す）に使う
fn unknown(name: &str, near: &str) -> String {
    format!("変数 '{name}' はここでは使えません（{near} の書き間違いなら直してください。自分で決める名前なら、{name}(x) = … の行を足してください）")
}

/// ほかの行 `src` もある一覧で、読む前に断る行なら、そのわけ
pub(crate) fn refused_among(src: &str, row: &str, params: &Params) -> Option<String> {
    // 深すぎる行は、その案内が先
    crate::depth::check(row).ok()?;
    let s = row.trim_end();
    if let Some(why) = cut_off(s).or_else(|| brackets(s)).or_else(|| bare_function(src, s)) {
        return Some(why);
    }
    // 決めた名前は、まだ入れていない行の文から見る
    let (name, near) = misspelt(src, s, params)?;
    let head = format!("{{{name}}}");
    (!src.lines().any(|l| l.trim_start().starts_with(&head) && l.trim() != s.trim())).then(|| unknown(&name, near))
}

/// 引数 1 つの関数 τ を決めた行があり、行の中で τ(…) と使っているのに、終わりが「+ τ」で切れている行
fn bare_function(src: &str, row: &str) -> Option<String> {
    let tight = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let row = tight(row);
    src.lines().map(tight).filter(|l| *l != row).find_map(|l| {
        let (name, rest) = l.split_once('(')?;
        // 定数 e・π と同じ字の関数は、後ろに括弧が無ければ定数
        let defined = !name.is_empty() && !matches!(name, "e" | "pi" | "i") && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '{' | '}' | '_')) && rest.split_once('=').is_some_and(|(args, _)| args.ends_with(')'));
        // n(γ,0)=-n の符号は、項をつなぐ記号でない
        let before = row.strip_suffix(name)?;
        let cut = before.ends_with(['+', '-', '−', '·']) && !before[..before.len() - before.chars().next_back()?.len_utf8()].ends_with(['=', '(', ',']);
        (defined && cut && row.contains(&format!("{name}("))).then(|| {
            let n = screen_name(name.trim_matches(['{', '}']));
            format!("{n} は関数です。{n}(x) のように引数を書いてください")
        })
    })
}
