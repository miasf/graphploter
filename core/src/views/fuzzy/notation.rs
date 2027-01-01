//! 双対 $T^*$・関係の合成 $R\circ_{\max,\min}S$・その定義 $Q_{ij}=\max_k\min(R_{ik},S_{kj})$・含意 $a\Rightarrow_Tb$ の読み。
//!
//! 行を読む前（代数の行を読むより前。`crate::algebra::declare` の頭）に、**定義の文そのもの**へ書き直す。だから曲面・厳密値・∀ の判定・
//! スライダーは、定義を書いた行と同じ道を通る。
//!
//! | 書き方 | 書き直した文 |
//! |---|---|
//! | `T^(∗)(a,b)`・`S=T^(∗)` | `(1-T(1-a,1-b))`・`S(x,y)=1-T(1-x,1-y)` |
//! | `R∘_(max,min)S` | `@relcomp(1,min(relp,relq),R,S)`（[`super::compose`]） |
//! | `Q_(ij)=@choicemax(k)min(R_(ik),S_(kj))` | `Q=@relcomp(…)` |
//! | `a⇒_(T)b`（T は 2 変数の関数） | 添字はそのまま。[`implication`] が $\max\{t\in[0,1]\mid T(a,t)\le b\}$ を T の含意として代数の読み手に渡す |
//!
//! T は、名前でなく「引数 2 つの関数の定義の行があるか」で見分ける。A が行列なら $A^*$ は今までどおり。
//!
//! **共役との見分け**: 引数 2 つの関数の $\psi^*(x,t)$ は、前から共役と読んでいる。双対と読むのは、$S=T^*$ のように引数の無い形（前は誤り）と、
//! 名前が英大文字で始まる関数の $T^*(a,b)$ だけ。式に $i$ か複素数のスライダーが入る関数は、いつも共役。双対と読んだ行には、そう書く（[`reading`]）

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use crate::eval::Params;
use crate::parser::{tokenize, Rel, Tok, Token};
use crate::views::{split_args, unwritten};

/// 用意された 2 変数の演算（と、含意の添字に使うときの中の名前）
const BUILT_IN: [(&str, &str); 5] = [("min", "{Tmin}"), ("max", "{Tmax}"), ("luk", "{Tluk}"), ("gcd", "{Tgcd}"), ("lcm", "{Tlcm}")];

/// 合成の中の 2 つの値の文字（利用者の文字とぶつからない名前）
pub(super) const LEFT: &str = "relp";
pub(super) const RIGHT: &str = "relq";

/// 行 1 つの字句
struct Line {
    chars: Vec<char>,
    toks: Vec<Token>,
}

impl Line {
    fn new(text: &str) -> Option<Line> {
        Some(Line { chars: text.chars().collect(), toks: tokenize(text).ok()? })
    }

    fn tok(&self, k: usize) -> Option<&Tok> {
        self.toks.get(k).map(|t| &t.tok)
    }

    /// 字句 a から b の前までの文
    fn text(&self, a: usize, b: usize) -> String {
        let end = |k: usize| self.toks.get(k).map_or(self.chars.len(), |t| t.pos.min(self.chars.len()));
        // 中身の無い命令 `@choicemax()` では、始まりが終わりより後ろになる
        self.chars.get(end(a)..end(b)).map_or(String::new(), |c| c.iter().collect::<String>().trim().to_string())
    }

    /// 開き括弧の字句に合う閉じ括弧
    fn close(&self, open: usize) -> Option<usize> {
        let mut depth = 0i32;
        for k in open..self.toks.len() {
            match self.toks[k].tok {
                Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Sym('⦃') => depth += 1,
                Tok::RParen | Tok::RBracket | Tok::RMat | Tok::Sym('⦄') => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(k);
                    }
                }
                _ => {}
            }
        }
        None
    }

    /// 閉じ括弧の字句に合う開き括弧
    fn open(&self, close: usize) -> Option<usize> {
        (0..close).rev().find(|k| self.close(*k) == Some(close))
    }

    /// 名前の字句か（`T`・`{luk}`・`min`）
    fn is_name(&self, k: usize) -> bool {
        matches!(self.tok(k), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_)))
    }
}

thread_local! {
    /// 双対と読んだ、これから読む行（書き直した文と、T の名前）
    static DUALS: RefCell<Vec<(String, String)>> = const { RefCell::new(Vec::new()) };
}

/// 行の $T^*$ を双対と読んだなら、その 1 行の説明
pub(super) fn reading(row: &str) -> Option<String> {
    let name = DUALS.with(|d| d.borrow().iter().find(|d| d.0 == row).map(|d| d.1.clone()))?;
    let t = crate::expand::pretty_name(&unwritten(&name));
    Some(format!("{t}* は、双対 1 − {t}(1 − x, 1 − y) と読みました（共役ではない）"))
}

/// 値が複素数になるかもしれない関数の名前: 式に i か複素数のスライダーが、ほかの行をたどっても出てくる
fn complex(lines: &[&str], params: &Params) -> BTreeSet<String> {
    let texts: BTreeMap<String, &str> = lines.iter().filter_map(|l| l.split_once('=')).map(|(a, b)| (unwritten(a.split('(').next().unwrap_or(a)), b)).collect_tree();
    let mut out = BTreeSet::new();
    loop {
        let before = out.len();
        for (n, body) in &texts {
            let Ok(toks) = tokenize(body) else { continue };
            let hit = toks.iter().any(|t| match &t.tok {
                Tok::Const(c) => *c == crate::parser::Constant::I,
                Tok::Var(v) => out.contains(v) || params.get(v).is_some_and(|p| p.im != 0.0),
                _ => false,
            });
            if hit {
                out.insert(n.clone());
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// 式の一覧が決めている、引数 2 つの関数の名前
#[derive(Default)]
struct Binary {
    names: BTreeSet<String>,
    complex: BTreeSet<String>,
}

impl Binary {
    fn read<'a>(lines: impl Iterator<Item = &'a str> + Clone, params: &Params) -> Binary {
        let mut out = BTreeSet::new();
        let name = |t: &str| Some(unwritten(t)).filter(|n| !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') && !params.contains_key(n));
        for l in lines.clone() {
            let Some((left, _)) = l.split_once('=') else { continue };
            let Some((head, args)) = left.trim().strip_suffix(')').and_then(|t| t.split_once('(')) else { continue };
            if head.ends_with('_') || !split_args(args).is_some_and(|a| a.len() == 2 && a.iter().all(|x| name(&x.text).is_some())) {
                continue;
            }
            out.extend(name(head.trim()));
        }
        let all: Vec<&str> = lines.clone().collect();
        let mut out = Binary { names: out, complex: complex(&all, params) };
        // S = T^* も、引数 2 つの関数（増えなくなるまで）
        loop {
            let before = out.names.len();
            for l in lines.clone() {
                if let Some((n, _)) = l.split_once('=').filter(|(_, r)| r.trim().strip_suffix("^(∗)").is_some_and(|t| out.real(t))) {
                    out.names.extend(name(n.trim()));
                }
            }
            if out.names.len() == before {
                return out;
            }
        }
    }

    fn has(&self, text: &str) -> bool {
        let n = unwritten(text);
        self.names.contains(&n) || BUILT_IN.iter().any(|b| b.0 == n)
    }

    /// 双対を考えられる、実数の値の演算か
    fn real(&self, text: &str) -> bool {
        self.has(text) && !self.complex.contains(&unwritten(text))
    }

    /// 引数を付けた $T^*(a,b)$ を、共役でなく双対と読む名前か
    fn capital(&self, text: &str) -> bool {
        let n = unwritten(text);
        BUILT_IN.iter().any(|b| b.0 == n) || n.starts_with(|c: char| c.is_ascii_uppercase()) && n.chars().skip(1).all(|c| c.is_ascii_digit())
    }
}

/// `f(a,b)` の文。用意された演算は、名前に波括弧の要るものだけ付ける
fn call(name: &str, a: &str, b: &str) -> String {
    format!("{name}({a},{b})")
}

/// 1 − a
fn complement(a: &str) -> String {
    let a = a.trim();
    if a.chars().all(char::is_alphanumeric) || a.starts_with('{') && a.ends_with('}') { format!("1-{a}") } else { format!("1-({a})") }
}

/// 一覧の行 `src` とこれから読む行 `rows` の書き方を、定義の文に書き直す。変わらなければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    DUALS.with(|d| d.borrow_mut().clear());
    let all = || src.lines().chain(rows.iter().map(String::as_str)).map(str::trim);
    let maybe = |l: &str| l.contains("^(∗)") || l.contains("∘_(") || l.contains("⇒_(") || l.contains("⇐_(") || summed(l);
    if !all().any(maybe) {
        return None;
    }
    let binary = Binary::read(all().collect::<Vec<_>>().into_iter(), params);
    // 含意を自分で決めた行 `a⇒_(T)b=…` のある T
    let written: Vec<String> = all().filter_map(|l| defined(l.split_once('=')?.0)).collect();
    let one = |l: &str| -> Option<String> {
        let l = l.trim();
        if !maybe(l) {
            return None;
        }
        let mut now = l.to_string();
        if let Some(next) = largest(&now, &binary, &written) {
            now = next;
        }
        for step in [dual, composed, entries, built_in] {
            // 1 行に何度も出てくれば、その数だけ
            while let Some(next) = step(&now, &binary) {
                now = next;
            }
        }
        (now != l).then_some(now)
    };
    let mut changed = false;
    let out: Vec<String> = src
        .lines()
        .map(|l| {
            let new = one(l);
            changed |= new.is_some();
            new.unwrap_or_else(|| l.to_string())
        })
        .collect();
    for (r, new) in rows.iter().map(|r| one(r)).collect::<Vec<_>>().into_iter().enumerate() {
        if let Some(t) = new {
            // どちらに読んだかを、行の説明に書く
            if let Some(name) = Line::new(&rows[r]).and_then(|l| (0..l.toks.len()).find(|&k| l.is_name(k) && l.tok(k + 1) == Some(&Tok::Caret) && matches!(l.tok(k + 3), Some(Tok::Var(v)) if v == "∗") && binary.real(&l.text(k, k + 1))).map(|k| l.text(k, k + 1))) {
                DUALS.with(|d| d.borrow_mut().push((t.trim().to_string(), name)));
            }
            rows[r] = t;
            changed = true;
        }
    }
    changed.then(|| out.join("\n"))
}

/// $\max_k$・$\min_k$ のある行 `Q_(ij)=…` か
fn summed(l: &str) -> bool {
    l.split_once("_(").is_some_and(|(n, _)| n.chars().count() < 16 && !n.contains(['=', '('])) && ["@choicemax(", "@choicemin(", "@choicesup(", "@choiceinf(", "@max(", "@min("].iter().any(|s| l.contains(s))
}

/// 初めの `T^(∗)` を書き直す
fn dual(text: &str, binary: &Binary) -> Option<String> {
    let l = Line::new(text)?;
    let star = |k: usize| l.is_name(k) && l.tok(k + 1) == Some(&Tok::Caret) && l.tok(k + 2) == Some(&Tok::LParen) && matches!(l.tok(k + 3), Some(Tok::Var(v)) if v == "∗") && l.tok(k + 4) == Some(&Tok::RParen);
    let k = (0..l.toks.len()).find(|&k| star(k) && binary.real(&l.text(k, k + 1)) && (l.tok(k + 5) != Some(&Tok::LParen) || binary.capital(&l.text(k, k + 1))))?;
    let name = l.text(k, k + 1);
    let (before, after) = (l.text(0, k), k + 5);
    if l.tok(after) == Some(&Tok::LParen) {
        let end = l.close(after)?;
        let args = split_args(&l.text(after + 1, end))?;
        let [a, b] = args.as_slice() else { return None };
        return Some(format!("{before}(1-{}){}", call(&name, &complement(&a.text), &complement(&b.text)), l.text(end + 1, l.toks.len())));
    }
    let rest = l.text(after, l.toks.len());
    let own = format!("1-{}", call(&name, "1-x", "1-y"));
    let head = before.strip_suffix('=').map(str::trim);
    match head {
        // 行の全体が T^* だけ
        _ if before.is_empty() && rest.is_empty() => Some(own),
        // S = T^*
        Some(n) if rest.is_empty() && !n.contains(['(', '=', ' ', '^']) => Some(if matches!(n, "z") { format!("z={own}") } else { format!("{n}(x,y)={own}") }),
        // 代数の行の演算・関数を渡す引数
        _ if before.ends_with([',', '(']) && rest.starts_with([',', ')', ';']) => Some(format!("{before}(x,y)↦{own}{rest}")),
        _ => None,
    }
}

/// 合成の外と中の演算の文: 外は大きいほう（`max`）か小さいほう（`min`）、中は 2 つの値の式
fn pair(text: &str, binary: &Binary) -> Option<(u8, String)> {
    let parts = split_args(text)?;
    let [outer, inner] = parts.as_slice() else { return None };
    let outer = match unwritten(&outer.text).as_str() {
        "max" | "sup" | "∨" | "@max" | "@supof" => 1,
        "min" | "inf" | "∧" | "@min" | "@infof" => 0,
        _ => return None,
    };
    let (p, q) = (format!("{{{LEFT}}}"), format!("{{{RIGHT}}}"));
    let inner = match inner.text.as_str() {
        "∧" => call("min", &p, &q),
        "∨" => call("max", &p, &q),
        "*" | "·" | "×" => format!("{p}*{q}"),
        n if binary.has(n) => call(n, &p, &q),
        _ => return None,
    };
    Some((outer, inner))
}

/// 初めの `R∘_(max,min)S` を書き直す（左から順に）
fn composed(text: &str, binary: &Binary) -> Option<String> {
    let l = Line::new(text)?;
    let k = (1..l.toks.len()).find(|&k| l.tok(k) == Some(&Tok::Compose) && l.tok(k + 1) == Some(&Tok::Sub))?;
    let end = l.close(k + 2).or_else(|| l.close(k + 1)).filter(|e| *e > k + 1)?;
    let open = if l.tok(k + 2) == Some(&Tok::LParen) { k + 3 } else { k + 2 };
    let (outer, inner) = pair(&l.text(open, end), binary)?;
    // 左の 1 つ: 閉じ括弧ならその開きまで（前に命令の名前か、べきの肩が付いていれば、それも）、ほかは字句 1 つ
    let mut a = k - 1;
    loop {
        if matches!(l.tok(a), Some(Tok::RParen | Tok::RMat)) {
            a = l.open(a)?;
            if a > 0 && matches!(l.tok(a), Some(Tok::LParen)) {
                match l.tok(a - 1) {
                    Some(Tok::Op(_) | Tok::Func(_)) => a -= 1,
                    Some(Tok::Caret) if a > 1 => {
                        a -= 2;
                        continue;
                    }
                    _ => {}
                }
            }
        }
        break;
    }
    // 右の 1 つ
    let mut b = end + 1;
    if matches!(l.tok(b), Some(Tok::Op(_) | Tok::Func(_))) && l.tok(b + 1) == Some(&Tok::LParen) {
        b += 1;
    }
    b = if matches!(l.tok(b), Some(Tok::LParen | Tok::LMat)) { l.close(b)? + 1 } else { b + 1 };
    if l.tok(b) == Some(&Tok::Caret) && l.tok(b + 1) == Some(&Tok::LParen) {
        b = l.close(b + 1)? + 1;
    }
    if b >= l.toks.len() {
        return None;
    }
    Some(format!("{}@relcomp({outer},{inner},{},{}){}", l.text(0, a), l.text(a, k), l.text(end + 1, b), l.text(b, l.toks.len())))
}

/// 名前と添字 2 つ `R_(ik)`・`R_(i,k)`: 名前・添字の文字・後ろの字句。i は字句では虚数単位なので、文で見る
fn entry(l: &Line, k: usize) -> Option<(String, [String; 2], usize)> {
    if !matches!(l.tok(k), Some(Tok::Var(_))) || l.tok(k + 1) != Some(&Tok::Sub) || l.tok(k + 2) != Some(&Tok::LParen) {
        return None;
    }
    let end = l.close(k + 2)?;
    let text = l.text(k + 3, end);
    let parts: Vec<String> = match text.split_once(',') {
        Some((a, b)) => vec![a.trim().into(), b.trim().into()],
        None => text.chars().filter(|c| !c.is_whitespace()).map(String::from).collect(),
    };
    let [a, b] = <[String; 2]>::try_from(parts).ok()?;
    [&a, &b].iter().all(|v| v.chars().count() == 1 && v.chars().all(char::is_alphabetic)).then(|| (l.text(k, k + 1), [a, b], end + 1))
}

/// 番号の範囲 `ℤ∩[1,3]`・`⦃1,2,3⦄` の終わりの番号。1 から順でなければ None
fn upto(range: &str) -> Option<String> {
    let inside = |a: &str, b: &str| range.strip_prefix(a).and_then(|t| t.strip_suffix(b)).and_then(split_args);
    if let Some(v) = inside("ℤ∩[", "]") {
        return (v.len() == 2 && v[0].text == "1").then(|| v[1].text.clone());
    }
    let v = inside("⦃", "⦄")?;
    v.iter().enumerate().all(|(k, a)| a.text == (k + 1).to_string()).then(|| v.len().to_string())
}

/// 合成の定義 `Q_(ij)=@choicemax(k)min(R_(ik),S_(kj))` を、行列の定義 `Q=@relcomp(…)` に。中の式は R_ik と S_kj を 1 回以上使う何でもよい
fn entries(text: &str, _: &Binary) -> Option<String> {
    if !summed(text) {
        return None;
    }
    let l = Line::new(text)?;
    let (name, [i, j], next) = entry(&l, 0)?;
    if l.tok(next) != Some(&Tok::Rel(Rel::Eq)) || i == j {
        return None;
    }
    let outer = match l.tok(next + 1)? {
        Tok::Op(o) => match o.as_str() {
            "choicemax" | "choicesup" | "max" => 1,
            "choicemin" | "choiceinf" | "min" => 0,
            _ => return None,
        },
        _ => return None,
    };
    let open = next + 2;
    let close = l.close(open)?;
    let k = l.text(open + 1, open + 2);
    if [&i, &j].contains(&&k) || k.chars().count() != 1 {
        return None;
    }
    // 番号の範囲（書いてあれば、行列の大きさと合うかを後で見る）
    let range = if open + 2 == close { String::new() } else { format!(",{}", upto(l.text(open + 2, close).trim_start_matches('∈').trim())?) };
    let mut body = String::new();
    let (mut r, mut s) = (None, None);
    let mut at = close + 1;
    let last = l.toks.len() - 1;
    while at < last {
        if let Some((n, [a, b], after)) = entry(&l, at) {
            let (slot, word) = if a == i && b == k {
                (&mut r, LEFT)
            } else if a == k && b == j {
                (&mut s, RIGHT)
            } else {
                return None;
            };
            if slot.get_or_insert_with(|| n.clone()) != &n {
                return None;
            }
            body += &format!("{{{word}}}");
            at = after;
            continue;
        }
        let word = l.text(at, at + 1);
        if [&i, &j, &k].contains(&&word) {
            return None;
        }
        body += &word;
        at += 1;
    }
    Some(format!("{name}=@relcomp({outer},{body},{},{}{range})", r?, s?))
}

/// `a⇒_(T)b` だけの左辺の T
fn defined(left: &str) -> Option<String> {
    let (a, rest) = left.split_once("⇒_(")?;
    let (t, b) = rest.split_once(')')?;
    let letter = |v: &str| v.trim().chars().count() == 1 && v.trim().chars().all(char::is_alphabetic);
    (letter(a) && letter(b)).then(|| unwritten(t.trim()))
}

/// 行の全体が 1 つの含意（`0.8⇒_(T)0.3`・`z=x⇒_(T)y`）なら、その定義の行 ` max ⦃t∣(t∈[0,1])∧(T(0.8,t)<=0.3)⦄` に。値も、最大の元が無い所の
/// 説明も、定義を書いた行と同じになる。含意を自分で決めた T・媒介変数 t を使う行は、そのまま（関数の値として計算する）
fn largest(text: &str, binary: &Binary, written: &[String]) -> Option<String> {
    let l = Line::new(text)?;
    let signs: Vec<usize> = (0..l.toks.len()).filter(|&k| l.tok(k) == Some(&Tok::Sym('⇒'))).collect();
    let [k] = signs[..] else { return None };
    let end = l.close(k + 2).filter(|_| l.tok(k + 1) == Some(&Tok::Sub) && l.tok(k + 2) == Some(&Tok::LParen))?;
    let name = l.text(k + 3, end);
    let last = l.toks.len() - 1;
    let from = if l.tok(1) == Some(&Tok::Rel(Rel::Eq)) && l.text(0, 1) == "z" { 2 } else { 0 };
    let plain = |t: &Tok| !matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Semi) && !matches!(t, Tok::Sym(_)) && !matches!(t, Tok::Var(v) if v == "t");
    let flat = |a: usize, b: usize| {
        // 括弧の中のカンマ f(a,b) はよい
        let mut depth = 0i32;
        a < b && (a..b).all(|j| {
            match l.tok(j) {
                Some(Tok::LParen | Tok::LBracket) => depth += 1,
                Some(Tok::RParen | Tok::RBracket) => depth -= 1,
                _ => {}
            }
            depth >= 0 && l.tok(j).is_some_and(|t| plain(t) || depth > 0 && *t == Tok::Comma)
        }) && depth == 0
    };
    if !binary.has(&name) || written.contains(&unwritten(&name)) || !flat(from, k) || !flat(end + 1, last) {
        return None;
    }
    // x⇒_(T)y だけの行は、点ごとの値（座標を「ある x, y で」と読む max の行にしない）
    let coordinates = (0..last).any(|j| matches!(l.tok(j), Some(Tok::Var(v)) if matches!(v.as_str(), "x" | "y")));
    let left = if from == 0 && coordinates { "z=".to_string() } else { l.text(0, from) };
    Some(format!("{left} max ⦃t∣(t∈[0,1])∧({}<=({}))⦄", call(&name, &l.text(from, k), "t"), l.text(end + 1, last)))
}

/// 含意の添字の `min`・`{luk}` を、中の名前に
fn built_in(text: &str, _: &Binary) -> Option<String> {
    for sign in ["⇒_(", "⇐_("] {
        for (own, inner) in BUILT_IN {
            for form in [format!("{{{own}}})"), format!("{own})")] {
                let whole = format!("{sign}{form}");
                if text.contains(&whole) {
                    return Some(text.replace(&whole, &format!("{sign}{inner})")));
                }
            }
        }
    }
    None
}

/// 含意の添字に使った、2 変数の関数の名前（代数の行に無いもの）と、含意の右辺（文字は x, y）
pub(crate) fn implications(lines: &[String], params: &Params) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    if !lines.iter().any(|l| l.contains("⇒_(") || l.contains("⇐_(")) {
        return out;
    }
    let binary = Binary::read(lines.iter().map(String::as_str), params);
    for l in lines {
        for part in l.split(['⇒', '⇐']).skip(1).filter_map(|p| p.strip_prefix("_(")) {
            let Some((name, _)) = part.split_once(')') else { continue };
            let name = name.trim();
            let built = BUILT_IN.iter().find(|b| b.1 == name).map(|b| if b.0 == "luk" { "{luk}" } else { b.0 });
            let Some(f) = built.or_else(|| binary.has(name).then_some(name)) else { continue };
            let key = unwritten(name);
            if !out.iter().any(|o| o.0 == key) {
                out.push((key, format!("max ⦃t∣(t∈[0,1])∧({}<=y)⦄", call(f, "x", "t"))));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[track_caller]
    fn opened(lines: &[&str], want: &str) {
        let mut row = vec![lines[lines.len() - 1].to_string()];
        open(&lines.join("\n"), &mut row, &Params::new());
        assert_eq!(row[0].replace(' ', ""), want.replace(' ', ""), "{lines:?}");
    }

    const T: &str = "T(x,y)=max(0,x+y-1)";

    #[test]
    fn duals() {
        opened(&[T, "S=T^(∗)"], "S(x,y)=1-T(1-x,1-y)");
        opened(&[T, "S(a,b)=T^(∗)(a,b)"], "S(a,b)=(1-T(1-a,1-b))");
        opened(&[T, "T^(∗)(0.3,1-0.4)"], "(1-T(1-(0.3),1-(1-0.4)))");
        opened(&[T, "T^(∗)"], "1-T(1-x,1-y)");
        opened(&[T, "z=T^(∗)"], "z=1-T(1-x,1-y)");
        opened(&["{luk} ^(∗)(x,y)"], "(1-{luk}(1-x,1-y))");
        // 双対の双対
        opened(&[T, "S=T^(∗)", "S^(∗)(x,y)"], "(1-S(1-x,1-y))");
        opened(&[T, "L=([0,1],T,T^(∗),x↦1-x,0,1)"], "L=([0,1],T,(x,y)↦1-T(1-x,1-y),x↦1-x,0,1)");
        // 2 変数の関数でなければ、そのまま
        opened(&["A=⟦1,2;3,4⟧", "A^(∗)"], "A^(∗)");
        opened(&["f(x)=x^2", "f^(∗)(x)"], "f^(∗)(x)");
        opened(&["F(x,y,z)=x y z", "F^(∗)(x,y,z)"], "F^(∗)(x,y,z)");
        // 共役: 小文字・ギリシャ文字の名前の値、i の入る関数（ほかの行をたどっても）
        opened(&["psi(x,t)=e^(-x^2-t)", "psi^(∗)(x,t)*psi(x,t)"], "psi^(∗)(x,t)*psi(x,t)");
        opened(&["F(x,y)=x+i*y", "F^(∗)(1,2)"], "F^(∗)(1,2)");
        opened(&["c=2*i", "F(x,y)=x+c*y", "S=F^(∗)"], "S=F^(∗)");
        // 小文字でも、引数の無い形（前は誤り）は双対
        opened(&["h(x,y)=x*y", "S=h^(∗)"], "S(x,y)=1-h(1-x,1-y)");
    }

    #[test]
    fn compositions() {
        let p = "{relp},{relq}";
        opened(&["Q=R∘_(max , min)S"], &format!("Q=@relcomp(1,min({p}),R,S)"));
        opened(&["(R∘_(max , min)S)^(T)"], &format!("(@relcomp(1,min({p}),R,S))^(T)"));
        opened(&[T, "R∘_(max ,T)S"], &format!("@relcomp(1,T({p}),R,S)"));
        opened(&["R∘_(max ,*)⟦1,2;3,4⟧"], "@relcomp(1,{relp}*{relq},R,⟦1,2;3,4⟧)");
        opened(&["R∘_(min , max)S"], &format!("@relcomp(0,max({p}),R,S)"));
        opened(&["R^(T)∘_(max , min)R"], &format!("@relcomp(1,min({p}),R^(T),R)"));
        // 続けて書けば、左から
        opened(&["R∘_(max , min)S∘_(max , min)Q"], &format!("@relcomp(1,min({p}),@relcomp(1,min({p}),R,S),Q)"));
        // 知らない演算・添字の無い合成は、そのまま
        opened(&["R∘_(max ,U)S"], "R∘_(max ,U)S");
        opened(&["f∘g"], "f∘g");
    }

    #[test]
    fn definitions_of_compositions() {
        let want = "Q=@relcomp(1,min({relp},{relq}),R,S)";
        opened(&["Q_(ij)= @choicemax(k) min (R_(ik),S_(kj))"], want);
        opened(&["Q_(i,j)= @choicemax(k) min (R_(i,k),S_(k,j))"], want);
        opened(&["Q_(ij)= @choicemax(k) min (S_(kj),R_(ik))"], "Q=@relcomp(1,min({relq},{relp}),R,S)");
        opened(&["Q_(i,j)= @max(k∈ℤ∩[1,2]) R_(i,k)*S_(k,j)"], "Q=@relcomp(1,{relp}*{relq},R,S,2)");
        opened(&["Q_(i,j)= @choicemax(k∈⦃1,2,3⦄) R_(i,k)*S_(k,j)"], "Q=@relcomp(1,{relp}*{relq},R,S,3)");
        // 添字の合わないものは、そのまま
        for l in ["Q_(ij)= @choicemax(k) min (R_(ki),S_(kj))", "Q_(ij)= @choicemax(k) min (R_(ik),S_(jk))", "Q_(ij)= @choicemax(k) R_(ik)", "Q_(ij)= @choicemax(k) i R_(ik)*S_(kj)", "Q_(ij)= @choicemax(k∈⦃1,3⦄) R_(ik)*S_(kj)"] {
            opened(&[l], l);
        }
    }

    #[test]
    fn residua() {
        let lines = |v: &[&str]| v.iter().map(|l| l.to_string()).collect::<Vec<_>>();
        let of = |v: &[&str]| implications(&lines(v), &Params::new());
        assert_eq!(of(&[T, "0.8⇒_(T)0.3"]), [("T".to_string(), "max ⦃t∣(t∈[0,1])∧(T(x,t)<=y)⦄".to_string())]);
        assert_eq!(of(&["0.8⇒_(K)0.3"]), []);
        assert_eq!(of(&["A⇒B"]), []);
        // 行の全体が 1 つの含意なら、定義の行
        opened(&["0.8⇒_(min)0.3"], "max ⦃t∣(t∈[0,1])∧(min(0.8,t)<=(0.3))⦄");
        opened(&[T, "z=x⇒_(T)y"], "z= max ⦃t∣(t∈[0,1])∧(T(x,t)<=(y))⦄");
        opened(&[T, "x⇒_(T)y"], "z= max ⦃t∣(t∈[0,1])∧(T(x,t)<=(y))⦄");
        opened(&["1+(0.8⇒_(min)0.3)"], "1+(0.8⇒_({Tmin})0.3)");
        opened(&["(t,0.8⇒_({luk})t)"], "(t,0.8⇒_({Tluk})t)");
        opened(&[T, "0.8⇒_(T)0.3=0.5"], "0.8⇒_(T)0.3=0.5");
        opened(&[T, "a⇒_(T)b=max(1-a,b)", "0.8⇒_(T)0.3"], "0.8⇒_(T)0.3");
    }
}
