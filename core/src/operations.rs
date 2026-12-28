//! 自分で決めた演算（文書 43 の OP1・OP2）。
//!
//! 演算は「記号と、添字の台の名前」の組 1 つにつき 1 つ。どの書き方の宣言も、ここで `x⋆y=式` の行 1 つにそろえる:
//!
//! | 書き方 | 計算エンジンに届く文 |
//! |---|---|
//! | $x\star y=\dots$・$x\star y:=\dots$ | `x⋆y=…` |
//! | $x\star y=\dots\quad(x,y\in A)$ | `x⋆y=…, x,y∈A` |
//! | $\forall x,y\in A\ (x\star y=\dots)$ | `@forall(x∈A) @forall(y∈A) x⋆y=…` |
//! | $\star:A\times A\to A,\ (x,y)\mapsto\dots$ | `@op(⋆;A×A;A)x⋆y=…` |
//! | $\star:A\times A\to A$（式は別の行） | `@op(⋆;A×A;A)` |
//! | $\star(x,y)=\dots$ | `⋆(x,y)=…` |
//! | $x\star_Gy=\dots$・$a+_Kb=\dots$ | `x⋆_(G)y=…` |
//! | $x\operatorname{op}y=\dots$ | `x {op} y=…` |
//! | $a^\ast=\dots$ | `a^(∗)=…` |
//!
//! くり返しの冪 $a^{\star n}$（`a^(⋆n)`）は、先に組の行の冪に直す（[`powered`]）。
//! 値が関数の演算 $f\star g=\int_0^xf(t)g(x-t)\,dt$ を、引数なしで書いた行 $u\star v=v\star u$ は、どの x でも等しいという文（[`lifted`]）。
//! 宣言が無く、$(a\star b)\star c=a\star(b\star c)$ のような等式の行だけがある記号は、公理だけの演算（[`crate::structure::theory`]）。
//!
//! `algebra` が前から読む記号（⋆ ⊗ ⊓ ⊔ ⊞ ⊠）の、添字の無い演算は、記号のまま渡す。ほかは、宣言ごとに**内部の記号**（私用領域の 1 文字）を割り当て、
//! 宣言と使う所の両方をそれに替える。だから、同じ $\star$ でも $\star_G$ と $\star_H$ は別の演算になり、1 つの式の中で混ぜられる。
//! $+$・$\cdot$ などは、添字の付いたものだけが替わる（添字なしの $3+4$ はいつも 7）。

pub(crate) mod entries;
pub(crate) mod exponents;

use std::cell::RefCell;

use crate::eval::Params;
use crate::parser::{tokenize, Rel, Tok};

/// 内部の記号の始まりと、数
const FIRST: u32 = 0xE200;
const MOST: u32 = 0x100;

/// 決めた演算と読める記号。右は、宣言が無くても意味のある記号か（あれば、∀ の行は宣言でなく文）
const SIGNS: [(char, bool); 15] = [
    ('⋆', false),
    ('⊞', false),
    ('⊠', false),
    ('⋄', false),
    ('⊖', false),
    ('⊗', true),
    ('⊓', false),
    ('⊔', false),
    ('•', true),
    ('⊛', true),
    ('⊕', true),
    ('⊙', true),
    ('△', true),
    ('∘', true),
    ('⊘', false),
];
/// 記号のまま `algebra` に渡すもの
const KEPT: [char; 6] = ['⋆', '⊗', '⊓', '⊔', '⊞', '⊠'];
/// 添字を付けたときだけ、決めた演算になる記号
const INDEXED: [char; 5] = ['+', '-', '*', '×', '/'];

/// 演算の名前: 記号（か、$\operatorname{op}$ の名前）と、添字
#[derive(Debug, Clone, PartialEq, Eq)]
struct Key {
    sign: String,
    of: Option<String>,
}

impl Key {
    /// 文の中の書き方
    fn text(&self) -> String {
        self.of.as_ref().map_or(self.sign.clone(), |k| format!("{}_({k})", self.sign))
    }

    /// 画面での書き方
    fn shown(&self) -> String {
        let sign = match self.sign.as_str() {
            "*" => "·".to_string(),
            "⊛" => "∗".to_string(),
            s => s.trim_matches(['{', '}']).to_string(),
        };
        self.of.as_ref().map_or(sign.clone(), |k| format!("{sign}_{k}"))
    }

    fn first(&self) -> char {
        self.sign.chars().next().unwrap_or(' ')
    }

    /// 画面が行の名前に使う字（添字が先: `G⋆`・`K+`。web/src/lib/operationText.ts と同じ）
    fn page(&self) -> String {
        format!("{}{}", self.of.as_deref().unwrap_or(""), self.sign.trim_matches(['{', '}']))
    }

    /// 和の強さ（積より弱い）の演算か: ⊕・⊖・$+_K$・$-_K$
    fn loose(&self) -> bool {
        matches!(self.first(), '⊕' | '⊖' | '+' | '-')
    }

    /// 記号のまま渡せるか
    fn kept(&self) -> bool {
        self.of.is_none() && self.sign.chars().count() == 1 && KEPT.contains(&self.first())
    }
}

/// 宣言 1 つ
#[derive(Debug, Clone)]
struct Found {
    key: Key,
    /// 左の文字・右の文字（組なら括弧つき）。後ろに付く印（$a^\ast$）は左だけ
    left: String,
    right: Option<String>,
    /// 式。別の行に書いた宣言だけの行は None
    body: Option<String>,
    /// ∀ の行（ほかに宣言があれば、宣言でなく文）
    claim: bool,
    /// `x⋆y=…` だけの行
    plain: bool,
}

/// 決めた演算 1 つの、画面での字
#[derive(Debug, Clone, Default)]
struct Told {
    shown: String,
    page: String,
    /// そろえた後の宣言の行と、その説明
    line: String,
    what: String,
    /// 引数の文字・決まりの式（中の演算は、呼び出しに直してある）と、集合・行列・関数・組も受ける演算か
    rule: Option<(Vec<Vec<String>>, String)>,
    general: bool,
    /// 宣言した台 $A\times B\to C$ と、値を計算する関数の名前
    on: Option<[String; 3]>,
    /// 台の名前が区間 V=(-1,1) なら、区間の文に替えたもの
    sets: Option<[String; 3]>,
    call: String,
}

thread_local! {
    /// 記号のまま `algebra` に渡す演算（⋆ など）の分
    static PLAIN: RefCell<Vec<(char, Told)>> = const { RefCell::new(Vec::new()) };
}

fn told<T>(c: char, f: impl FnOnce(&Told) -> Option<T>) -> Option<T> {
    if is_own(c) {
        return SHOWN.with(|s| s.borrow().get((c as u32 - FIRST) as usize).and_then(f));
    }
    PLAIN.with(|p| p.borrow().iter().find(|x| x.0 == c).and_then(|x| f(&x.1)))
}

/// 集合・行列・関数・組を受ける演算の、引数の文字と決まりの式
pub(crate) fn rule(c: char) -> Option<(Vec<Vec<String>>, String)> {
    told(c, |t| t.rule.clone().filter(|_| t.general))
}

/// 決めた演算の、引数の文字と決まりの式
pub(crate) fn formula(c: char) -> Option<(Vec<Vec<String>>, String)> {
    told(c, |t| t.rule.clone())
}

/// 和の強さの演算（⊕・$+_K$）か
pub(crate) fn sums(c: char) -> bool {
    c == '+' || told(c, |t| Some(t.page.ends_with(['⊕', '+']))).unwrap_or(false)
}

/// 演算 `c` を、台 `k` の上のものと宣言しているか
pub(crate) fn typed_on(c: char, k: &str) -> bool {
    told(c, |t| t.on.clone()).is_some_and(|on| on.iter().all(|s| s == k))
}

/// 画面での名前 `page` の、決めた演算
fn paged(page: &str) -> Option<Told> {
    let own = SHOWN.with(|s| s.borrow().iter().find(|t| t.page == page).cloned());
    own.or_else(|| PLAIN.with(|p| p.borrow().iter().find(|x| x.1.page == page).map(|x| x.1.clone())))
}

/// 宣言した台 $A\times B\to C$ の値が、いつも C に入るか（宣言の行の説明。台を書いていなければ None）
pub(crate) fn closure(page: &str, params: &Params) -> Option<String> {
    let t = paged(page)?;
    let [a, b, c] = t.on.as_ref()?;
    let ps = &t.rule.as_ref()?.0;
    let shown = |s: &str| {
        let t = crate::structure::solved::set_shown(s).trim().replace("^(2)", "²").replace("^(3)", "³");
        if t.contains('×') { format!("({t})") } else { t }
    };
    let head = format!("{}: {} × {} → {}", t.shown, shown(a), shown(b), shown(c));
    // 台の名前が、一覧に無い（G×G→G と書いただけ）
    let known = |s: &str| !name(s) || crate::expand::names().iter().any(|n| n == s) || crate::expand::current_defs().get(s).is_some();
    if ![a, b, c].iter().all(|s| known(s)) {
        return None;
    }
    let body = &t.rule.as_ref()?.1;
    // 成分ごとの集合と、値の成分
    let [a, b, c] = t.sets.as_ref()?;
    let split = |s: &str, n: usize| if n == 1 { Some(vec![s.to_string()]) } else { crate::structure::solved::factors(s).filter(|v| v.len() == n) };
    let (x, y) = (ps.first()?, ps.get(1)?);
    let (from, to) = ([split(a, x.len())?, split(b, y.len())?].concat(), split(c, x.len())?);
    let values: Vec<String> = if to.len() == 1 { vec![body.clone()] } else { crate::views::split_args(crate::algebra::read::parens(body.trim())?)?.into_iter().map(|a| a.text).collect() };
    if values.len() != to.len() {
        return None;
    }
    let bound: String = ps.iter().flatten().zip(&from).map(|(n, s)| format!("@forall({n}∈{s}) ")).collect();
    let inside: Vec<String> = values.iter().zip(&to).map(|(v, s)| format!("(({v})∈{s})")).collect();
    let text = format!("{bound}{}", inside.join("∧"));
    let plain = ps.iter().flatten().all(|n| !n.starts_with(char::is_uppercase));
    use crate::structure::laws::{asked, Outcome};
    Some(match asked(&text, params) {
        Outcome::Holds(_) | Outcome::Proved => format!("{head} は演算になっています（値はいつも {} に入る）", shown(c)),
        Outcome::Fails(at) => {
            // 反例の値
            let put: Vec<String> = ps.iter().flatten().filter_map(|n| at.split(", ").find_map(|p| p.strip_prefix(&format!("{} = ", crate::expand::screen_name(n))).map(|v| v.replace('−', "-")))).collect();
            let names: Vec<&String> = ps.iter().flatten().collect();
            let value = (put.len() == 2 && names.len() == 2).then(|| crate::algebra::substitute(body, &names, &put).and_then(|v| crate::equation::eval_constant_complex(&v, params).ok())).flatten().filter(|v| v.re.is_finite() && v.im == 0.0);
            let value = value.map_or(String::new(), |v| format!("、{} {} {} = {}", put[0], t.shown, put[1], crate::views::table::number_text(v.re)).replace('-', "−"));
            format!("{head} は演算になっていません（反例 {at}{value}。値が {} に入らない）", shown(c))
        }
        // 集合・行列・関数の演算は、決まらなければ何も言わない
        _ if !plain => return None,
        _ => format!("{head} の値がいつも {} に入るかは、この方法では決められません", shown(c)),
    })
}

thread_local! {
    /// 内部の記号の順の、画面での字（終わりに、後ろに付く印 a^* の分）
    static SHOWN: RefCell<Vec<Told>> = const { RefCell::new(Vec::new()) };
}

fn forget() {
    SHOWN.with(|s| s.borrow_mut().clear());
    PLAIN.with(|p| p.borrow_mut().clear());
}

/// 内部の記号の、画面が行の名前に使う字
pub(crate) fn page(c: char) -> String {
    let k = (c as u32).wrapping_sub(FIRST) as usize;
    SHOWN.with(|s| s.borrow().get(k).filter(|_| is_own(c)).map_or(c.to_string(), |t| t.page.clone()))
}

/// 行が、そろえた宣言の行なら、演算の名前と説明
pub(crate) fn declared(line: &str) -> Option<(String, String)> {
    SHOWN.with(|s| s.borrow().iter().find(|t| t.line == line.trim()).map(|t| (t.page.clone(), t.what.clone())))
}

/// 隠れた関数の名前から、画面が行の名前に使う字へ
pub(crate) fn origins() -> Vec<(String, Vec<String>)> {
    let bare = |n: String| n.trim_matches(['{', '}']).to_string();
    let names = |k: usize, t: &Told| if t.page == "∗" { vec![postfix_name()] } else { vec![function_name(k), general_name(k)] };
    SHOWN.with(|s| s.borrow().iter().enumerate().flat_map(|(k, t)| names(k, t).into_iter().map(|n| (bare(n), vec![t.page.clone()]))).collect())
}

/// 後ろに付く印 a^* の、隠れた関数の名前
fn postfix_name() -> String {
    format!("{{ast{}op}}", crate::generic::MARK)
}

/// 内部の記号か
pub(crate) fn is_own(c: char) -> bool {
    (FIRST..FIRST + MOST).contains(&(c as u32))
}

/// 演算を決められる記号か
pub(crate) fn signed(c: char) -> bool {
    SIGNS.iter().any(|s| s.0 == c) || is_own(c)
}

/// 決めた演算（積と同じ強さ）の記号か
pub(crate) fn is_star(c: char) -> bool {
    matches!(c, '⋆' | '⊗' | '⊞' | '⊠') || is_own(c)
}

/// 内部の記号を、画面での書き方に戻す
pub(crate) fn shown(text: &str) -> String {
    if !text.contains(is_own) {
        return text.to_string();
    }
    SHOWN.with(|s| {
        let s = s.borrow();
        text.chars().map(|c| if is_own(c) { s.get((c as u32 - FIRST) as usize).map_or("⋆".into(), |t| t.shown.clone()) } else { c.to_string() }).collect()
    })
}

/// 文字の並び（引用符の中は飛ばす）の、開き括弧 `at` に対応する閉じ括弧
fn close(cs: &[char], at: usize) -> Option<usize> {
    let mut depth = 0;
    for (k, c) in cs.iter().enumerate().skip(at) {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => {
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

/// 1 文字の名前か（`x`・`x_1`・`alpha`）
fn name(t: &str) -> bool {
    let t = t.trim();
    !t.is_empty() && t.chars().next().is_some_and(char::is_alphabetic) && t.chars().all(|c| c.is_alphanumeric() || c == '_') && matches!(tokenize(t), Ok(v) if matches!(v.first().map(|t| &t.tok), Some(Tok::Var(_))) && matches!(v.get(1).map(|t| &t.tok), Some(Tok::Eof) | None))
}

/// 演算の相手の文字: 1 文字か、文字の組。中の文字
fn operand(t: &str) -> Option<Vec<String>> {
    let t = t.trim();
    if name(t) {
        return Some(vec![t.to_string()]);
    }
    let inner = t.strip_prefix('(')?.strip_suffix(')')?;
    let parts: Vec<String> = inner.split(',').map(|p| p.trim().to_string()).collect();
    (parts.len() > 1 && parts.iter().all(|p| name(p))).then_some(parts)
}

/// `at` から始まる演算の記号と、その後ろの字
fn sign_at(cs: &[char], at: usize) -> Option<(Key, usize)> {
    let c = *cs.get(at)?;
    let (sign, mut end) = if c == '{' {
        let e = (at + 1..cs.len()).find(|&k| cs[k] == '}')?;
        let word: String = cs[at + 1..e].iter().collect();
        if word.is_empty() || !word.chars().all(|c| c.is_ascii_alphabetic()) {
            return None;
        }
        (format!("{{{word}}}"), e + 1)
    } else {
        (c.to_string(), at + 1)
    };
    let mut of = None;
    if cs.get(end) == Some(&'_') && cs.get(end + 1) == Some(&'(') {
        let e = close(cs, end + 1)?;
        let word: String = cs[end + 2..e].iter().collect();
        if !name(&word) {
            return None;
        }
        of = Some(word.trim().to_string());
        end = e + 1;
    }
    let known = c == '{' || SIGNS.iter().any(|s| s.0 == c) || of.is_some() && INDEXED.contains(&c);
    known.then_some((Key { sign, of }, end))
}

/// 文の、いちばん外の `=`（関係の等号）の位置。ほかの関係があれば None
fn equals(text: &str) -> Option<usize> {
    let toks = tokenize(text).ok()?;
    let mut depth = 0i32;
    let mut at = None;
    for t in &toks {
        match &t.tok {
            Tok::LParen | Tok::LBracket => depth += 1,
            Tok::RParen | Tok::RBracket => depth -= 1,
            Tok::Rel(r) if depth == 0 => {
                if at.is_some() || *r != Rel::Eq {
                    return None;
                }
                at = Some(t.pos);
            }
            _ => {}
        }
    }
    at
}

/// 左辺 `x⋆y`・`⋆(x,y)`・`a^(∗)` の、記号・左・右
fn left_side(text: &str) -> Option<(Key, String, Option<String>)> {
    let t = text.trim();
    let cs: Vec<char> = t.chars().collect();
    // ⋆(x,y)=…
    // {Cov}(X,Y)=… は、ふつうの関数の定義
    if let Some((key, end)) = sign_at(&cs, 0).filter(|(k, _)| k.first() != '{') {
        let rest: String = cs[end..].iter().collect();
        let [a, b] = &operand(&rest)?[..] else { return None };
        return Some((key, a.clone(), Some(b.clone())));
    }
    if let Some(a) = t.strip_suffix("^(∗)") {
        return (name(a) && !a.starts_with(char::is_uppercase)).then(|| (Key { sign: "∗".into(), of: None }, a.trim().to_string(), None));
    }
    let start = if cs.first() == Some(&'(') { close(&cs, 0)? + 1 } else { cs.iter().position(|c| !c.is_alphanumeric() && *c != '_')? };
    // 文字のすぐ後の `_(`（添字の番号）は、演算の添字ではない
    let at = (start..cs.len()).find(|&k| cs[k] != ' ')?;
    let (key, end) = sign_at(&cs, at)?;
    let (a, b): (String, String) = (cs[..start].iter().collect(), cs[end..].iter().collect());
    operand(&a)?;
    operand(&b)?;
    Some((key, a.trim().to_string(), Some(b.trim().to_string())))
}

/// 式の後ろの範囲 `, x,y∈A` を外す（文字は左辺のものだけ）
fn unranged<'a>(body: &'a str, letters: &[String]) -> (&'a str, bool) {
    let cs: Vec<(usize, char)> = body.char_indices().collect();
    let mut depth = 0;
    for (at, c) in &cs {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            ',' if depth == 0 => {
                let rest = &body[at + 1..];
                let ranged = rest.contains('∈')
                    && rest.split('∈').enumerate().all(|(k, part)| {
                        // 1 つ目は文字だけ。2 つ目からは「台」か「台,文字…」
                        let names = if k == 0 { part } else { part.split_once(',').map_or("", |p| p.1) };
                        names.split(',').all(|n| n.trim().is_empty() && k > 0 || letters.iter().any(|l| l == n.trim()))
                    });
                return if ranged { (body[..*at].trim_end(), true) } else { (body, false) };
            }
            _ => {}
        }
    }
    (body, false)
}

/// 行が、演算の宣言か
fn declaration(line: &str, params: &Params, taken: &dyn Fn(&str) -> bool) -> Option<Found> {
    let mut rest = line.trim();
    if let Some(r) = rest.strip_prefix("@op(") {
        let sign = r.split(';').next()?;
        let cs: Vec<char> = sign.chars().collect();
        let (key, _) = sign_at(&cs, 0)?;
        let all: Vec<char> = rest.chars().collect();
        let end = close(&all, 3)?;
        let tail: String = all[end + 1..].iter().collect();
        if tail.trim().is_empty() {
            return Some(Found { key, left: String::new(), right: None, body: None, claim: false, plain: false });
        }
        let (left, body) = tail.split_at(tail.char_indices().nth(equals(&tail)?)?.0);
        let (own, a, b) = left_side(left)?;
        return (own == key).then(|| Found { key, left: a, right: b, body: Some(body[1..].trim().to_string()), claim: false, plain: false });
    }
    let mut bound: Vec<String> = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall(") {
        let cs: Vec<char> = r.chars().collect();
        let end = close(&["(".chars().collect::<Vec<_>>(), cs.clone()].concat(), 0)? - 1;
        let one: String = cs[..end].iter().collect();
        bound.push(one.split('∈').next()?.trim().to_string());
        let at = r.char_indices().nth(end + 1)?.0;
        rest = r[at..].trim_start();
    }
    let claim = !bound.is_empty();
    if claim {
        let cs: Vec<char> = rest.chars().collect();
        if cs.first() == Some(&'(') && close(&cs, 0) == Some(cs.len() - 1) {
            rest = rest[1..rest.len() - 1].trim();
        }
    }
    if rest.starts_with('@') || !rest.contains('=') {
        return None;
    }
    // 式の中の関係（場合分けの条件など）は括弧の中。いちばん外の = は 1 つ
    let split = |t: &str| -> Option<(String, String)> {
        let at = t.char_indices().nth(equals(t)?)?.0;
        Some((t[..at].to_string(), t[at + 1..].trim().to_string()))
    };
    let (left, body) = split(rest).or_else(|| rest.split_once('=').map(|(l, r)| (l.to_string(), r.trim().to_string())))?;
    let (key, a, b) = left_side(&left)?;
    let letters: Vec<String> = operand(&a)?.into_iter().chain(b.as_ref().and_then(|b| operand(b)).unwrap_or_default()).collect();
    let (body, ranged) = unranged(&body, &letters);
    if body.is_empty() || equals(&format!("t={body}")).is_none() {
        return None;
    }
    // x⋆x=…・スライダーの文字・大文字の名前は、式の値の等式
    let repeated = letters.iter().enumerate().any(|(k, n)| letters[..k].contains(n));
    if repeated || letters.iter().any(|n| params.contains_key(n) || taken(n)) {
        return None;
    }
    let toks = tokenize(body).ok()?;
    if !toks.iter().any(|t| matches!(&t.tok, Tok::Var(v) if letters.contains(v))) {
        return None;
    }
    let own = key.text();
    // 自分を使った式（x⋆y=y⋆x）は、法則の文
    if body.contains(&own) && !(key.of.is_none() && body.contains(&format!("{own}_("))) {
        return None;
    }
    // もとの意味のある記号と大文字の行 A△B=… は、集合・行列の恒等式
    let capital = letters.iter().any(|n| n.starts_with(char::is_uppercase));
    let meaning = SIGNS.iter().any(|s| s.1 && s.0 == key.first()) && key.of.is_none();
    if meaning && (claim || capital) {
        return None;
    }
    // もとの意味のある記号の、論理・集合の式との等式 x⊕y=(x∧¬y)∨(¬x∧y) は、恒等式の行
    if meaning && !body.trim().starts_with("@cases(") && body.contains(['∧', '∨', '¬', '∩', '∪', '∖']) {
        return None;
    }
    if claim && !letters.iter().all(|l| bound.contains(l)) {
        return None;
    }
    let all: Vec<&String> = letters.iter().collect();
    let joined = composed(body, &all);
    let body = joined.as_deref().unwrap_or(body);
    Some(Found { plain: !claim && !ranged && left.trim().chars().next().is_some_and(|c| c.is_alphanumeric() || c == '('), key, left: a, right: b, body: Some(body.to_string()), claim })
}

/// 座標の文字か。グラフの行 `y=x⊕v` は、名前 y を決めた行でない
pub(crate) fn coordinate(n: &str) -> bool {
    matches!(n, "x" | "y" | "z")
}

/// 台の名前 `k` が、組の行 `k=(台,演算,…)` か（その添字の演算は `algebra` が読む）
fn structured(k: &str, lines: &[&str]) -> bool {
    // G=(⦃0,1,2⦄) は、かっこで囲んだだけの集合
    let pair = |r: &str| r.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')).and_then(crate::views::split_args).is_some_and(|v| v.len() > 1);
    lines.iter().any(|l| l.split_once('=').is_some_and(|(n, r)| n.trim() == k && pair(r)))
}

/// `at` で終わる式 1 つ（後ろに印の付いた相手）の始まり
fn atom_start(cs: &[char], at: usize) -> Option<usize> {
    let mut k = at;
    if k == 0 {
        return None;
    }
    if cs[k - 1] == ')' {
        k = (0..k - 1).rev().find(|&o| cs[o] == '(' && close(cs, o) == Some(k - 1))?;
        // f(x)^* の f
        while k > 0 && (cs[k - 1].is_alphanumeric() || cs[k - 1] == '_') {
            k -= 1;
        }
        return Some(k);
    }
    if cs[k - 1].is_ascii_digit() {
        while k > 0 && (cs[k - 1].is_ascii_digit() || matches!(cs[k - 1], '.' | '_')) {
            k -= 1;
        }
        // x_1
        return Some(if k > 0 && k < at && cs[k] == '_' { k - 1 } else { k });
    }
    (cs[k - 1].is_alphabetic() && !cs[k - 1].is_uppercase()).then(|| k - 1)
}

/// 決めた演算 1 つと、内部の記号
struct Own {
    key: Key,
    sign: char,
    /// 点・集合・行列・関数を受ける演算: 一般の定義（文書 29）の関数の名前。中置きの記号でなく、この関数の呼び出しに替える
    call: Option<String>,
    /// 数の演算でも呼び出しに替える、和の強さの演算
    loose: bool,
}

/// `k` 番目の内部の記号の、隠れた関数の名前（`algebra` の記号の関数と同じ名前）
fn function_name(k: usize) -> String {
    format!("{{own{k}{}op}}", crate::generic::MARK)
}

/// `k` 番目の演算の、一般の定義（点・集合・行列・関数を受ける）の関数の名前
fn general_name(k: usize) -> String {
    format!("{{gen{k}{}op}}", crate::generic::MARK)
}

/// 演算の相手の式の、切れ目になる字（いちばん外）
fn cuts(c: char) -> bool {
    "=≠<>≤≥∈∉⇒⇐⇔∧∨¬,;∣∼≈+-−∪∩∖⊆⊂→↦|".contains(c)
}

/// 閉じ括弧 `at` に対応する開き括弧
fn open_of(cs: &[char], at: usize) -> Option<usize> {
    (0..at).rev().find(|&o| matches!(cs[o], '(' | '[' | '⦃' | '⟦') && close(cs, o) == Some(at))
}

/// `@forall(…)`・`@int(0,x)` の括弧（演算の相手の外）か
fn headed(cs: &[char], open: usize) -> bool {
    let mut k = open;
    while k > 0 && (cs[k - 1].is_alphanumeric() || cs[k - 1] == ' ') {
        k -= 1;
    }
    k > 0 && cs[k - 1] == '@' && !cs[k..open].contains(&' ')
}

/// 組の行 `M=(ℝ,⊕,⊗)` の成分の記号（相手が無い）か
fn component(cs: &[char], at: usize) -> bool {
    let near = |k: Option<&char>| k.copied().unwrap_or(' ');
    near(cs[..at].iter().rev().find(|c| **c != ' ')) == ',' && matches!(near(cs[at + 1..].iter().find(|c| **c != ' ')), ',' | ')')
}

/// 中置きの記号 `signs` のどれかを、左から順に、関数の呼び出し `call(左,右)` に替える。和の強さの演算は、積の強さの演算の外側
fn called(line: &str, signs: &[(char, &str)], loose: bool) -> Result<String, String> {
    let mut cs: Vec<char> = line.chars().collect();
    let edge = |c: char| cuts(c) || if loose { signs.iter().any(|s| s.0 == c) } else { is_star(c) };
    while let Some((at, call)) = (0..cs.len()).find_map(|k| signs.iter().find(|s| s.0 == cs[k] && !component(&cs, k)).map(|s| (k, s.1))) {
        let sign = cs[at];
        let mut a = at;
        while a > 0 {
            let c = cs[a - 1];
            if matches!(c, ')' | ']' | '⦄' | '⟧') {
                let Some(o) = open_of(&cs, a - 1).filter(|&o| !headed(&cs, o)) else { break };
                a = o;
            } else if edge(c) || matches!(c, '(' | '[' | '⦃' | '⟦') {
                break;
            } else {
                a -= 1;
            }
        }
        while a < at && cs[a] == ' ' {
            a += 1;
        }
        let mut b = at + 1;
        while b < cs.len() && matches!(cs[b], ' ' | '-' | '−') {
            b += 1;
        }
        while b < cs.len() {
            let c = cs[b];
            if matches!(c, '(' | '[' | '⦃' | '⟦') {
                let Some(e) = close(&cs, b) else { break };
                b = e + 1;
            } else if edge(c) || matches!(c, ')' | ']' | '⦄' | '⟧') {
                break;
            } else {
                b += 1;
            }
        }
        let (l, r): (String, String) = (cs[a..at].iter().collect(), cs[at + 1..b].iter().collect());
        let (l, r) = (l.trim(), r.trim());
        if l.is_empty() || r.is_empty() {
            return Err(format!("{sign} の両側に式を書いてください"));
        }
        let new: Vec<char> = format!("{call}({l},{r})").chars().collect();
        cs.splice(a..b, new);
    }
    // (f⋆g)(x) の、値を取る括弧
    let mut text: String = cs.into_iter().collect();
    for (_, call) in signs {
        while let Some(k) = text.find(&format!("({call}(")) {
            let cs: Vec<char> = text[k..].chars().collect();
            let inner = 1 + call.chars().count();
            let Some(end) = close(&cs, inner).filter(|&e| cs.get(e + 1) == Some(&')') && cs.get(e + 2) == Some(&'(')) else { break };
            let new: String = cs[1..=end].iter().chain(&cs[end + 2..]).collect();
            text = format!("{}{new}", &text[..k]);
        }
    }
    Ok(text)
}

/// 文字 `n` を、後ろに括弧を付けて関数として使っているか（`f(t)`。積の `a(b+c)` は、名前が f・g・h のときだけ関数）
fn applied(body: &str, n: &str) -> bool {
    let called = format!("{n}(");
    if matches!(n, "f" | "g" | "h") {
        return body.contains(&called);
    }
    // ほかの文字は、括弧の中に x があるときだけ u(v(x))
    n.chars().count() == 1 && n != "x" && body.match_indices(&called).any(|(k, _)| {
        let before = body[..k].chars().next_back();
        let cs: Vec<char> = body[k + n.len()..].chars().collect();
        !before.is_some_and(char::is_alphanumeric) && close(&cs, 0).is_some_and(|e| crate::generic::uses(&cs[1..e].iter().collect::<String>(), "x"))
    })
}

/// 決まりの式の合成 `f∘g`（どちらも引数の文字）を、値の式 `f(g(x))` に
fn composed(body: &str, letters: &[&String]) -> Option<String> {
    let (a, b) = body.trim().split_once('∘')?;
    let of = |t: &str| letters.iter().any(|l| *l == t.trim() && l.starts_with(char::is_lowercase)).then(|| t.trim().to_string());
    Some(format!("{}({}(x))", of(a)?, of(b)?))
}

/// 組の文字に書いた e・i（自然対数の底・虚数単位と同じ字）$(a,b,c)\star(d,e,f)$ を、ほかの文字に
fn plain_letters(line: &str) -> Option<String> {
    let (l, r) = line.split_once('=')?;
    let cs: Vec<char> = l.trim().chars().collect();
    let first = close(&cs, 0).filter(|_| cs.first() == Some(&'('))?;
    let (_, end) = sign_at(&cs, first + 1)?;
    let last = close(&cs, end).filter(|e| *e + 1 == cs.len())?;
    let inner = |a: usize, b: usize| cs[a + 1..b].iter().collect::<String>().split(',').map(|t| t.trim().to_string()).collect::<Vec<_>>();
    let all = [inner(0, first), inner(end, last)].concat();
    let odd: Vec<&String> = all.iter().filter(|t| matches!(t.as_str(), "e" | "i")).collect();
    if odd.is_empty() || !all.iter().all(|t| name(t) || matches!(t.as_str(), "e" | "i")) {
        return None;
    }
    let mut out = format!("{}={r}", l.trim());
    for n in odd {
        let new = ["h", "k", "m", "n", "s", "u", "v", "w"].into_iter().find(|c| !all.iter().any(|a| a == c) && !crate::generic::uses(&out, c))?;
        let cs: Vec<char> = out.chars().collect();
        let toks = tokenize(&out).ok()?;
        let at: Vec<usize> = toks.iter().filter(|t| matches!(t.tok, Tok::Const(_)) && cs.get(t.pos).is_some_and(|c| n.starts_with(*c))).map(|t| t.pos).collect();
        out = cs.iter().enumerate().map(|(k, c)| if at.contains(&k) { new.to_string() } else { c.to_string() }).collect();
    }
    Some(out)
}

/// 数でないものを受ける演算の、一般の定義の行 `名前(p,q)=…`。数だけの演算なら None
fn general(f: &Found, call: &str, body: &str) -> Option<String> {
    let sides = [operand(&f.left)?, operand(f.right.as_ref()?)?];
    let all: Vec<&String> = sides.iter().flatten().collect();
    if !sides.iter().any(|s| s.len() > 1) && !all.iter().any(|n| n.starts_with(char::is_uppercase) || applied(body, n)) {
        return None;
    }
    // 組 (a,b) で受けた文字は、点 p の成分 p_1・p_2
    let used = |n: &str| crate::generic::uses(body, n) || all.iter().any(|a| *a == n);
    let mut fresh = ["p", "q", "r", "s", "u", "v", "w"].into_iter().filter(|n| !used(n));
    let (mut names, mut put, mut args) = (Vec::new(), Vec::new(), Vec::new());
    for side in &sides {
        if let [one] = &side[..] {
            args.push(one.clone());
            continue;
        }
        let p = fresh.next()?;
        for (k, n) in side.iter().enumerate() {
            names.push(n);
            put.push(format!("{p}_{}", k + 1));
        }
        args.push(p.to_string());
    }
    let body = if names.is_empty() { body.to_string() } else { crate::algebra::substitute(body, &names, &put)? };
    // 関数どうしの演算で、式に x が残れば、値は x の関数
    let at = if all.iter().any(|n| applied(&body, n)) && crate::generic::uses(&body, "x") && !all.iter().any(|n| *n == "x") { "(x)" } else { "" };
    Some(format!("{call}({}){at}={body}", args.join(",")))
}

/// 値が関数の演算（`calls` の頭の呼び出し）を、引数を省いて書いた行 $h=u\star v$・$u\star v=v\star u$ に、引数 x を補う。
/// 名前だけの左辺は定義（`define` のとき）、両側が関数なら、どの x でも等しいという文。`function`: 1 変数の関数の名前か
fn lifted(line: &str, calls: &[String], function: &dyn Fn(&str) -> bool, define: bool) -> Option<String> {
    let cs: Vec<char> = line.trim().chars().collect();
    let mut depth = 0;
    let mut cut = None;
    for (k, c) in cs.iter().enumerate() {
        match c {
            '(' | '[' | '⦃' | '⟦' => depth += 1,
            ')' | ']' | '⦄' | '⟧' => depth -= 1,
            '=' | '≠' if depth == 0 => {
                if cut.replace(k).is_some() {
                    return None;
                }
            }
            _ => {}
        }
    }
    let Some(at) = cut else {
        // 関数の値の式 u⋆v だけの行は、曲線 y=(u⋆v)(x)
        let whole = calls.iter().any(|c| line.trim().strip_prefix(c.as_str()).is_some_and(|r| r.starts_with('(') && close(&r.chars().collect::<Vec<_>>(), 0) == Some(r.chars().count() - 1)));
        return whole.then(|| format!("y={}(x)", line.trim()));
    };
    let side = |t: &[char]| -> (String, bool, bool) {
        let mut t: String = t.iter().collect::<String>().trim().to_string();
        while t.starts_with('(') && close(&t.chars().collect::<Vec<_>>(), 0) == Some(t.chars().count() - 1) {
            t = t[1..t.len() - 1].trim().to_string();
        }
        let whole = calls.iter().any(|c| t.strip_prefix(c.as_str()).is_some_and(|r| r.starts_with('(') && close(&r.chars().collect::<Vec<_>>(), 0) == Some(r.chars().count() - 1)));
        let known = function(&t);
        (t, whole, known)
    };
    let (l, lw, lf) = side(&cs[..at]);
    let (r, rw, rf) = side(&cs[at + 1..]);
    if (lw || lf) && (rw || rf) && (lw || rw) {
        let all = format!("@forall(x) {l}(x)={r}(x)");
        return Some(if cs[at] == '=' { all } else { format!("¬({all})") });
    }
    (define && rw && name(&l) && !coordinate(&l) && cs[at] == '=').then(|| format!("{l}(x)={r}(x)"))
}

/// 行の中の、決めた演算の記号を内部の記号に替える
fn replaced(line: &str, own: &[Own]) -> String {
    let cs: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut quoted = false;
    let mut k = 0;
    while k < cs.len() {
        if cs[k] == '"' {
            quoted = !quoted;
        }
        if !quoted {
            if let Some((key, end)) = sign_at(&cs, k) {
                if let Some(o) = own.iter().find(|o| o.key == key) {
                    while key.sign.starts_with('{') && out.ends_with(' ') {
                        out.pop();
                    }
                    out.push(o.sign);
                    k = end;
                    continue;
                }
            }
        }
        out.push(cs[k]);
        k += 1;
    }
    out
}

/// 文の ∀・∃ が動く台が、どれも同じ 1 つの名前なら、それ（D3: 添字の無い ⋆ を、文字の台で決める）
fn carrier_in(line: &str) -> Option<String> {
    let mut out: Option<String> = None;
    for (k, _) in line.match_indices("@forall(").chain(line.match_indices("@exists(")) {
        let inner = line[k + 8..].split(')').next()?;
        let g = inner.split_once('∈')?.1.trim().to_string();
        if !name(&g) || out.as_ref().is_some_and(|o| *o != g) {
            return None;
        }
        out = Some(g);
    }
    out
}

/// 後ろの印 `a^(∗)` を、隠れた関数の呼び出しに替える
fn starred(line: &str, function: &str) -> String {
    let mark: Vec<char> = "^(∗)".chars().collect();
    let mut cs: Vec<char> = line.chars().collect();
    let mut from = 0;
    while let Some(at) = (from..cs.len().saturating_sub(3)).find(|&k| cs[k..k + 4] == mark[..]) {
        let Some(a) = atom_start(&cs, at) else {
            from = at + 4;
            continue;
        };
        let inner: String = cs[a..at].iter().collect();
        let new: Vec<char> = format!("{function}({inner})").chars().collect();
        from = a + new.len();
        cs.splice(a..at + 4, new);
    }
    cs.into_iter().collect()
}

/// 宣言 `@op(⋆;A×B;C)` の A・B・C
fn typed(line: &str, key: &Key) -> Option<[String; 3]> {
    let cs: Vec<char> = line.trim().strip_prefix("@op(").map(|_| line.trim().chars().collect())?;
    let inner: String = cs[4..close(&cs, 3)?].iter().collect();
    let mut parts = inner.split(';');
    let sign: Vec<char> = parts.next()?.chars().collect();
    sign_at(&sign, 0).filter(|s| s.0 == *key)?;
    let (from, to) = (parts.next()?, parts.next()?);
    let mut sides: Vec<String> = crate::views::split_outside(from, '×')?.into_iter().map(|a| a.text.trim().to_string()).collect();
    // ℝ^2×ℝ^2 は、ℝ^(2)×ℝ×ℝ の形で届くことがある
    if sides.len() > 2 {
        sides = crate::structure::solved::factors(from).unwrap_or(sides);
    }
    let half = sides.len() / 2;
    let join = |v: &[String]| v.join("×");
    (sides.len() % 2 == 0).then(|| [join(&sides[..half]), join(&sides[half..]), to.trim().to_string()])
}

/// 名前 `n` の行が、小さい順の 2 つの数の組 V=(-1,1) なら、その区間の文（⋆:V×V→V と台に使ったので、点ではない）
fn interval_named(lines: &[&str], n: &str) -> Option<String> {
    let text = lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == n && name(n)).map(|p| p.1.trim()))?;
    let ends = crate::views::split_args(crate::algebra::read::parens(text)?)?;
    let [a, b] = &ends[..] else { return None };
    let value = |t: &str| crate::equation::eval_constant_complex(t, &Params::new()).ok().filter(|v| v.im == 0.0).map(|v| v.re);
    (value(&a.text)? < value(&b.text)?).then(|| text.to_string())
}

/// 行の中の宣言の、台の書き方（`@op(⋆;A×A;C)` の C・`x,y∈A` の A・`@forall(x∈A)` の A）
fn declared_on(line: &str) -> Option<String> {
    let t = line.trim();
    if t.starts_with("@op(") {
        let cs: Vec<char> = t.chars().collect();
        let inner: String = cs[4..close(&cs, 3)?].iter().collect();
        return inner.rsplit(';').next().map(|c| c.trim().to_string());
    }
    if t.starts_with("@forall(") {
        let cs: Vec<char> = t.chars().collect();
        let inner: String = cs[8..close(&cs, 7)?].iter().collect();
        return inner.split_once('∈').map(|p| p.1.trim().to_string());
    }
    t.rsplit_once('∈').map(|p| p.1.trim().to_string()).filter(|a| !a.is_empty() && !a.contains('='))
}

/// `^(⋆n)` の印の位置・演算の名前・回数の文・閉じ括弧
fn exponent(cs: &[char], from: usize) -> Option<(usize, Key, String, usize)> {
    (from..cs.len()).filter(|&k| cs[k] == '^' && cs.get(k + 1) == Some(&'(')).find_map(|k| {
        let at = (k + 2..cs.len()).find(|&j| cs[j] != ' ')?;
        let (key, end) = sign_at(cs, at)?;
        let e = close(cs, k + 1)?;
        let n: String = cs[end..e].iter().collect::<String>().trim().to_string();
        (!n.is_empty()).then_some((k, key, n, e))
    })
}

/// 冪の底の始まり: 数・文字・括弧・集合・行列
fn base_start(cs: &[char], at: usize) -> Option<usize> {
    let last = *cs.get(at.checked_sub(1)?)?;
    if matches!(last, ']' | '⦄' | '⟧') {
        return open_of(cs, at - 1);
    }
    atom_start(cs, at).or_else(|| last.is_alphabetic().then(|| at - 1))
}

/// 決まりの行が無い記号の誤り
fn undeclared(key: &Key) -> String {
    let s = key.shown();
    format!("{s} の決まりの行 x {s} y = … がありません")
}

/// くり返しの冪 `a^(⋆n)` を、その演算を持つ組の行 K の冪 `{pow}_(K)(a,n)`（[`crate::structure::powers`]）に直す。
/// K の行が無ければ、隠れた組の行を `made` に足す。集合・行列・関数の冪は、⋆ を並べた式に
fn powered(line: &str, found: &[Found], lines: &[&str], made: &mut Vec<String>, params: &Params) -> Result<String, String> {
    let mut cs: Vec<char> = line.chars().collect();
    let mut from = 0;
    while let Some((at, mut key, n, end)) = exponent(&cs, from) {
        let direct = key.of.clone().filter(|k| structured(k, lines));
        let settled = |f: &&Found| f.right.is_some() && f.body.is_some();
        if direct.is_none() && !found.iter().filter(settled).any(|f| f.key == key) {
            let same: Vec<&Key> = found.iter().filter(settled).map(|f| &f.key).filter(|k| k.sign == key.sign && key.of.is_none()).collect();
            // 宣言が無くてもほかの意味のある書き方 V^(⊗2)・f^(∘2)
            let other = key.first() == '{' || INDEXED.contains(&key.first()) || SIGNS.iter().any(|s| s.1 && s.0 == key.first());
            match &same[..] {
                [one] => key = (*one).clone(),
                [] if other => {
                    from = at + 1;
                    continue;
                }
                [] => return Err(undeclared(&key)),
                [first, ..] => {
                    let all: Vec<String> = same.iter().filter_map(|k| k.of.clone()).collect();
                    let s = key.shown();
                    return Err(format!("{s} は {} の {} つにあります。a^({s} n) の {s} を、{} のように書いてください", all.join("・"), all.len(), first.shown()));
                }
            }
        }
        let Some(a) = base_start(&cs, at) else { return Err(format!("{} の冪の底を読めません（括弧で囲んでください）", key.shown())) };
        let base: String = cs[a..at].iter().collect();
        let rule = found.iter().find(|f| f.key == key);
        let numbers = rule.is_none_or(|f| {
            let body = f.body.as_deref().unwrap_or("");
            // 場合分けの決まり（演算表など）の 1 回以上の冪は、⋆ を並べて
            !(body.trim().starts_with("@cases(") && n.trim_matches(['(', ')']).parse::<usize>().is_ok_and(|n| n > 0)) && [Some(&f.left), f.right.as_ref()].into_iter().flatten().filter_map(|t| operand(t)).flatten().all(|v| !v.starts_with(char::is_uppercase) && !applied(body, &v))
        });
        let new = if !numbers {
            let count = n.trim_matches(['(', ')']).parse::<usize>().ok().filter(|n| (1..=64).contains(n));
            let count = count.ok_or_else(|| format!("集合・行列・関数の冪 A^({} n) の回数は、1 から 64 までの整数で書いてください", key.shown()))?;
            let s = key.text();
            let s = if s.starts_with('{') { format!(" {s} ") } else { s };
            (1..count).fold(base.clone(), |out, k| if k == 1 { format!("{out}{s}{base}") } else { format!("({out}){s}{base}") })
        } else {
            let k = match direct {
                Some(k) => k,
                None => home(&key, &n, rule, lines, made, params)?,
            };
            format!("{{pow}}_({k})({base},{n})")
        };
        let new: Vec<char> = if numbers { new } else { format!("({new})") }.chars().collect();
        from = a + new.len();
        cs.splice(a..=end, new);
    }
    Ok(cs.into_iter().collect())
}

/// 冪を計算する組の行の名前: その演算 1 つの組の行 `M=(A,⋆)` が 1 つだけならそれ、無ければ隠れた行
fn home(key: &Key, n: &str, rule: Option<&Found>, lines: &[&str], made: &mut Vec<String>, params: &Params) -> Result<String, String> {
    let mut rows: Vec<String> = Vec::new();
    for l in lines {
        let Some((left, right)) = l.split_once('=') else { continue };
        let Some(parts) = right.trim().strip_prefix('(').and_then(|r| r.strip_suffix(')')).and_then(crate::views::split_args) else { continue };
        let sign = |t: &str| t.trim() == key.text() || t.trim() == key.sign;
        if parts.len() == 2 && sign(&parts[1].text) && name(left) && !rows.iter().any(|r| r == left.trim()) {
            rows.push(left.trim().to_string());
        }
    }
    let positive = n.trim_matches(['(', ')']).trim().parse::<u64>().is_ok_and(|n| n > 0);
    match &rows[..] {
        [one] => return Ok(one.clone()),
        [_, _, ..] if !positive => return Err(format!("{} の組の行が {} の {} つあり、どの単位元か決まりません。台を付けた記号で書いてください", key.shown(), rows.join("・"), rows.len())),
        _ => {}
    }
    let own = |l: &&&str| declaration(l, params, &|_| false).is_some_and(|d| d.key == *key);
    let defined = |g: &String| lines.iter().any(|l| l.split_once('=').is_some_and(|p| p.0.trim() == g));
    let size = rule.and_then(|f| operand(&f.left)).map_or(1, |v| v.len());
    let set = key.of.clone().filter(defined).or_else(|| lines.iter().filter(own).find_map(|l| declared_on(l))).unwrap_or_else(|| if size > 1 { format!("ℝ^({size})") } else { "ℝ".into() });
    let row = format!("=({set},{})", key.text());
    let at = made.iter().position(|m| m.ends_with(&row)).unwrap_or(made.len());
    let k = format!("{{own{}pow{at}}}", crate::generic::MARK);
    if at == made.len() {
        made.push(format!("{k}{row}"));
    }
    Ok(k)
}

/// 公理だけで決められる記号（宣言が無くても、ほかに意味のある記号と、代数の行の記号は入れない）
const ABSTRACT: [char; 5] = ['⋆', '⋄', '⊞', '⊠', '⊘'];

/// 式の一覧と、これから読む行の、演算の宣言をそろえる。公理だけの演算（文書 43 の OP6）の行は、先に抜き出す
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if src.lines().chain(rows.iter().map(String::as_str)).any(|l| plain_letters(l).is_some()) {
        let read = src.lines().map(|l| plain_letters(l).unwrap_or_else(|| l.to_string())).collect::<Vec<_>>().join("\n");
        rows.iter_mut().for_each(|r| if let Some(new) = plain_letters(r) { *r = new });
        return Ok(Some(open(&read, rows, params)?.unwrap_or(read)));
    }
    crate::structure::theory::clear();
    let marked = |l: &str| l.contains("@law(");
    let any = |l: &str| l.contains('=') && (l.contains(ABSTRACT) || l.contains(['}', '⊔'])) || marked(l) || l.starts_with("@op(");
    if !src.lines().chain(rows.iter().map(String::as_str)).any(any) {
        return opened(src, rows, params);
    }
    let read = rows.to_vec();
    let own: Vec<&str> = read.iter().map(|r| r.trim()).filter(|r| !src.lines().any(|l| l.trim() == *r)).collect();
    let lines: Vec<&str> = src.lines().map(str::trim).chain(own).filter(|l| !l.is_empty()).collect();
    let theories = theories(&lines, params);
    crate::structure::theory::listed(&theories);
    let mut touched = false;
    let mut kept: Vec<String> = Vec::new();
    // 式の無い宣言 @op(⋆;A×A;A) も、公理の行と一緒に抜き出す
    let bare = |l: &str| declaration(l, params, &|_| false).filter(|d| d.body.is_none()).and_then(|d| Some((theories.iter().find(|t| t.owns(&d.key.page()))?, d.key.page())));
    for l in src.lines() {
        if theories.iter().any(|t| t.index(l).is_some()) || bare(l).is_some() {
            touched = true;
        } else {
            touched |= marked(l);
            kept.push(crate::structure::theory::unmarked(l).1.to_string());
        }
    }
    for (r, l) in rows.iter_mut().zip(&read) {
        if let Some((t, k)) = theories.iter().find_map(|t| t.index(l).map(|k| (t, k))) {
            *r = crate::structure::theory::remember(t, k, None);
            touched = true;
        } else if let Some((t, page)) = bare(l) {
            *r = crate::structure::theory::remember(t, crate::structure::theory::DECLARATION, Some(page));
            touched = true;
        } else if marked(l) {
            *r = crate::structure::theory::unmarked(l).1.to_string();
        }
    }
    if !touched {
        return opened(src, rows, params);
    }
    let src = kept.join("\n");
    // 印になった行は、そのまま
    let at: Vec<usize> = (0..rows.len()).filter(|k| !rows[*k].starts_with("@operationlaw(")).collect();
    let mut rest: Vec<String> = at.iter().map(|k| rows[*k].clone()).collect();
    let out = opened(&src, &mut rest, params)?;
    for (k, r) in at.into_iter().zip(rest) {
        rows[k] = r;
    }
    Ok(Some(out.unwrap_or(src)))
}

/// 決まりの行が無く、公理の行だけのある演算の全部。1 つの行に一緒に出る演算（環の和と積など）は、1 つの集まりに
fn theories(lines: &[&str], params: &Params) -> Vec<std::rc::Rc<crate::structure::theory::Theory>> {
    let found = collected(lines, params);
    // もとの意味のある記号 ⊕・∘ と、束の ⊔・⊓ は、式の無い宣言 ⊕:R×R→R があるときだけ（⊔・⊓ は、使う行が 2 つとも公理の形のとき）
    let bare = |key: &Key| found.iter().any(|f| f.key == *key && f.body.is_none());
    let lattice = lines.iter().any(|l| l.contains('⊔') && l.contains('⊓')) && !lines.iter().any(|l| l.contains(",⊓") || l.contains(",⊔"));
    let open = |key: &Key| ABSTRACT.contains(&key.first()) || key.first() == '{' || lattice && key.of.is_none() && matches!(key.first(), '⊔' | '⊓') || bare(key);
    let mut keys: Vec<Key> = Vec::new();
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for l in lines.iter().filter(|l| l.contains('=') || l.starts_with("@op(")) {
        let cs: Vec<char> = l.chars().collect();
        let mut own = Vec::new();
        for k in 0..cs.len() {
            if let Some((key, _)) = sign_at(&cs, k).filter(|s| open(&s.0)) {
                let at = keys.iter().position(|x| *x == key).unwrap_or_else(|| {
                    keys.push(key);
                    keys.len() - 1
                });
                if !own.contains(&at) {
                    own.push(at);
                }
            }
        }
        rows.push(own);
    }
    if keys.is_empty() {
        return Vec::new();
    }
    let free = |n: &str| !params.contains_key(n) && !taken(lines, n);
    let settled = |key: &Key| {
        found.iter().filter(|f| f.body.is_some()).any(|f| f.key == *key || f.key.sign == key.sign && key.of.is_none())
            // 組の行 M=(A,⋆) の演算は、組の行が決める
            || lines.iter().any(|l| l.split_once('=').is_some_and(|(_, r)| r.trim().starts_with('(') && r.replace(' ', "").contains(&format!(",{}", key.text()))))
    };
    let left: Vec<usize> = (0..keys.len()).filter(|k| !settled(&keys[*k])).collect();
    // 一緒に出る演算をつなぐ
    let mut group: Vec<usize> = (0..keys.len()).collect();
    for r in rows.iter().filter(|r| r.iter().all(|k| left.contains(k))) {
        for k in r.iter().skip(1) {
            let (a, b) = (group[r[0]], group[*k]);
            group.iter_mut().filter(|g| **g == b).for_each(|g| *g = a);
        }
    }
    // ∀a∈G の G: ほかの行で決めていない名前
    let carrier = |t: &str| name(t) && t.starts_with(char::is_uppercase) && free(t);
    let mut out = Vec::new();
    for head in left.iter().filter(|k| left.iter().find(|j| group[**j] == group[**k]) == Some(k)) {
        let own: Vec<&Key> = left.iter().filter(|k| group[**k] == group[*head]).map(|k| &keys[*k]).collect();
        let at = |cs: &[char], k: usize| sign_at(cs, k).and_then(|s| Some((own.iter().position(|x| **x == s.0)?, s.1)));
        let signs = own.iter().map(|k| crate::structure::axiom_rows::Sign { shown: k.shown(), page: k.page(), loose: k.loose() }).collect();
        out.extend(crate::structure::theory::collect(lines, signs, &at, &free, &carrier).map(std::rc::Rc::new));
    }
    out
}

/// 演算の宣言をそろえる（冪 `a^(⋆n)` を開いてから）
fn opened(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let marked = |l: &str| l.contains("^(") && exponent(&l.chars().collect::<Vec<_>>(), 0).is_some();
    let read = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(read.iter().map(String::as_str)).collect();
    let found = || collected(&lines, params);
    // 決まりの行の無い ⋄・⊘ は、ほかに意味の無い記号
    for r in rows.iter() {
        if let Some(c) = r.chars().find(|c| matches!(c, '⋄' | '⊘')) {
            if !lines.iter().any(|l| l.contains(c) && (l.starts_with("@op(") || l.contains('↦'))) && !found().iter().any(|f| f.key.first() == c) {
                return Err(undeclared(&Key { sign: c.to_string(), of: None }));
            }
        }
    }
    if !lines.iter().any(|l| marked(l)) {
        return settle(src, rows, params);
    }
    let found = found();
    // 回数が ∀ で動く文字の冪の法則
    exponents::take(rows, &|key| {
        let settled = |f: &&Found| f.right.is_some() && f.body.is_some();
        let same: Vec<&Key> = found.iter().filter(settled).map(|f| &f.key).filter(|k| *k == key || k.sign == key.sign && key.of.is_none()).collect();
        same.iter().find(|k| **k == key).or(if let [one] = &same[..] { Some(one) } else { None }).map(|k| (*k).clone())
    });
    let read = rows.to_vec();
    let mut made = Vec::new();
    for (r, new) in read.iter().zip(rows.iter_mut()) {
        *new = powered(r, &found, &lines, &mut made, params)?;
    }
    let mut out: Vec<String> = src.lines().map(|l| powered(l, &found, &lines, &mut made, params).unwrap_or_else(|_| l.to_string())).collect();
    out.extend(made);
    let src = out.join("\n");
    Ok(Some(settle(&src, rows, params)?.unwrap_or(src)))
}

/// 演算の宣言の全部（`taken`: ほかの行で決めた名前は、宣言の文字でない）
fn collected(lines: &[&str], params: &Params) -> Vec<Found> {
    // ほかの行で決めた名前は、宣言の文字でない（A=…・B=… の後の A△B=C は、値の等式）。y=x⊕v の y は座標で、名前を決めた行でない
    let taken = |n: &str| taken(lines, n);
    let mut found: Vec<Found> = Vec::new();
    // ベクトル空間の行 V=(台,⊕,⊙) があれば、⊕・⊙ は `space` が読む
    let vectors = lines.iter().any(|l| l.contains(",⊕,") && l.contains(",⊙)")) && !both_inside(lines);
    // 1 回目は、文でない宣言。∀ の行は、ほかに宣言が無いときだけ
    for claims in [false, true] {
        for l in lines {
            let Some(d) = declaration(l, params, &taken).filter(|d| d.claim == claims) else { continue };
            if d.key.of.as_ref().is_some_and(|k| structured(k, lines)) || vectors && d.key.of.is_none() && matches!(d.key.first(), '⊕' | '⊙') {
                continue;
            }
            match found.iter_mut().find(|f| f.key == d.key) {
                Some(f) if f.body.is_none() => *f = d,
                Some(_) => {}
                None => found.push(d),
            }
        }
    }
    found
}

/// ⊕ と ⊙ が、どちらも台の元 2 つの演算か（環など）: ⊙ の 1 つ目の文字が、⊕ の文字と同じ。ベクトル空間の $c\odot x$ は、違う文字で書く
fn both_inside(lines: &[&str]) -> bool {
    let letters = |c: char| lines.iter().filter_map(|l| left_side(l.split_once('=')?.0)).find(|s| s.0.first() == c && s.0.of.is_none()).and_then(|s| Some([operand(&s.1)?, operand(&s.2?)?]));
    matches!((letters('⊕'), letters('⊙')), (Some([a, b]), Some([c, _])) if a.len() == 1 && c.len() == 1 && (a == c || b == c))
}

/// ほかの行で決めた名前か
fn taken(lines: &[&str], n: &str) -> bool {
    !coordinate(n) && lines.iter().any(|l| l.split_once('=').is_some_and(|(a, _)| a.trim() == n))
}

/// 式の一覧 `src` と、これから読む行 `rows` の、演算の宣言をそろえる。返すのは、そろえた `src`（決めた演算が無ければ None）。
///
/// 使う行の演算が決まらないとき（同じ記号が 2 つの台にある・式の無い宣言）は、その行だけの誤り
fn settle(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    let read = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(read.iter().map(String::as_str)).collect();
    let quick = |l: &&str| l.contains(|c| SIGNS.iter().any(|s| s.0 == c)) || l.contains("@op(") || l.contains("^(∗)=") || INDEXED.iter().any(|c| l.contains(&format!("{c}_("))) || l.contains("} ") && l.contains('=');
    if !lines.iter().any(quick) {
        forget();
        return Ok(None);
    }
    let taken = |n: &str| taken(&lines, n);
    let found = collected(&lines, params);
    if found.is_empty() {
        forget();
        return Ok(None);
    }
    let mut own: Vec<Own> = Vec::new();
    let mut names = Vec::new();
    let broad = |f: &Found| f.body.as_ref().is_some_and(|b| general(f, "f", b).is_some());
    for f in found.iter().filter(|f| f.right.is_some() && (!f.key.kept() || broad(f))) {
        let Some(sign) = char::from_u32(FIRST + own.len() as u32).filter(|_| own.len() < MOST as usize) else { return Err("決めた演算が多すぎます（256 個まで）".into()) };
        let call = general_name(own.len());
        let call = general(f, &call, f.body.as_deref().unwrap_or("")).map(|_| call);
        own.push(Own { key: f.key.clone(), sign, call, loose: f.key.loose() });
        names.push(Told { shown: f.key.shown(), page: f.key.page(), ..Told::default() });
    }
    PLAIN.with(|p| p.borrow_mut().clear());
    SHOWN.with(|s| *s.borrow_mut() = names);
    let postfix = found.iter().find(|f| f.right.is_none() && f.body.is_some()).cloned();
    let function = postfix_name();
    let calls = |l: &str| -> Result<String, String> {
        let mut l = replaced(l, &own);
        // K ⊨ … の中の演算は、`algebra` が K の演算と見比べて読む
        if !l.contains(['⊨', '⊭']) {
            for loose in [true, false] {
                let named: Vec<(char, String)> = own.iter().enumerate().filter(|(_, o)| o.loose == loose && (loose || o.call.is_some())).map(|(k, o)| (o.sign, o.call.clone().unwrap_or_else(|| function_name(k)))).collect();
                if !named.is_empty() {
                    l = called(&l, &named.iter().map(|(c, n)| (*c, n.as_str())).collect::<Vec<_>>(), loose)?;
                }
            }
        }
        Ok(if postfix.is_some() { starred(&l, &function) } else { l })
    };
    let uses = |l: &str| calls(l).unwrap_or_else(|_| l.to_string());
    // 宣言の行を、そろえた形に
    let row = |f: &Found| -> Option<String> {
        let body = uses(f.body.as_ref()?);
        Some(match &f.right {
            None => format!("{function}({})={body}", f.left),
            Some(_) if own.iter().any(|o| o.key == f.key && o.call.is_some()) => {
                let call = own.iter().find(|o| o.key == f.key)?.call.clone()?;
                general(f, &call, &body)?
            }
            Some(r) => {
                let sign = own.iter().find(|o| o.key == f.key).map_or(f.key.first(), |o| o.sign);
                format!("{}{sign}{r}={body}", f.left)
            }
        })
    };
    // 組を受ける演算の、中置きの形の行
    let infix = |f: &Found| -> Option<String> {
        let o = own.iter().find(|o| o.key == f.key && o.call.is_some())?;
        let r = f.right.as_ref()?;
        let small = [&f.left, r].iter().all(|t| operand(t).is_some_and(|v| v.iter().all(|n| !n.starts_with(char::is_uppercase) && !applied(f.body.as_deref().unwrap_or(""), n))));
        small.then(|| Some(format!("{}{}{r}={}", f.left, o.sign, uses(f.body.as_ref()?)))).flatten()
    };
    // 宣言の行の説明（どの書き方の行でも同じ）
    for f in &found {
        let Some(line) = row(f) else { continue };
        let s = f.key.shown();
        let form = f.right.as_ref().map_or(format!("{}^{s}", f.left), |r| format!("{} {s} {r}", f.left));
        let what = format!("演算 {s} の定義（{form} の形で使います）");
        SHOWN.with(|all| {
            let mut all = all.borrow_mut();
            let rule = f.right.as_ref().and_then(|r| Some((vec![operand(&f.left)?, operand(r)?], uses(f.body.as_ref()?))));
            let on = lines.iter().find_map(|l| typed(l, &f.key));
            let sets = on.clone().map(|on| on.map(|s| interval_named(&lines, &s).unwrap_or(s)));
            match own.iter().position(|o| o.key == f.key) {
                Some(k) => {
                    let call = own[k].call.clone();
                    all[k] = Told { line, what, rule, general: call.is_some(), on, sets, call: call.unwrap_or_else(|| function_name(k)), ..all[k].clone() };
                }
                None if f.right.is_some() => PLAIN.with(|p| p.borrow_mut().push((f.key.first(), Told { shown: s, page: f.key.page(), line, what, rule, general: false, on, sets, call: crate::algebra::star_name(f.key.first()) }))),
                None if f.right.is_none() => all.push(Told { shown: s, page: f.key.page(), line, what, ..Told::default() }),
                None => {}
            }
        });
    }
    let settled = |l: &str| -> Option<Result<String, String>> {
        let d = declaration(l, params, &taken)?;
        let f = found.iter().find(|f| f.key == d.key)?;
        if d.claim && !f.claim {
            return None;
        }
        // 2 つ目の宣言は、宣言でなく式の行
        if d.body.is_some() && d.body != f.body {
            return None;
        }
        if f.plain && f.key.kept() && d.plain && !own.iter().any(|o| o.key == f.key) {
            return Some(Ok(l.to_string()));
        }
        Some(row(f).ok_or_else(|| {
            let s = f.key.shown();
            format!("{s} の式がまだありません（x {s} y = … の行を足してください）")
        }))
    };
    // 添字の無い記号の、1 つしか無い演算（D2）か、決まらない理由（D3）
    let bare = |l: &str| -> Result<String, String> {
        let cs: Vec<char> = l.chars().collect();
        let mut out = String::new();
        let mut k = 0;
        while k < cs.len() {
            if let Some((key, end)) = sign_at(&cs, k).filter(|s| s.0.of.is_none() && !INDEXED.contains(&s.0.first()) && !found.iter().any(|f| f.key == s.0)) {
                let same: Vec<&Found> = found.iter().filter(|f| f.key.sign == key.sign && f.body.is_some()).collect();
                let alone = !SIGNS.iter().any(|s| s.1 && s.0 == key.first());
                match &same[..] {
                    [one] if alone => {
                        out.push_str(&one.key.text());
                        k = end;
                        continue;
                    }
                    [_, _, ..] if alone && !l.contains(['⊨', '⊭']) && carrier_in(l).is_some_and(|g| same.iter().any(|f| f.key.of.as_ref() == Some(&g))) => {
                        out.push_str(&Key { of: carrier_in(l), ..key }.text());
                        k = end;
                        continue;
                    }
                    [_, _, ..] if alone && !l.contains(['⊨', '⊭']) => {
                        let all: Vec<String> = same.iter().filter_map(|f| f.key.of.clone()).collect();
                        let s = key.shown();
                        return Err(format!("{s} は {} の {} つにあります。どれかが決まるように、{s}_{} のように書いてください", all.join("・"), all.len(), all[0]));
                    }
                    _ => {}
                }
            }
            out.push(cs[k]);
            k += 1;
        }
        Ok(out)
    };
    // 式の無い宣言だけの演算を使った行
    let missing = |l: &str| found.iter().find(|f| f.body.is_none() && l.contains(&f.key.text())).map(|f| f.key.shown());
    // 値が関数の演算
    let whole: Vec<String> = own.iter().filter_map(|o| Some((o.call.clone()?, found.iter().find(|f| f.key == o.key)?))).filter(|(c, f)| general(f, c, f.body.as_deref().unwrap_or("")).is_some_and(|g| g.contains(")(x)="))).map(|o| o.0).collect();
    let function = |n: &str| (name(n) || n.starts_with('{') && n.ends_with('}')) && lines.iter().any(|l| l.split_once('=').is_some_and(|(h, _)| ["x", "t"].iter().any(|v| h.replace(' ', "") == format!("{n}({v})"))));
    let mut out: Vec<String> = Vec::new();
    for l in src.lines() {
        match settled(l) {
            Some(Ok(new)) => {
                // 組の行 D=(台,⋆) の表のために、中置きの形でも渡す（組の演算だけ）
                for one in declaration(l, params, &taken).and_then(|d| infix(found.iter().find(|f| f.key == d.key)?)).into_iter().chain([new]) {
                    if !out.contains(&one) {
                        out.push(one);
                    }
                }
            }
            Some(Err(_)) => {}
            None => {
                // これから読む行そのもの（h=u⋆v）は、名前だけの定義の行のまま（図 y = h(x) を描く道）
                let define = !read.iter().any(|r| r.trim() == l.trim());
                let l = uses(&bare(l).unwrap_or_else(|_| l.to_string()));
                out.push(if whole.is_empty() { l } else { lifted(&l, &whole, &function, define).unwrap_or(l) });
            }
        }
    }
    for r in rows.iter_mut() {
        *r = match settled(r) {
            Some(new) => new?,
            None => {
                // 同じ記号の、2 つ目の宣言
                if let Some(d) = Some(&*r).filter(|r| r.starts_with("@op(")).and_then(|r| declaration(r, params, &taken)) {
                    let s = d.key.shown();
                    return Err(format!("{s} は、ほかの行で別の決まりにしてあります。台が違う演算なら、{s}_G のように台の名前を付けて分けてください"));
                }
                if let Some(s) = missing(r) {
                    return Err(format!("{s} の式がまだありません（x {s} y = … の行を足してください）"));
                }
                let l = calls(&bare(r)?)?;
                if whole.is_empty() { l } else { lifted(&l, &whole, &function, false).unwrap_or(l) }
            }
        };
    }
    Ok(Some(out.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(src: &[&str], row: &str) -> (Vec<String>, Result<String, String>) {
        let mut rows = [row.to_string()];
        let out = open(&src.join("\n"), &mut rows, &Params::default());
        match out {
            Ok(s) => (s.unwrap_or_default().lines().map(shown).collect(), Ok(shown(&rows[0]))),
            Err(e) => (Vec::new(), Err(e)),
        }
    }

    /// どの書き方の宣言も、同じ行になる
    #[test]
    fn every_way_to_declare_is_the_same_row() {
        for d in ["x⋆y=x+y+xy", "x⋆y=x+y+xy, x,y∈ℝ", "x⋆y=x+y+xy, x∈ℝ,y∈ℝ", "@forall(x) @forall(y) x⋆y=x+y+xy", "@forall(x∈A) @forall(y∈A) (x⋆y=x+y+xy)", "@op(⋆;ℝ×ℝ;ℝ)x⋆y=x+y+xy", "⋆(x,y)=x+y+xy"] {
            assert_eq!(opened(&[d], "2⋆3"), (vec!["x⋆y=x+y+xy".to_string()], Ok("2⋆3".to_string())), "{d}");
        }
    }

    /// 文と宣言を取り違えない
    #[test]
    fn statements_are_not_declarations() {
        let p = Params::default();
        for l in ["x⋆y=y⋆x", "x⋆x=3", "x⊕y=1", "@forall(x) @forall(y) x⊕y=x+y-2xy", "x⊕y=(x∧¬y)∨(¬x∧y)", "A△B=C", "x⋆y=1", "A^(∗)=A", "x+y=xy"] {
            assert!(declaration(l, &p, &|_| false).is_none(), "{l}");
        }
        // ほかに宣言があれば、∀ の行は文のまま
        assert_eq!(opened(&["x⋆y=x+y"], "@forall(x) @forall(y) x⋆y=x+y+xy").1, Ok("@forall(x) @forall(y) x⋆y=x+y+xy".into()));
    }

    /// ⊕ は和の強さ、⊗・⊙ は積の強さ。組の行の記号には、相手が無い
    #[test]
    fn sums_are_looser_than_products() {
        let two = ["a⊕b= max (a,b)", "a⊙b=a+b+1"];
        assert_eq!(opened(&two, "2⊙3⊕2⊙4").1, Ok("{own0ǀop}(2⊙3,2⊙4)".into()));
        assert_eq!(opened(&two, "1⊕2⊕3").1, Ok("{own0ǀop}({own0ǀop}(1,2),3)".into()));
        assert_eq!(opened(&two, "M=(ℝ,⊕,⊙)").1, Ok("M=(ℝ,⊕,⊙)".into()));
        assert_eq!(opened(&["x⊕y=x y", "a⊙x=x^(a)"], "V=(ℝ,⊕,⊙)").1, Ok("V=(ℝ,⊕,⊙)".into()));
    }

    /// 組・集合・関数の演算は、一般の定義の関数になる
    #[test]
    fn operations_on_other_things_are_general_definitions() {
        let f = "{gen0ǀop}";
        let (src, row) = opened(&["(a,b)⋆(c,d)=(ac,ad+b)"], "(2,1)⋆(3,4)");
        assert!(src[0] == "(a,b)⋆(c,d)=(ac,ad+b)" && src[1].starts_with(&format!("{f}(p,q)=(")) && src[1].contains("p_1"), "{src:?}");
        assert_eq!(row, Ok(format!("{f}((2,1),(3,4))")));
        assert_eq!(opened(&["A⋆B=(A∪B)∖(A∩B)"], "S⋆T").1, Ok(format!("{f}(S,T)")));
        assert_eq!(opened(&["f⋆g=@int(t,0,x)(f(t)g(x-t))"], "(p⋆q)(1)"), (vec![format!("{f}(f,g)(x)=@int(t,0,x)(f(t)g(x-t))")], Ok(format!("{f}(p,q)(1)"))));
        assert_eq!(opened(&["(a,b)⋆(c,d)=(ac,ad+b)"], "@forall(p∈A) p⋆p=p").1, Ok(format!("@forall(p∈A) {f}(p,p)=p")));
    }

    /// 式の無い宣言・2 つの台の同じ記号は、黙って掛け算にしない
    #[test]
    fn an_unsettled_operation_is_refused() {
        assert!(opened(&["@op(⋆;ℝ×ℝ;ℝ)"], "2⋆3").1.unwrap_err().contains("式がまだありません"));
        let two = ["x⋆_(G)y=x+y", "x⋆_(H)y=xy"];
        assert!(opened(&two, "2⋆3").1.unwrap_err().contains("G・H"));
        assert_eq!(opened(&two, "2⋆_(G)3+2⋆_(H)3").1, Ok("2⋆_G3+2⋆_H3".into()));
        // 1 つだけなら、添字なしでも
        assert_eq!(opened(&two[..1], "2⋆3").1, Ok("2⋆_G3".into()));
    }
}
