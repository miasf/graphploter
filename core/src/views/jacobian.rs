//! ヤコビ行列を値にする命令（文書 30 の DF14）: $J_F(u,v)$ と $\dfrac{\partial(X,Y)}{\partial(u,v)}$・$\dfrac{\partial F}{\partial(u,v)}$。
//!
//! - `jacobian`: 引数は [F, 点の成分…]（点を書かなければ、F の引数の文字のまま）。解析器が `J_(F)(u,v)`・`J_(F)` から作る
//! - `jacobianof`: 引数は [分子, 変数…]。分子は関数の名前か、組（成分は関数の名前か式）。`latex.ts` が分数の形から作る。行列式は `@det` を前に付けた形
//! - 値はふつうの行列なので、`det`・積・曲線・曲面・積分の中でそのまま使える。微分は式のまま（[`crate::diff`]）
//! - 厳密値の道は `exact/convert.rs` の `jacobian`

use crate::diff::diff_n_marked;
use crate::expand::linalg::Mat;
use crate::expand::{apply_body, arg_name, Expander, Val};
use crate::parser::{Expr, SubCall};

/// 値の成分（組・縦ベクトルなら成分、数なら 1 つ）
fn components(v: Expr) -> Vec<Expr> {
    match Mat::of(&v) {
        Some(m) if m.cols == 1 => m.items,
        _ => vec![v],
    }
}

/// 成分ごと・変数ごとの偏微分を並べた行列
fn table(parts: &[Expr], vars: &[String]) -> Result<Expr, String> {
    let mut items = Vec::with_capacity(parts.len() * vars.len());
    for p in parts {
        for v in vars {
            items.push(diff_n_marked(p, v, 1)?);
        }
    }
    Ok(Mat { rows: parts.len(), cols: vars.len(), items }.into_expr())
}

/// 点の成分（点 1 つを渡した J_F(P) は、成分ごと）
fn point(x: &mut Expander, args: &[Expr]) -> Result<Vec<Expr>, String> {
    let mut out = args.iter().map(|a| x.scalar(a)).collect::<Result<Vec<_>, _>>()?;
    if let [one] = out.as_slice() {
        out = components(one.clone());
    }
    Ok(out)
}

pub(crate) fn jacobian(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let Some(Expr::Var(f)) = args.first() else { return Err("ヤコビ行列 J_F の F には、関数の名前を書いてください".into()) };
    let Some(Val::Fn { arity, body }) = x.def_value(f)? else {
        // 関数でない名前（番号 n など）なら、ベッセル関数 J_n(x) か、今までどおりの文字
        let index = Box::new(Expr::Var(f.clone()));
        return match &args[1..] {
            [a] => x.val(&SubCall::expr("J", Some(*index), None, vec![a.clone()])),
            [] => x.val(&Expr::Index { name: "J".into(), index }),
            _ => Err(format!("ヤコビ行列 J_{f} の {f} は、関数として決めてください（例: {f}(u,v) = (u cos v, u sin v)）")),
        };
    };
    let vars: Vec<String> = (0..arity).map(arg_name).collect();
    let matrix = table(&components(body), &vars)?;
    let at = match &args[1..] {
        // 点を書かない J_F は、F の引数の文字のまま
        [] => x.names_of(f).iter().map(|n| x.scalar(&Expr::Var(n.clone()))).collect::<Result<Vec<_>, _>>()?,
        given => point(x, given)?,
    };
    if at.len() != arity {
        return Err(format!("{f} の引数は {arity} 個なので、J_{f} の点も {arity} 個の成分で書いてください"));
    }
    Ok(Val::S(apply_body(&matrix, &at)))
}

/// ヘッセ行列 $H_f(a,b)$（文書 42 の ST10）: 2 階の偏微分を並べた行列。引数は [`jacobian`] と同じ
pub(crate) fn hessian(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let Some(Expr::Var(f)) = args.first() else { return Err("ヘッセ行列 H_f の f には、関数の名前を書いてください".into()) };
    let Some(Val::Fn { arity, body }) = x.def_value(f)? else { return Err(format!("ヘッセ行列 H_{f} の {f} は、関数として決めてください（例: {f}(x,y) = x²y + y³）")) };
    let parts = components(body);
    let [value] = parts.as_slice() else { return Err(format!("{f} の値がベクトルなので、ヘッセ行列はありません（ヤコビ行列 J_{f} なら計算できます）")) };
    let vars: Vec<String> = (0..arity).map(arg_name).collect();
    let slopes = vars.iter().map(|v| diff_n_marked(value, v, 1)).collect::<Result<Vec<_>, _>>()?;
    let matrix = table(&slopes, &vars)?;
    let at = match &args[1..] {
        [] => x.names_of(f).iter().map(|n| x.scalar(&Expr::Var(n.clone()))).collect::<Result<Vec<_>, _>>()?,
        given => point(x, given)?,
    };
    if at.len() != arity {
        return Err(format!("{f} の引数は {arity} 個なので、H_{f} の点も {arity} 個の成分で書いてください"));
    }
    Ok(Val::S(apply_body(&matrix, &at)))
}

/// 分子の成分の式。関数の名前には、変数をそのまま渡す
pub(crate) fn numerator(top: &Expr, vars: &[Expr], known: &dyn Fn(&str) -> Option<usize>) -> Result<Expr, String> {
    let one = |e: &Expr| match e {
        Expr::Var(n) => match known(n) {
            Some(k) if k == vars.len() => Ok(Expr::Apply { name: n.clone(), primes: 0, args: vars.to_vec() }),
            Some(k) => Err(format!("{n} の引数は {k} 個ですが、分母の変数は {} 個です", vars.len())),
            None => Ok(e.clone()),
        },
        _ => Ok(e.clone()),
    };
    match top {
        Expr::Tuple(items) => Ok(Expr::Tuple(items.iter().map(one).collect::<Result<_, _>>()?)),
        e => one(e),
    }
}

pub(crate) fn jacobianof(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [top, vars @ ..] = args else { return Err("∂(x, y)/∂(u, v) の形で書いてください".into()) };
    let mut names = Vec::new();
    for v in vars {
        match x.scalar(v)? {
            Expr::Var(n) => names.push(n),
            _ => return Err("∂(x, y)/∂(u, v) の分母には、変数の文字を書いてください".into()),
        }
    }
    // 決めていない文字をそのまま微分すると、黙って 0 になる
    let items: &[Expr] = if let Expr::Tuple(items) = top { items } else { std::slice::from_ref(top) };
    if let Some(n) = items.iter().find_map(|e| match e {
        Expr::Var(n) if !vars.contains(e) && !x.params.contains_key(n) && x.def_value(n).ok().flatten().is_none() => Some(n),
        _ => None,
    }) {
        let list = vars.iter().filter_map(|v| if let Expr::Var(n) = v { Some(n.as_str()) } else { None }).collect::<Vec<_>>().join(", ");
        let upper = n.to_uppercase();
        return Err(format!("{n} が {list} のどんな式かが決まっていません。{upper}({list}) = … のように関数で決めて ∂({upper}, …) と書くか、分子に式を直に書いてください"));
    }
    let arities: Vec<(String, usize)> = items
        .iter()
        .filter_map(|e| if let Expr::Var(n) = e { Some(n) } else { None })
        .filter_map(|n| match x.def_value(n) {
            Ok(Some(Val::Fn { arity, .. })) => Some((n.clone(), arity)),
            _ => None,
        })
        .collect();
    let top = numerator(top, vars, &|n| arities.iter().find(|a| a.0 == n).map(|a| a.1))?;
    let value = x.scalar(&top)?;
    Ok(Val::S(table(&components(value), &names)?))
}
