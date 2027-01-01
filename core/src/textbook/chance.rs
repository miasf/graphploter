//! 確率と期待値の、教科書の公式（どの事象・どの確率変数でも成り立つか）。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $P(A\cup B)=P(A)+P(B)-P(A\cap B)$・$P(A^c)=1-P(A)$・$P(A\mid B)=\frac{P(A\cap B)}{P(B)}$ | [`events`]: 事象を、互いに重ならない細かい部分に分ける |
//! | $V[aX+b]=a^2V[X]$・$V[X]=E[X^2]-(E[X])^2$・$\operatorname{Cov}(X,Y)=E[XY]-E[X]E[Y]$ | [`moments`]: 平均の線形性で、積の平均の式にそろえる |
//! | $X\sim\mathrm{Exp}(\lambda)$ の下の $P(X>t)=e^{-\lambda t}$（母数が文字） | [`density`]: 分布の式を入れた ∀ の文に |
//! | $X\sim B(n,p)$ の下の $E[X]=np$・$V[X]=np(1-p)$（母数が文字） | [`moments`]: 分布の積率の式（[`laws`]） |
//!
//! | $\rho(X,Y)=\frac{\operatorname{Cov}(X,Y)}{\sigma(X)\sigma(Y)}$・$E[E[X\mid Y]]=E[X]$・$P(\lvert X\rvert\ge a)\le\frac{E[\lvert X\rvert]}a$ | [`claims`]: 両辺を文字のままそろえる・不等式の定理・有限個の場合の反例 |
//! | $X+Y\sim\mathrm{Po}(\lambda+\mu)$・$X_{(k)}\sim\mathrm{Beta}(k,n-k+1)$ | [`named`]: 分布の族の性質 |
//! | $E[e^{tX}]=\dots$・$P(\max X_i\le x)=x^n$・$\forall t\in\mathbb R\ P(X>t)=e^{-\lambda t}$ | [`transforms`]: 分布の式を入れた ∀ の文と、数での反例 |
//! | $\bar X_n\xrightarrow{P}\mu$ | [`tendency`]: 平均と分散の極限 |
//! | $P(\bigcup A_i)\le\sum P(A_i)$ | [`unions`]: 起こる個数ごとに |
//! | $\sum(x_i-\bar x)^2\ge0$・$V[X]=\sum(x_i-m)^2p_i$ | [`listed`]: 番号の和を平均に |
//!
//! | $X\sim U(0,1),\ Y=X^2$ の下の $f_Y(y)=\frac1{2\sqrt y}$ | [`changed`]: $y=g(x)$ と置いて比べる |
//! | $E[g(Y)E[X\mid Y]]=E[g(Y)X]$ | [`functions`]: $g(Y)$ を、$Y$ で決まる確率変数に |
//!
//! 事象・確率変数に中身を決めた行があるときと、確率・平均の値を与えた行があるときは、今までの道（`views/random`）が答える

mod bounds;
mod changed;
mod claims;
mod density;
pub(super) mod events;
mod expected;
mod finite;
mod functions;
mod laws;
mod listed;
mod moments;
mod named;
mod spelling;
pub(crate) mod poly;
mod tendency;
mod transforms;
mod tree;
mod unions;

use super::{depends, Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::Rat;
use crate::views::set_of_sets::outside;

/// 答え: 種類の文と、使った行の名前
type Told = Option<(String, Vec<String>)>;

/// 答えの出なかった主張
const UNSURE: &str = "真か偽か、この方法では決められません";

#[derive(Clone, Copy, PartialEq, Debug)]
enum Sign {
    Eq,
    /// 左 ≤ 右
    Le,
    /// 左 < 右
    Lt,
}

/// 関係 1 つだけの文 `左 = 右`（≥・> は左右を入れ替え、入れ替えたかも返す）
fn relation(text: &str) -> Option<(String, Sign, String, bool)> {
    let signs = outside(text, |c| "=<>≤≥≠≈".contains(c));
    let (at, c) = *signs.first()?;
    let (sign, swap, end) = match (c, signs.len()) {
        ('=', 1) => (Sign::Eq, false, at + 1),
        ('<', 1) => (Sign::Lt, false, at + 1),
        ('>', 1) => (Sign::Lt, true, at + 1),
        ('≤', 1) => (Sign::Le, false, at + c.len_utf8()),
        ('≥', 1) => (Sign::Le, true, at + c.len_utf8()),
        ('<' | '>', 2) if signs[1] == (at + 1, '=') => (Sign::Le, c == '>', at + 2),
        _ => return None,
    };
    let (l, r) = (text[..at].trim().to_string(), text[end..].trim().to_string());
    (!l.is_empty() && !r.is_empty()).then_some(if swap { (r, sign, l, true) } else { (l, sign, r, false) })
}

/// 同じ向きの不等号 2 つの文 `a<=b<=c` を、2 つの文に
fn chain(text: &str) -> Option<(String, String)> {
    let signs: Vec<(usize, char)> = outside(text, |c| "=<>≤≥≠≈⇒".contains(c));
    let heads: Vec<(usize, char)> = signs.iter().filter(|(k, c)| !(*c == '=' && signs.contains(&(k.wrapping_sub(1), '<')) || *c == '=' && signs.contains(&(k.wrapping_sub(1), '>')))).copied().collect();
    let [(a, x), (b, y)] = heads.as_slice() else { return None };
    let up = |c: char| matches!(c, '<' | '≤');
    let down = |c: char| matches!(c, '>' | '≥');
    let after = |k: usize, c: char| k + c.len_utf8() + usize::from(text[k + c.len_utf8()..].starts_with('='));
    (up(*x) && up(*y) || down(*x) && down(*y)).then(|| (text[..*b].trim().to_string(), text[after(*a, *x)..].trim().to_string()))
}

/// `頭(中身)`・`頭[中身]` を、決まった名前に置き換えた文と、頭の番号・中身の並び
fn lifted(text: &str, heads: &[&str]) -> Option<(String, Vec<(usize, String)>)> {
    let (mut out, mut found, mut at) = (String::new(), Vec::new(), 0);
    'next: while at < text.len() {
        let rest = &text[at..];
        let before = text[..at].chars().next_back();
        for (k, h) in heads.iter().enumerate() {
            let Some(after) = rest.strip_prefix(h) else { continue };
            // 名前の途中（`_E`・`{hat_E}`・大文字の並び）は、頭でない
            if h.len() == 1 && before.is_some_and(|c| c == '_' || c == '\\' || c == '{' || c.is_uppercase()) {
                continue;
            }
            let gap = after.len() - after.trim_start().len();
            let body = &after[gap..];
            if !body.starts_with(['(', '[']) {
                continue;
            }
            let end = crate::views::set_of_sets::thin(body)?;
            out += &format!(" {} ", placeholder(found.len()));
            found.push((k, body[1..end].trim().to_string()));
            at += h.len() + gap + end + 1;
            continue 'next;
        }
        let c = rest.chars().next()?;
        out.push(c);
        at += c.len_utf8();
    }
    Some((out, found))
}

/// k 番目の値の、式の中での名前
fn placeholder(k: usize) -> String {
    format!("{{hat_q{}}}", 9000 + k)
}

/// 式の文を、値の名前ごとの式を使って比に
fn value(text: &str, found: &[poly::Frac], leaf: &dyn Fn(&str) -> Option<poly::Frac>) -> Option<poly::Frac> {
    let e = crate::parser::parse(text).ok()?;
    poly::read(&e, &|n| {
        let k = n.strip_prefix("hat_q").and_then(|t| t.parse::<usize>().ok()).and_then(|k| k.checked_sub(9000));
        k.map_or_else(|| leaf(n), |k| found.get(k).cloned())
    })
}

fn shown(r: &Rat) -> String {
    r.to_string()
}

/// 番号 1 文字の付いた小文字 `a_(n)=` で始まる、確率・平均の数列を決める行か
fn sequence(line: &str) -> bool {
    let Some((head, body)) = line.split_once('=') else { return false };
    let c: Vec<char> = head.chars().filter(|c| !c.is_whitespace()).collect();
    matches!(c.as_slice(), [a, '_', '(', n, ')'] if a.is_ascii_lowercase() && n.is_ascii_lowercase()) && ["E[", "V[", "@mean(", "@var(", "@prob(", "P("].iter().any(|h| body.contains(h))
}

/// ほかの段より先に読む行（[`first`]）かもしれないか
pub(crate) fn early(row: &str, src: &str) -> bool {
    src.contains('∼') && ["f_(", "F_(", "@prob("].iter().any(|h| row.trim_start().starts_with(h)) || functions::maybe(row)
}

/// 式で決めた確率変数の密度と、決めていない関数の条件つき平均。分布を決める行・関数を決める行と読む段より先に
pub(crate) fn first(t: &str, sheet: &Sheet) -> Option<String> {
    let (kind, used) = changed::read(t, sheet).or_else(|| functions::read(t, sheet))?;
    crate::derivatives::remember(used);
    Some(answer(Answer { kind, latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if let Some((own, lines)) = spelling::plain(t, sheet) {
        let wide = Sheet::new(sheet.params, &lines, &[own.clone()]);
        return read(&own, &wide, notes);
    }
    // 数列の定義 $a_n=E[G\mid G>n]-n$
    if sequence(t) {
        return Ok(None);
    }
    // 正規分布の確率は、標準化して erf の形をそろえる道が先
    let normal = t.contains("@prob(") && sheet.others.iter().filter_map(|l| l.split_once('∼')).filter_map(|(_, r)| crate::views::random_law(r)).any(|l| l.0 == "N");
    if let Some((new, note, name)) = density::read(t, sheet).filter(|_| !normal) {
        notes.push(note);
        depends(&new, vec![name]);
        return Ok(Some(new));
    }
    if t.contains('∼') || t.contains("@converges(") || t.contains("@lim(") {
        return Ok(named::read(t, t, sheet).or_else(|| tendency::read(t, sheet)).map(told_as));
    }
    if let Some((out, used)) = transforms::read(t, t, sheet) {
        return Ok(Some(match out {
            transforms::Out::Told(kind) => told_as((kind, used)),
            transforms::Out::Statement(new, note) => {
                notes.push(note);
                depends(&new, used);
                new
            }
        }));
    }
    if let Some(told) = listed::weighted(t, sheet).or_else(|| unions::read(t, t, sheet)) {
        return Ok(Some(told_as(told)));
    }
    if t.starts_with("@forall(") || t.contains("@prob(@cases(") && !t.contains(['∃', '⦃', '⟦']) {
        return Ok(claims::read(t, t, sheet).map(told_as));
    }
    if t.starts_with("@derived") || t.contains(['∀', '∃', '⦃', '⟦', ';']) || t.contains("@forall") || t.contains("@exists") {
        return Ok(None);
    }
    // $\operatorname{Var}(X)=E[(X-E[X])^2]$ の行を、ほかの行が $\operatorname{Var}(Y)$ と使っていれば、名前の定義のまま
    if let Some((name, args)) = crate::parser::definition_head(t) {
        let head = crate::views::written(&name);
        let used = |l: &String| {
            l.match_indices(head.as_str()).any(|(at, _)| {
                let rest = l[at + head.len()..].trim_start();
                let inside = rest.starts_with('(').then(|| crate::views::set_of_sets::matching(rest)).flatten().map(|end| rest[1..end].replace(' ', ""));
                inside.is_some_and(|i| i != args.join(","))
            })
        };
        let plain = args.iter().all(|a| !sheet.others.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| crate::views::set_of_sets::name_of(h).as_ref() == Some(a))));
        if plain && name != "P" && sheet.others.iter().any(|l| l.trim() != t && used(l)) {
            return Ok(None);
        }
    }
    // 条件だけの行 $X\perp Y$（ほかの行の公式が使う）
    if let Some((a, b)) = t.split_once(['⟂', '⊥']).and_then(|(a, b)| Some((crate::views::set_of_sets::name_of(a)?, crate::views::set_of_sets::name_of(b)?))) {
        // $P_X\perp P_Y$ は測度の関係
        let letter = |n: &str| n.starts_with(|c: char| c.is_ascii_uppercase()) && n[1..].bytes().all(|b| b.is_ascii_digit());
        let free = |n: &str| !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !sheet.others.iter().any(|l| l.trim() != t && l.split_once('=').is_some_and(|(h, _)| crate::views::set_of_sets::name_of(h).as_deref() == Some(n)));
        // 分布・密度の行があれば、独立かを聞く文
        let about = |l: &String| crate::generic::Scan::new(l).is_none_or(|s| s.names().iter().any(|n| *n == a || *n == b));
        let told = sheet.others.iter().filter(|l| about(l)).any(|l| l.trim() != t && ["∼", "f_(", "F_(", "p_(", "@prob(", "P(", "@givenlaw", "@lawc"].iter().any(|w| l.contains(w)));
        if letter(&a) && letter(&b) && free(&a) && free(&b) && !told {
            let kind = format!("条件: {} と {} は独立（確率・期待値の公式の行が使います）", crate::expand::screen_name(&a), crate::expand::screen_name(&b));
            return Ok(Some(answer(Answer { kind, latex: String::new() })));
        }
    }
    // 番号の文字の付いた事象 $A_k$ は、1 つの事象
    if let Some(new) = events::lettered(t) {
        if let Some((kind, used)) = events::read(&new.0, t, sheet) {
            return Ok(Some(told_as((kind.replace(&new.1, &new.2), used))));
        }
    }
    let one = |p: &str| match events::read(p, t, sheet).or_else(|| moments::read(p, t, sheet)) {
        Some(k) if k.0 != UNSURE => Some(k),
        k => claims::read(p, t, sheet).or(k),
    };
    // 並べた公式 $E[X]=np,\ V[X]=np(1-p)$ は「かつ」。数だけの分布の値を並べた行は、文にして値の道へ
    let parts = crate::views::set_of_sets::split(t, |c| c == ',' || c == '∧');
    if parts.len() > 1 && parts.iter().all(|p| relation(p).is_some() && moments::told(p)) {
        let known = |p: &&str| sheet.others.iter().filter_map(|l| l.split_once('∼')).any(|(h, _)| h.split(',').any(|h| moments::about(p, h.trim())));
        let all: Option<Vec<(String, Vec<String>)>> = parts.iter().map(|p| one(p)).collect();
        if let Some(all) = all {
            let used = all.iter().flat_map(|a| a.1.clone()).collect();
            let kind = all.iter().find(|a| !a.0.starts_with("成り立つ")).or(all.last()).map(|a| a.0.clone()).unwrap_or_default();
            let out = answer(Answer { kind, latex: String::new() });
            depends(&out, used);
            return Ok(Some(out));
        }
        if !t.contains('∧') && parts.iter().all(known) {
            return Ok(Some(parts.iter().map(|p| format!("({})", p.trim())).collect::<Vec<_>>().join("∧")));
        }
        return Ok(None);
    }
    // $0\le P(A)\le1$ は、2 つの不等式の「かつ」
    let told = match chain(t) {
        Some((a, b)) => match (one(&a), one(&b)) {
            (Some(a), Some(b)) => Some(if a.0.starts_with("成り立つ") { b } else { a }),
            _ => None,
        },
        None => one(t),
    };
    Ok(told.map(told_as))
}

/// 平均・分散の値だけを数で与えた行（$E[X]=0$・$\operatorname{Cov}(X,Y)=0$）の下で、値の決まらない行 `line` の主張の答え
/// （`both` でなければ、真のときだけ）
pub(crate) fn under_values(line: &str, lines: &[String], params: &crate::eval::Params, both: bool) -> Option<String> {
    let sheet = Sheet::new(params, lines, &[line.to_string()]);
    claims::read(line.trim(), line.trim(), &sheet).filter(|k| k.0 != UNSURE && (both || k.0.starts_with("成り立つ（真）"))).map(told_as)
}

/// 一覧の条件の下で、どの事象でも成り立つ式なら、その答え
pub(crate) fn always_true(line: &str, lines: &[&str], params: &crate::eval::Params) -> Option<String> {
    let t = line.trim();
    let lines: Vec<String> = lines.iter().filter(|l| l.trim() != t).map(|l| l.to_string()).collect();
    let sheet = Sheet::new(params, &lines, &[t.to_string()]);
    events::read(t, t, &sheet).filter(|k| k.0.starts_with("成り立つ（真）")).map(told_as)
}

/// 値を決めていないデータの、不等式・根号のある式（[`crate::textbook::samples`] の後に読む）
pub(crate) fn data(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let out = data_alone(line, sheet, notes)?;
    Ok(crate::derivatives::elsewhere::settled(out, &[super::sequence_laws::read, super::sum_inequalities::alone], line, sheet, notes))
}

/// [`data`] の、ほかの段に聞かない答え
pub(super) fn data_alone(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    let about = |l: &str| ["@sum(", "@sumset(", "conj(", "{bar_"].iter().any(|w| l.contains(w));
    if !about(t) && !sheet.others.iter().any(|l| about(l)) {
        return Ok(None);
    }
    Ok(listed::data(t, sheet).map(told_as))
}

/// 答えの文
fn told_as((kind, used): (String, Vec<String>)) -> String {
    let out = answer(Answer { kind, latex: String::new() });
    depends(&out, used);
    out
}
