//! 行で決めていない、教科書で意味の決まった数の名前。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $F_{n+1}F_{n-1}-F_n^2=(-1)^n$・$\gcd(F_m,F_n)=F_{\gcd(m,n)}$（$F_n$ と一緒に使う $L_n$ も） | フィボナッチ数列 $F_0=0,F_1=1$・リュカ数列 $L_0=2,L_1=1$ |
//! | $S(4,2)=7$・$S(n,k)=kS(n-1,k)+S(n-1,k-1)$ | 第 2 種スターリング数（$n$ 個を、空でない $k$ 個の組に分ける数） |
//! | $B_{n+1}=\sum_{k=0}^n\binom nkB_k$・$B_n=\sum_{k=0}^nS(n,k)$ | ベル数 |
//! | $D_n=(n-1)(D_{n-1}+D_{n-2})$・$D_n=nD_{n-1}+(-1)^n$ | 撹乱順列の数 |
//! | $C_{n+1}=\sum_{k=0}^nC_kC_{n-k}$ | カタラン数 |
//! | $p(5)=7$ | 分割数 |
//!
//! その名前の行・スライダーが 1 つでもあれば、読まない。$S$・$B$・$D$・$C$ の漸化式は、これから名前を決める行かもしれないので、
//! その数の漸化式として正しいときだけ答える（違うときは、今までの案内のまま）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::exact::num::Int;
use crate::generic::Scan;
use crate::parser::{parse_formula, BinOp, Expr, Formula, Tok};

/// 読んだ行の文・注・使った名前を知らせる口（[`crate::derivatives::ahead`]）
type Tell<'a> = &'a mut dyn FnMut(&str, String);

const FIBONACCI: &str = "F_(n+2)=F_(n+1)+F_(n), F_0=0, F_1=1";
const LUCAS: &str = "L_(n+2)=L_(n+1)+L_(n), L_0=2, L_1=1";

/// 行の中の、番号つきの名前 `n_(…)` の番号の文
fn indices(row: &str, n: &str) -> Vec<String> {
    let Some(s) = Scan::new(row) else { return Vec::new() };
    (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).filter_map(|k| Some(s.chars(s.start(k + 3), s.start(s.close(k + 2)?)))).collect()
}

/// 名前 `n` を、番号の文字の数列として使っているか（分布関数 $F_X(x)$・多項式の列 $F_n(x)$ は違う）
fn numbered(row: &str, n: &str) -> bool {
    let all = indices(row, n);
    let whole = |t: &String| {
        let t = t.replace("gcd", "").replace("lcm", "");
        t.chars().all(|c| !c.is_alphabetic() || matches!(c, 'i'..='t' | 'd' | 'a' | 'b'))
    };
    let squeezed: String = row.chars().filter(|c| !c.is_whitespace()).collect();
    let applied = ["x", "y", "z", "t", "u", "v", "w"].iter().any(|v| squeezed.match_indices(&format!("){}", format_args!("({v})"))).any(|(k, _)| squeezed[..k].rfind('(').is_some_and(|at| squeezed[..at].ends_with(&format!("{n}_")))));
    // 集合の列 F_{n+2}=F_{n+1}∪(F_n+4) も違う
    !all.is_empty() && all.iter().all(whole) && !applied && !row.contains(['⦃', '⟦', '∪', '∩'])
}

/// 名前 `n` を決めている行・値があるか（`own` は、これから読む行）
fn given(n: &str, lines: &[&str], own: &str, params: &Params) -> bool {
    params.keys().any(|p| p == n || p.strip_prefix(n).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())))
        || lines.iter().filter(|l| l.trim() != own.trim()).any(|l| crate::generic::uses(l, n) || l.contains(&format!("{n}_")) || l.contains(&format!("{n}(")))
}

/// 名前 `n` を決めている行・値があるか
pub(super) fn named(n: &str, sheet: &super::Sheet) -> bool {
    sheet.params.contains_key(n) || sheet.lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| h.trim_start().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with(['_', '(']) && !r.contains("abs"))))
}

/// 分割数（五角数の漸化式）
fn partitions(n: usize) -> Int {
    let mut p = vec![Int::ONE];
    for m in 1..=n {
        let mut v = Int::ZERO;
        for k in 1usize.. {
            let (a, b) = (k * (3 * k - 1) / 2, k * (3 * k + 1) / 2);
            if a > m {
                break;
            }
            let t = p[m - a].clone() + if b <= m { p[m - b].clone() } else { Int::ZERO };
            if k % 2 == 1 { v += t } else { v -= t }
        }
        p.push(v);
    }
    p.swap_remove(n)
}

/// 一覧の行 `src` と、これから読む行 `rows`。足した一覧を返す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params, tell: Tell) -> Option<String> {
    let lines: Vec<&str> = src.lines().collect();
    let mut more: Vec<&str> = Vec::new();
    let mut claims: Vec<String> = Vec::new();
    for row in rows.iter_mut() {
        let t = row.trim().to_string();
        if t.is_empty() || !t.contains(['=', '∣', '<', '>', '≤', '≥', '⇒']) {
            continue;
        }
        // F_{ij}=δ_{ij}+∂u_i/∂x_j の F は、変形勾配のような 2 階のテンソル
        let pair = t.strip_prefix("F_(").and_then(|r| r.split_once(')')).is_some_and(|(n, r)| n.trim().len() == 2 && n.trim().bytes().all(|b| b.is_ascii_lowercase()) && r.trim_start().starts_with('='));
        if !pair && numbered(&t, "F") && !given("F", &lines, &t, params) {
            let lucas = numbered(&t, "L") && !given("L", &lines, &t, params);
            more.push(FIBONACCI);
            if lucas {
                more.push(LUCAS);
            }
            claims.push(t.clone());
            *row = everywhere(&t, params).unwrap_or(t);
            tell(row, format!("F_n はフィボナッチ数列（F_0 = 0、F_1 = 1）{}と読みました", if lucas { "、L_n はリュカ数列（L_0 = 2、L_1 = 1）" } else { "" }));
            continue;
        }
        if let Some((new, note)) = partition(&t, &lines, params).or_else(|| stirling(&t, &lines, params)).or_else(|| counting(&t, &lines, params)) {
            tell(&new, note);
            *row = new;
        }
    }
    if more.is_empty() {
        return None;
    }
    // 定義の形をした文 F_{2n}=… を、F_n の定義とは読まない
    let mut all: Vec<String> = lines.iter().filter(|l| !claims.iter().any(|c| c == l.trim())).map(|l| l.to_string()).collect();
    all.extend(more.iter().map(|m| m.to_string()));
    Some(all.join("\n"))
}

/// 番号の文字を動かす ∀ を補った文
fn everywhere(t: &str, params: &Params) -> Option<String> {
    let f = parse_formula(t, &[]).ok()?;
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.sort();
    free.dedup();
    let bound = super::whole_claims::bound_letters(t);
    free.retain(|n| !params.contains_key(n) && !bound.contains(n));
    if free.is_empty() || !free.iter().all(|n| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q" | "r" | "s" | "t" | "d")) {
        return None;
    }
    // F_{n−2} のある文の n は 2 から（番号は 0 から）
    let low = std::cell::RefCell::new(BTreeMap::<String, i64>::new());
    let _ = f.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|x| {
            if let Expr::Index { index, .. } = x {
                for n in &free {
                    if let Some((1, d)) = crate::judge::index_form(index, n) {
                        let mut low = low.borrow_mut();
                        let old = low.entry(n.clone()).or_insert(1);
                        *old = (*old).max(-d);
                    }
                }
            }
            None
        });
        None
    });
    let low = low.into_inner();
    Some(format!("{}({t})", free.iter().map(|n| match low.get(n) {
        Some(k) if *k > 1 => format!("@forall({n}∈(ℤ∩[{k},∞))) "),
        _ => format!("@forall({n}∈ℕ) "),
    }).collect::<String>()))
}

/// $p(5)=7$: 分割数
fn partition(t: &str, lines: &[&str], params: &Params) -> Option<(String, String)> {
    let s = t.replace(' ', "");
    let (l, r) = s.split_once('=')?;
    let n: usize = l.strip_prefix("p(")?.strip_suffix(')')?.parse().ok().filter(|n| *n <= 3000)?;
    let v: Int = r.parse().ok()?;
    if given("p", lines, t, params) {
        return None;
    }
    let own = partitions(n);
    let kind = if own == v { "成り立つ（真）".to_string() } else { format!("成り立たない（偽）。分割数 p({n}) は {own} です") };
    Some((answer(Answer { kind, latex: String::new() }), "p(n) は分割数（n を正の整数の和に分ける方法の数）と読みました".into()))
}

/// 名前 `n` の、引数が `many` 個の呼び出し `n(a,b)` を、`by` の文に
fn called(t: &str, n: &str, by: &dyn Fn(&[String]) -> String) -> Option<String> {
    let s = Scan::new(t)?;
    let (mut out, mut from, mut hit) = (String::new(), 0, false);
    let mut k = 0;
    while k < s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(k + 1) == Some(&Tok::LParen) {
            let end = s.close(k + 1)?;
            let args = s.arguments(k + 1, end);
            if args.len() == 2 {
                out += &s.chars(from, s.start(k));
                out += &by(&args);
                from = s.end(end);
                hit = true;
                k = end;
            }
        }
        k += 1;
    }
    hit.then(|| out + &s.chars(from, s.len()))
}

/// $S(n,k)$: 第 2 種スターリング数
fn stirling(t: &str, lines: &[&str], params: &Params) -> Option<(String, String)> {
    if !t.contains("S(") || given("S", lines, t, params) || t.contains(['⦃', '⟦', '∈']) {
        return None;
    }
    // 曲面 S(u,v)=(…)・自作の関数 S(a,b)=a+b を決める行は、スターリング数ではない（S(n,k)=kS(n−1,k)+… は漸化式）
    let head: String = t.split('=').next().unwrap_or("").chars().filter(|c| !c.is_whitespace()).collect();
    if let Some([a, b]) = head.strip_prefix("S(").and_then(|h| h.strip_suffix(')')).map(|h| h.split(',').collect::<Vec<_>>()).as_deref() {
        let letter = |n: &str| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_alphabetic());
        if letter(a) && letter(b) && a != b && !(matches!(*a, "m" | "n") && matches!(*b, "j" | "k" | "m" | "r")) {
            return None;
        }
    }
    // 組の数が数なら、累乗の式に: S(n,2) = (2^n − 2)/2
    let powers = |n: &str, k: &str| -> Option<String> {
        let k: i64 = k.trim().parse().ok().filter(|k| (1..=8).contains(k))?;
        Scan::new(n).filter(|s| !s.names().is_empty())?;
        let (mut all, mut choose) = (Vec::new(), 1i64);
        for j in (1..=k).rev() {
            // (−1)^{k−j} C(k, j) j^n
            all.push(format!("({})*{j}^({n})", if (k - j) % 2 == 0 { choose } else { -choose }));
            choose = choose * j / (k - j + 1);
        }
        Some(format!("(({})/({}))", all.join("+"), (1..=k).product::<i64>()))
    };
    // 組の数が n に近ければ、二項係数の式に: S(n, n−1) = C(n, 2)、S(n, n−2) = C(n, 3) + 3C(n, 4)
    let near = |n: &str, k: &str| -> Option<String> {
        let (n, k) = (n.replace(' ', ""), k.replace(' ', ""));
        match k.strip_prefix(n.as_str()).filter(|_| n.chars().all(char::is_alphabetic))? {
            "-1" => Some(format!(" nCr({n},2)")),
            "-2" => Some(format!("( nCr({n},3)+3 nCr({n},4))")),
            _ => None,
        }
    };
    let new = called(t, "S", &|a| powers(&a[0], &a[1]).or_else(|| near(&a[0], &a[1])).unwrap_or_else(|| format!(" stirling({},{})", a[0], a[1])))?;
    let note = "S(n, k) は第 2 種スターリング数（n 個を、空でない k 個の組に分ける方法の数）と読みました".to_string();
    let new = bell(&new, t, lines, params).unwrap_or(new);
    let Some(whole) = everywhere(&new, params) else {
        // 数だけの行 S(4,2)=7
        return Some((new, note));
    };
    let f = parse_formula(&whole, &[]).ok()?;
    let truth = |t: bool| answer(Answer { kind: if t { "成り立つ（真）。どの番号でも" } else { "" }.into(), latex: String::new() });
    // 両辺が、文字の名前だけ違う同じ式
    if let Formula::Chain(c) = parse_formula(&new, &[]).ok()? {
        if c.exprs.windows(2).all(|w| alike(&w[0], &w[1])) && c.rels.iter().all(|r| *r == crate::parser::Rel::Eq) {
            return Some((truth(true), note));
        }
    }
    if crate::judge::refuted_small(&f, params) {
        return None;
    }
    let (true, _) = crate::expand::isolated(|| crate::judge::known(&f, params))? else { return None };
    Some((truth(true), note))
}

/// $B_n$ を $\sum_kS(n,k)$ に（`own` は、書いてある行）
fn bell(t: &str, own: &str, lines: &[&str], params: &Params) -> Option<String> {
    if given("B", lines, own, params) {
        return None;
    }
    let s = Scan::new(t)?;
    let (mut out, mut from, mut hit) = (String::new(), 0, false);
    for k in 0..s.len_tokens() {
        if matches!(s.tok(k), Some(Tok::Var(v)) if v == "B") && s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
            let end = s.close(k + 2)?;
            let n = s.chars(s.start(k + 3), s.start(end));
            out += &format!("{}(@sum(j,0,{n}) stirling({n},j))", s.chars(from, s.start(k)));
            from = s.end(end);
            hit = true;
        }
    }
    hit.then(|| out + &s.chars(from, s.len()))
}

/// 数の決まった数列と、その漸化式（どれも、数え方から直に出るもの）
struct Known {
    name: &'static str,
    note: &'static str,
    /// 番号 0 からの値
    first: &'static [i64],
    /// 名前 X の漸化式
    rules: &'static [&'static str],
}

const COUNTS: &[Known] = &[
    Known { name: "B", note: "B_n はベル数（n 個を、空でない組に分ける方法の数）と読みました", first: &[1, 1, 2, 5, 15, 52, 203, 877], rules: &["X_(n+1)=@sum(k,0,n) nCr(n,k) X_(k)", "X_(n+1)=@sum(k,0,n) nCr(n,k) X_(n-k)"] },
    Known {
        name: "D",
        note: "D_n は撹乱順列の数（どの番号も自分の所に来ない並べ方の数）と読みました",
        first: &[1, 0, 1, 2, 9, 44, 265, 1854],
        rules: &["X_(n)=(n-1)(X_(n-1)+X_(n-2))", "X_(n)=nX_(n-1)+(-1)^(n)", "X_(n)=n! @sum(k,0,n) (((-1)^(k))/(k!))", "n!=@sum(k,0,n) nCr(n,k) X_(k)", "n!=@sum(k,0,n) nCr(n,k) X_(n-k)"],
    },
    Known { name: "C", note: "C_n はカタラン数と読みました", first: &[1, 1, 2, 5, 14, 42, 132, 429], rules: &["X_(n+1)=@sum(k,0,n) X_(k)X_(n-k)", "X_(n)=((1)/(n+1)) nCr(2n,n)", "X_(n)=nCr(2n,n)-nCr(2n,n+1)", "(n+2)X_(n+1)=(4n+2)X_(n)"] },
];

/// 和・積のある 2 つの式が、動く文字の名前と項の順のほかは同じ式か
pub(crate) fn alike(a: &Expr, b: &Expr) -> bool {
    let mut free = Vec::new();
    [a, b].into_iter().for_each(|e| e.collect_vars(&mut free));
    let own: BTreeMap<String, String> = free.into_iter().map(|n| (n.clone(), n)).collect_tree();
    matches!((shape(a, &own, 0), shape(b, &own, 0)), (Some(p), Some(q)) if p == q)
}

/// 式の、順序と番号のずれによらない形: 番号の 1 次式は値で、和と積は並べ替えて書く。番号の文字は `put` で名前を替える
fn shape(e: &Expr, put: &BTreeMap<String, String>, depth: usize) -> Option<String> {
    let poly = crate::textbook::chance::poly::read(e, &|n| put.get(n).map(|m| crate::textbook::chance::poly::Frac::of(crate::textbook::chance::poly::Poly::var(m))));
    if let Some(p) = poly.filter(|p| p.1.letters().is_empty()) {
        let c = p.1 .0.values().next()?.clone();
        return Some(format!("{:?}", p.0.scale(&(crate::exact::num::Rat::ONE / c)).0));
    }
    fn parts<'a>(e: &'a Expr, op: BinOp, out: &mut Vec<&'a Expr>) {
        match e {
            Expr::Bin(o, a, b) if *o == op => {
                parts(a, op, out);
                parts(b, op, out);
            }
            e => out.push(e),
        }
    }
    Some(match e {
        Expr::Bin(op @ (BinOp::Add | BinOp::Mul), ..) => {
            let mut v = Vec::new();
            parts(e, *op, &mut v);
            // 番号の式の因数 2(2n + 1) は、1 つの因数に
            let plain = |e: &Expr| crate::textbook::chance::poly::read(e, &|n| put.get(n).map(|m| crate::textbook::chance::poly::Frac::of(crate::textbook::chance::poly::Poly::var(m)))).is_some_and(|p| p.1.letters().is_empty());
            let (numbers, rest): (Vec<&Expr>, Vec<&Expr>) = v.iter().partition(|e| *op == BinOp::Mul && plain(e));
            if numbers.len() > 1 {
                let number = numbers.into_iter().cloned().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)))?;
                let mut v: Vec<String> = rest.into_iter().map(|e| shape(e, put, depth)).collect::<Option<_>>()?;
                v.push(shape(&number, put, depth)?);
                v.sort();
                return Some(format!("{op:?}({})", v.join(",")));
            }
            let mut v: Vec<String> = v.into_iter().map(|e| shape(e, put, depth)).collect::<Option<_>>()?;
            v.sort();
            format!("{op:?}({})", v.join(","))
        }
        Expr::Bin(op, a, b) => format!("{op:?}({},{})", shape(a, put, depth)?, shape(b, put, depth)?),
        Expr::Neg(a) => format!("Neg({})", shape(a, put, depth)?),
        Expr::Index { name, index } => format!("{name}[{}]", shape(index, put, depth)?),
        Expr::Call(f, v) => format!("{f:?}({})", v.iter().map(|e| shape(e, put, depth)).collect::<Option<Vec<_>>>()?.join(",")),
        Expr::Binder { op, var, args, body } => {
            let args = args.iter().map(|e| shape(e, put, depth)).collect::<Option<Vec<_>>>()?.join(",");
            let mut put = put.clone();
            put.insert(var.clone(), format!("#{depth}"));
            format!("{op}({args};{})", shape(body, &put, depth + 1)?)
        }
        _ => return None,
    })
}

/// 等式の両辺
fn sides(t: &str) -> Option<(Expr, Expr)> {
    let Formula::Chain(c) = parse_formula(t, &[]).ok()? else { return None };
    let [a, b] = c.exprs.as_slice() else { return None };
    (c.rels == [crate::parser::Rel::Eq]).then(|| (a.clone(), b.clone()))
}

/// $B_n$・$D_n$・$C_n$ の漸化式
fn counting(t: &str, lines: &[&str], params: &Params) -> Option<(String, String)> {
    let known = COUNTS.iter().find(|k| !indices(t, k.name).is_empty())?;
    if given(known.name, lines, t, params) {
        return None;
    }
    let (a, b) = sides(t)?;
    let mut free = Vec::new();
    [&a, &b].into_iter().for_each(|e| e.collect_vars(&mut free));
    free.sort();
    free.dedup();
    let [n] = free.as_slice() else { return None };
    let hit = follows(known, known.name, n, &a, &b)?;
    let values: Vec<String> = known.first.iter().take(6).map(ToString::to_string).collect();
    hit.then(|| (answer(Answer { kind: format!("成り立つ（真）。{}_n の漸化式です（{}_0 から順に {}、…）", known.name, known.name, values.join("、")), latex: String::new() }), known.note.into()))
}

/// 等式 `a = b`（番号の文字 `n`、数列の名前 `name`）が、`known` の漸化式のどれかと同じ形か
fn follows(known: &Known, name: &str, n: &str, a: &Expr, b: &Expr) -> Option<bool> {
    let own = BTreeMap::from([(n.to_string(), "n".to_string())]);
    let mine = [shape(a, &own, 0)?, shape(b, &own, 0)?];
    Some(known.rules.iter().any(|r| {
        let Some((a, b)) = sides(&r.replace("X_", &format!("{name}_"))) else { return false };
        // 番号を −2〜2 ずらした形とも比べる
        (-2i32..=2).any(|d| {
            let moved = |e: &Expr| e.substitute(&|v| (v == "n").then(|| if d == 0 { Expr::Var("n".into()) } else { Expr::Bin(BinOp::Add, Box::new(Expr::Var("n".into())), Box::new(Expr::Num(f64::from(d)))) }));
            let put = BTreeMap::from([("n".to_string(), "n".to_string())]);
            let (Some(a), Some(b)) = (shape(&moved(&a), &put, 0), shape(&moved(&b), &put, 0)) else { return false };
            mine == [a.clone(), b.clone()] || mine == [b, a]
        })
    }))
}

/// 数列 `name` を決める 2 つの等式（左辺・右辺・番号の文字）が、どちらも同じ数（カタラン数など）の漸化式か。初めの番号の値が同じことは、呼ぶ側が見る
pub(crate) fn same_numbers(name: &str, a: (&Expr, &Expr, &str), b: (&Expr, &Expr, &str)) -> bool {
    COUNTS.iter().any(|k| [a, b].iter().all(|(l, r, n)| follows(k, name, n, l, r) == Some(true)))
}
