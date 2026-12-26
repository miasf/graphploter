//! 教科書の像の書き方 $f([0,2])$・$f(A\cap B)$・$f(\mathbb R)$・$f^{-1}(f(A))$（文書 36 の RG4）を、解析器が像と読む角括弧の形 `f[…]` に直す。
//!
//! 丸括弧の中が集合なのは、中身の書き方と、一覧の名前から決める:
//!
//! - ほかに読み方の無いもの（$A\cap B$・$[0,2)$・$\mathbb R$・$\{1,2\}$）は、いつも像
//! - 並びとも読める $[0,2]$ は、**集合の位置**だけ（文書 42 の ST3）: 行の全部・∪∩∖△ の相手・$\in$ の右・大文字の名前の定義 $B=f([0,2])$・
//!   集合どうしの関係（$=$・$\subseteq$ など。ほかの辺も集合のとき）・ほかの像の中 $f^{-1}(f([1,2]))$。
//!   式の中の $y=f([1,4])$・$f([1,4])+1$ は、要素ごとの値の並びのまま。並びを受けて数を返す関数（合計など）・点を受ける関数
//!   （$f(p)=\lvert p\rvert$ の $f((0,1))$）は、行の全部でも像にしない（[`Names::whole`]）
//! - 集合の名前 1 つの $f(A)$ は、集合どうしの関係とほかの像の中だけ直す（$f(A)$ だけの行・$3\in f(A)$ は、今までの道が像と読む）
//! - 保存した行の `(0,2)` は、波括弧の {0, 2} かもしれないので、新しく打った行だけ
//! - ∧∨⇒⇔・∀∃ のある文と、$\{x\mid\dots\}$ の条件は、関係 1 つずつに分けて同じ決まり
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
    /// 宣言した定義域 X の文（あれば、逆像は X の中だけ、像は X にある元だけ）
    domain: Option<String>,
}

/// 文の中の、写像の呼び出しの全部（外側だけ。括弧の外にあるもの）
fn calls<'c>(c: &'c [char], names: &Names) -> Vec<Call<'c>> {
    let toks = mark::tokens(c).unwrap_or_default();
    let mut out: Vec<Call> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        if out.last().is_some_and(|l| t.pos < l.end) {
            continue;
        }
        let mut user = None;
        let (known, arity) = match &t.tok {
            Tok::Var(n) => match (names.function)(n) {
                Some(k) => {
                    user = Some(n.clone());
                    (None, k)
                }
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
        let domain = user.and_then(|n| (names.domain)(&n));
        out.push(Call { from: t.pos, open, end, arg: trimmed(&c[open + 1..end]), arity, known: name, inverse, domain });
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

/// 数の並び・点とも読めるものを渡した呼び出しが、どれも像と読んでよいか（並びを受けて数を返す関数・点を受ける関数でない）
fn elementwise(c: &[char], names: &Names) -> bool {
    calls(c, names).iter().all(|k| k.inverse || k.known.is_some() || kind(k.arg, names) != Kind::Maybe || (names.whole)(&text(&c[k.from..=k.end])))
}

/// 項の置かれている所
#[derive(Clone, Copy, PartialEq)]
enum At {
    /// 数の式の中
    Value,
    /// 集合の位置（行の全部・∈ の右・定義の右辺）
    Set,
    /// 集合どうしの関係の辺・ほかの像の中
    Among,
}

/// 像を直した文
fn opened(c: &[char], names: &Names, at: At) -> String {
    let among = at == At::Among;
    let mut out = String::new();
    let mut from = 0;
    for call in calls(c, names) {
        let sure = match kind(call.arg, names) {
            // 式の中の逆像 λ(f^(-1)([0,1/2))) は、今までの道が読む（宣言した定義域・像の入れ子があるときだけ直す）
            _ if call.inverse && at == At::Value && call.domain.is_none() && calls(call.arg, names).is_empty() => false,
            Kind::Sure if mark::single(call.arg).is_some() => among || call.domain.is_some(),
            Kind::Sure => true,
            // (0,1) は、2 変数の関数なら点。逆像の相手は値なので、引数の数によらない
            Kind::Maybe if braces(call.arg) => at != At::Value && names.marked && (call.arity == 1 || call.inverse),
            Kind::Maybe => at != At::Value,
            Kind::No => false,
        };
        let inner = opened(call.arg, names, if sure { At::Among } else { at });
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
                let name: String = c[call.from..call.open].iter().collect();
                out.push_str(&match (&call.domain, call.inverse) {
                    // 行の辺の全部なら、括弧は付けない
                    (Some(x), true) if trimmed(c).len() == call.end + 1 - call.from => format!("{x}∩{name}[{inner}]"),
                    (Some(x), true) => format!("({x}∩{name}[{inner}])"),
                    (Some(x), false) if inner.trim() != x => format!("{name}[({inner})∩{x}]"),
                    _ => format!("{name}[{inner}]"),
                });
            }
        }
    }
    out.extend(&c[from..]);
    out
}

/// 全部の行で呼ばれるので、字の並びだけで早く返す: 集合を入れた呼び出しがあるかもしれないか
pub(super) fn maybe(source: &str) -> bool {
    possible(source, true)
}

/// 定義の右辺 `C=f(A∩B)`・`B=f([-1,2])` の像があるかもしれないか（`C=f(A)` は解析器が像と読む）
pub(super) fn defines(line: &str) -> bool {
    possible(line, line.trim_start_matches('{').starts_with(|c: char| c.is_uppercase()))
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
    let new = sentence(&c, names);
    (new != source).then_some(new)
}

/// 文をつなぐ記号
const LOGIC: &str = "∧∨⇒⇐⇔";

fn joined(c: &[char]) -> String {
    c.iter().collect()
}

/// 文を、関係 1 つずつに分けて直す
fn sentence(c: &[char], names: &Names) -> String {
    let joints: Vec<usize> = outside(c).into_iter().filter(|&k| LOGIC.contains(c[k])).collect();
    // ∀・∃ の頭は、後ろの全部に掛かる
    for q in ["@forall", "@exists", "@unique"] {
        let n = q.chars().count();
        if c.len() > n && c[n] == '(' && joined(&c[..n]) == q {
            let Some(end) = close(c, n) else { break };
            return format!("{q}({}){}", atom(&c[n + 1..end], names), sentence(&c[end + 1..], names));
        }
    }
    if !joints.is_empty() {
        let mut out = String::new();
        let mut from = 0;
        for k in joints.into_iter().chain([c.len()]) {
            out.push_str(&sentence(&c[from..k], names));
            out.extend(c.get(k));
            from = k + 1;
        }
        return out;
    }
    if c.first() == Some(&'¬') {
        return format!("¬{}", sentence(&c[1..], names));
    }
    // 括弧でくくった文
    if let Some(inner) = unwrapped(c, '(').filter(|i| outside(i).iter().any(|&k| LOGIC.contains(i[k]) || RELATIONS.contains(i[k]) || i[k] == '¬')) {
        return format!("({})", sentence(inner, names));
    }
    atom(c, names)
}

/// 関係 1 つか、集合の式
fn atom(c: &[char], names: &Names) -> String {
    // {x ∣ 条件} の条件の中
    if let Some(inner) = unwrapped(c, '⦃') {
        let Some(bar) = outside(inner).into_iter().find(|&k| inner[k] == '∣') else { return joined(c) };
        return format!("⦃{}∣{}⦄", joined(&inner[..bar]), sentence(&inner[bar + 1..], names));
    }
    if calls(c, names).is_empty() {
        return joined(c);
    }
    let sides = split(c, RELATIONS);
    let cuts: Vec<usize> = outside(c).into_iter().filter(|&k| RELATIONS.contains(c[k])).collect();
    let claims = cuts.iter().any(|&k| "=≠⊆⊂⊊⊇⊃⊋⊄⊈⊅⊉".contains(c[k]));
    let among = claims && sides.iter().all(|s| kind(s, names) != Kind::No);
    // 大文字の名前の定義 B=f([-1,2])
    let defined = matches!(cuts.as_slice(), [k] if c[*k] == '=') && mark::single(sides[0]).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase()) && !crate::expand::is_slider(&n));
    let place = |k: usize| {
        let before = k.checked_sub(1).map(|j| c[cuts[j]]);
        let set = cuts.is_empty() || defined && k == 1 || matches!(before, Some('∈' | '∉')) || cuts.get(k).is_some_and(|&j| c[j] == '∋');
        if among {
            At::Among
        } else if set && kind(sides[k], names) != Kind::No && elementwise(sides[k], names) {
            At::Set
        } else {
            At::Value
        }
    };
    let mut out = String::new();
    let mut from = 0;
    for (k, end) in cuts.iter().copied().chain([c.len()]).enumerate() {
        let made = opened(&c[from..end], names, place(k));
        // 相手の辺の開区間 (0,4) は、点の組と読まれないように、集合の形に（新しく打った行だけがここに来る）
        let own: Vec<char> = made.chars().collect();
        let side = trimmed(&own);
        if among && names.marked && braces(side) && kind(side, names) == Kind::Maybe {
            out.push_str(&format!("⦃x∣x∈({})⦄", text(side)));
        } else {
            out.push_str(&made);
        }
        out.extend(c.get(end));
        from = end + 1;
    }
    out
}

/// 関係の記号の無い、集合だけの行か（名前の定義・文でない）
pub(super) fn alone(source: &str) -> bool {
    let c: Vec<char> = source.chars().collect();
    !outside(&c).iter().any(|&k| RELATIONS.contains(c[k]) || LOGIC.contains(c[k]) || c[k] == '¬') && !source.starts_with('@')
}

/// 行の文を、説明に書く形に（`f^(-1)(f([1,2]))` → f⁻¹(f([1, 2]))）
pub(crate) fn shown(source: &str) -> String {
    crate::own_letters::plain(source).replace("^(-1)", "⁻¹").replace('⦃', "{").replace('⦄', "}").replace('-', "−").replace(',', ", ").replace("^(2)", "²").replace("^(3)", "³")
}
