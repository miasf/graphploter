//! 文字を決める行でもあり、上の行から出る結論でもある行: $a^2=b^2,\ a>0,\ b>0$ の下の $a=b$、$p+q=5$ の下の $p=5-q$。
//!
//! 上の行だけから出るかを、3 つに分けて言う。
//!
//! | 上の行を満たす値では | 答え |
//! |---|---|
//! | いつも成り立つ | 真（[`super::above`] がそのまま答える） |
//! | 決して成り立たない | 偽 |
//! | 成り立つ値も、成り立たない値もある | 上の行だけからは決まりません（両方の例） |
//!
//! 「偽」と言うのは、上の行とこの行が同時に成り立たないと示せたときだけ。どちらとも示せなければ何も言わず、今までの読み（名前を決める行）のまま

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};

/// 答えの種類の文の、例の値 `a = 1、b = −1`
fn example(kind: &str) -> Option<&str> {
    let (_, at) = kind.split_once("反例: ")?;
    Some(at.split('（').next().unwrap_or(at).trim()).filter(|t| t.contains('='))
}

/// 上の行 `given` を満たすのに成り立たない値 `broken` が見つかった行 `t` の答え。
/// `judged`: 文に省いた ∀ を補って判定した、真偽と種類の文。`real`: 文字が実数と分かる（大小の条件がある）か、名前を決める行か。
/// $\alpha+\beta=3$ の下の $\alpha\beta=5$ は、実数では成り立たないが、2 次方程式の複素数の解なら成り立つので、偽と言わない
pub(super) fn role(t: &str, (given, count): (&str, usize), letters: &[String], broken: &str, real: bool, judged: &dyn Fn(&str) -> Option<(bool, String)>) -> Option<String> {
    let no = example(broken)?;
    let from = if count == 1 { "上の行".to_string() } else { format!("上の {count} 行") };
    let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let found = judged(&format!("{given}∧{t}⇒0=1"));
    let Some((never, kind)) = found else {
        return Some(answer(Answer { kind: format!("真か偽か、この方法では決められません（{from}を満たす {no} では成り立ちません）"), latex: String::new() }));
    };
    let kind = if never && !real {
        format!("実数の {list} では、{from}と同時には成り立ちません（{list} が複素数のときは調べていません）")
    } else if never {
        format!("成り立たない（偽）。{from}を満たす {list} では、決して成り立ちません（例: {no}）")
    } else {
        format!("{from}だけからは決まりません（{} では成り立ち、{no} では成り立ちません）", example(&kind)?)
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 絶対値・根号のある $|a|=b$ の下の $a=b$・$a^2=b$ の下の $a=\sqrt b$ は、長さの計算（`vector_rules.rs`）が「偽」と言う前に
pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.contains("vec_") || !t.contains("sqrt(") && !sheet.lines.iter().any(|l| l.trim() != t && l.contains("abs(") && !l.contains("vec_")) {
        return Ok(None);
    }
    Ok(super::above::undecided(t, sheet))
}
