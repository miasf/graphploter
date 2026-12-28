//! 点どうしの関係（文書 42 の 1 章）: `x∼y⇔(x=y∨x=-y)` の関係に、点・ベクトルを渡した `u∼-u`・`(1,0)∼(-1,0)`。
//!
//! 関係は 2 つの**数**の組の集合として持つ（[`crate::relation`]）ので、点を渡すと成分の数が合わず、前は「偽」になっていた。
//! 両側が点なら、条件の x・y にその点を入れた文として読む（文の定義 [`super::statements`] の呼び出しと同じ道）。
//! 2 つ組の関係 `(a,b)∼(c,d)⇔…` に点の名前を渡したときは、成分を並べた組にする。

use super::body::Scan;
use super::{World, MARK};
use crate::parser::Tok;

/// 関係の行 1 つ: 記号か名前・片側の文字の数・条件を開く文の定義の名前・定義の行
pub(super) struct Related {
    symbol: Tok,
    pub(super) shown: String,
    width: usize,
    pub(super) key: String,
}

/// 式の一覧の、関係を決める行。同じ名前は 1 つ目だけ
pub(super) fn all(lines: &[&str]) -> Vec<(Related, Option<super::Template>)> {
    let mut out: Vec<(Related, Option<super::Template>)> = Vec::new();
    // 点の出てこない一覧では、何もしない
    let points = |l: &&&str| l.contains('⟦') || l.contains('×') || l.contains(',') && (l.contains("=(") || l.starts_with('(') || l.contains(['∼', '≼', '≺', '≽', '≻', '≋', '≅', '≃']));
    if !lines.iter().any(|l| points(&&l)) {
        return out;
    }
    for l in lines.iter().filter(|l| l.contains('⇔') && !l.contains(super::statements::SIGN)) {
        let Some((shown, left, right, cond)) = crate::parser::relation_head(l) else { continue };
        if out.iter().any(|r| r.0.shown == shown) || lines.iter().filter(|o| *o != l && o.contains(shown.as_str())).count() == 0 {
            continue;
        }
        let symbol = match shown.chars().next() {
            Some(c) if !c.is_alphanumeric() => Tok::Sym(c),
            _ => Tok::Var(shown.clone()),
        };
        let key = format!("rel{MARK}{}", out.len());
        // 数の関係だけ: 2 つ組の関係は、今までの道が成分の組をそのまま受ける
        let head = format!("{{{key}}}({},{})", super::body::written(&left[0]), super::body::written(&right[0]));
        let t = if left.len() == 1 { World::template(&format!("{key}:⇔"), &cond, &head) } else { None };
        out.push((Related { symbol, shown, width: left.len(), key }, t));
    }
    out
}

/// 項の切れ目になる字句（関係・論理の記号・区切り）
fn cuts(t: &Tok) -> bool {
    matches!(t, Tok::Rel(_) | Tok::Comma | Tok::Semi | Tok::Eof | Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇔' | '∈' | '∉' | '⊆' | '⊂' | '∣' | '∼' | '≼' | '≺' | '≽' | '≻' | '≋' | '≅' | '≃' | '⦃' | '⦄'))
}

/// 開き括弧の後ろ `at` から始まる項の、頭の字句（左へ戻る）
pub(crate) fn left_edge(s: &Scan, at: usize) -> usize {
    let level = s.around(at);
    let mut k = at;
    while k > 0 && s.around(k - 1).len() >= level.len() {
        if s.around(k - 1).len() == level.len() && s.tok(k - 1).is_some_and(cuts) {
            break;
        }
        if let Some(o) = (0..k - 1).rev().find(|&o| s.close(o) == Some(k - 1)) {
            // ∀(x∈A) の括弧は、項の外
            if o > 0 && matches!(s.tok(o - 1), Some(Tok::Op(q)) if matches!(q.as_str(), "forall" | "exists" | "unique")) {
                break;
            }
            k = o;
            continue;
        }
        k -= 1;
    }
    k
}

/// `at` から始まる項の、終わりの次の字句
pub(crate) fn right_edge(s: &Scan, at: usize) -> usize {
    let mut k = at;
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(t) if cuts(t) => break,
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => match s.close(k) {
                Some(e) => k = e + 1,
                None => break,
            },
            Some(Tok::RParen | Tok::RBracket) | None => break,
            _ => k += 1,
        }
    }
    k
}

impl World<'_> {
    /// 文の中の、点どうしの関係を条件の文に替える。無ければ None
    pub(super) fn relate(&mut self, s: &Scan, locals: &[String]) -> Result<Option<String>, String> {
        if self.related.is_empty() {
            return Ok(None);
        }
        for k in 1..s.len_tokens().saturating_sub(1) {
            let Some(r) = self.related.iter().find(|r| s.tok(k) == Some(&r.symbol)) else { continue };
            let (width, key) = (r.width, r.key.clone());
            let (a, b) = (left_edge(s, k), right_edge(s, k + 1));
            if a >= k || b <= k + 1 {
                continue;
            }
            let (left, right) = (s.chars(s.start(a), s.start(k)), s.chars(s.start(k + 1), s.end(b - 1)));
            let (Some(p), Some(q)) = (self.point(left.trim(), locals)?, self.point(right.trim(), locals)?) else { continue };
            if p.len() != q.len() {
                return Err(format!("{} の左は {} 成分、右は {} 成分です（同じ成分の数の点を比べてください）", self.related.iter().find(|r| r.key == key).map_or("", |r| &r.shown), p.len(), q.len()));
            }
            // 組を返す関数の値 M((1,3),(2,5)) は、今までの道が成分に開く
            let calls = |t: &str| Scan::new(t).is_some_and(|s| (1..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::LParen) && matches!(s.tok(k - 1), Some(Tok::Var(_)))));
            if width == 2 && (calls(&left) || calls(&right)) {
                continue;
            }
            let new = match width {
                // 行の全部が関係 1 つなら、括弧を付けない（条件が等式のとき、括弧の中の等号になるため）
                1 if self.templates.contains_key(&key) && a == 0 && b + 1 >= s.len_tokens() => format!("{{{key}}}({},{})", left.trim(), right.trim()),
                1 if self.templates.contains_key(&key) => format!("({{{key}}}({},{}))", left.trim(), right.trim()),
                2 if p.len() == 2 && (Scan::new(&left).is_some_and(|l| l.tuple().is_none()) || Scan::new(&right).is_some_and(|l| l.tuple().is_none())) => {
                    let own: String = s.chars(s.start(k), s.end(k));
                    format!("(({}){own}({}))", p.join(","), q.join(","))
                }
                _ => continue,
            };
            return Ok(Some(format!("{}{new}{}", s.chars(0, s.start(a)), s.chars(s.end(b - 1), s.len()))));
        }
        Ok(None)
    }
}
