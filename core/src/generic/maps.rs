//! 写像の書き方のうち、名前だけで書くもの。
//!
//! - ヤコビ行列 $Df$: $\det Df=3$・$Df=\begin{pmatrix}3&0\\0&1\end{pmatrix}$・$Df(1,2)$ を $J_f$ と読む。$f(z)$（複素数の関数）の $Df$ は、
//!   $(\operatorname{Re}f,\operatorname{Im}f)(x+iy)$ の 2×2
//! - 有理関数のリーマン球面の値: $T(0)=\infty$（極）。極での $T(0)=3$ は、読めない行でなく偽
//! - 部分トレース $\operatorname{Tr}_2\rho$（$d^2$ 次の行列を $\mathbb C^d\otimes\mathbb C^d$ の上の作用素と読み、2 つ目の因子でトレースを取る。$\operatorname{Tr}_1$ は 1 つ目）
//! - 値が行列の周回積分 $\oint_C(zI-A)^{-1}dz$: 成分ごとの積分の行列

use super::body::Scan;
use super::{laws::one_equation, MARK};
use crate::eval::Params;
use crate::parser::{Expr, Rel, Tok};

/// 1 行で決めた関数: 名前・引数・右辺の文
struct Function {
    name: String,
    args: Vec<String>,
    body: String,
}

fn functions(lines: &[&str]) -> Vec<Function> {
    let mut out: Vec<Function> = Vec::new();
    for l in lines {
        let Some(scan) = Scan::new(l) else { continue };
        let Some((name, args, first, from)) = super::head(&scan) else { continue };
        if first == args.len() && !out.iter().any(|f| f.name == name) {
            out.push(Function { name, args, body: scan.from(from) });
        }
    }
    out
}

/// 複素数の関数の、実数の 2 変数の写像としての名前
fn real_name(f: &str) -> String {
    format!("{{{f}{MARK}}}")
}

/// `Df`・`J_(f)` を読み直した行と、実数の写像として使った関数
fn jacobian(line: &str, known: &[Function], params: &Params, lines: &[&str]) -> Option<(String, Vec<String>, Vec<String>)> {
    let scan = Scan::new(line)?;
    let taken = params.contains_key("D") || lines.iter().any(|l| super::left_name(l).as_deref() == Some("D"));
    let mut out = String::new();
    let (mut from, mut planes, mut used) = (0, Vec::new(), Vec::new());
    let mut k = 0;
    while k < scan.len_tokens() {
        // 名前の字句と、終わりの字句の次
        let found = match (scan.tok(k), scan.tok(k + 1), scan.tok(k + 2), scan.tok(k + 3)) {
            (Some(Tok::Var(d)), Some(Tok::Var(f)), ..) if d == "D" && !taken => Some((f, k + 2, true)),
            (Some(Tok::Var(j)), Some(Tok::Sub), Some(Tok::LParen), Some(Tok::Var(f))) if j == "J" && scan.tok(k + 4) == Some(&Tok::RParen) => Some((f, k + 5, false)),
            _ => None,
        };
        let Some((f, end, plain)) = found.and_then(|(f, end, plain)| Some((known.iter().find(|x| x.name == *f)?, end, plain))) else {
            k += 1;
            continue;
        };
        let operated = k > 0 && matches!(scan.tok(k - 1), Some(Tok::Op(o)) if matches!(o.as_str(), "det" | "tr" | "rank"));
        let matrix = k == 0 && scan.tok(end) == Some(&Tok::Rel(Rel::Eq)) && scan.from(end + 1).trim_start().starts_with(['⟦', 'I']);
        let point = scan.tok(end) == Some(&Tok::LParen) && scan.close(end).is_some_and(|c| scan.arguments(end, c).len() == f.args.len().max(2));
        // $Df(1,2)[(3,4)]$ は、向きを入れた微分（今までの道）
        let applied = point && scan.close(end).is_some_and(|c| !matches!(scan.tok(c + 1), None | Some(Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::RParen)));
        let complex = f.args.len() == 1 && (matches!(f.args[0].as_str(), "z" | "w" | "zeta") || Scan::new(&f.body).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(crate::parser::Constant::I)))));
        if plain && (applied || !(operated || matrix || point && f.args.len() > 1)) || f.args.len() == 1 && !complex {
            k += 1;
            continue;
        }
        out.push_str(&scan.chars(from, scan.start(k)));
        let name = if complex { real_name(&f.name) } else { super::body::written(&f.name) };
        out.push_str(&format!("J_({name})"));
        if complex && !planes.contains(&f.name) {
            planes.push(f.name.clone());
        }
        used.push(f.name.clone());
        from = scan.end(end - 1);
        k = end;
    }
    if used.is_empty() {
        return None;
    }
    out.push_str(&scan.chars(from, scan.len()));
    Some((out, planes, used))
}

/// 引数の有理式か（四則と整数の冪だけ。決めていない文字・関数が無い）
fn rational(f: &Function, params: &Params) -> bool {
    let Some(s) = Scan::new(&f.body) else { return false };
    let plain = (0..s.len_tokens()).all(|k| match s.tok(k) {
        Some(Tok::Num(_) | Tok::Const(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash | Tok::LParen | Tok::RParen) => true,
        Some(Tok::Caret) => matches!((s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)), (Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) if n.fract() == 0.0) || matches!(s.tok(k + 1), Some(Tok::Num(n)) if n.fract() == 0.0),
        Some(Tok::Var(v)) => *v == f.args[0] || params.contains_key(v),
        _ => false,
    });
    plain && s.uses(&f.args[0]).next().is_some()
}

/// 球面の値 `T(a)=∞`・極での `T(a)=b`
fn sphere(line: &str, known: &[Function], params: &Params) -> Option<(String, String)> {
    let scan = Scan::new(line)?;
    let Some(Tok::Var(name)) = scan.tok(0) else { return None };
    let close = scan.close(1).filter(|_| scan.tok(1) == Some(&Tok::LParen))?;
    if one_equation(&scan)? != close + 1 {
        return None;
    }
    let f = known.iter().find(|f| f.name == *name && f.args.len() == 1 && matches!(f.args[0].as_str(), "z" | "w" | "zeta") && rational(f, params))?;
    let (at, right) = (scan.chars(scan.end(1), scan.start(close)), scan.from(close + 2));
    let (at, right) = (at.trim(), right.trim());
    let infinite = right == "∞";
    let z = &f.args[0];
    let written = super::body::written(z);
    let size = format!("abs({}({written}))", super::body::written(name));
    if at == "∞" {
        // 有理関数の ∞ での値は、どの向きの極限でも同じ
        let side = if infinite { size } else { format!("{}({written})", super::body::written(name)) };
        return Some((format!("@lim({written},∞) {side}={right}"), name.clone()));
    }
    let a = crate::equation::eval_constant_complex(at, params).ok()?;
    // 極か: その点では値が無く、近くで大きい
    let value = |v: num_complex::Complex64| {
        let mut p = params.clone();
        p.insert("s".into(), v);
        crate::equation::eval_constant_complex(&super::letters::put(&Scan::new(&f.body)?, z, "s"), &p).ok().filter(|v| v.re.is_finite() && v.im.is_finite())
    };
    let near = [(1e-6, 0.0), (0.0, 1e-6), (-7e-7, 7e-7)].map(|(x, y)| value(a + num_complex::Complex64::new(x, y)));
    let pole = value(a).is_none_or(|v| v.norm() > 1e9) && near.iter().all(|v| v.is_some_and(|v| v.norm() > 1e4));
    if pole && infinite && a.im != 0.0 {
        // 実数でない点での極は、逆数の極限で
        return Some((format!("@lim({written},{at}) 1/({}({written}))=0", super::body::written(name)), name.clone()));
    }
    if pole {
        return Some((format!("@lim({written},{at}) {size}={}", if infinite { "∞".into() } else { format!("abs({right})") }), name.clone()));
    }
    infinite.then(|| (format!("abs({}({at}))=∞", super::body::written(name)), name.clone()))
}

/// 値が行列の周回積分を 1 つ、成分ごとの積分の行列に。使った名前も
fn entries(line: &str, src: &str, params: &Params) -> Option<(String, Vec<String>)> {
    if !line.contains("@intset(") || !line.contains("{d_") {
        return None;
    }
    let scan = Scan::new(line)?;
    for k in 0..scan.len_tokens() {
        if !matches!(scan.tok(k), Some(Tok::Op(o)) if o == "intset") || scan.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(close) = scan.close(k + 1) else { continue };
        let Some(end) = scan.close(close + 1).filter(|_| scan.tok(close + 1) == Some(&Tok::LParen)) else { continue };
        let body = scan.chars(scan.end(close + 1), scan.start(end));
        let whole = format!("{src}\n{line}");
        let _defs = crate::expand::install(crate::expand::Defs::parse(&whole, params));
        let Ok(e) = crate::parser::parse_with(&body, &crate::expand::names()) else { continue };
        let Ok(Expr::Matrix { rows, cols, items }) = crate::expand::isolated(|| crate::expand::expand(&e, params)) else { continue };
        if rows < 2 || cols < 2 {
            continue;
        }
        let head = scan.chars(scan.start(k), scan.end(close));
        let one = |e: &Expr| if matches!(e, Expr::Num(v) if *v == 0.0) { Some("0".to_string()) } else { entry_text(e).map(|t| format!("{head}({t})")) };
        let Some(items) = items.iter().map(one).collect::<Option<Vec<String>>>() else { continue };
        let text = items.chunks(cols).map(|r| r.join(",")).collect::<Vec<_>>().join(";");
        let names = Scan::new(&body).map(|s| s.names()).unwrap_or_default();
        return Some((format!("{}⟦{text}⟧{}", scan.chars(0, scan.start(k)), scan.chars(scan.end(end), scan.len())), names));
    }
    None
}

/// 行列の成分を、計算エンジンの文に（ψψ^* の成分は、共役・√ の入った式）
fn entry_text(e: &Expr) -> Option<String> {
    use crate::functions::Func;
    crate::views::measure::engine_text(e).or_else(|| match e {
        Expr::Const(crate::parser::Constant::I) => Some("i".into()),
        Expr::Neg(a) => Some(format!("(-{})", entry_text(a)?)),
        Expr::Bin(op, a, b) => {
            let sign = match op {
                crate::parser::BinOp::Add => '+',
                crate::parser::BinOp::Sub => '-',
                crate::parser::BinOp::Mul => '*',
                crate::parser::BinOp::Div => '/',
                crate::parser::BinOp::Pow => return Some(format!("({})^({})", entry_text(a)?, entry_text(b)?)),
            };
            Some(format!("({}{sign}{})", entry_text(a)?, entry_text(b)?))
        }
        Expr::Call(f @ (Func::Conj | Func::Sqrt | Func::Exp | Func::Sin | Func::Cos | Func::Abs), v) => match v.as_slice() {
            [a] => Some(format!("{}({})", f.names()[0], entry_text(a)?)),
            _ => None,
        },
        _ => None,
    })
}

/// 部分トレース `{Tr}_2(rho)`・`{Tr}_2 rho` を 1 つ、成分の行列に
fn partial_trace(line: &str, src: &str, params: &Params) -> Option<(String, Vec<String>)> {
    if !line.contains("{Tr}_") {
        return None;
    }
    let scan = Scan::new(line)?;
    let src = &src.lines().map(|l| super::columns::plain(l).unwrap_or_else(|| l.into())).collect::<Vec<String>>().join("\n");
    for k in 0..scan.len_tokens() {
        let second = match scan.tok(k) {
            Some(Tok::Var(v)) if v == "Tr1" => false,
            Some(Tok::Var(v)) if v == "Tr2" => true,
            _ => continue,
        };
        let end = match scan.tok(k + 1) {
            Some(Tok::LParen) => scan.close(k + 1)?,
            Some(Tok::Var(_)) => k + 1,
            _ => continue,
        };
        let body = scan.chars(scan.start(k + 1), scan.end(end));
        let _defs = crate::expand::install(crate::expand::Defs::parse(&format!("{src}\n{line}"), params));
        let e = crate::parser::parse_with(&body, &crate::expand::names()).ok()?;
        let Ok(Expr::Matrix { rows, cols, items }) = crate::expand::isolated(|| crate::expand::expand(&e, params)) else { continue };
        let d = (rows as f64).sqrt().round() as usize;
        if rows != cols || d < 2 || d * d != rows {
            continue;
        }
        let items = items.iter().map(entry_text).collect::<Option<Vec<String>>>()?;
        let at = |i: usize, j: usize| (0..d).map(|m| if second { (i * d + m, j * d + m) } else { (m * d + i, m * d + j) }).map(|(r, c)| format!("({})", items[r * cols + c])).collect::<Vec<_>>().join("+");
        let text = (0..d).map(|i| (0..d).map(|j| at(i, j)).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";");
        let names = Scan::new(&body).map(|s| s.names()).unwrap_or_default();
        return Some((format!("{}⟦{text}⟧{}", scan.chars(0, scan.start(k)), scan.chars(scan.end(end), scan.len())), names));
    }
    None
}

/// 定義の一覧に足す行（無ければ None）と、使った名前。`rows` はその場で書き直す
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> (Option<String>, Vec<String>) {
    let mut used = Vec::new();
    let mut more: Vec<String> = Vec::new();
    let whole: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).collect();
    let lines: Vec<&str> = whole.iter().map(String::as_str).collect();
    let mut known: Option<Vec<Function>> = None;
    for r in rows.iter_mut() {
        if r.contains(['D', 'J']) || r.contains('=') && r.contains(')') && !r.contains('@') {
            let known = known.get_or_insert_with(|| functions(&lines));
            if known.is_empty() {
                continue;
            }
            if let Some((new, planes, names)) = jacobian(r, known, params, &lines) {
                *r = new;
                used.extend(names);
                for f in planes {
                    let f_text = super::body::written(&f);
                    let line = format!("{}(x,y)=(Re({f_text}(x+iy)),Im({f_text}(x+iy)))", real_name(&f));
                    if !more.contains(&line) {
                        more.push(line);
                    }
                }
            }
            // 定義の行 T(z)=… は、値の行でない
            let definition = Scan::new(r).is_some_and(|s| super::head(&s).is_some());
            if let Some((new, name)) = sphere(r, known, params).filter(|_| !definition) {
                *r = new;
                used.push(name);
            }
        }
        for _ in 0..4 {
            let Some((new, names)) = entries(r, src, params).or_else(|| partial_trace(r, src, params)) else { break };
            *r = new;
            used.extend(names);
        }
    }
    let src = (!more.is_empty()).then(|| src.lines().map(str::to_string).chain(more).collect::<Vec<_>>().join("\n"));
    (src, used)
}
