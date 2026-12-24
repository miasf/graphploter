//! 教科書の像の書き方 $f([0,2])$・$f(A\cap B)$・$f(\mathbb R)$・$f^{-1}(f(A))$（文書 36 の RG4）を、解析器が像と読む角括弧の形 `f[…]` に直す。
//!
//! 丸括弧の中が集合なのは、中身の書き方と、一覧の名前から決める:
//!
//! - ほかに読み方の無いもの（$A\cap B$・$[0,2)$・$\mathbb R$・$\{1,2\}$）は、いつも像
//! - 並びとも読める $[0,2]$・集合の名前 1 つの $f(A)$ は、集合どうしの関係（$=$・$\subseteq$ など）で、ほかの辺も集合のときだけ。
//!   $f([0,2])$ だけの行は、今までどおり要素ごとの値の並び（$f(A)$ だけの行は、今までの道が像と読む）
//! - 保存した行の `(0,2)` は、波括弧の {0, 2} かもしれないので、新しく打った行だけ
//!
//! $\sin(\mathbb R)$ のような決まった関数の像は、要素を式で書いた像 `⦃ sin(t)∣t∈ℝ⦄` にする

use super::mark::{self, close, outside, split, text, trimmed, unwrapped, Kind, Names, JOINS, RELATIONS};
use crate::functions::Func;
use crate::parser::Tok;

/// 像を集合として読む、決まった関数（1 変数の初等関数）
/// （$\lvert A\rvert$ は集合の大きさなので入れない）
const KNOWN: [Func; 12] =
    [Func::Sin, Func::Cos, Func::Tan, Func::Asin, Func::Acos, Func::Atan, Func::Sinh, Func::Cosh, Func::Tanh, Func::Exp, Func::Ln, Func::Sqrt];

/// 写像の呼び出し `f(…)`・`f^(-1)(…)`・`f[…]`
struct Call<'c> {
    /// 名前（と ^(-1)）の始まり・開き括弧・閉じ括弧の位置
    from: usize,
    open: usize,
    end: usize,
    arg: &'c [char],
    arity: usize,
    /// 決まった関数の名前の文（利用者の関数なら None）
    known: Option<String>,
    inverse: bool,
}

/// 文の中の、写像の呼び出しの全部（外側だけ。括弧の外にあるもの）
fn calls<'c>(c: &'c [char], names: &Names) -> Vec<Call<'c>> {
    let toks = mark::tokens(c).unwrap_or_default();
    let mut out: Vec<Call> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if out.last().is_some_and(|l| t.pos < l.end) {
            continue;
        }
        let (known, arity) = match &t.tok {
            Tok::Var(n) => match (names.function)(n) {
                Some(k) => (None, k),
                None => continue,
            },
            Tok::Func(f) if KNOWN.contains(f) => (Some(()), 1),
            _ => continue,
        };
        let one = |j: usize| matches!(toks.get(j).map(|t| &t.tok), Some(Tok::Num(n)) if *n == 1.0);
        let is = |j: usize, tok: Tok| toks.get(j).is_some_and(|t| t.tok == tok);
        let inverse = known.is_none() && is(k + 1, Tok::Caret) && is(k + 2, Tok::LParen) && is(k + 3, Tok::Minus) && one(k + 4) && is(k + 5, Tok::RParen);
        let Some(open) = toks.get(if inverse { k + 6 } else { k + 1 }).filter(|t| t.tok == Tok::LParen || t.tok == Tok::LBracket && known.is_none()).map(|t| t.pos) else { continue };
        let Some(end) = close(c, open) else { continue };
        let name = known.map(|_| text(&c[t.pos..open]));
        out.push(Call { from: t.pos, open, end, arg: trimmed(&c[open + 1..end]), arity, known: name, inverse });
    }
    out
}

/// 集合か（像の入ったものも）
fn kind(c: &[char], names: &Names) -> Kind {
    let c = trimmed(c);
    let parts = split(c, JOINS);
    if parts.len() > 1 {
        return if parts.iter().any(|p| kind(p, names) == Kind::No) { Kind::No } else { Kind::Sure };
    }
    if let [call] = calls(c, names).as_slice() {
        if call.from == 0 && call.end + 1 == c.len() {
            return if c[call.open] == '[' { Kind::Sure } else { kind(call.arg, names) };
        }
    }
    let own = names.kind(c);
    if own != Kind::No {
        return own;
    }
    unwrapped(c, '(').filter(|i| split(i, ",").len() == 1).map_or(Kind::No, |i| kind(i, names))
}

/// 波括弧の並びかもしれない、丸括弧の組か
fn braces(c: &[char]) -> bool {
    c.first() == Some(&'(') && unwrapped(c, '(').is_some_and(|i| split(i, ",").len() > 1)
}

/// 像を直した文。`among` は、集合どうしの関係の辺か
fn opened(c: &[char], names: &Names, among: bool) -> String {
    let mut out = String::new();
    let mut from = 0;
    for call in calls(c, names) {
        let sure = match kind(call.arg, names) {
            Kind::Sure if mark::single(call.arg).is_some() => among,
            Kind::Sure => true,
            // (0,1) は、2 変数の関数なら点
            Kind::Maybe if braces(call.arg) => among && names.marked && call.arity == 1,
            Kind::Maybe => among,
            Kind::No => false,
        };
        let inner = opened(call.arg, names, among || sure);
        out.extend(&c[from..call.from]);
        from = call.end + 1;
        match &call.known {
            // 直す所が無ければ、空白もそのまま（違う文になると、像があったことになる）
            _ if (!sure || c[call.open] == '[') && inner == text(call.arg) => out.extend(&c[call.from..=call.end]),
            _ if !sure || c[call.open] == '[' => {
                out.extend(&c[call.from..=call.open]);
                out.push_str(&inner);
                out.push(c[call.end]);
            }
            Some(f) => out.push_str(&format!("⦃{f}(t)∣t∈({inner})⦄")),
            None => {
                out.extend(&c[call.from..call.open]);
                out.push_str(&format!("[{inner}]"));
            }
        }
    }
    out.extend(&c[from..]);
    out
}

/// 全部の行で呼ばれるので、字の並びだけで早く返す: 集合を入れた呼び出しがあるかもしれないか
pub(super) fn maybe(source: &str) -> bool {
    possible(source, source.contains(['=', '≠', '⊆', '⊂', '⊇', '⊃', '⊄', '⊈']))
}

/// 定義の右辺 `C=f(A∩B)` の像があるかもしれないか（ほかに読み方の無いもの。`C=f(A)` は解析器が像と読む）
pub(super) fn defines(line: &str) -> bool {
    possible(line, false)
}

/// `claims` は、集合どうしの関係の行かもしれないか
fn possible(source: &str, claims: bool) -> bool {
    let chars: Vec<char> = source.chars().collect();
    chars.iter().enumerate().filter(|(_, c)| **c == '(').any(|(k, _)| {
        // 名前か、逆像の `^(-1)` のすぐ後ろの括弧（`abs(…)` は大きさ）
        let before: String = chars[..k].iter().rev().skip_while(|c| c.is_whitespace()).take(5).collect();
        let named = before.starts_with(|c: char| c.is_alphanumeric() || c == '}') && !before.starts_with("sba");
        if !named && before != ")1-(^" {
            return false;
        }
        let Some(end) = close(&chars, k) else { return false };
        let inner = trimmed(&chars[k + 1..end]);
        let sign = inner.iter().any(|c| "⦃∩∪∖△ℝℤℕℚ".contains(*c));
        let interval = matches!(inner.first(), Some('(' | '[')) && matches!(inner.last(), Some(')' | ']')) && inner.contains(&',');
        let name = inner.first().is_some_and(|c| c.is_uppercase()) && inner.iter().all(|c| c.is_alphanumeric() || *c == '_');
        let nested = inner.last() == Some(&')') && inner.iter().any(|c| c.is_uppercase());
        // [0,2)・(0,1] は、区間としか読めない
        let half = interval && (inner.first() == Some(&'(')) != (inner.last() == Some(&')'));
        sign || half || claims && (interval || name || nested)
    })
}

/// 行の文の像を直したもの（像が無ければ None）
pub(super) fn line(source: &str, names: &Names) -> Option<String> {
    let c: Vec<char> = source.chars().collect();
    let all = calls(&c, names);
    // 関数の定義 f(x)=… の左辺・量化の中は見ない
    if all.is_empty() || ["@forall", "@exists", "@unique", "⇔"].iter().any(|q| source.contains(q)) {
        return None;
    }
    let sides = split(&c, RELATIONS);
    // 逆像だけの行は、今までの道が読む
    let forward = |c: &[char]| calls(c, names).iter().any(|k| !k.inverse || calls(k.arg, names).iter().any(|k| !k.inverse));
    if !forward(&c) {
        return None;
    }
    let claims = |s: &[char]| s.iter().any(|x| "=≠⊆⊂⊊⊇⊃⊋⊄⊈⊅⊉".contains(*x));
    let among = sides.len() > 1 && sides.iter().all(|s| kind(s, names) != Kind::No) && outside(&c).iter().any(|&k| claims(&c[k..=k]));
    let new = opened(&c, names, among);
    // 相手の辺の開区間 (0,4) は、点の組と読まれないように、集合の形に（新しく打った行だけがここに来る）
    let new = if among && names.marked {
        let c: Vec<char> = new.chars().collect();
        let mut out = String::new();
        let mut from = 0;
        let cuts: Vec<usize> = outside(&c).into_iter().filter(|&k| RELATIONS.contains(c[k])).chain([c.len()]).collect();
        for k in cuts {
            let side = trimmed(&c[from..k]);
            if braces(side) && kind(side, names) == Kind::Maybe {
                out.push_str(&format!("⦃x∣x∈({})⦄", text(side)));
            } else {
                out.extend(&c[from..k]);
            }
            out.extend(c.get(k));
            from = k + 1;
        }
        out
    } else {
        new
    };
    (new != source).then_some(new)
}
