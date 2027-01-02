//! 曲線・動く点の変数の名前: $x(u)=\cos u$ の下の $x''+x=0$、$c(w)=(\cos w,\sin w)$ の下の $c'(w)$。
//!
//! 引数を書かない $x'$ や、曲線の積分・回転数を読む段は、変数の名前が $t$ のつもりで書いてあるので、ほかの文字だと、
//! その文字を別の量（$t$ や $x$ の関数・定数）と読み、真偽が逆になることがあった。
//! 変数の名前を替えても文の意味は同じなので、一覧に $t$ が無ければ $t$ に書き替えてから読み、答えの文では元の名前に戻す

use crate::eval::Params;
use crate::generic::Scan;
use std::cell::RefCell;

thread_local! {
    /// 書き替えた定義の行と、元の変数の画面の字
    static NAMED: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// 曲線・動く点を決める行 `x(u)=…`・`c(w)=(…,…)`・`E(a)=…x'(a)…` の、名前と変数
fn moving(line: &str) -> Option<(String, String)> {
    let (_, body) = line.split_once('=')?;
    let (name, args) = crate::parser::definition_head(line)?;
    let [v] = args.as_slice() else { return None };
    let curve = matches!(name.as_str(), "x" | "y" | "z" | "X" | "gamma") || body.trim_start().starts_with('(') && body.contains(',') || body.contains(&format!("'({v})"));
    (curve && !matches!(v.as_str(), "t" | "x") && name != *v).then(|| (name, v.clone()))
}

/// 一覧 `src` と読む行 `rows` の、曲線の変数を t に。変わった一覧
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    // 読む間に、書き替えた一覧をもう一度入れることがある
    NAMED.with(|n| n.borrow_mut().take_if(|(l, _)| !src.lines().any(|s| s == l)));
    let row = rows.first()?.trim().to_string();
    // 図の行は、変数の範囲の設定を名前で引くので、そのまま
    if !row.contains(['=', '<', '>', '≤', '≥']) {
        return None;
    }
    let own = Scan::new(&row)?.names();
    let heads: Vec<(&str, String, String)> = src.lines().filter(|l| l.trim() != row).filter_map(|l| moving(l.trim()).map(|(n, v)| (l, n, v))).filter(|h| own.contains(&h.1)).collect();
    let (_, name, v) = heads.first()?;
    if !row.contains('\'') && !row.contains(&format!("@diff({v}")) && !row.contains(&format!("@diff( {v}")) && name != "gamma" || heads.iter().any(|h| h.2 != *v) {
        return None;
    }
    // t・変数の名前が、ほかの意味で使われていないか
    let used = |l: &str, n: &str| Scan::new(l).is_none_or(|s| s.names().iter().any(|m| m == n));
    let taken = ["t", v.as_str()].iter().any(|n| params.contains_key(*n)) || src.lines().chain(rows.iter().map(String::as_str)).filter(|l| !l.trim().is_empty()).any(|l| used(l, "t"));
    let decided = src.lines().any(|l| crate::generic::left_name(l.trim()).is_some_and(|n| n == *v) || l.split_once(['∈', '<', '>', '≤', '≥', '≠']).is_some_and(|p| p.0.trim() == v));
    if taken || decided {
        return None;
    }
    let turned = |l: &str| if l.trim().is_empty() || !used(l, v) { Some(l.to_string()) } else { crate::basis::replaced(l, v, "t") };
    let lines: Vec<String> = src.lines().map(turned).collect::<Option<_>>()?;
    let now: Vec<String> = rows.iter().map(|r| turned(r)).collect::<Option<_>>()?;
    rows.iter_mut().zip(now).for_each(|(r, n)| *r = n);
    let head = turned(heads[0].0)?;
    NAMED.with(|n| *n.borrow_mut() = Some((head, crate::expand::screen_name(v))));
    Some(lines.join("\n"))
}

/// 答えの文の、1 字だけの t を元の名前に戻す
pub(crate) fn shown(text: String) -> String {
    let Some(v) = NAMED.with(|n| n.borrow().as_ref().map(|n| n.1.clone())) else { return text };
    let c: Vec<char> = text.chars().collect();
    let edge = |k: Option<&char>| k.is_none_or(|c| !c.is_ascii_alphabetic() && *c != '\\');
    (0..c.len()).map(|k| if c[k] == 't' && edge(k.checked_sub(1).and_then(|k| c.get(k))) && edge(c.get(k + 1)) { v.clone() } else { c[k].to_string() }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parameter_is_called_t() {
        let p = Params::new();
        let mut row = ["x''+x=0".to_string()];
        assert_eq!(open("x(u)= cos u\nx''+x=0", &mut row, &p).as_deref(), Some("x(t)= cos t\nx''+x=0"));
        assert_eq!(shown("反例: t = 1、sin t のとき".into()), "反例: u = 1、sin u のとき");
        // t を使う一覧・ふつうの関数・関数を引数にとる A(q) は、そのまま
        assert_eq!(open("A(q)= @int(x,0,1)(q'(x)^(2))\nA'(q)=0", &mut ["A'(q)=0".to_string()], &p), None);
        assert_eq!(open("x(u)= cos u\nt=2\nx'=0", &mut ["x'=0".to_string()], &p), None);
        assert_eq!(open("f(s)=s^(2)\nf'(s)=2s", &mut ["f'(s)=2s".to_string()], &p), None);
        assert_eq!(shown("t = 1".into()), "t = 1");
    }
}
