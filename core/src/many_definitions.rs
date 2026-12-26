//! 1 行に並べた定義 $p=0.99,\ q=0.01$・$a=(1,2),\ b=(3,4)$・$f(x)=x^2,\ g(x)=x^3$。
//!
//! - ほかの行の定義としては、1 つずつの行に分けて読む（[`separated`]。入口は [`crate::generic::install`]）
//! - その行そのものは、定義した点・曲線・面をまとめて描く（[`plot`]。数の定義は、描くものが無い）
//! - どの片も「名前 = 式」か「名前(文字, …) = 式」で、名前がどれも違うときだけ。座標の $x=1,\ y=2$ は点・連立方程式、
//!   $y(0)=1$ は初期値、$a_{n+1}=2a_n,\ a_1=1$ は数列の行のまま。スライダーのある名前も、今までどおり等式

use std::cell::{Cell, RefCell};

use crate::equation::{Plot, Space};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};

thread_local! {
    /// 分けた行で、値を決めた名前（数 1 つの `p=0.99` も、スライダーでなく定義にする。[`names_value`]）
    static VALUES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// これから読む行が、分けた行そのものか（画面は、自分の行も定義の一覧に入れて渡す）
    static ITSELF: Cell<bool> = const { Cell::new(false) };
}

/// 定義 1 つ
struct Part {
    name: String,
    /// 引数の無い定義か
    value: bool,
    text: String,
}

/// 括弧の外の「,」で分ける
fn pieces(line: &str) -> Vec<&str> {
    let (mut out, mut depth, mut from) = (Vec::new(), 0i32, 0);
    for (k, c) in line.char_indices() {
        match c {
            '(' | '[' | '{' | '⦃' | '⟦' | '⟪' => depth += 1,
            ')' | ']' | '}' | '⦄' | '⟧' | '⟫' => depth -= 1,
            ',' if depth == 0 => {
                out.push(&line[from..k]);
                from = k + 1;
            }
            _ => {}
        }
    }
    out.push(&line[from..]);
    out
}

/// 「名前 = 式」・「名前(文字, …) = 式」の片
fn part(text: &str, params: &Params) -> Option<Part> {
    let s = Scan::new(text)?;
    // 字句では定数・関数の π(x,y)・Γ(t) も、引数があれば名前（own_letters.rs が、分けた後に読む）
    let (name, special) = match s.tok(0)? {
        Tok::Var(v) => (v.clone(), false),
        Tok::Const(_) | Tok::Func(_) => (s.chars(s.start(0), s.end(0)), true),
        _ => return None,
    };
    if params.contains_key(&name) {
        return None;
    }
    let called = s.tok(1) == Some(&Tok::LParen);
    let end = if called { s.close(1)? + 1 } else { 1 };
    let eq = s.find_outside(|t| matches!(t, Tok::Rel(_) | Tok::Sym('∈' | '∉' | '∋' | '⇒' | '⇐' | '⇔' | '∧' | '∨' | '¬' | '≠' | '∣' | '∼' | '⊆' | '⊂')))?;
    if eq != end || s.tok(eq) != Some(&Tok::Rel(Rel::Eq)) || eq + 1 >= s.len_tokens() {
        return None;
    }
    // 右辺にもう 1 つ関係があれば、定義でない
    if (eq + 1..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Rel(_) | Tok::Sym('∈' | '∉' | '⇒' | '⇔' | '≠'))) && s.around(k).is_empty()) {
        return None;
    }
    if called {
        let args: Vec<&String> = (2..end - 1).filter_map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }).collect();
        let plain = !args.is_empty() && end - 1 == 2 * args.len() + 1 && args.iter().enumerate().all(|(k, a)| !args[..k].contains(a) && **a != name);
        // π(x)=3 のように、引数を使わない組み込みの字の片は、方程式
        let own = !special || args.iter().any(|a| s.uses(a).any(|k| k > eq));
        return (plain && own && (special || crate::expand::callable(&name))).then(|| Part { name, value: false, text: text.trim().to_string() });
    }
    // u=(1,2), v=(3,4) は、ベクトルのときだけ
    let vector = s.tok(eq + 1) == Some(&Tok::LParen) && s.close(eq + 1) == Some(s.len_tokens() - 1) && s.arguments(eq + 1, s.len_tokens() - 1).len() > 1;
    let name_ok = !special && (crate::expand::definable(&name) || vector && crate::expand::callable(&name));
    name_ok.then(|| Part { name, value: true, text: text.trim().to_string() })
}

/// 行が 2 つ以上の定義の並びなら、その 1 つずつ
fn parts(line: &str, params: &Params) -> Option<Vec<Part>> {
    if !line.contains(',') || line.matches('=').count() < 2 || line.trim_start().starts_with('@') || line.contains(['"', '~', ':']) {
        return None;
    }
    let pieces = pieces(line);
    if pieces.len() < 2 {
        return None;
    }
    let out: Vec<Part> = pieces.into_iter().map(|p| part(p, params)).collect::<Option<_>>()?;
    out.iter().enumerate().all(|(k, p)| out[..k].iter().all(|q| q.name != p.name)).then_some(out)
}

/// 一覧の、定義を並べた行を 1 つずつの行に（無ければ None）。`rows` はこれから読む行
pub(crate) fn separated(src: &str, rows: &[String], params: &Params) -> Option<String> {
    VALUES.with(|v| v.borrow_mut().clear());
    ITSELF.with(|i| i.set(false));
    let read: Vec<Option<Vec<Part>>> = src.lines().map(|l| parts(l, params)).collect();
    if read.iter().all(Option::is_none) {
        return None;
    }
    let mut out: Vec<String> = Vec::new();
    for (line, read) in src.lines().zip(read) {
        let Some(read) = read else {
            out.push(line.into());
            continue;
        };
        if rows.iter().any(|r| r.trim() == line.trim()) {
            ITSELF.with(|i| i.set(true));
        }
        for p in read {
            if p.value {
                VALUES.with(|v| v.borrow_mut().push(p.name));
            }
            out.push(p.text);
        }
    }
    Some(out.join("\n"))
}

/// 分けた行で値を決めた名前か（[`crate::expand::Defs::parse`] が、数だけの右辺も定義にする）
pub(crate) fn names_value(name: &str) -> bool {
    VALUES.with(|v| v.borrow().iter().any(|n| n == name))
}

/// これから読む行 `source` が、分けた行そのものか（一覧の定義があるので、f(x)=x^2, g(x)=x^3 が等式の連立と読まれる前に描く）
pub(crate) fn itself(source: &str, params: &Params) -> bool {
    ITSELF.with(Cell::get) && parts(source, params).is_some()
}

/// 定義を並べた行の絵: 点・曲線・面をまとめて描く。`compile` は 1 つの行を描く形にする。定義の並びでなければ None
pub(crate) fn plot(source: &str, params: &Params, space: &Space, compile: &dyn Fn(&str, &Params, &Space) -> Result<Plot, String>) -> Option<Result<Plot, String>> {
    let parts = parts(source, params)?;
    let names = parts.iter().map(|p| crate::own_letters::face(&p.name).unwrap_or_else(|| crate::expand::screen_name(&p.name))).collect::<Vec<_>>();
    let mut drawn = Vec::new();
    for (p, name) in parts.iter().zip(&names) {
        let plot = match compile(&p.text, params, space) {
            Ok(plot) => plot,
            Err(e) => return Some(Err(format!("{name} の定義: {e}"))),
        };
        if !(matches!(plot, Plot::Param { .. }) || p.value && number(&p.text, params)) {
            drawn.push(plot);
        }
    }
    crate::expand::clear_kind();
    crate::expand::set_kind(format!("{} の定義", names.join("・")));
    crate::expand::mark_def_line(&parts[0].name, None);
    Some(Ok(match drawn.len() {
        1 => drawn.remove(0),
        _ => Plot::Multi(drawn),
    }))
}

/// 右辺が数 1 つか
fn number(text: &str, params: &Params) -> bool {
    let Some((_, right)) = text.split_once('=') else { return false };
    let Ok(e) = crate::parser::parse_with(right, &crate::expand::names()) else { return false };
    crate::expand::expand(&e, params).is_ok_and(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..))) && crate::expand::numbers(std::slice::from_ref(&e), params).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(line: &str) -> Vec<String> {
        parts(line, &Params::new()).map_or(Vec::new(), |v| v.into_iter().map(|p| p.name).collect())
    }

    #[test]
    fn rows_of_definitions() {
        for (line, want) in [
            ("p=0.99, q=0.01", vec!["p", "q"]),
            ("a=(1,2), b=(3,4)", vec!["a", "b"]),
            ("u=(1,2), v=(3,4), w=(5,6)", vec!["u", "v", "w"]),
            ("f(x)=x^2, g(x)=x^3", vec!["f", "g"]),
            ("{alpha}=1, {beta}=2", vec!["alpha", "beta"]),
            ("r_1=1, r_2=2", vec!["r1", "r2"]),
            ("a=1, f(x)=a x", vec!["a", "f"]),
            (" {pi}_1(x,y)=x, {pi}_2(x,y)=y", vec!["pi1", "pi2"]),
        ] {
            assert_eq!(names(line), want, "{line}");
        }
    }

    #[test]
    fn rows_that_are_not_definitions() {
        for line in ["x=1, y=2", "a=1", "a=1, x=2", "a=1, a=2", "y'=x, y(0)=1", "a_(n+1)=2a_(n), a_1=1", "f(x)=x^2, x>0", "a=1, b", "a=1, b=2=3", "u=x+y, v=x-y", "x=cos t, y=sin t", "a,b=1", "a=1, b<2", "(a,b)=(1,2)", "f(1)=2, f(2)=3", "A=⦃1,2⦄"] {
            assert_eq!(names(line), Vec::<String>::new(), "{line}");
        }
        // スライダーのある名前は、等式
        let params: Params = [("p".to_string(), num_complex::Complex64::new(1.0, 0.0))].into_iter().collect();
        assert!(parts("p=0.99, q=0.01", &params).is_none());
    }
}
