//! 条件・文字の種類を確かめないまま出した「真」「偽」を、「決められません」に直す段。
//!
//! 行を答えに替える段（[`crate::derivatives::ahead`]）が読まない行は、いつもの道が文字を実数と読んで判定する。その答えは、次のときには使えない:
//!
//! | 使えないとき | 例 |
//! |---|---|
//! | 反例が、上の行の条件を満たさない | $a+b+c=0$ の下の $a^3+b^3+c^3=3abc$ に、$a=0.7,\ b=2.2,\ c=0.6$ |
//! | 反例の値では、主張の両辺が違わない・値が無い | $a\ge b$ の下の $\sqrt a\ge\sqrt b$ に、$a=b=-1$ |
//! | 反例の値が、整数の文字に合わない | $a^p\equiv a\pmod p$ に $a=\frac12$ |
//! | 文字が数ではない | $a,b\in G$ の下の $ab=ba$・$P^{-1}AP$・$\lVert AB\rVert$ |
//! | 決めていない関数・作用素を、数の積と読んだ | $\int_{-1}^1f(x)\,dx=0$・$\sigma(-2Y)=-2\sigma(Y)$・$\nabla^2f$ |
//! | 微分する文字と、微分される名前の関係が分からない | $x'=-y$ の下の $\frac d{dt}(x^2-y^2)=0$ |
//! | 記号に、別の意味がある | 論理の上線 $\overline{AB}=\overline A+\overline B$・グラフの次数 $\deg(v)$ |
//!
//! 調べるのは、数を入れて比べる・両辺を同じ式に直すだけの、いつもの道の答え（[`plain`]）だけ。調べ方や条件の使い方を断ってある答え
//! （群・行列・分布・写像のまま調べた行）と、段が答えた行には掛けない。反例が条件に合わないときは、合う反例を少しだけ探し直す

use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};
use std::cell::{Cell, RefCell};

/// いつもの道の答えに付く断り（これだけなら、条件・種類は確かめていない）
const PLAIN_WORDS: [&str; 18] = [
    "ほかの行で決めた数",
    "∀ が省かれて", "のもとで調べました", "どの値でもと読みました", "なら成り立ちます", "両辺を別々に計算した式が同じ", "文字を残した式に直して", "左辺を計算すると", "の今の値で調べました",
    "有限集合なので", "行列では、積の順", "「かつ」の文を", "係数が全部等しい", "値の決まっていない文字のまま計算", "関係しない文字と読みました", "左 ", "log は自然対数", "どの実数でもよいと",
];

/// 数の集合の名前（字句では名前になるもの）
const NUMBERS: [&str; 7] = ["vec_R", "vec_C", "vec_Z", "vec_N", "vec_Q", "vec_P", "vec_H"];

#[derive(Clone)]
struct Given {
    /// 上の行（自分の行を除く）
    lines: Vec<String>,
    /// 書いたままの行
    row: String,
    /// 書き直した後の行
    read: String,
}

thread_local! {
    static GIVEN: RefCell<Option<Given>> = const { RefCell::new(None) };
    /// 条件を調べている間
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// 一覧を入れた後に、書いたままの文を覚える（[`crate::generic::install`]）
pub(crate) fn remember(src: &str, row: Option<&String>, read: Option<&String>) {
    if INSIDE.with(Cell::get) {
        return;
    }
    let given = row.zip(read).filter(|(_, read)| crate::derivatives::answered(read).is_none() || crate::derivatives::told_ahead_of(read).is_empty()).map(|(row, read)| Given {
        lines: src.lines().map(str::trim).filter(|l| !l.is_empty() && *l != row.trim() && !crate::consistent::whole(l)).map(String::from).collect(),
        row: row.trim().into(),
        read: read.clone(),
    });
    GIVEN.with(|g| *g.borrow_mut() = given);
}

/// これから読む行の控え（読む間に、ほかの行の読み込みで消えるので、先に取っておく）
pub(crate) struct Kept(Option<Given>);

pub(crate) fn kept(source: &str) -> Kept {
    Kept(if INSIDE.with(Cell::get) { None } else { GIVEN.with(|g| g.borrow().clone().filter(|g| g.read == source)) })
}

/// 答えの真偽。言い切っていなければ None
fn verdict(kind: &str) -> Option<bool> {
    if kind.starts_with("成り立つ（真）") {
        return Some(true);
    }
    ["成り立たない（偽）", "いつでも成り立つ式ではありません（偽）", "いつでも成り立つ文ではない（偽）"].iter().any(|w| kind.starts_with(w)).then_some(false)
}

/// 文を字句に。$|V|$ の中が集合の個数と読まれて字句の位置が合わない行は、$|\ |$ をただの括弧と見る
fn scan(t: &str) -> Option<Scan> {
    Scan::new(t).or_else(|| Scan::new(&t.replace("abs(", "(")))
}

/// 一覧の 1 行の役目
enum Line {
    /// 名前を決める行: 名前・引数
    Names(String, Vec<String>),
    /// 条件・宣言の行
    Claims,
    /// この段では見ない行
    Other,
}

fn role(line: &str, all: &[String], params: &Params) -> Line {
    if let Some((n, args)) = crate::parser::definition_head(line).or_else(|| crate::parser::definition_head_indexed(line)) {
        return Line::Names(n, args);
    }
    if let Some(n) = crate::generic::left_name(line).filter(|n| crate::parser::assigns(line, n)) {
        return Line::Names(n, Vec::new());
    }
    // 分布・写像・並び・集合・行列・測度・自分で決めた演算の行は、ほかの段が読む
    if line.starts_with("d ") || line.contains(['⋆', '⊛', '∘', '⊕', '⊗', '⊙', '∗', '∧']) || line.contains(['∼', ':', ';', '→', '↦', '…', '⦃', '⟦', '≅', '[', '⟨', '⇔']) || ["@cases", "@dot", "@sum", "@falling"].iter().any(|w| line.contains(w)) {
        return Line::Other;
    }
    // 番号つきの名前: 初めの項を別の行で決めた漸化式・右辺に自分の出ない a_n=… は、定義
    if let Some((head, right)) = line.split_once('=') {
        // 2 段の括弧の定義 (T_a f)(x)=f(x-a)・組を引数に取る N((a,b))=a²+b²
        let called = Scan::new(head).is_some_and(|h| matches!(h.tok(0), Some(Tok::Var(_) | Tok::LParen)));
        // 数の形で決めた写像 σ(a+b√2)=a-b√2・N(a+bi)=a²+b²
        let imaginary = Scan::new(head).is_some_and(|h| h.tok(1) == Some(&Tok::LParen) && (0..h.len_tokens()).any(|k| h.tok(k) == Some(&Tok::Const(crate::parser::Constant::I))));
        let surd = called && head.trim_end().ends_with(')') && (head.contains("sqrt(") || imaginary);
        // ∀ の行で決めた s(n,k) の、初めの値 s(0,0)=1
        let start = crate::generic::left_name(line).is_some_and(|n| all.iter().any(|l| l.starts_with("@forall(") && crate::generic::uses(l, &n)));
        if surd || start || called && (head.contains(")(") || head.contains("((")) {
            return Line::Other;
        }
        let base = Scan::new(head).and_then(|h| {
            let Some(Tok::Var(n)) = h.tok(0) else { return None };
            // 作用素 G(a)_n=(-1)^n a_n
            if h.tok(1) == Some(&Tok::LParen) {
                let end = h.close(1)?;
                return ((2..end).all(|k| matches!(h.tok(k), Some(Tok::Var(_) | Tok::Comma))) && h.tok(end + 1) == Some(&Tok::Sub)).then(|| n.clone());
            }
            if h.tok(1) != Some(&Tok::Sub) {
                return None;
            }
            let open = if h.tok(2) == Some(&Tok::LParen) { 2 } else { return None };
            let mut end = h.close(open)?;
            // 関数の列 f_n(x)=x^n
            if h.tok(end + 1) == Some(&Tok::LParen) {
                end = h.close(end + 1)?;
            }
            (end + 1 == h.len_tokens()).then(|| n.clone())
        });
        if let Some(n) = base {
            let first = |l: &String| {
                let t: String = l.chars().filter(|c| !c.is_whitespace()).collect();
                let rest = t.strip_prefix(&format!("{}_", crate::generic::written(&n)));
                rest.is_some_and(|r| r.trim_start_matches(['(', ')']).trim_start_matches(|c: char| c.is_ascii_digit()).trim_start_matches(')').starts_with('=') && r.starts_with(['(', '0', '1', '2', '3']))
            };
            // 右辺の文字 a（a_n=ar^{n-1}）は、数列 a とは別
            let again = Scan::new(right).is_none_or(|r| r.uses(&n).any(|k| r.tok(k + 1) == Some(&Tok::Sub)) || r.names().iter().any(|m| m.strip_prefix(n.as_str()).is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()))));
            // 初項を同じ行に並べた a_(n+1)=3a_(n),a_1=2
            let listed = right.replace(' ', "").contains(&format!(",{}_", crate::generic::written(&n)));
            if !again || listed || head.contains(")_(") || all.iter().any(first) || (0..4).any(|k| params.contains_key(&format!("{n}{k}"))) {
                return Line::Names(n, Vec::new());
            }
        }
    }
    Line::Claims
}

fn coordinate(n: &str) -> bool {
    matches!(n, "x" | "y" | "z" | "t")
}

/// エンジンが、どれかの行（写像 $f:X\to Y$・微分方程式と初めの値・性質で決めた写像なども）から決めた名前か。
/// ほかの名前を決める行 `z=f(x-y)` の右辺にしか出なければ、決まっていない関数の目印として入れた定義
fn known(n: &str, lines: &[String]) -> bool {
    let base = n.trim_end_matches(|c: char| c.is_ascii_digit());
    let settles = |l: &String| {
        let other = crate::generic::left_name(l).filter(|m| crate::parser::assigns(l, m) || crate::parser::definition_head(l).is_some()).is_some_and(|m| m.trim_end_matches(|c: char| c.is_ascii_digit()) != base);
        (!other || l.contains(':')) && scan(l).map_or_else(|| l.contains(n), |s| s.names().iter().any(|m| m == n || m.trim_end_matches(|c: char| c.is_ascii_digit()) == base))
    };
    if !lines.iter().any(settles) {
        return false;
    }
    let defs = crate::expand::current_defs();
    let base = n.trim_end_matches(|c: char| c.is_ascii_digit());
    [n, base].iter().any(|n| !n.is_empty() && (crate::expand::is_defined(n) || defs.seq(n).is_some() || crate::expand::is_set_name(n)))
}

/// 一覧と行から分かること
struct Facts<'a> {
    given: &'a Given,
    params: &'a Params,
    row: Scan,
    /// 行からたどれる、定義の行の文と、引数の名前
    definitions: Vec<(&'a str, Vec<String>)>,
    /// 行の文字についての、条件・宣言の行
    claims: Vec<&'a str>,
    /// 値も定義も無い文字
    free: Vec<String>,
}

fn facts<'a>(given: &'a Given, params: &'a Params) -> Option<Facts<'a>> {
    let row = scan(&given.row)?;
    let roles: Vec<(&str, Line, Vec<String>)> = given.lines.iter().map(|l| (l.as_str(), role(l, &given.lines, params), scan(&l.replace('⟂', "*")).map_or_else(|| spelled(l), |s| s.names()))).map(|(l, r, n)| (l, r, n.into_iter().filter(|n| n != "e").collect())).collect();
    // もう決まった名前 B の性質の行 B(au+bv,w)=… は、条件でない
    let settled = |l: &str| l.contains('=') && !l.contains("_(") && Scan::new(l).is_some_and(|s| matches!(s.tok(0), Some(Tok::Var(n)) if known(n, &given.lines)));
    let roles: Vec<(&str, Line, Vec<String>)> = roles.into_iter().map(|(l, r, n)| if matches!(r, Line::Claims) && settled(l) { (l, Line::Other, n) } else { (l, r, n) }).collect();
    let defined = |n: &str| roles.iter().any(|r| matches!(&r.1, Line::Names(m, _) if m == n)) || known(n, &given.lines);
    // ∀x・Σ_k の動く文字は、行の中で決まっている
    let bound: Vec<String> = (0..row.len_tokens())
        .filter(|k| matches!(row.tok(*k), Some(Tok::Op(o)) if crate::generic::body::binds(o) && o != "diff") && row.tok(k + 1) == Some(&Tok::LParen))
        .flat_map(|k| (k + 2..row.len_tokens()).map_while(|j| match row.tok(j) {
            Some(Tok::Var(v)) => Some(Some(v.clone())),
            Some(Tok::Comma | Tok::LParen) => Some(None),
            _ => None,
        }).flatten().take(6).collect::<Vec<_>>())
        .chain((1..row.len_tokens()).filter_map(|k| match (row.tok(k - 1), row.tok(k), row.tok(k + 1)) {
            (Some(Tok::Sym('⦃')), Some(Tok::Var(v)), Some(Tok::Sym('∣' | '⊆' | '⊂'))) | (_, Some(Tok::Var(v)), Some(Tok::Sym('∈'))) | (Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::Semi)) => Some(v.clone()),
            _ => None,
        }))
        .collect();
    let mut letters: Vec<String> = row.names().into_iter().filter(|n| !bound.contains(n)).collect();
    let mut used = vec![false; roles.len()];
    while let Some(k) = (0..roles.len()).find(|&k| {
        !used[k]
            && match &roles[k].1 {
                Line::Names(n, _) => letters.contains(n),
                Line::Other => false,
                // x・y・z・t は、どの行にも出る文字なので、それだけの条件のときに見る
                Line::Claims => {
                    let plain = roles[k].2.iter().all(|n| coordinate(n)) || roles[k].0.contains('∈');
                    roles[k].2.iter().any(|n| letters.contains(n) && (plain || !coordinate(n)))
                }
            }
    }) {
        used[k] = true;
        let args: &[String] = if let Line::Names(_, a) = &roles[k].1 { a } else { &[] };
        for n in &roles[k].2 {
            if !letters.contains(n) && !args.contains(n) {
                letters.push(n.clone());
            }
        }
    }
    let free = letters.iter().filter(|n| !defined(n) && !params.contains_key(*n)).cloned().collect();
    let of = |claim: bool| roles.iter().zip(&used).filter(move |(r, u)| **u && matches!(r.1, Line::Claims) == claim).map(|(r, _)| r);
    let definitions = of(false).map(|r| (r.0, if let Line::Names(_, a) = &r.1 { a.clone() } else { Vec::new() })).collect();
    let mut claims: Vec<&str> = of(true).map(|r| r.0).collect();
    if row.names().iter().any(|n| n == "V" || n == "E") {
        claims.extend(given.lines.iter().map(String::as_str).filter(|l| l.contains('は') && (l.contains('木') || l.contains("グラフ"))));
    }
    Some(Facts { given, params, row, definitions, claims, free })
}

/// 字句に分けられない宣言の行（$T$ は木）の、頭の文字
fn spelled(line: &str) -> Vec<String> {
    line.split('は').next().unwrap_or("").split([',', ' ', '、']).map(str::trim).filter(|n| n.chars().count() == 1).map(String::from).collect()
}

/// どこでも後ろに括弧が付き、1 つ以上の引数が裸の文字・数の名前: 関数として書いてある（$k(a+b)=ka+kb$ の k は違う）
fn called(s: &Scan, n: &str) -> bool {
    let at: Vec<usize> = s.uses(n).collect();
    let open = |k: usize| {
        let j = s.after_primes(k);
        (s.tok(j) == Some(&Tok::LParen)).then(|| s.close(j).map(|c| (j, c))).flatten()
    };
    !at.is_empty() && at.iter().all(|k| open(*k).is_some()) && at.iter().filter_map(|k| open(*k)).any(|(j, c)| c == j + 2 && matches!(s.tok(j + 1), Some(Tok::Var(_) | Tok::Num(_))) || s.arguments(j, c).len() > 1)
}

/// 決めていなければ関数と読む名前か: $f$・$g$・$h$ などと、大文字（行列・乱数）を引数に取るギリシャ文字 $\sigma(X)$。
/// $\varphi(n)$・$\mu(n)$ は整数の関数で、いつもの道が知っている
fn function(s: &Scan, n: &str, loose: &dyn Fn(&str) -> bool) -> bool {
    if (n.chars().count() == 1 || matches!(n, "phi" | "psi")) && differentiated(s, n) {
        return true;
    }
    if matches!(n, "f" | "g" | "h" | "F" | "G") {
        return s.uses(n).next().is_some() && s.uses(n).all(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen));
    }
    let capital = |k: usize| s.close(k + 1).is_some_and(|c| (k + 2..c).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if v.len() == 1 && v.starts_with(|c: char| c.is_ascii_uppercase()) && loose(v))));
    called(s, n) && (matches!(n, "u" | "v") || ["sigma", "rho", "mu", "tau", "kappa", "phi", "psi"].contains(&n) && s.uses(n).all(capital))
}

/// $f^{(n)}$・$f'$・$\nabla f$ と書いた名前
fn differentiated(s: &Scan, n: &str) -> bool {
    let found = s.uses(n).any(|k| {
        let raised = s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::LParen) && s.close(k + 3).is_some_and(|c| {
            // a^((m/n)) は累乗。導関数の階数は、関数らしい名前か、後ろに引数があるとき
            s.close(k + 2) == Some(c + 1) && (s.tok(c + 2) == Some(&Tok::LParen) || matches!(n, "f" | "g" | "h" | "u" | "v" | "y" | "F" | "G" | "H" | "phi" | "psi"))
        });
        raised || s.tok(k + 1) == Some(&Tok::Prime) || !matches!(n, "i" | "j" | "k" | "l" | "m" | "n") && k > 0 && matches!(s.tok(k - 1), Some(Tok::Op(o)) if matches!(o.as_str(), "lap" | "grad"))
    });
    found
}

/// 微分の記号 `@diff(v)` の後ろの、微分される部分（括弧のまとまりか、続く字句 1 つ）の字句の範囲
fn bodies(s: &Scan) -> Vec<(String, usize, usize)> {
    (0..s.len_tokens())
        .filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "diff"))
        .filter_map(|k| {
            let end = s.close(k + 1)?;
            let Some(Tok::Var(v)) = s.tok(k + 2) else { return None };
            let call = s.after_primes(end + 1);
            let last = if s.tok(end + 1) == Some(&Tok::LParen) { s.close(end + 1)? } else if s.tok(call) == Some(&Tok::LParen) { s.close(call)? } else { end + 1 };
            (last < s.len_tokens()).then(|| (v.clone(), end + 1, last))
        })
        .collect()
}

impl Facts<'_> {
    fn name(&self, n: &str) -> String {
        crate::expand::screen_name(n)
    }

    fn loose(&self, n: &str) -> bool {
        self.free.iter().any(|f| f == n)
    }

    /// 関数の呼び出し・‖ ‖ を、1 つずつ別の文字と見ても真か（$f(x)+g(x)=g(x)+f(x)$）。動く文字のある行は見ない
    fn whatever(&self, space: &Space) -> bool {
        let s = &self.row;
        let (mut out, mut from, mut seen) = (String::new(), 0, Vec::<String>::new());
        let mut k = 0;
        while k < s.len_tokens() {
            let size = matches!(s.tok(k), Some(Tok::Op(o)) if o == "norm");
            if matches!(s.tok(k), Some(Tok::Op(_))) && !size || s.tok(k) == Some(&Tok::Prime) {
                return false;
            }
            let call = size || matches!(s.tok(k), Some(Tok::Var(n)) if s.tok(k + 1) == Some(&Tok::LParen) && (self.loose(n) && function(s, n, &|n| self.loose(n)) || self.definitions.iter().any(|d| !d.1.is_empty() && crate::generic::left_name(d.0).as_ref() == Some(n))));
            if let Some(end) = call.then(|| s.close(k + 1)).flatten() {
                let text: String = s.chars(s.start(k), s.end(end)).chars().filter(|c| !c.is_whitespace()).collect();
                let at = seen.iter().position(|t| *t == text).unwrap_or_else(|| {
                    seen.push(text);
                    seen.len() - 1
                });
                let Some(letter) = ["a", "b", "c", "d", "p", "q", "s"].into_iter().filter(|n| s.uses(n).next().is_none()).nth(at) else { return false };
                out += &format!("{}({letter})", s.chars(from, s.start(k)));
                from = s.end(end);
                k = end;
            }
            k += 1;
        }
        !seen.is_empty() && self.judge(&(out + &s.chars(from, s.len())), space) == Some(true)
    }

    /// 群・環の元の等式の「真」が、積の順を替えなくても成り立つか。元に、自由群を生成する 2 つの行列 $\begin{pmatrix}1&2\\0&1\end{pmatrix}$・
    /// $\begin{pmatrix}1&0\\2&1\end{pmatrix}$ を入れる: 語の等式は、ここで成り立てばどの群でも成り立つ（3 次までの環の恒等式も同じ）
    fn noncommutative(&self, names: &[String], space: &Space) -> bool {
        const AT: [&str; 2] = ["⟦1,2;0,1⟧", "⟦1,0;2,1⟧"];
        let used: Vec<&String> = names.iter().filter(|n| self.row.uses(n).next().is_some()).collect();
        if used.is_empty() || used.len() > 2 || !self.definitions.is_empty() || self.given.row.contains('@') || self.claims.len() > 1 || self.row.names().iter().any(|n| self.loose(n) && !used.contains(&n)) {
            return false;
        }
        let at: Vec<(String, String)> = used.iter().zip(AT).map(|(n, m)| (n.to_string(), m.to_string())).collect();
        let Some(t) = self.placed(&self.given.row, &at) else { return false };
        // 0a=0 の右辺の 0 は、零行列
        self.judge(&t.replace("=0", "=⟦0,0;0,0⟧"), space) == Some(true)
    }

    /// グラフの頂点の次数を、多項式の次数と読んだ行
    fn degrees(&self, notes: &[String]) -> Option<String> {
        if notes.iter().any(|n| n.contains("から数えました")) || !self.given.read.contains("@deg") {
            return None;
        }
        let deg = (0..self.row.len_tokens()).any(|k| matches!(self.row.tok(k), Some(Tok::Op(o)) if o == "deg"));
        (deg && ["V", "E"].iter().all(|n| self.given.lines.iter().any(|l| crate::parser::assigns(l, n)))).then(|| "deg を、グラフの頂点の次数として計算できませんでした".into())
    }

    /// 数ではない文字のある行: 真とも偽とも言えない理由
    fn kinds(&self, kind: &str, truth: bool, space: &Space) -> Option<String> {
        self.elements(truth, space).or_else(|| self.functions(kind, truth, space)).or_else(|| self.moving())
    }

    /// 決めていない集合・群の元 $a,b\in G$ のある行
    fn elements(&self, truth: bool, space: &Space) -> Option<String> {
        let s = &self.row;
        for l in &self.claims {
            let Some((heads, set)) = l.split_once('∈') else {
                if l.contains('は') {
                    return Some(format!("上の行「{l}」を、この判定では使えません"));
                }
                continue;
            };
            let Some(names) = Scan::new(set).map(|s| s.names()) else { continue };
            let head = Scan::new(heads).map_or(Vec::new(), |s| s.names());
            let unknown = |n: &String| self.loose(n) && (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) || n == "vec_F") && !NUMBERS.contains(&n.as_str());
            let plain = !set.contains(['⦃', '[', '∣', 'ℝ', 'ℂ', 'ℤ', 'ℚ']) && !set.trim_start().starts_with('(');
            if let Some(g) = names.iter().find(|n| unknown(n)).filter(|_| plain && head.iter().any(|h| !s.uses(h).collect::<Vec<_>>().is_empty())) {
                if truth && self.noncommutative(&head, space) {
                    continue;
                }
                let list = head.iter().map(|h| self.name(h)).collect::<Vec<_>>().join("・");
                return Some(format!("{list} は {} の元で、数とは限りません", self.name(g)));
            }
        }
        None
    }

    /// 上の行の文
    fn texts(&self) -> Vec<Scan> {
        self.claims.iter().chain(self.definitions.iter().map(|d| &d.0)).filter_map(|l| Scan::new(l)).collect()
    }

    /// 決めていない関数・作用素・ノルム・相似な行列のある行
    fn functions(&self, kind: &str, truth: bool, space: &Space) -> Option<String> {
        let s = &self.row;
        // 決めていない関数・作用素と、大きさ ‖A‖（A が行列か数か分からない）。呼び出しを 1 つの文字と見ても真なら、そのまま
        // ∇φ・f' のまま調べた「真」は、そのまま（値を入れた反例と、両辺を積と見た恒等式だけが使えない）
        let loose = |n: &str| self.loose(n);
        let constant = |t: &Scan, n: &str| t.uses(n).all(|k| t.close(k + 1).is_some_and(|c| (k + 2..c).all(|j| !matches!(t.tok(j), Some(Tok::Var(_))))));
        // v^2=g(v,v) の g は計量、g([x]) は商の上の写像
        let form = |n: &str| n == "g" && self.given.lines.iter().any(|l| Scan::new(l).is_some_and(|s| s.uses(n).any(|k| s.close(k + 1).is_some_and(|c| matches!(s.arguments(k + 1, c).as_slice(), [a, b] if a == b)))));
        let asked = |t: &Scan, n: &str| !form(n) && !self.given.row.contains("@gauss(") && function(t, n, &loose) && (!truth || (kind.contains("両辺が決まる") || !differentiated(t, n)) && !constant(t, n));
        let names = |t: &Scan| t.names().into_iter().filter(|n| self.loose(n) && !self.definitions.iter().any(|d| d.1.contains(n)) && asked(t, n)).collect::<Vec<_>>();
        let function = names(s).into_iter().chain(self.definitions.iter().filter_map(|d| Scan::new(d.0)).flat_map(|t| names(&t))).next();
        let inside = |t: &Scan, open: usize| t.close(open).is_some_and(|c| {
            let names: Vec<&String> = (open..c).filter_map(|j| if let Some(Tok::Var(v)) = t.tok(j) { Some(v) } else { None }).filter(|v| *v != "T").collect();
            !names.is_empty() && names.iter().all(|v| self.loose(v))
        });
        // κ(A)=‖A‖‖A⁻¹‖ のように、‖ ‖ で決めた名前の呼び出しも
        let measures = |n: &str| self.definitions.iter().any(|d| !d.1.is_empty() && d.0.contains("@norm") && crate::generic::left_name(d.0).as_deref() == Some(n));
        let sized = (0..s.len_tokens()).any(|k| match s.tok(k) {
            Some(Tok::Op(o)) if o == "norm" => inside(s, k + 1),
            Some(Tok::Var(n)) if s.tok(k + 1) == Some(&Tok::LParen) => measures(n) && inside(s, k + 1),
            _ => false,
        });
        if function.is_some() || sized {
            // z=f(x-y) の下の ∂z/∂x は、z を座標と読んで 0 になる
            let bare = bodies(s).iter().any(|(_, from, to)| from == to && matches!(s.tok(*from), Some(Tok::Var(n)) if self.definitions.iter().any(|d| crate::parser::assigns(d.0, n))));
            if truth && !bare && (self.whatever(space) || self.sampled(space).is_some_and(|f| f.0)) {
                return None;
            }
            return Some(match function {
                Some(f) => format!("{} は決めていない関数です。{} を決める行を足すと調べられます", self.name(&f), self.name(&f)),
                None => "‖ ‖ の中の文字が、行列・ベクトル・数のどれか決まりません".into(),
            });
        }
        // 名前だけを書いた ∇²r を、定数の微分と読んだ恒等式
        let field = (0..s.len_tokens()).find_map(|k| match (s.tok(k), s.tok(k + 1)) {
            (Some(Tok::Op(o)), Some(Tok::Var(n))) if matches!(o.as_str(), "lap" | "grad") && self.definitions.iter().any(|d| crate::parser::assigns(d.0, n)) => Some(n.clone()),
            _ => None,
        });
        if let Some(n) = field.filter(|_| kind.contains("両辺が決まる")) {
            return Some(format!("{} の変数を書いていないので、微分できませんでした", self.name(&n)));
        }
        // 相似 P^(-1)AP は行列
        let squeezed = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        let similar = self.free.iter().filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())).find(|p| {
            self.definitions.iter().map(|d| d.0).chain(self.claims.iter().copied()).chain([self.given.row.as_str()]).map(squeezed).any(|t| t.split(&format!("{p}^(-1)")).skip(1).any(|rest| rest.chars().take(3).skip(1).any(|c| p.starts_with(c)) && rest.starts_with(|c: char| c.is_ascii_uppercase() && !p.starts_with(c))))
        });
        if let Some(p) = similar {
            return Some(format!("{} は行列と思われ、積の順を替えられるとは限りません", self.name(p)));
        }
        None
    }

    /// 微分する文字と、微分される名前の関係が書いていない行。書いていない文字を定数と読めば、$\frac{dE}{dt}=0$ はいつも真になる
    fn moving(&self) -> Option<String> {
        let texts = self.texts();
        let all = || [&self.row].into_iter().chain(&texts);
        for s in all() {
            for (v, from, to) in bodies(s) {
                let inner: Vec<String> = (from..=to).filter_map(|k| if let Some(Tok::Var(n)) = s.tok(k) { Some(n.clone()) } else { None }).collect();
                if inner.contains(&v) {
                    continue;
                }
                // ∂f/∂x の f は関数
                if let ([n], true) = (inner.as_slice(), from == to && self.loose(inner.first().map_or("", |n| n)) && !coordinate(&inner[0]) && !inner[0].starts_with("vec_") && !matches!(s.tok(to + 1), Some(Tok::Sub | Tok::LParen))) {
                    return Some(format!("{} は決めていない関数です。{} を決める行を足すと調べられます", self.name(n), self.name(n)));
                }
                // x'=−y・v=h' の行のある文字は、動く
                let moves = |n: &String| all().any(|s| s.uses(n).any(|k| s.tok(k + 1) == Some(&Tok::Prime)));
                let reached = |n: &String| moves(n) || self.definitions.iter().any(|d| crate::parser::assigns(d.0, n) && Scan::new(d.0).is_some_and(|s| s.names().iter().any(|m| m != n && moves(m)) || d.0.contains('\'')));
                if let Some(n) = inner.iter().find(|n| !n.starts_with("vec_") && reached(n)) {
                    return Some(format!("{} は {} の関数ですが、その式を決めていません", self.name(n), self.name(&v)));
                }
            }
        }
        None
    }

    /// 答えの「反例: a = 0.7、b = 2.2 のとき…」の、文字と値の文。読めなければ None
    fn example(&self, kind: &str) -> Option<Vec<(String, String)>> {
        let (_, at) = kind.split_once("反例: ")?;
        // ベクトルの (1, 0, 0) の括弧の外で切る
        let (mut depth, mut parts, mut now) = (0, Vec::new(), String::new());
        for c in at.chars() {
            match c {
                '(' => depth += 1,
                ')' => depth -= 1,
                '（' | '。' => break,
                '、' if depth == 0 => {
                    parts.push(std::mem::take(&mut now));
                    continue;
                }
                _ => {}
            }
            now.push(c);
        }
        parts.push(now);
        let mut out = Vec::new();
        for p in &parts {
            let Some((n, v)) = p.split_once(" = ") else { break };
            let v = v.split(" のとき").next()?.trim().replace('−', "-");
            let name = self.free.iter().find(|f| {
                let shown = self.name(f);
                shown == n.trim() || shown.trim_end_matches('\u{20d7}') == n.trim() || f.strip_prefix("vec_") == Some(n.trim())
            });
            // 番号つきの成分 a_(1,1) は、番号の付いた名前のまま
            let name = name.cloned().unwrap_or_else(|| n.trim().to_string());
            crate::parser::parse(&v).ok()?;
            out.push((name, v));
            if p.contains(" のとき") {
                break;
            }
        }
        (!out.is_empty()).then_some(out)
    }

    /// 文の文字を、値に替えた文
    fn placed(&self, text: &str, at: &[(String, String)]) -> Option<String> {
        let s = Scan::new(text)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(n)) = s.tok(k) else { continue };
            let Some((_, v)) = at.iter().find(|a| a.0 == *n) else { continue };
            // 束縛の文字・関数の名前・番号つきの名前には、値を入れない
            let bound = s.around(k).first().is_some_and(|o| *o > 0 && matches!(s.tok(o - 1), Some(Tok::Op(_))) && k == o + 1);
            if bound || called(&s, n) || s.tok(k + 1) == Some(&Tok::Sub) || s.tok(k + 1) == Some(&Tok::Prime) {
                return None;
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&if v.starts_with('(') { v.clone() } else { format!("({v})") });
            from = s.end(k);
        }
        Some(out + &s.chars(from, s.len()))
    }

    /// 値を入れた文が真か。決まらない・値が無いなら None
    fn holds(&self, text: &str, at: &[(String, String)], space: &Space) -> Option<bool> {
        let t = self.placed(text, at)?;
        if let Some((a, b)) = t.split_once('⟂') {
            return self.judge(&format!("{a}*{b}=0"), space);
        }
        let parts = crate::views::set_of_sets::split(&t, |c| c == ',');
        // a,b>0 のような並びは、後ろの式の関係を、どの文字にも
        let relation = |p: &str| p.find(['=', '<', '>', '≤', '≥', '≠', '∈', '∣', '∤']);
        let mut waiting: Vec<&str> = Vec::new();
        for p in &parts {
            let Some(k) = relation(p) else {
                waiting.push(p);
                continue;
            };
            for h in waiting.drain(..) {
                if !self.judge(&format!("{h}{}", &p[k..]), space)? {
                    return Some(false);
                }
            }
            if !self.judge(p, space)? {
                return Some(false);
            }
        }
        waiting.is_empty().then_some(true)
    }

    fn judge(&self, text: &str, space: &Space) -> Option<bool> {
        crate::expand::isolated(|| {
            let plot = crate::equation::compile_one(text.trim(), self.params, space).ok()?;
            verdict(&crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()))
        })
    }

    /// 「偽」の反例を使えない理由
    fn refuted(&self, kind: &str, space: &Space) -> Option<String> {
        let t = self.given.row.as_str();
        if boolean(t) == Some(true) {
            return Some("数の式としては成り立ちませんが、上線を否定と読むブール代数の等式としては成り立ちます".into());
        }
        if opposite_braces(&self.row) && self.free.iter().any(|n| self.row.uses(n).next().is_some()) {
            return Some("{f, g} が、集合か、ポアソン括弧か決まりません".into());
        }
        // ∂_z = ½(∂_x − i∂_y) は、z = x + iy の関係で決まる
        if kind.contains("。∂_") {
            let by: Vec<&str> = (0..self.row.len_tokens()).filter(|k| matches!(self.row.tok(*k), Some(Tok::Op(o)) if o == "diff")).filter_map(|k| if let Some(Tok::Var(v)) = self.row.tok(k + 2) { Some(v.as_str()) } else { None }).collect();
            return (by.contains(&"z") && (by.contains(&"x") || by.contains(&"y"))).then(|| "z を x・y で表す式（z = x + iy など）を決めていません".into());
        }
        // 1/RC の読み方で真偽が変わる行
        let moving = t.contains('\'') || t.contains("@diff(");
        if moving && self.definitions.iter().any(|d| tight_slash(d.0)) {
            return Some("上の行の / の後ろに並べた文字の、どこまでが分母か決まりません。分数で書いてください".into());
        }
        if kind.contains("上の行を満たす反例") {
            return None;
        }
        let at = self.example(kind);
        let Some(at) = at else {
            // 値の書いていない「偽」: 条件を使ったとは分からない。$r\ne1$ は、等式の両辺の式が違うことを変えない
            let apart = |l: &str| l.contains('≠') && !l.contains(['=', '<', '>', '≤', '≥']) && t.contains('=');
            let open: Vec<&&str> = self.claims.iter().filter(|l| !l.contains('∈') && !l.contains('は') || l.contains("vec_P")).filter(|l| !apart(l)).filter(|l| Scan::new(l).is_some_and(|s| s.names().iter().any(|n| self.loose(n) && !coordinate(n) && self.row.uses(n).next().is_some()))).collect();
            return open.first().map(|l| format!("上の行 {} を使った判定ができません", shown(l)));
        };
        // ∈ ℝ^(2×3) のような、値を入れて調べられない宣言は、いつもの道が読んでいる
        let claims = self.claims.iter().filter(|l| !l.contains('は') && l.split_once('∈').is_none_or(|(_, set)| !set.contains(['^', '×', '⦃', '['])));
        // a∈G の行は、段が行の頭の「どの a∈S_3 でも」に直してあれば、反例もその集合から選んでいる
        let chosen = self.given.read.trim_start().starts_with("@forall(") && !self.given.row.contains("@forall(") || self.given.read.trim_start().starts_with("@group(");
        for l in claims.filter(|l| !(chosen && l.contains('∈') && !l.contains(['=', '<', '>', '≤', '≥', '≠']))) {
            match self.holds(l, &at, space) {
                Some(true) => {}
                Some(false) => return Some(format!("見つけた反例は、上の行 {} を満たしません", shown(l))),
                None => return Some(format!("見つけた反例が、上の行 {} を満たすか確かめられません", shown(l))),
            }
        }
        self.pointless(t, &at, space)
    }

    /// 決めていない関数に、決めた関数（1 変数なら $x^2+x+2$、$\nabla$ のある行と 2 変数なら $x^2+3y+2$）を入れ、ほかの文字に数を入れて読んだ真偽と、入れた値。
    /// 条件の行があれば、その関数が条件を満たすとは限らないので、調べない
    fn sampled(&self, space: &Space) -> Option<(bool, String)> {
        if !self.claims.is_empty() {
            return None;
        }
        let loose = |n: &str| self.loose(n);
        let scans: Vec<Scan> = self.definitions.iter().filter_map(|d| Scan::new(d.0)).collect();
        let all: Vec<&Scan> = [&self.row].into_iter().chain(&scans).collect();
        let field = ["@lap", "@grad"].iter().any(|w| self.given.row.contains(w));
        let args = |n: &str| all.iter().flat_map(|s| s.uses(n).filter_map(|k| {
            let open = s.after_primes(k);
            (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open).map(|c| s.arguments(open, c).len())).flatten()
        }).collect::<Vec<_>>()).max();
        let (mut lines, mut shown, mut text, mut params) = (Vec::new(), Vec::new(), self.given.row.clone(), self.params.clone());
        let mut values = [2.0, 3.0, 5.0].into_iter();
        for n in self.free.iter().filter(|n| all.iter().any(|s| s.uses(n).next().is_some()) && !self.definitions.iter().any(|d| d.1.contains(n))) {
            if all.iter().any(|s| function(s, n, &loose)) {
                let k = lines.len();
                let many = if field { 2 } else { args(n).unwrap_or(1) };
                let (head, body) = match many {
                    1 => ("x", ["x^(2)+x+2", "x^(3)+3x+1"].get(k)?),
                    2 => ("x,y", ["x^(2)+3y+2", "x+y^(2)+1"].get(k)?),
                    _ => return None,
                };
                lines.push(format!("{}({head})={body}", crate::generic::written(n)));
                shown.push(format!("{}({}) = {}", self.name(n), head.replace(',', ", "), body.replace("^(2)", "²").replace("^(3)", "³").replace('+', " + ")));
            } else if matches!(n.as_str(), "n" | "m" | "k") && field {
                text = crate::varieties::order_sums::put(&text, n, "3")?;
                shown.push(format!("{} = 3", self.name(n)));
            } else if n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !coordinate(n) {
                let v = values.next()?;
                params.insert(n.clone(), num_complex::Complex64::new(v, 0.0));
                shown.push(format!("{} = {v}", self.name(n)));
            } else if n.len() == 1 && !coordinate(n) {
                return None;
            }
        }
        if lines.is_empty() {
            return None;
        }
        lines.extend(self.given.lines.iter().cloned());
        let found = crate::expand::isolated(|| {
            let mut own = [text];
            let _defs = crate::generic::install(&lines.join("\n"), &mut own, &params).ok()?;
            let plot = crate::equation::compile_one(&own[0], &params, space).ok()?;
            let kind = crate::expand::notes().iter().fold(crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()), |k, n| k + n);
            match (kind.contains("（偽）") || kind.contains("としては偽"), kind.contains("（真")) {
                (true, false) => Some(false),
                (false, true) => Some(true),
                _ => None,
            }
        });
        // 段ごとの「今の行」の記録を、この行のものに戻す
        let mut own = [self.given.row.clone()];
        crate::expand::isolated(|| drop(crate::generic::install(&self.given.lines.join("\n"), &mut own, self.params)));
        found.map(|v| (v, shown.join("、")))
    }

    /// 矢印・太字の文字を数と読んだ「真」の、平面（外積があれば空間）のベクトルの反例
    fn vectors(&self, space: &Space) -> Option<String> {
        const PLANE: [&str; 4] = ["(1,0)", "(1,2)", "(0,1)", "(-1,1)"];
        const SPACE: [&str; 4] = ["(1,0,0)", "(1,2,0)", "(0,1,1)", "(-1,1,2)"];
        // 外積のある文は、空間のベクトルで
        let places = if self.given.row.contains('×') || self.given.row.contains("@cross") { SPACE } else { PLANE };
        let vector = |n: &String| n.strip_prefix("vec_").is_some_and(|r| r.len() == 1 && r.starts_with(|c: char| c.is_ascii_lowercase()));
        let names: Vec<String> = self.row.names().into_iter().filter(|n| vector(n) && !self.given.lines.iter().any(|l| crate::parser::assigns(l, n))).collect();
        if names.is_empty() || names.len() > 3 || !self.claims.is_empty() {
            return None;
        }
        // 頭の ∀ を外した中身
        let mut t = self.given.row.trim();
        while let Some(rest) = t.strip_prefix("@forall") {
            let close = crate::views::matching(&rest.chars().collect::<Vec<_>>(), 0)?;
            t = rest[rest.char_indices().nth(close + 1)?.0..].trim_start();
        }
        (0..places.len().pow(names.len() as u32)).find_map(|k| {
            let at: Vec<(String, String)> = names.iter().enumerate().map(|(j, n)| (n.clone(), places[k / places.len().pow(j as u32) % places.len()].to_string())).collect();
            (self.holds(t, &at, space) == Some(false)).then(|| format!("成り立たない（偽）。反例: {}", at.iter().map(|(n, v)| format!("{} = {}", self.name(n), v.replace(',', ", "))).collect::<Vec<_>>().join("、")))
        })
    }

    /// 上の行を満たす反例を、近い値で探し直す
    fn another(&self, kind: &str, space: &Space) -> Option<String> {
        let at = self.example(kind)?;
        if self.claims.is_empty() || at.len() > 3 || at.iter().any(|(n, v)| v.contains(['(', 'i']) || !self.loose(n)) || self.claims.iter().any(|l| l.contains(['は', '⟂'])) {
            return None;
        }
        let whole = at.iter().all(|(n, v)| v.trim().parse::<i64>().is_ok() || modular(&self.row, n));
        // ∞ までの和は、収束する値から
        let endless = self.given.row.contains('∞');
        let list: &[&str] = if endless { &["1/2", "1/3", "-1/2", "2", "3", "1"] } else if whole { &["2", "3", "4", "5", "1", "7"] } else { &["2", "1/2", "3", "1", "1/3", "-2"] };
        let most = list.len().pow(at.len() as u32).min(40);
        (0..most).find_map(|k| {
            let now: Vec<(String, String)> = at.iter().enumerate().map(|(j, (n, _))| (n.clone(), list[(k / list.len().pow(j as u32) + usize::from(j > 0) * (k % list.len()) + j) % list.len()].to_string())).collect();
            let fits = self.claims.iter().all(|l| self.holds(l, &now, space) == Some(true)) && self.holds(self.given.row.as_str(), &now, space) == Some(false) && self.pointless(&self.given.row, &now, space).is_none();
            fits.then(|| format!("成り立たない（偽）。反例: {}（上の行を満たす値）", now.iter().map(|(n, v)| format!("{} = {v}", self.name(n))).collect::<Vec<_>>().join("、")))
        })
    }

    /// 反例の値では、主張が違わない・値が無い・整数のはずの文字が整数でない
    fn pointless(&self, t: &str, at: &[(String, String)], space: &Space) -> Option<String> {
        let whole = |v: &str| v.trim().parse::<i64>().is_ok();
        if let Some((n, _)) = at.iter().find(|(n, v)| !whole(v) && self.loose(n) && !t.contains("pi") && modular(&self.row, n)) {
            return Some(format!("見つけた反例の {} は、整数ではありません", self.name(n)));
        }
        // Σ の終わりの番号 log₂n が整数でない
        for (k, end) in (0..self.row.len_tokens()).filter(|k| matches!(self.row.tok(*k), Some(Tok::Op(o)) if matches!(o.as_str(), "sum" | "prod"))).filter_map(|k| Some((k, self.row.close(k + 1)?))) {
            let args = self.row.arguments(k + 1, end);
            let Some(last) = args.get(2).filter(|a| a.contains("log") || a.contains('/') || a.contains("sqrt")) else { continue };
            if self.placed(last, at).is_some_and(|e| e != *last && self.judge(&format!("{e}∈ℤ"), space) != Some(true)) {
                return Some("見つけた反例では、Σ の終わりの番号が整数になりません".into());
            }
        }
        // 根号・対数・分数に、値の無い所がある
        let partial = ["sqrt(", "log", "ln ", "ln(", "/"].iter().any(|w| t.contains(w));
        if !self.claims.is_empty() && partial && self.placed(t, at).is_some() && self.holds(t, at, space) != Some(false) {
            return Some("見つけた反例の値では、両辺の値が決まりません".into());
        }
        None
    }
}

/// 一覧の行を、画面の文に近い形で
fn shown(line: &str) -> String {
    let t = line.replace("vec_", "").replace("@norm", "‖‖").replace(['{', '}'], "");
    format!("「{}」", t.split_whitespace().collect::<Vec<_>>().join(" "))
}

/// 文字 `n` が、法の付いた式・約数・最大公約数の中にあるか
fn modular(s: &Scan, n: &str) -> bool {
    let divides = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Sym('∣' | '∤')))) && !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Sym('⦃'))));
    let found = s.uses(n).any(|k| divides || s.around(k).iter().any(|o| *o > 0 && matches!(s.tok(o - 1), Some(Tok::Func(Func::Mod | Func::Gcd | Func::Lcm)))));
    found
}

/// $-\{g,f\}$: 波括弧の前に負号のある等式
fn opposite_braces(s: &Scan) -> bool {
    (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Minus) && s.tok(k + 1) == Some(&Tok::Sym('⦃'))) && s.tok(0) == Some(&Tok::Sym('⦃'))
}

/// `/` のすぐ後ろに、文字が 2 つ以上並ぶか（$t/RC$）
fn tight_slash(line: &str) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Slash) && matches!(s.tok(k + 1), Some(Tok::Var(_) | Tok::Num(_))) && matches!(s.tok(k + 2), Some(Tok::Var(_))))
}

/// 上線のある、大文字だけの等式 $\overline{AB}=\overline A+\overline B$ を、ブール代数の等式と読んだときの真偽。その形でなければ None
fn boolean(t: &str) -> Option<bool> {
    if !t.contains("conj(") || t.contains(['@', '<', '>', '≤', '≥', '≠', '∈', '⇒', '⇔', ',', '⦃', '⟦', '/']) {
        return None;
    }
    let chains = crate::parser::parse_system_with(t, &[]).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if chain.rels.as_slice() != [Rel::Eq] {
        return None;
    }
    let mut names = Vec::new();
    chain.exprs.iter().for_each(|e| e.collect_vars(&mut names));
    names.sort();
    names.dedup();
    if names.is_empty() || names.len() > 10 || !names.iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase())) {
        return None;
    }
    fn bit(e: &Expr, names: &[String], code: u32) -> Option<bool> {
        let of = |e: &Expr| bit(e, names, code);
        match e {
            Expr::Num(v) if *v == 0.0 || *v == 1.0 => Some(*v == 1.0),
            Expr::Var(n) => Some(code >> names.iter().position(|m| m == n)? & 1 == 1),
            Expr::Bin(BinOp::Add, a, b) => Some(of(a)? | of(b)?),
            Expr::Bin(BinOp::Mul, a, b) => Some(of(a)? & of(b)?),
            Expr::Call(Func::Conj, a) => Some(!of(a.first()?)?),
            _ => None,
        }
    }
    let same = (0..1u32 << names.len()).map(|c| Some(bit(&chain.exprs[0], &names, c)? == bit(&chain.exprs[1], &names, c)?)).collect::<Option<Vec<bool>>>()?;
    Some(same.iter().all(|s| *s))
}

/// いつもの道の、調べ方を断っていない答えか: 真偽の後ろが、反例の値と [`PLAIN_WORDS`] の断りだけ
fn plain(kind: &str, notes: &[String]) -> bool {
    let text = notes.iter().fold(kind.to_string(), |t, n| format!("{t}（{n}）"));
    let Some((_, rest)) = text.split_once("（真）").filter(|p| !p.0.contains('（')).or_else(|| text.split_once("（偽）")) else { return false };
    let (mut depth, mut outside, mut inside) = (0, String::new(), Vec::<String>::new());
    for c in rest.chars() {
        match c {
            '（' => {
                if depth == 0 {
                    inside.push(String::new());
                }
                depth += 1;
            }
            '）' => depth -= 1,
            _ if depth > 0 => inside.last_mut().expect("括弧の中").push(c),
            _ => outside.push(c),
        }
    }
    let known = |t: &String| (PLAIN_WORDS.iter().any(|w| t.contains(w)) || t.ends_with("のとき")) && !t.contains("と書いて調べました") && !t.contains("整数になる");
    let value = |t: &str| {
        let t = t.trim();
        // 反例の値が、数・ベクトル（行列 [[…]]・関数・導関数の記号でない）
        let called = |t: &str| t.char_indices().any(|(k, c)| c == '(' && t[..k].ends_with(char::is_alphabetic));
        // 「左 − 右 = 1」は、どの値でも差が同じ 1 なので、条件によらない
        let numbers = |t: &str| !t.starts_with("左 − 右 = ") && !t.contains(['[', '′', '∂', '…']) && !["のとき 左", "のとき、左 ", "左辺 − 右辺", "なら、"].iter().any(|w| t.contains(w)) && !called(t) && t.contains(" = ") && t.split(" = ").skip(1).all(|v| v.trim_start().starts_with(|c: char| c.is_ascii_digit() || matches!(c, '-' | '−' | '(' | 'i')));
        let sets = t.starts_with(": ") && t.contains("にあって");
        t.is_empty() || sets || t.strip_prefix("反例: ").or_else(|| t.strip_prefix("上の行を満たす反例: ")).is_some_and(numbers) || t.starts_with("両辺が決まるどの") || t.starts_with('(') && t.contains("左 − 右") || t.starts_with("∂_")
    };
    outside.split('。').all(value) && inside.iter().all(known)
}

/// 整数の文字の行: $n\in\mathbb Z$ の下の $12\mid n(n+1)(n+2)$ を 1 つの値だけで調べた「真」と、$17x\equiv1\Leftrightarrow x\equiv38\pmod{43}$ を
/// 実数の $x$ の図と読んだ行は、どの整数でもの文で決め直す
fn over_integers(facts: &Facts, kind: &str, notes: &[String], truth: Option<bool>, space: &Space) -> Option<Result<(bool, String), String>> {
    let t = facts.given.row.as_str();
    let mut heads: Vec<(String, &str)> = Vec::new();
    let chosen = truth == Some(true) && notes.iter().any(|n| n.ends_with("選んだ元の今の値で調べました"));
    let conditioned = truth == Some(false) && !kind.contains("反例") && t.contains("mod(") && facts.claims.iter().any(|l| l.contains("mod("));
    if (chosen || conditioned) && plain(kind, notes) {
        for l in &facts.given.lines {
            let Some((names, set)) = l.split_once('∈') else { continue };
            let set = match set.trim() {
                "ℤ" => "ℤ",
                "ℕ" => "ℕ",
                _ => continue,
            };
            heads.extend(names.split(',').map(str::trim).filter(|n| facts.row.uses(n).next().is_some()).map(|n| (n.to_string(), set)));
        }
    } else if truth.is_none() && t.contains(['⇔', '⇒']) && format!("{kind}{}", notes.concat()).contains("いつでも成り立つ文ではない（偽）") {
        let names = facts.row.names();
        if names.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z") && modular(&facts.row, n)) {
            heads.extend(names.into_iter().map(|n| (n, "ℤ")));
        }
    }
    if heads.is_empty() {
        return None;
    }
    let text = heads.iter().map(|(n, set)| format!("@forall({n}∈{set}) ")).collect::<String>() + &{
        let given: Vec<String> = facts.claims.iter().filter(|l| !l.contains(['∈', 'は'])).map(|l| format!("({l})")).collect();
        if given.is_empty() { format!("({t})") } else { format!("({}⇒({t}))", given.join("∧")) }
    };
    let list = heads.iter().map(|(n, _)| facts.name(n)).collect::<Vec<_>>().join("、");
    // 上の行で選んだ元の名前は、∀ の中でも今の値になるので、使っていない文字に替えて読む
    let mut text = text;
    if chosen || conditioned {
        let all = Scan::new(&text)?.names();
        let mut spare = ["m", "l", "j", "q", "p", "u"].into_iter().filter(|n| !all.iter().any(|a| a == n) && !facts.params.contains_key(*n) && !crate::expand::is_defined(n));
        for (n, _) in &heads {
            text = crate::basis::replaced(&text, n, spare.next()?)?;
        }
    }
    Some(facts.judge(&text, space).map(|v| (v, format!("どの{} {list} でもと読みました", if heads.iter().all(|h| h.1 == "ℕ") { "自然数" } else { "整数" }))).ok_or_else(|| format!("{list} の 1 つの値でだけ確かめました")))
}

/// unnamed_sets の反例は有限個の元を並べたもの。位相の反例では ℝ 自体が位相空間。
/// その反例が満たす宣言だけを除き、個数や開集合などの追加条件は残す。
fn covers_declaration(plot: &Plot, line: &str) -> bool {
    let Plot::Scene(scene) = plot else { return false };
    let Some((names, kind)) = line.split_once('は') else { return false };
    let letter = |s: &str| s.trim().len() == 1 && s.trim().starts_with(|c: char| c.is_ascii_uppercase());
    match kind.trim() {
        "有限集合" => names.split(',').all(letter) && scene.notes.iter().any(|n| n.starts_with("反例: ")),
        "位相空間" => letter(names) && scene.notes.iter().any(|n| n.starts_with("反例（ℝ の部分集合）: ")),
        _ => false,
    }
}

/// 条件・種類を確かめられない「真」「偽」を、「決められません」に
pub(crate) fn settled(read: Result<Plot, String>, kept: Kept, params: &Params, space: &Space) -> Result<Plot, String> {
    let (Some(given), Ok(plot)) = (kept.0, &read) else { return read };
    let kind = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
    let truth = verdict(&kind);
    let notes = crate::expand::notes();
    let region = truth.is_none() && given.row.contains("mod(") && given.row.contains(['⇔', '⇒']);
    // 図のまま、注で「恒等式（真）」「恒等式としては偽」と言った行
    let drawn = truth.is_none() && !region && !matches!(plot, Plot::Scene(_)) && (kind.contains("恒等式") || notes.iter().any(|n| n.contains("恒等式")));
    let sets = truth == Some(false) && matches!(plot, Plot::Scene(s) if s.notes.iter().any(|n| n.contains("どの集合でもよい文字")));
    if truth.is_none() && !region && !drawn || !sets && matches!(plot, Plot::Scene(s) if !s.notes.is_empty()) {
        return read;
    }
    enum Now {
        Drawn(String),
        Said(bool, String),
        Other(String),
        Open(String),
    }
    INSIDE.with(|i| i.set(true));
    let (now, ..) = crate::expand::recorded(|| {
        let facts = facts(&given, params)?;
        if drawn {
            let truth = format!("{kind}{}", notes.concat()).contains("真");
            return facts.elements(truth, space).or_else(|| facts.moving()).map(Now::Drawn);
        }
        // |V|=3 の反例 V=∅ が、上の行（木・部分群・要素の数）を満たすとは限らない
        if sets {
            let l = facts.claims.iter().copied().chain(given.lines.iter().map(String::as_str))
                .filter(|l| !covers_declaration(plot, l))
                .find(|l| l.contains(['は', '≤', '⊴']) || l.contains("abs(") || l.contains("<=")).map(shown)?;
            return Some(Now::Open(format!("上の行 {l} を使った判定ができません")));
        }
        match over_integers(&facts, &kind, &notes, truth, space) {
            Some(Ok((v, note))) => return Some(Now::Said(v, note)),
            Some(Err(why)) => return Some(Now::Open(why)),
            None => {}
        }
        let truth = truth?;
        if let Some(why) = facts.degrees(&notes) {
            return Some(Now::Open(why));
        }
        // 直交行列の反例（軸のまわりの回転）は、AB=BA のような等式の条件を見ていない
        if !truth && kind.contains("軸のまわりの") {
            let l = facts.claims.iter().find(|l| l.contains('=') && !l.contains('∈') && !l.replace(' ', "").ends_with("=I"))?;
            return Some(Now::Open(format!("見つけた反例が、上の行 {} を満たすか確かめられません", shown(l))));
        }
        // 一般の定義の呼び出しを具体化した行は、定義が入っている
        if !plain(&kind, &notes) || given.read.contains(crate::generic::MARK) {
            return None;
        }
        if let Some(why) = facts.kinds(&kind, truth, space) {
            // 決めた関数で確かめ直し、それでも違えば、その関数が反例
            let broken = if truth { None } else { facts.sampled(space).filter(|f| !f.0) };
            return Some(broken.map_or(Now::Open(why), |(_, at)| Now::Other(format!("成り立たない（偽）。反例: {at}"))));
        }
        if truth {
            return facts.vectors(space).map(Now::Other);
        }
        let why = facts.refuted(&kind, space)?;
        Some(facts.another(&kind, space).map_or(Now::Open(why), Now::Other))
    });
    INSIDE.with(|i| i.set(false));
    let Some(now) = now else { return read };
    crate::expand::clear_notes();
    if let Now::Drawn(why) = now {
        // 図は残し、恒等式かどうかの注だけを替える
        notes.iter().filter(|n| !n.contains("恒等式") && !n.contains("関係しない文字")).for_each(|n| crate::expand::add_note(n));
        crate::expand::add_note(&format!("いつも成り立つ式かは決められません: {why}"));
        if kind.contains("恒等式") {
            crate::expand::set_kind(kind.split('（').next().unwrap_or(&kind).to_string());
        }
        return read;
    }
    crate::expand::set_kind(match now {
        Now::Drawn(why) => why,
        Now::Said(v, note) => {
            crate::expand::add_note(&note);
            if v { "成り立つ（真）" } else { "成り立たない（偽）" }.into()
        }
        Now::Other(kind) => kind,
        Now::Open(why) => format!("真か偽か、この方法では決められません（{why}）"),
    });
    Ok(Plot::Multi(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overlines_are_read_as_negations() {
        for (t, want) in [("conj(AB)=conj(A)+conj(B)", Some(true)), ("conj(AB)=conj(A)*conj(B)", Some(false)), ("A+conj(A)=1", Some(true)), ("conj(a+b)=conj(a)+conj(b)", None), ("A+B=B+A", None)] {
            assert_eq!(boolean(t), want, "{t}");
        }
    }

    #[test]
    fn a_called_name_is_a_function() {
        for (t, n, want) in [("f(x)+f(-x)=0", "f", true), ("k(a+b)=ka+kb", "k", false), ("sigma (X+Y)=sigma (X)+sigma (Y)", "sigma", true), ("k(a+b)=k(b+a)", "k", false)] {
            assert_eq!(called(&Scan::new(t).unwrap(), n), want, "{t}");
        }
    }

    #[test]
    fn only_a_bare_answer_is_checked() {
        let none: &[String] = &[];
        for (t, want) in [
            ("成り立たない（偽）。反例: a = 0.7、b = 2.2 のとき、左辺 1.5・右辺 2", true),
            ("成り立つ（真）。両辺が決まるどの a、b でも（両辺を別々に計算した式が同じ）", true),
            ("成り立たない（偽）（左 0、右 3）", true),
            ("成り立つ（真）", true),
            ("成り立たない（偽）。上の行を満たす ω では、決して成り立ちません", false),
            ("成り立つ（真）（定義 グラフのガウス曲率 K で答えます）", false),
            ("成り立たない（偽）。反例: λ = 1（ポアソン分布の式を入れて比べました）", false),
        ] {
            assert_eq!(plain(t, none), want, "{t}");
        }
    }

    #[test]
    fn a_line_names_or_claims() {
        for (t, names) in [("a=3", true), ("f(x)=x^(2)", true), ("f(-x)=f(x)", false), ("a+b=1", false), ("AB=-BA", false)] {
            assert_eq!(matches!(role(t, &[], &Params::new()), Line::Names(..)), names, "{t}");
        }
    }
}
