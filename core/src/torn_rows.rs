//! 打っている途中・写し間違いの行のうち、文だけで「まだ終わっていない」と分かるもの（全部の段より前に断る）。
//!
//! 段の中には、読めない終わりを捨てて残りだけで答えるものがある（$\sum a_n\text{ は収束}\Rightarrow$ を、右の文の無いまま「真」と言う）。
//! ここで断るのは、**どの書き方でも正しい行にならない形だけ**: 含意・同値の記号で始まる・終わる行と、波括弧 `{ }`（名前・命令の括弧）の数が合わない行。
//! 丸・角括弧は半開区間 `[0,1)` で、`⟨ ⟩` は $|\psi\rangle$ で、片方だけのことがあるので見ない

/// 途中の行なら、行に出す誤り
pub(crate) fn check(row: &str) -> Result<(), String> {
    let text = row.trim();
    for (sign, name) in [('⇒', "⇒"), ('⇔', "⇔")] {
        // 記号だけを渡す命令・演算の表は、記号が行の端に来ない
        if text.ends_with(sign) {
            return Err(format!("式が途中で終わっています（{name} の右に文を書いてください）"));
        }
        if text.starts_with(sign) {
            return Err(format!("{name} の左に文を書いてください"));
        }
    }
    let count = |c: char| text.matches(c).count();
    if count('{') != count('}') {
        return Err("波括弧 { } の数が合いません".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check;

    #[test]
    fn only_what_cannot_be_a_row_is_refused() {
        for row in ["@sum(n,1,∞) a_(n) は収束 ⇒", "x=1⇔ ", "⇒x=1", "@intset((x,y),x∈V; d_V})(1)=1", "{alpha=1"] {
            assert!(check(row).is_err(), "{row}");
        }
        for row in ["x=1⇒x^(2)=1", "[0,1)", "(0,1]", "abs(x)", "", "{alpha}=1", "⦃x∣x>0⦄", "L=(⦃0,1⦄,∧,∨,⇒)", "3+4=", "⟨x,y⟩=0"] {
            assert!(check(row).is_ok(), "{row}");
        }
    }
}
