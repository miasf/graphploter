//! 教科書の式を打ったときに、今までの段が読めなかった書き方（kc35）。
//!
//! 入口は 2 つ:
//!
//! - [`read`]: ほかの段より先に読む行。今までの段が別の読み方で答えを間違えていたもの（個数を条件にした集合の文・$S_n$ の文字の積・
//!   範囲を後ろに書いた文字の方程式）。自分の形だと確かめられなければ何もしない
//! - [`forms::alternatives`]: 読み直し方の一覧。ふつうに読んだ答えが誤り・決められない・図だけの行を、同じ意味の別の書き方に直して
//!   今までの段に聞く（[`crate::second_reading`] が使う。いま答えている行には触らない）
//!
//! 図を描いた行に注を足すのは [`after`]。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`venn_counts`] | $A\cap B=\emptyset,\ \lvert A\rvert=3,\ \lvert B\rvert=4$ の下の $\lvert A\cup B\rvert=7$・$n(A\cup B)$ |
//! | [`permutation_words`] | $\sigma,\tau\in S_3$ の下の $\sigma\tau=\tau\sigma$・2 行の書き方の逆置換 |
//! | [`ranged_equations`] | $2\cos^2\theta-\cos\theta-1=0\ (0\le\theta<2\pi)$ |
//! | [`ranged_inequalities`] | $2\sin\theta\ge1\ (0\le\theta\le2\pi)$ の解 |
//! | [`triangle_values`] | 3 辺を決めた $\triangle ABC$ の下の $\cos A=-\frac12$ |
//! | [`group_orders`] | $\lvert G\rvert=7$ の下の「$G$ は巡回群」 |
//! | [`derivative_values`] | $f(x)=\frac1{1-x}$ の下の $f^{(n)}(0)=n!$ |
//! | [`dimensions`] | $f:\mathbb R^5\to\mathbb R^3$ の下の $\dim\operatorname{Ker}f+\dim\operatorname{Im}f=5$・$[S_n:A_n]=2$・$A^k=O\Rightarrow\det A=0$ |
//! | [`forms`] | 三角形の辺と角・引数を書かない $u=\sin(x-ct)$・後ろの $D:x^2+y^2\le1$・$M\,dx+N\,dy=0$ ほか |
//! | [`logarithms`] | $a>1,\ b>1$ の下の $\log_ab+\log_ba\ge2$ |

pub(crate) mod after;
mod derivative_values;
mod dimensions;
mod equivalences;
pub(crate) mod forms;
mod group_orders;
mod logarithms;
mod permutation_words;
pub(crate) mod plane_loci;
mod ranged_equations;
mod ranged_inequalities;
mod triangle_values;
mod venn_counts;

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

type Step = fn(&str, &[&str], &Sheet) -> Option<String>;
const STEPS: &[Step] = &[venn_counts::read, permutation_words::read, ranged_equations::read, ranged_inequalities::read, triangle_values::read, group_orders::read, derivative_values::read, dimensions::read, logarithms::read];

/// ほかの段より先に読む行
pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let line = line.trim();
    let others: Vec<&str> = sheet.others.iter().map(|l| l.trim()).filter(|l| !l.is_empty() && *l != line).collect();
    Ok(STEPS.iter().find_map(|s| s(line, &others, sheet)))
}

/// 真偽の答え
fn told(kind: String) -> Option<String> {
    Some(crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() }))
}

/// 名前 `to` の返す名前だけを取り替えた文
fn renamed(text: &str, to: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if let Some(new) = to(n) {
            out += &s.chars(from, s.start(k));
            // 隣の名前・数とくっつかないように
            out += &format!(" {new} ");
            from = s.end(k);
        }
    }
    out += &s.chars(from, s.len());
    Some(out)
}

/// 文の中の名前
fn names(text: &str) -> Vec<String> {
    Scan::new(text).map(|s| s.names()).unwrap_or_default()
}
