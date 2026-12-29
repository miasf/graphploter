//! 主値の名前 $\operatorname{Log}$・$\operatorname{Arg}$（大文字）。$\ln$・$\arg$（どちらも主値 $-\pi<\operatorname{Arg}z\le\pi$）と同じ値で、
//! $\operatorname{Log}$ の引数は、実数でも複素数として読む（$\operatorname{Log}(-1)=\pi i$。⚙「複素数として評価」の `+0i` と同じ）。
//!
//! 計算エンジンの文では `{Log}`・`{Arg}`。字句に分けるとき（[`crate::parser`]）に [`function`] を引いて関数の名前にする。
//! 式の一覧に自分で決めた $\operatorname{Log}(x)=\dots$ があれば、名前のまま残して、その定義を使う（[`remember`]）

use std::cell::RefCell;

use crate::eval::Params;

/// 大文字の名前と、同じ値の関数の名前（計算エンジンの字句）
const NAMES: &[(&str, &str)] = &[("Log", "Log"), ("Arg", "arg"), ("atan2", ""), ("arctan2", ""), ("wpǀ0", "wpǀ0"), ("wpǀ1", "wpǀ1")];

thread_local! {
    /// 式の一覧で自分で決めた大文字の名前
    static OWN: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    /// 右辺に $\operatorname{Log}$ のある関数の名前（$f(z)=\operatorname{Log}z$）
    static USERS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 行が、名前 `name` を左辺で決めているか（`{Log}(x)=…`・`{Log}=…`）。引数がスライダーの `{Log}(a)=…`、右辺に引数が無い `{Arg}(z)=pi/4`、
/// 右辺にも同じ名前のある `{Log}(z)=ln abs(z)+…{Log}…` は、定義でなく等式
fn defines(line: &str, name: &str, params: &Params) -> bool {
    let head = line.trim_start().strip_prefix("@arrow").unwrap_or(line).trim_start();
    let braced = format!("{{{name}}}");
    let Some(rest) = head.strip_prefix(&braced).map(str::trim_start) else { return false };
    if let Some(body) = rest.strip_prefix('=') {
        return !body.contains(&braced);
    }
    let Some((args, after)) = rest.strip_prefix('(').and_then(|r| r.split_once(')')) else { return false };
    let Some(body) = after.trim_start().strip_prefix('=').filter(|b| !b.contains(&braced)) else { return false };
    let used: Vec<String> = crate::parser::tokenize(body).into_iter().flatten().filter_map(|t| if let crate::parser::Tok::Var(v) = t.tok { Some(v) } else { None }).collect();
    let args: Vec<&str> = args.split(',').map(|a| a.trim().trim_matches(['{', '}'])).collect();
    let letters = args.iter().all(|a| !a.is_empty() && a.chars().all(char::is_alphabetic) && !params.contains_key(*a));
    letters && args.iter().any(|a| used.iter().any(|u| u == a))
}

/// 式の一覧の行から、自分で決めた大文字の名前を覚える
pub(super) fn remember<'a>(lines: impl Iterator<Item = &'a str> + Clone, params: &Params) {
    let own = NAMES.iter().map(|n| n.0).filter(|n| lines.clone().any(|l| l.contains(n) && defines(l, n, params))).collect();
    OWN.with(|o| *o.borrow_mut() = own);
    let user = |l: &str| {
        let (left, right) = l.split_once('=')?;
        let name = left.split_once('(')?.0.trim();
        (right.contains("Log") && !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'))).then(|| name.to_string())
    };
    USERS.with(|u| *u.borrow_mut() = lines.filter_map(user).collect());
}

/// 行が主値の対数を使っているか（書いてあるか、使っている関数の中にあるか）
pub(crate) fn uses_log(line: &str) -> bool {
    line.contains("Log") || USERS.with(|u| u.borrow().iter().any(|n| line.contains(&format!("{n}("))))
}

/// 文に、自分で決めたかどうかで読み方の変わる名前（[`function`]）が出てくるか
pub(crate) fn mentioned(text: &str) -> bool {
    text.contains('{') && NAMES.iter().any(|n| text.contains(n.0))
}

/// 波括弧の名前 `{Log}` を関数として読むときの、関数の名前。自分で決めた名前・ほかの名前は None
pub(crate) fn function(name: &str) -> Option<&'static str> {
    let (own, f) = NAMES.iter().find(|n| n.0 == name)?;
    (!OWN.with(|o| o.borrow().contains(own))).then_some(f)
}

/// $(x,y)$ の偏角 $\operatorname{atan2}(y,x)$（値域 $(-\pi,\pi]$。引数は y, x の順）を、偏角 $\arg(x+iy)$ に。自分で決めた名前・ほかの名前は None
pub(crate) fn two_argument(name: &str, args: &[crate::parser::Expr]) -> Option<crate::parser::Expr> {
    use crate::parser::{BinOp, Constant, Expr};
    let [y, x] = args else { return None };
    if !matches!(name, "atan2" | "arctan2") || function(name).is_none() {
        return None;
    }
    crate::expand::add_note(&format!("{name}(y, x) は点 (x, y) の偏角（−π より大きく π 以下）。引数は y, x の順"));
    let up = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(y.clone()));
    Some(Expr::Call(crate::functions::Func::Arg, vec![Expr::Bin(BinOp::Add, Box::new(x.clone()), Box::new(up))]))
}
