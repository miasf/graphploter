//! Σ・Π・max・sup・lim などの演算子が動かす文字が e（選んだ元の最大・最小では i も）なら、ネイピア数・虚数単位でなく名前にする:
//! $\sum_{e=1}^4e^2$・$\prod_{e\in\{2,5\}}(e+1)$・$\sup_{e\in[0,2]}e^2$・$\max_{i\in\{1,2,3\}}(4-i)$。
//!
//! 作用域は、頭の条件（`@sumset(e; e∈S)` の `;` の後・`@max(e∈S)` の ∈ の後）と、続く項 1 つ（括弧の外の + − ・関係・区切りの前まで）。
//! `@sum(e,1,3)` の範囲の式は外の文字なので、そのまま（$\sum_{k=1}^{3}e^k$ の e も定数のまま）。
//! 名前になるのは、演算子がその文字を動かすと書いてある所だけ。Σ の i は、解析器（`Parser::op`）が中身を番号に読む

use super::{logic_sign, name_at, until};
use crate::parser::{op_kind, Constant, OpKind, Tok, Token};

/// 選んだ元の最大・最小 `@choicemax(i∈S) 項`
fn chosen(name: &str) -> bool {
    matches!(name, "choicesup" | "choiceinf" | "choicemax" | "choicemin")
}

/// 文字を動かす演算子か
pub(super) fn binds(t: &Tok) -> bool {
    matches!(t, Tok::Op(n) if chosen(n) || matches!(n.as_str(), "sumset" | "prodset") || matches!(op_kind(n), Some(OpKind::Binder)))
}

/// 動かす文字の i・e を、作用域の中だけ名前にする。`close` は、開く括弧ごとの閉じる括弧の位置
pub(super) fn letters(toks: &mut [Token], close: &[usize]) {
    for k in 0..toks.len() {
        if !binds(&toks[k].tok) {
            continue;
        }
        let head = k + 1;
        let Some(end) = close.get(head).copied().filter(|&e| e > 0 && toks[head].tok == Tok::LParen) else { continue };
        let choice = matches!(&toks[k].tok, Tok::Op(n) if chosen(n));
        // 動かす文字: 頭の始めの名前（`e`・`e,x`・`(e,i)`）と、条件の始まり
        let first = if toks[head + 1].tok == Tok::LParen { head + 2 } else { head + 1 };
        let semi = until(toks, close, head + 1, &|t| *t == Tok::Semi);
        let names = if semi < end { first..semi } else { first..first + 1 };
        // 文字だけの並びのとき。式の極限 `@mlim((e^(x)),(1))` の頭の e は定数
        let plain = |j: usize| name_at(toks, j).is_some() || matches!(toks[j].tok, Tok::Comma | Tok::RParen);
        let alone = matches!(toks.get(names.end).map(|t| &t.tok), Some(Tok::Comma | Tok::Semi | Tok::RParen | Tok::Sym('∈')));
        if !alone || !names.clone().all(plain) {
            continue;
        }
        let constant = |t: &Token| matches!(t.tok, Tok::Const(Constant::E)) || choice && matches!(t.tok, Tok::Const(Constant::I));
        let moved: Vec<String> = names.filter(|&j| constant(&toks[j])).filter_map(|j| name_at(toks, j).map(String::from)).collect();
        if moved.is_empty() {
            continue;
        }
        // 頭: 条件で書いた範囲は全部、`@sum(e,1,3)` は始めの名前だけ
        let head_end = if toks[head + 2].tok == Tok::Comma && semi >= end { head + 2 } else { end };
        let body = body_end(toks, close, end + 1);
        for j in (head + 1..head_end).chain(end + 1..body) {
            if matches!(toks[j].tok, Tok::Const(Constant::I | Constant::E)) {
                if let Some(name) = name_at(toks, j).filter(|n| moved.iter().any(|m| m == n)).map(String::from) {
                    toks[j].tok = Tok::Var(name);
                }
            }
        }
    }
}

/// 項 1 つの終わり（`from` から、括弧の外の + − ・関係・区切りの前まで。頭の符号と、演算子の後の符号 `2·-e` は項の中）
fn body_end(toks: &[Token], close: &[usize], from: usize) -> usize {
    let mut at = from;
    loop {
        let stop = |t: &Tok| logic_sign(t) || matches!(t, Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::Sym('∈' | '∉' | '≠' | '∣'));
        let end = until(toks, close, at, &stop);
        let signed = matches!(toks.get(end).map(|t| &t.tok), Some(Tok::Plus | Tok::Minus))
            && (end == from || matches!(toks[end - 1].tok, Tok::Star | Tok::Slash | Tok::Caret | Tok::Plus | Tok::Minus | Tok::Op(_)));
        if !signed {
            return end;
        }
        at = end + 1;
    }
}

#[cfg(test)]
mod tests {
    use crate::parser::{tokenize, Constant, Tok};

    /// 字句に残った定数 i・e の数
    fn constants(src: &str) -> usize {
        tokenize(src).unwrap().iter().filter(|t| matches!(t.tok, Tok::Const(Constant::I | Constant::E))).count()
    }

    #[test]
    fn moving_letters_are_names() {
        for src in [
            "@sum(e,1,4) e^(2)",
            "@sumset(e; e∈⦃2,5⦄) (e+1)",
            "@prod(e,1,3) -e",
            "@max(e,0,2) (e^(2)-e)",
            "@sup(e∈(0,2)) e",
            "@choicemax(i∈⦃1,2,3⦄) (4-i)",
            "@choicemin(e∈⦃1,2⦄) 2*e",
        ] {
            assert_eq!(constants(src), 0, "{src}");
        }
        for (src, n) in [("@sum(k,1,3) e^(k)", 1), ("@sum(e,1,3) e+e", 1), ("@sum(e,1,3) e=e", 1), ("@max(x,0,e) e x", 2), ("@sumset(k; k∈⦃1,2⦄) i^(k)", 1), ("@mlim((e^(x)),(1)) x", 1), ("e+@prod(e,1,2) e", 1)] {
            assert_eq!(constants(src), n, "{src}");
        }
    }
}
