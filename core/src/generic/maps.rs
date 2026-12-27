//! 写像の書き方のうち、名前だけで書くもの。
//!
//! - ヤコビ行列 $Df$: $\det Df=3$・$Df=\begin{pmatrix}3&0\\0&1\end{pmatrix}$・$Df(1,2)$ を $J_f$ と読む。$f(z)$（複素数の関数）の $Df$ は、
//!   $(\operatorname{Re}f,\operatorname{Im}f)(x+iy)$ の 2×2
//!   写像の 1 次の近似（微分）として書く形も、同じ行列に開く（$F(x,y)=(x^2-y,xy)$・$v=(3,4)$）: $DF(p)v$・$dF_p(v)$ は行列とベクトルの積、
//!   $F'(p)$（2 変数から）は行列、$D(G\circ F)(p)$ は合成した写像の行列（連鎖律 $DG(F(p))\,DF(p)$ とは別に計算して比べられる）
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

/// 値が組の関数か
fn vector_valued(f: &Function) -> bool {
    Scan::new(&f.body).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() > 1)
}

/// 合成した写像の名前（ほかの行の名前とぶつからない）
fn composed_name(names: &[&str]) -> String {
    format!("{{{}{MARK}}}", names.concat())
}

/// 合成 $D(G\circ F)$ を、合成した写像の $D$ に直した行と、足す定義の行・使った名前
fn composed(line: &str, known: &[Function]) -> Option<(String, Vec<String>, Vec<String>)> {
    if !line.contains('∘') {
        return None;
    }
    let s = Scan::new(line)?;
    let (mut out, mut from, mut more, mut used) = (String::new(), 0, Vec::new(), Vec::new());
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(d)) if d == "D") || s.tok(k + 1) != Some(&Tok::LParen) || s.start(k) < from {
            continue;
        }
        let Some(end) = s.close(k + 1) else { continue };
        let inside: Option<Vec<&Function>> = (k + 2..end).step_by(2).map(|j| if let Some(Tok::Var(f)) = s.tok(j) { known.iter().find(|x| x.name == *f) } else { None }).collect();
        let Some(chain) = inside.filter(|c| c.len() > 1 && 2 * c.len() == end - k - 1 && (k + 3..end).step_by(2).all(|j| s.tok(j) == Some(&Tok::Compose))) else { continue };
        let first = chain[chain.len() - 1];
        // 1 変数の関数どうしは、今までの道
        if first.args.len() == 1 && chain.iter().all(|f| f.args.len() == 1 && !vector_valued(f)) {
            continue;
        }
        let name = composed_name(&chain.iter().map(|f| f.name.as_str()).collect::<Vec<_>>());
        let args = first.args.iter().map(|a| super::body::written(a)).collect::<Vec<_>>().join(",");
        let body = chain.iter().rev().fold(String::new(), |x, f| format!("{}({})", super::body::written(&f.name), if x.is_empty() { &args } else { &x }));
        let row = format!("{name}({args})={body}");
        if !more.contains(&row) {
            more.push(row);
        }
        used.extend(chain.iter().map(|f| f.name.clone()));
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("J_({name})"));
        from = s.end(end);
    }
    (from > 0).then(|| (out + &s.chars(from, s.len()), more, used))
}

/// 字句 `k` から、$dF_p(v)$（`dF_(p)(v)`）と $F'(p)$（2 変数から）: 関数・点の引数・向き・終わりの字句
fn at_point<'a>(s: &Scan, k: usize, known: &'a [Function]) -> Option<(&'a Function, Vec<String>, Option<String>, usize)> {
    let find = |n: &str| known.iter().find(|f| f.name == n && (f.args.len() > 1 || vector_valued(f)));
    match (s.tok(k)?, s.tok(k + 1)?, s.tok(k + 2)?, s.tok(k + 3)) {
        (Tok::Var(d), Tok::Var(f), Tok::Sub, Some(Tok::LParen)) if d == "d" => {
            let f = find(f)?;
            let end = s.close(k + 3)?;
            // 向きの無い $dF_p$ は、行列（1 次の写像）
            if s.tok(end + 1) != Some(&Tok::LParen) {
                return Some((f, s.arguments(k + 3, end), None, end));
            }
            let to = s.close(end + 1)?;
            let v = s.arguments(end + 1, to);
            let v = if let [one] = v.as_slice() { one.clone() } else { format!("({})", v.join(",")) };
            Some((f, s.arguments(k + 3, end), Some(v), to))
        }
        // F_{*p}(v)
        (Tok::Var(f), Tok::Sub, Tok::LParen, Some(Tok::Star)) => {
            let f = find(f)?;
            let end = s.close(k + 2)?;
            (s.tok(end + 1) == Some(&Tok::LParen)).then_some(())?;
            let to = s.close(end + 1)?;
            let v = s.arguments(end + 1, to);
            let v = if let [one] = v.as_slice() { one.clone() } else { format!("({})", v.join(",")) };
            Some((f, vec![s.chars(s.end(k + 3), s.start(end))], Some(v), to))
        }
        (Tok::Var(f), Tok::Prime, Tok::LParen, _) => {
            let f = find(f).filter(|f| f.args.len() > 1)?;
            let end = s.close(k + 2)?;
            // f'(p)[v] は、向きを入れた微分
            let slot = matches!(s.tok(end + 1), Some(Tok::LBracket)) || matches!(s.tok(end + 1), Some(Tok::Op(o)) if o == "gauss");
            // f'(p;v) は、点と向き（derivatives::spelled）
            let paired = (k + 3..end).any(|j| s.tok(j) == Some(&Tok::Semi));
            (!slot && !paired).then(|| (f, s.arguments(k + 2, end), None, end))
        }
        _ => None,
    }
}

/// `Df`・`J_(f)` を読み直した行と、実数の写像として使った関数
fn jacobian(line: &str, known: &[Function], params: &Params, lines: &[&str]) -> Result<Option<(String, Vec<String>, Vec<String>)>, String> {
    let Some(scan) = Scan::new(line) else { return Ok(None) };
    let own: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let sheet = crate::textbook::Sheet::new(params, &own, &[]);
    // 点の決まった行列は、厳密な成分で（場合分けの境目の点は、定義の極限で）
    let settled = |f: &Function, args: &[String], total: bool| crate::derivatives::whole::constant(&f.name, args, total, &sheet);
    let taken = params.contains_key("D") || lines.iter().any(|l| super::left_name(l).as_deref() == Some("D"));
    let mut out = String::new();
    let (mut from, mut planes, mut used) = (0, Vec::new(), Vec::new());
    let mut k = 0;
    while k < scan.len_tokens() {
        if let Some((f, point, along, end)) = at_point(&scan, k, known).filter(|f| f.1.len() == f.0.args.len() || f.1.len() == 1) {
            out.push_str(&scan.chars(from, scan.start(k)));
            let matrix = settled(f, &point, true)?.unwrap_or_else(|| format!("J_({})({})", super::body::written(&f.name), point.join(",")));
            used.extend(Scan::new(&point.join(",")).map(|s| s.names()).unwrap_or_default());
            out.push_str(&along.map_or_else(|| matrix.clone(), |v| format!("({matrix}*({v}))")));
            used.push(f.name.clone());
            from = scan.end(end);
            k = end + 1;
            continue;
        }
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
        let after = (scan.tok(end) == Some(&Tok::LParen)).then(|| scan.close(end)).flatten();
        // 点は、成分を並べて書くか、点 1 つ（$DG(F(p))$・$DF(p)$）
        let point = after.is_some_and(|c| scan.arguments(end, c).len() == f.args.len().max(2) || f.args.len() > 1 && scan.arguments(end, c).len() == 1);
        // $Df(1,2)[(3,4)]$ は、向きを入れた微分（今までの道）
        let applied = point && after.is_some_and(|c| matches!(scan.tok(c + 1), Some(Tok::LBracket)) || matches!(scan.tok(c + 1), Some(Tok::Op(o)) if o == "gauss"));
        // 行が $DF$ だけ: 点ごとに 1 次の写像
        let matrix = matrix || plain && k == 0 && end == scan.len_tokens() && f.args.len() > 1;
        let complex = f.args.len() == 1 && (matches!(f.args[0].as_str(), "z" | "w" | "zeta") || Scan::new(&f.body).is_some_and(|s| (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Const(crate::parser::Constant::I)))));
        if plain && (applied || !(operated || matrix || point && f.args.len() > 1)) || f.args.len() == 1 && !complex {
            k += 1;
            continue;
        }
        out.push_str(&scan.chars(from, scan.start(k)));
        let name = if complex { real_name(&f.name) } else { super::body::written(&f.name) };
        if let Some(c) = after.filter(|_| point && !complex) {
            let args = scan.arguments(end, c);
            if let Some(text) = settled(f, &args, plain)? {
                out.push_str(&text);
                used.push(f.name.clone());
                used.extend(Scan::new(&args.join(",")).map(|s| s.names()).unwrap_or_default());
                from = scan.end(c);
                k = c + 1;
                continue;
            }
        }
        // J_(F)=… は、行列に名前を付ける行と読まれるので、括弧で囲む（D(…)=⟦…⟧ は主張）
        let claimed = k == 0 && plain && scan.tok(end) == Some(&Tok::Rel(Rel::Eq));
        out.push_str(&if claimed { format!("(J_({name}))") } else { format!("J_({name})") });
        if complex && !planes.contains(&f.name) {
            planes.push(f.name.clone());
        }
        used.push(f.name.clone());
        from = scan.end(end - 1);
        k = end;
    }
    if used.is_empty() {
        return Ok(None);
    }
    out.push_str(&scan.chars(from, scan.len()));
    Ok(Some((out, planes, used)))
}

/// 微分した写像に名前を付ける行（ほかの行で $L(v)$・$L\circ M$・$g(2)$ と使えるように、右辺も読む）:
/// $L=DF(p)$ は行列、$L=DF$・$g=f'$・$h=f'\circ f$ は、引数を書いた $L(x,y)=DF(x,y)$・$g(x)=f'(x)$・$h(x)=f'(f(x))$
///
/// 点での微分が無い（場合分けの境目など）定義の行は、開かずに置く（わけは、その行を見るときに言う）
fn named(line: &str, known: &[Function], params: &Params, lines: &[&str]) -> Option<(String, Vec<String>, Vec<String>)> {
    let own = super::left_name(line).filter(|n| n != "D" && n != "J")?;
    let (left, right) = line.split_once('=')?;
    let s = Scan::new(right)?;
    let find = |k: usize| if let Some(Tok::Var(f)) = s.tok(k) { known.iter().find(|x| x.name == *f) } else { None };
    let bare = Scan::new(left).is_some_and(|l| l.len_tokens() == 1) && crate::equation::coord_index(&own).is_none();
    let args = |f: &Function| f.args.iter().map(|a| super::body::written(a)).collect::<Vec<_>>().join(",");
    if bare {
        // f'・f''∘g（1 変数）
        let (mut k, mut chain) = (0, Vec::new());
        while let Some(f) = find(k).filter(|f| f.args.len() == 1) {
            let next = s.after_primes(k);
            chain.push((f, next - k - 1));
            k = next;
            if s.tok(k) != Some(&Tok::Compose) {
                break;
            }
            k += 1;
        }
        // Dg は g'
        let derived = matches!(s.tok(0), Some(Tok::Var(d)) if d == "D") && !params.contains_key("D") && s.len_tokens() == 2;
        if let Some(f) = find(1).filter(|f| derived && f.args.len() == 1 && !f.args[0].starts_with(char::is_uppercase)) {
            (k, chain) = (2, vec![(f, 1)]);
        }
        if k == s.len_tokens() && chain.iter().any(|c| c.1 > 0) {
            let inner = args(chain[chain.len() - 1].0);
            let body = chain.iter().rev().fold(inner.clone(), |x, (f, n)| format!("{}{}({x})", super::body::written(&f.name), "'".repeat(*n)));
            return Some((format!("{}({inner})={body}", left.trim()), Vec::new(), chain.iter().map(|c| c.0.name.clone()).collect()));
        }
        // DF
        if let Some(f) = find(1).filter(|f| derived && f.args.len() > 1) {
            let inner = args(f);
            return Some((format!("{}({inner})=J_({})({inner})", left.trim(), super::body::written(&f.name)), Vec::new(), vec![f.name.clone()]));
        }
    }
    let first = composed(right.trim(), known);
    let (text, more, mut used) = first.unwrap_or_else(|| (right.trim().to_string(), Vec::new(), Vec::new()));
    let second = jacobian(&text, known, params, lines).ok().flatten().filter(|r| r.1.is_empty());
    if second.is_none() && used.is_empty() {
        return None;
    }
    let text = second.map_or(text, |(t, _, u)| {
        used.extend(u);
        t
    });
    // L=D(G∘F)
    if let Some(f) = more.first().filter(|m| bare && m.starts_with(&text["J_(".len().min(text.len())..].trim_end_matches(')').to_string())) {
        let inner = f.split_once('(').and_then(|(_, r)| r.split_once(")=")).map(|(a, _)| a.to_string()).unwrap_or_default();
        return Some((format!("{}({inner})={text}({inner})", left.trim()), more, used));
    }
    Some((format!("{}={text}", left.trim()), more, used))
}

/// 微分した写像どうしの $DG(F(p))\circ DF(p)$・$L\circ M$（$L=DF(p)$ と決めた名前）の ∘ は合成なので、行列の積に。
/// ほかの行列の $A\circ B$ は、成分ごとの積のまま
fn chained(line: &str, known: &[Function], lines: &[&str]) -> Option<String> {
    if !line.contains('∘') {
        return None;
    }
    let s = Scan::new(line)?;
    // 字句 k から始まる D f…・d f_…・f'(点)
    let derived = |s: &Scan, k: usize| {
        let function = |j: usize| matches!(s.tok(j), Some(Tok::Var(f)) if known.iter().any(|x| x.name == *f && x.args.len() > 1));
        let head = matches!(s.tok(k), Some(Tok::Var(d)) if d == "D" || d == "d" && s.tok(k + 2) == Some(&Tok::Sub));
        head && function(k + 1) || function(k) && s.tok(k + 1) == Some(&Tok::Prime)
    };
    let map = |k: usize| {
        let named = matches!(s.tok(k), Some(Tok::Var(v)) if lines.iter().any(|l| {
            super::left_name(l).as_deref() == Some(v) && l.split_once('=').and_then(|(_, r)| Scan::new(r)).is_some_and(|r| derived(&r, 0))
        }));
        named || derived(&s, k)
    };
    // ∘ の左の項の始まり: 括弧の外の、前の ∘・=・足し引き・開き括弧の次
    let start = |k: usize| {
        let mut depth = 0i32;
        (0..k).rev().find(|&j| {
            match s.tok(j) {
                Some(Tok::RParen | Tok::RBracket | Tok::RMat) => depth += 1,
                Some(Tok::LParen | Tok::LBracket | Tok::LMat) if depth > 0 => depth -= 1,
                Some(Tok::LParen | Tok::LBracket | Tok::LMat | Tok::Compose | Tok::Rel(_) | Tok::Plus | Tok::Minus | Tok::Comma) if depth == 0 => return true,
                _ => {}
            }
            false
        }).map_or(0, |j| j + 1)
    };
    let (mut out, mut from) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|&k| s.tok(k) == Some(&Tok::Compose) && map(k + 1) && map(start(k))) {
        out.push_str(&s.chars(from, s.start(k)));
        out.push('*');
        from = s.end(k);
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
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

/// 球面の値 `T(a)=∞`・極での `T(a)=b`。∞ を値か引数に取れると宣言した写像（[`crate::textbook::spheres`]）だけ。宣言が無ければ、
/// 値の無い理由を言う道（`limits_state/undefined.rs`）へ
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
    let ends = crate::textbook::spheres::ends(name);
    if ends.is_none_or(|e| !e.to || at == "∞" && !e.from) {
        // 値のある点の T(5)=∞ は、宣言が無くても、数と ∞ の比べ
        let known = at != "∞" && infinite && crate::equation::eval_constant_complex(at, params).ok().and_then(|a| {
            let mut p = params.clone();
            p.insert("s".into(), a);
            crate::equation::eval_constant_complex(&super::letters::put(&Scan::new(&f.body)?, z, "s"), &p).ok()
        }).is_some_and(|v| v.norm() < 1e9);
        return known.then(|| (format!("abs({}({at}))=∞", super::body::written(name)), name.clone()));
    }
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
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<(Option<String>, Vec<String>), String> {
    let mut used = Vec::new();
    let mut more: Vec<String> = Vec::new();
    let whole: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).collect();
    let lines: Vec<&str> = whole.iter().map(String::as_str).collect();
    let mut known: Option<Vec<Function>> = None;
    for r in rows.iter_mut().filter(|r| r.contains('∘')) {
        if let Some(new) = chained(r, known.get_or_insert_with(|| functions(&lines)), &lines) {
            *r = new;
        }
    }
    // 名前を付ける行（この行でも、ほかの行でも）
    let marked = |l: &str| l.contains('=') && (l.contains(['D', '\'']) || l.contains("d") && l.contains("_("));
    let mut opened: Option<Vec<String>> = None;
    if whole.iter().any(|l| marked(l)) && !params.contains_key("D") && !lines.iter().any(|l| super::left_name(l).as_deref() == Some("D")) {
        let known = known.get_or_insert_with(|| functions(&lines));
        let mut read = |l: &str| {
            let joined = chained(l, known, &lines);
            let (new, rows, names) = named(joined.as_deref().unwrap_or(l).trim(), known, params, &lines).filter(|_| marked(l))?;
            used.extend(names);
            let fresh: Vec<String> = rows.into_iter().filter(|l| !more.contains(l)).collect();
            more.extend(fresh);
            Some(new)
        };
        for r in rows.iter_mut() {
            if let Some(new) = read(r) {
                *r = new;
            }
        }
        let list: Vec<Option<String>> = src.lines().map(&mut read).collect();
        if list.iter().any(Option::is_some) {
            opened = Some(src.lines().zip(list).map(|(old, new)| new.unwrap_or_else(|| old.to_string())).collect());
        }
    }
    for r in rows.iter_mut() {
        if r.contains(['D', 'J', '\'']) || r.contains("_(") || r.contains('=') && r.contains(')') && !r.contains('@') {
            let known = known.get_or_insert_with(|| functions(&lines));
            if known.is_empty() {
                continue;
            }
            let own_d = params.contains_key("D") || lines.iter().any(|l| super::left_name(l).as_deref() == Some("D"));
            if let Some((new, rows, names)) = composed(r, known).filter(|_| !own_d) {
                *r = new;
                used.extend(names);
                let fresh: Vec<String> = rows.into_iter().filter(|l| !more.contains(l)).collect();
                more.extend(fresh);
            }
            if let Some((new, planes, names)) = jacobian(r, known, params, &lines)? {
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
    let src = (opened.is_some() || !more.is_empty()).then(|| opened.unwrap_or_else(|| src.lines().map(str::to_string).collect()).into_iter().chain(more).collect::<Vec<_>>().join("\n"));
    Ok((src, used))
}
