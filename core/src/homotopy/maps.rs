//! ホモトピーの端の条件 $H(x,0)=f(x)$・$H(x,1)=g(x)$: どちらも決めた関数の値なら、すべての点での等式として確かめる。
//!
//! 大文字の関数の、文字 t・s の所に 0 か 1 を入れた行だけ。ほかの $F(x,2)=g(x)$ は、今までどおり x の方程式

use super::page::{shown, Page};
use super::space::{name, split, tight};

/// `f(x,y)` の、名前と引数
fn call(t: &str) -> Option<(String, Vec<String>)> {
    let t = tight(t);
    let (f, r) = t.split_once('(')?;
    let inner = r.strip_suffix(')')?;
    let args: Vec<String> = split(inner, |c| c == ',').into_iter().map(str::to_string).collect();
    // f(x)g(x) の積でない
    let level = inner.chars().try_fold(0i32, |d, c| {
        let d = d + i32::from(c == '(') - i32::from(c == ')');
        (d >= 0).then_some(d)
    });
    (level == Some(0) && !f.is_empty()).then(|| (f.to_string(), args))
}

/// 関数の行の、引数の文字
fn letters(f: &str, page: &Page) -> Option<Vec<String>> {
    page.lines.iter().find_map(|l| {
        let (h, args) = call(l.split_once('=')?.0)?;
        (h == f && args.iter().all(|a| name(a).is_some_and(|a| a.starts_with(char::is_lowercase)))).then_some(args)
    })
}

/// 行の文を `∀x …` に書き直したものと、注
pub(super) fn read(line: &str, page: &Page) -> Option<(String, Vec<String>)> {
    let [l, r] = split(line, |c| c == '=')[..] else { return None };
    let (h, args) = call(l)?;
    let (g, rest) = call(r)?;
    if !h.starts_with(char::is_uppercase) || args.len() < 2 {
        return None;
    }
    let vars = letters(&h, page)?;
    letters(&g, page)?;
    let (at, time) = (args.last()?, vars.last()?);
    if !matches!(at.as_str(), "0" | "1") || !matches!(time.as_str(), "t" | "s") {
        return None;
    }
    let free = &args[..args.len() - 1];
    if rest != free || free.iter().any(|v| name(v).is_none() || page.params.contains_key(v) || page.right(v).is_some()) {
        return None;
    }
    let all: String = free.iter().map(|v| format!("@forall({v}) ")).collect();
    Some((format!("{all}{}", line.trim()), vec![format!("すべての {} で確かめました（{} の {time} = {at} の端）", free.join("・"), shown(&h))]))
}
