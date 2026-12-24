//! 座標と同じ字の名前に付けた値を、ほかの行で使えるようにする（文書 33 の「残りの組 1」）。
//!
//! - 複素数 `z=3+4i`: $z$ は座標でもあるので、前は $\lvert z\rvert$ が曲面の式と読まれた。複素数の値を付けた行があれば、
//!   座標を使わないほかの行の $z$ に、その値の式を入れる。$z$ が座標の行（$z=x^2+y^2$・$x^2+y^2+z^2=4$）、$z$ を自分で束縛する行
//!   （$f(z)=z^2$・$\{z\in\mathbb C\mid\dots\}$・$\forall z$・$\sum_z$）は変えない
//! - ベクトル $w=(3,4)$ の成分 $w_1$・$w_2$: 字句では 4 次元目からの座標の名前になるので、番号の添字 `w_(1)` に書き直す。
//!   $w_1=7$ と決めた行があれば、その値

use std::cell::RefCell;

use super::body::Scan;
use crate::eval::Params;
use crate::parser::{Constant, Expr, Rel, Tok};

/// 座標の名前（1 文字）
const COORDINATES: [&str; 4] = ["x", "y", "z", "w"];

thread_local! {
    /// 書き直した定義の行（書き直した後の文と、見せる名前）
    static ROW: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

/// 行が、名前 `name` だけを左辺にした等式なら、右辺の文
fn right_of<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let rest = line.trim().strip_prefix(name)?.trim_start().strip_prefix('=')?;
    (!rest.contains(['=', '<', '>', '≤', '≥', '≠', '∈', '≈', '∣'])).then(|| rest.trim())
}

/// 座標を使わず、$i$ を使って書いた、値が実数と決まっていない式か。スライダーの値では決めない（動かすと読みが変わるため）
fn complex_number(text: &str, params: &Params) -> bool {
    let Ok(e) = crate::parser::parse_with(text, &[]) else { return false };
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().any(|v| crate::equation::coord_index(v).is_some() || (crate::equation::is_param_var(v) || matches!(v.as_str(), "theta" | "phi")) && !params.contains_key(v)) {
        return false;
    }
    // 値の決まった式は、値で見る（y=i^2 は −1 の水平線）
    let real = || crate::equation::eval_constant_complex(text, params).is_ok_and(|v| v.im.abs() <= 1e-12 * (1.0 + v.re.abs()));
    imaginary(&e) && !(vars.is_empty() && real())
}

/// 値が実数でないかもしれない式か
fn imaginary(e: &Expr) -> bool {
    use crate::functions::Func;
    match e {
        Expr::Const(Constant::I) => true,
        Expr::Neg(a) => imaginary(a),
        Expr::Bin(_, a, b) => imaginary(a) || imaginary(b),
        Expr::Call(Func::Abs | Func::Re | Func::Im | Func::Arg, _) => false,
        Expr::Call(_, a) => a.iter().any(|a| imaginary(a)),
        _ => false,
    }
}

/// `w_1` の形の成分の、始まり・終わり（字の番号）と番号
fn subscripts(text: &str) -> Vec<(usize, usize, usize)> {
    let c: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    for k in 0..c.len().saturating_sub(2) {
        // 名前の途中（`{vec_w}`・`@w`）は除く。続けて書いた積 `2w_1`・`xw_1` は成分
        let inside = c[..k].iter().rposition(|x| *x == '{').is_some_and(|a| !c[a..k].contains(&'}'));
        let command = c[..k].iter().rposition(|x| !x.is_ascii_alphabetic()).is_some_and(|a| c[a] == '@');
        if c[k] != 'w' || c[k + 1] != '_' || inside || command {
            continue;
        }
        let digits: String = c[k + 2..].iter().take_while(|d| d.is_ascii_digit()).collect();
        if let Ok(n) = digits.parse::<usize>() {
            out.push((k, k + 2 + digits.len(), n));
        }
    }
    out
}

/// 成分の番号の数。`w=…` がベクトルの定義でなければ None
fn vector(lines: &[&str], params: &Params) -> Option<usize> {
    lines.iter().find_map(|l| right_of(l, "w"))?;
    let defs = crate::expand::Defs::parse(&lines.join("\n"), params);
    let Some(crate::expand::Def::Value(_)) = defs.get("w") else { return None };
    let _defs = crate::expand::install(defs);
    match crate::expand::isolated(|| crate::expand::expand(&Expr::Var("w".into()), params)).ok()? {
        Expr::Tuple(v) => Some(v.len()),
        Expr::Matrix { rows, cols, items } if rows == 1 || cols == 1 => Some(items.len()),
        _ => None,
    }
}

/// 行の `w_1` を、決めた値か、成分 `w_(1)` に
fn with_components(line: &str, own: &[(usize, String)]) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for (a, b, n) in subscripts(line) {
        out.extend(&c[from..a]);
        match own.iter().find(|o| o.0 == n) {
            Some((_, v)) => out.push_str(&format!("({v})")),
            None => out.push_str(&format!("w_({n})")),
        }
        from = b;
    }
    out.extend(&c[from..]);
    out
}

/// 行の中の名前 `z` に、値の式を入れた文。`z` が座標か、束縛した文字の行は None
fn with_value(line: &str, name: &str, value: &str, others: &[(String, String)]) -> Option<String> {
    let scan = Scan::new(line)?;
    if scan.uses(name).next().is_none() || line.contains(['↦', '"']) || line.trim_start().starts_with("@arrow") {
        return None;
    }
    // 左辺が座標 1 つの行はグラフ
    if COORDINATES.iter().any(|c| right_of(line, c).is_some()) {
        return None;
    }
    // f(z)=… の z・Σ_z・{z ∣ …}・∀z
    let head = scan.tok(1) == Some(&Tok::LParen) && matches!(scan.tok(0), Some(Tok::Var(_))) && scan.close(1).is_some_and(|k| scan.tok(k + 1) == Some(&Tok::Rel(Rel::Eq)));
    let mut bound = scan.bound(&|_| false);
    if head {
        bound.extend(scan.arguments(1, scan.close(1)?));
    }
    // 値を付けていない座標があれば、z も座標
    if scan.names().iter().any(|v| crate::equation::coord_index(v).is_some() && v != name && !bound.contains(v.as_str()) && !others.iter().any(|o| o.0 == *v)) {
        return None;
    }
    if bound.contains(name) {
        return None;
    }
    let places: Vec<usize> = scan.uses(name).collect();
    let mut out = String::new();
    let mut from = 0;
    for k in places {
        out.push_str(&scan.chars(from, scan.start(k)));
        out.push_str(&format!("({value})"));
        from = scan.start(k) + name.chars().count();
    }
    out.push_str(&scan.chars(from, scan.len()));
    Some(out)
}

/// 書き直した定義の一覧（変わらなければ None）。`rows` はその場で書き直す。使った名前も返す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> (Option<String>, Vec<String>) {
    ROW.with(|r| r.borrow_mut().take());
    let mut used = Vec::new();
    // ほとんどのシートには当てはまらないので、先に文だけで見分ける
    let all = || src.lines().chain(rows.iter().map(String::as_str));
    let numbers = all().any(|l| COORDINATES.iter().any(|c| right_of(l, c).is_some_and(|r| r.contains('i'))));
    let parts = all().any(|l| l.contains("w_")) && all().any(|l| right_of(l, "w").is_some());
    if !numbers && !parts {
        return (None, used);
    }
    let mut lines: Vec<String> = src.lines().map(str::to_string).collect();
    let mut own: Vec<String> = rows.to_vec();
    let mut row = None;

    // 複素数
    let mut values: Vec<(String, String)> = Vec::new();
    for l in lines.iter().chain(&own) {
        for c in COORDINATES {
            if let Some(v) = right_of(l, c).filter(|v| complex_number(v, params)) {
                if !values.iter().any(|x| x.0 == c) {
                    values.push((c.into(), v.into()));
                }
            }
        }
    }
    if let [r] = &own[..] {
        if let Some((n, v)) = values.iter().find(|(n, v)| right_of(r, n) == Some(v.as_str())).cloned() {
            row = Some((v.clone(), n));
            own[0] = v;
        }
    }
    for (n, v) in &values {
        for l in &mut lines {
            if let Some(new) = with_value(l, n, v, &values) {
                *l = new;
            }
        }
        for r in &mut own {
            if let Some(new) = with_value(r, n, v, &values) {
                *r = new;
                used.push(n.clone());
            }
        }
    }

    // w の成分
    let texts: Vec<&str> = lines.iter().chain(&own).map(String::as_str).collect();
    if let Some(size) = if parts { vector(&texts, params) } else { None } {
        let fixed: Vec<(usize, String)> = (1..=size).filter_map(|k| texts.iter().find_map(|l| right_of(l, &format!("w_{k}"))).map(|v| (k, v.to_string()))).collect();
        let whose = |l: &str| fixed.iter().find(|(k, v)| right_of(l, &format!("w_{k}")) == Some(v.as_str())).map(|(k, v)| (format!("w{k}"), v.clone()));
        if let [r] = &mut own[..] {
            if let Some((n, v)) = whose(r) {
                row = Some((v.clone(), n));
                *r = v;
            }
        }
        for r in &mut own {
            for (_, _, k) in subscripts(r) {
                used.push(if fixed.iter().any(|f| f.0 == k) { format!("w{k}") } else { "w".into() });
            }
            *r = with_components(r, &fixed);
        }
        lines = lines.iter().map(|l| if whose(l).is_some() { l.clone() } else { with_components(l, &fixed) }).collect();
    }
    rows.clone_from_slice(&own);
    ROW.with(|r| *r.borrow_mut() = row);
    let new = lines.join("\n");
    let same = new.lines().eq(src.lines());
    (if same { None } else { Some(new) }, used)
}

/// 座標と同じ字の名前を決めた行なら、定義の行にする（行の図は、右辺の値の図）
pub(crate) fn mark(source: &str) {
    let name = ROW.with(|r| r.borrow().as_ref().filter(|(text, _)| text.trim() == source.trim()).map(|(_, n)| n.clone()));
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, (n.len() == 1).then(|| "複素平面の点".into()));
    }
}
