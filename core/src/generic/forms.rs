//! 引数の種類「形式」「ベクトル場」「写像」（文書 39 の WF2）: `L(X,A)=d(ι_X A)+ι_X(dA)`・`R(F,A)=F^(∗)(dA)`・`I(ω)=@intset(…; {form})(ω)`。
//!
//! 形式の中の x, y は座標そのものなので、呼び出した所だけの文字と数えず、文のまま本体に入れる（[`plain`]）。

use super::body::Scan;
use super::kinds::Taken;
use super::World;
use crate::parser::Tok;

/// 字句 k が、`^(∗)` か `{iota}_(X)` の終わりの括弧か（すぐ後ろが、演算の相手）
fn operated(body: &Scan, k: usize) -> bool {
    if body.tok(k) != Some(&Tok::RParen) {
        return false;
    }
    let star = k >= 3 && matches!(body.tok(k - 1), Some(Tok::Var(v)) if v == "∗") && body.tok(k - 3) == Some(&Tok::Caret);
    star || (0..k).any(|j| iota(body, j) && body.close(j + 2) == Some(k))
}

fn iota(body: &Scan, j: usize) -> bool {
    matches!(body.tok(j), Some(Tok::Var(v)) if v == "iota") && body.tok(j + 1) == Some(&Tok::Sub) && body.tok(j + 2) == Some(&Tok::LParen)
}

/// 積分 `@intset(…; {form})(…A…)` の中身か
fn integrated(body: &Scan, k: usize) -> bool {
    body.around(k).into_iter().any(|open| {
        open > 1 && body.tok(open - 1) == Some(&Tok::RParen) && (0..open - 1).any(|j| {
            matches!(body.tok(j), Some(Tok::Op(o)) if o == "intset") && body.close(j + 1) == Some(open - 1) && (j..open).any(|i| matches!(body.tok(i), Some(Tok::Var(v)) if v == "form"))
        })
    })
}

fn after_d(body: &Scan, k: usize) -> bool {
    k > 0 && matches!(body.tok(k - 1), Some(Tok::Var(v)) if v == "d") || k > 1 && body.tok(k - 1) == Some(&Tok::LParen) && matches!(body.tok(k - 2), Some(Tok::Var(v)) if v == "d")
}

/// 形式として使われているか（∧ の隣は「かつ」かもしれないので、渡されたものが形式のときだけ受ける）
pub(super) fn formed(body: &Scan, a: &str) -> bool {
    crate::forms::Coord::standard(a).is_none()
        && body.uses(a).any(|k| {
            let wedge = |j: usize| matches!(body.tok(j), Some(Tok::Sym('∧' | '⊗')));
            after_d(body, k) || k > 0 && (operated(body, k - 1) || wedge(k - 1)) || wedge(k + 1) || integrated(body, k)
        })
}

pub(super) fn surely_formed(body: &Scan, a: &str) -> bool {
    let named = a.chars().next().is_some_and(char::is_uppercase) || a.chars().count() > 1;
    crate::forms::Coord::standard(a).is_none() && body.uses(a).any(|k| named && after_d(body, k) || k > 0 && operated(body, k - 1) || integrated(body, k))
}

/// `{iota}_(X)` の X
pub(super) fn inserted(body: &Scan, x: &str) -> bool {
    body.uses(x).any(|k| k > 2 && iota(body, k - 3))
}

/// 引き戻し `F^(∗)A` の F（後ろに相手のあるもの。行列の随伴 `A^(∗)` だけなら違う）
pub(super) fn pulled(body: &Scan, f: &str) -> bool {
    body.uses(f).any(|k| {
        body.tok(k + 1) == Some(&Tok::Caret) && body.tok(k + 2) == Some(&Tok::LParen) && matches!(body.tok(k + 3), Some(Tok::Var(v)) if v == "∗") && matches!(body.tok(k + 5), Some(Tok::LParen | Tok::Var(_)))
    })
}

/// 文をそのまま入れる。座標の文字は、呼び出した所だけの文字に数えない
fn plain(world: &World, arg: &str) -> Taken {
    let arg = arg.trim();
    let one = Scan::new(arg).is_some_and(|s| s.len_tokens() == 1);
    let mut out = Taken::text(world, if one { arg.into() } else { format!("({arg})") }, &[]);
    out.names.retain(|n| world.defined.contains(n));
    out.locals.clear();
    out
}

pub(super) fn form(world: &mut World, arg: &str, _: &[String]) -> Result<Option<Taken>, String> {
    let book = crate::forms::Book::new(world.lines.iter().map(String::as_str).collect(), world.params);
    Ok(book.is_form(arg).then(|| plain(world, arg)))
}

pub(super) fn field(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    let named = matches!(scan.tok(0), Some(Tok::Var(v)) if scan.len_tokens() == 1 && !locals.contains(v) && (world.tuples.contains_key(v) || world.points.contains_key(v)));
    Ok((named || scan.tuple().is_some()).then(|| plain(world, arg)))
}

pub(super) fn map(world: &mut World, arg: &str, locals: &[String]) -> Result<Option<Taken>, String> {
    let Some(scan) = Scan::new(arg) else { return Ok(None) };
    // F か、合成 G∘F
    let functions = scan.names().iter().all(|v| world.functions.contains(v) && !locals.contains(v)) && !scan.names().is_empty();
    let shape = (0..scan.len_tokens()).all(|k| matches!(scan.tok(k), Some(Tok::Var(_) | Tok::Compose | Tok::LParen | Tok::RParen)));
    Ok((functions && shape).then(|| plain(world, arg)))
}
