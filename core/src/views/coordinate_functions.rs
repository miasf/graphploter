//! 座標の名前の関数 $x(r,\theta)=r\cos\theta$（文書 35 の DT2）。座標 $x,y,z$ は定義の名前にできないので、行は定義の表に入らない。
//! ここは、式の一覧の行から読んで、$\frac{\partial x}{\partial r}$・$\frac{\partial(x,y)}{\partial(r,\theta)}$・$x(2,0)$ の x だけを、その右辺に替える。
//! ほかの所の x は、今までどおり座標。

use crate::parser::{BinOp, Expr, Tok};

const NAMES: [&str; 3] = ["x", "y", "z"];

/// 行 `x(r,theta)=…` の、名前・引数・右辺の文。引数は 2 つ以上で、全部違う、座標でない名前（`x(t)` の呼び出しは `generic::edges` が読む）
fn head(line: &str) -> Option<(String, Vec<String>, &str)> {
    parts(line).filter(|h| h.1.len() >= 2)
}

/// 一覧の行 `x(r,theta)=…` で決めた座標の名前 `name` の、引数と右辺の文（右辺に座標があれば、座標の式なので読まない）
pub(crate) fn written<'a>(lines: &'a [String], name: &str) -> Option<(Vec<String>, &'a str)> {
    let (_, args, right) = lines.iter().filter_map(|l| head(l)).find(|h| h.0 == name)?;
    let names = crate::generic::Scan::new(right)?.names();
    (!names.iter().any(|n| NAMES.contains(&n.as_str()))).then(|| (args, right.trim()))
}

/// 引数が 1 つの行 `x(t)=…` も含めた、名前・引数・右辺の文
fn parts(line: &str) -> Option<(String, Vec<String>, &str)> {
    let (left, right) = line.split_once('=')?;
    let toks = crate::parser::tokenize(left).ok()?;
    let mut it = toks.into_iter().map(|t| t.tok).filter(|t| *t != Tok::Eof);
    let Some(Tok::Var(name)) = it.next() else { return None };
    if !NAMES.contains(&name.as_str()) || it.next() != Some(Tok::LParen) {
        return None;
    }
    let mut args = Vec::new();
    loop {
        match (it.next(), it.next()) {
            (Some(Tok::Var(v)), Some(end @ (Tok::Comma | Tok::RParen))) if crate::equation::coord_index(&v).is_none() && !args.contains(&v) => {
                args.push(v);
                if end == Tok::RParen {
                    break;
                }
            }
            _ => return None,
        }
    }
    let alone = it.next().is_none() && !right.contains(['=', '<', '>', '≠', '⇔']) && !right.trim().is_empty();
    alone.then_some((name, args, right))
}

/// 名前の関数の、引数と右辺の式
fn function(name: &str) -> Option<(Vec<String>, Expr)> {
    if !NAMES.contains(&name) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let (_, args, right) = defs.views.lines().into_iter().filter_map(head).find(|h| h.0 == name)?;
    let e = crate::parser::parse_with(right, &defs.names()).ok()?;
    // 右辺に自分の名前があれば、座標の式なので読まない
    (!NAMES.iter().any(|n| e.uses_var(n))).then_some((args, e))
}

/// 式の中の、座標の名前の関数を右辺に替えた式。替える所が無ければ None
pub(crate) fn opened(e: &Expr) -> Option<Expr> {
    if !NAMES.iter().any(|n| e.uses_var(n)) || !crate::expand::current_defs().views.lines().iter().any(|l| head(l).is_some()) {
        return None;
    }
    let by = |e: &Expr, vars: &[&str]| -> Option<Expr> {
        let Expr::Var(n) = e else { return None };
        function(n).filter(|(args, _)| vars.iter().all(|v| args.iter().any(|a| a == v))).map(|f| f.1)
    };
    let out = e.rewrite(&|e| match e {
        Expr::Binder { op, var, args, body } if op == "diff" => {
            let body = match &**body {
                b @ Expr::Var(_) => by(b, &[var])?,
                // 2 階の偏微分 ∂/∂r ∂x/∂θ
                b => opened(b)?,
            };
            Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(body) })
        }
        Expr::Op { op, args } if op == "jacobianof" => {
            let (top, vars) = args.split_first()?;
            let names: Vec<&str> = vars.iter().filter_map(|v| if let Expr::Var(n) = v { Some(n.as_str()) } else { None }).collect();
            let top = match top {
                Expr::Tuple(items) => Expr::Tuple(items.iter().map(|e| by(e, &names).unwrap_or_else(|| e.clone())).collect()),
                e => by(e, &names)?,
            };
            Some(Expr::Op { op: op.clone(), args: std::iter::once(top).chain(vars.iter().cloned()).collect() })
        }
        // x(2, 0)
        Expr::Bin(BinOp::Mul, a, b) => match (&**a, &**b) {
            (Expr::Var(n), Expr::Tuple(at)) => {
                let (args, body) = function(n).filter(|f| f.0.len() == at.len())?;
                Some(body.substitute(&|v: &str| args.iter().position(|a| a == v).map(|k| at[k].clone())))
            }
            _ => None,
        },
        _ => None,
    });
    (out != *e).then_some(out)
}

/// 行 `x(r,theta)=…` の説明。ほかの行は None
pub(crate) fn row(source: &str, params: &crate::eval::Params) -> Option<Result<(), String>> {
    let (name, args, right) = parts(source)?;
    if args.len() == 1 && (params.contains_key(&args[0]) || matches!(args[0].as_str(), "e" | "i")) {
        return None;
    }
    let e = match crate::parser::parse_with(right, &crate::expand::names()) {
        Ok(e) => e,
        Err(e) => return Some(Err(e.to_string())),
    };
    if NAMES.iter().any(|n| e.uses_var(n)) {
        return None;
    }
    let shown: Vec<String> = args.iter().map(|a| crate::expand::screen_name(a)).collect();
    if let [t] = shown.as_slice() {
        crate::expand::set_kind(format!("{name} を {t} で決めた関数（{name}({t})・{name}′({t}) の形で使います。曲線は、成分を並べた (x({t}), y({t})) の行で描けます）"));
        return Some(Ok(()));
    }
    crate::expand::set_kind(format!("{name} を {} で決めた式（∂{name}/∂{} と {name}(…) で使います）", shown.join("・"), shown[0]));
    Some(Ok(()))
}
