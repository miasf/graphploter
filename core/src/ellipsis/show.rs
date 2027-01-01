//! 読み方の文の式の書き出し（文書 19 の D7。EL2）。
//!
//! [`tex`] は説明の行と「明示の形に書き直す」（EL9）の LaTeX（`latex.ts` が読み戻せる書き方: `\frac`・`\left(\right)`・`k!`・`\left\lfloor\right\rfloor`）。
//! [`plain`] は誤りの文に入れる文字の式（「最後の項 63 は並び 1, 2, 4, … に入りません」「次の項 −1/7」）。
//! 読み取りが作る式（型の窓に族の式を入れたもの）を書くためのもので、どんな式でもきれいに書けるわけではない。

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 式の強さ（括弧が要るかの判定）: 和 1・積と単項の − 2・累乗 3・それ以上は 4
fn prec(e: &Expr) -> u8 {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => 1,
        Expr::Neg(_) | Expr::Bin(BinOp::Mul, ..) => 2,
        Expr::Bin(BinOp::Div, ..) => 3,
        Expr::Bin(BinOp::Pow, ..) => 3,
        Expr::Num(v) if *v < 0.0 => 2,
        _ => 4,
    }
}

fn num_text(v: f64) -> String {
    if v == v.trunc() && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else if v.is_infinite() {
        if v > 0.0 { "∞".into() } else { "-∞".into() }
    } else {
        format!("{v}")
    }
}

const GREEK: [&str; 24] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa", "lambda", "mu", "nu", "xi", "omicron", "pi", "rho", "sigma",
    "tau", "upsilon", "phi", "chi", "psi", "omega",
];

/// 名前の LaTeX（a1 → a_{1}、alpha → \alpha）
fn var_tex(name: &str) -> String {
    if GREEK.contains(&name) {
        return format!("\\{name}");
    }
    let letters: String = name.chars().take_while(|c| c.is_alphabetic()).collect();
    let rest = &name[letters.len()..];
    if letters.chars().count() == 1 && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
        return format!("{letters}_{{{rest}}}");
    }
    if name.chars().count() == 1 {
        name.to_string()
    } else {
        format!("\\mathrm{{{name}}}")
    }
}

fn wrap_tex(s: String) -> String {
    format!("\\left({s}\\right)")
}

fn tex_at(e: &Expr, min: u8) -> String {
    let s = tex(e);
    if prec(e) < min {
        wrap_tex(s)
    } else {
        s
    }
}

/// − の後ろの式。負の数は括弧に入れる: 2-\left(-2\right)
fn taken_away(e: &Expr) -> String {
    let s = tex_at(e, 2);
    if s.starts_with('-') {
        wrap_tex(s)
    } else {
        s
    }
}

/// 階乗の中身（Γ(x + 1) の x）
fn factorial_arg(arg: &Expr) -> Option<Expr> {
    match arg {
        Expr::Bin(BinOp::Add, a, b) => match &**b {
            Expr::Num(c) if *c >= 1.0 && *c == c.trunc() => Some(if *c == 1.0 {
                (**a).clone()
            } else {
                Expr::Bin(BinOp::Add, a.clone(), Box::new(Expr::Num(c - 1.0)))
            }),
            _ => None,
        },
        Expr::Num(c) if *c >= 1.0 && *c == c.trunc() => Some(Expr::Num(c - 1.0)),
        _ => None,
    }
}

/// 右の因子の前に \cdot が要るか（数どうし・分数どうし）
fn needs_dot(a: &Expr, b: &Expr) -> bool {
    matches!(b, Expr::Num(_) | Expr::Neg(_))
        || matches!((a, b), (Expr::Bin(BinOp::Div, ..), Expr::Bin(BinOp::Div, ..)))
        || matches!(b, Expr::Bin(BinOp::Pow, x, _) if matches!(**x, Expr::Num(_)))
        || matches!(b, Expr::Bin(BinOp::Mul, x, _) if matches!(**x, Expr::Num(_)))
}

/// 並べて書くと、左の命令と右の文字がつながって読めなくなるか（$\pi k$ の \\pik）
fn glued(l: &str, r: &str) -> bool {
    let word = l.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    word.len() < l.len() && word.ends_with('\\') && r.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// LaTeX
pub fn tex(e: &Expr) -> String {
    match e {
        Expr::Num(v) => num_text(*v).replace('∞', "\\infty"),
        Expr::Const(c) => match c {
            Constant::Pi => "\\pi".into(),
            Constant::E => "e".into(),
            Constant::I => "i".into(),
            Constant::EulerGamma => "\\gamma".into(),
            Constant::Catalan => "G".into(),
        },
        Expr::Var(n) => var_tex(n),
        Expr::Neg(a) => format!("-{}", taken_away(a)),
        Expr::Bin(BinOp::Add, a, b) => match &**b {
            Expr::Neg(bb) => format!("{}-{}", tex(a), taken_away(bb)),
            // 負の数で始まる項は、そのまま続ける: -2-2（-2+-2 と書かない）
            _ => match tex(b) {
                r if r.starts_with('-') => format!("{}{r}", tex(a)),
                r => format!("{}+{r}", tex(a)),
            },
        },
        Expr::Bin(BinOp::Sub, a, b) => format!("{}-{}", tex(a), taken_away(b)),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (l, r) = (tex_at(a, 2), tex_at(b, 3));
            if needs_dot(a, b) {
                format!("{l}\\cdot {r}")
            } else if glued(&l, &r) {
                format!("{l} {r}")
            } else {
                format!("{l}{r}")
            }
        }
        Expr::Bin(BinOp::Div, a, b) => format!("\\frac{{{}}}{{{}}}", tex(a), tex(b)),
        Expr::Bin(BinOp::Pow, a, b) => {
            let base = match &**a {
                Expr::Num(v) if *v >= 0.0 => tex(a),
                Expr::Var(_) | Expr::Const(_) | Expr::Index { .. } => tex(a),
                // \sqrt{2}^{T}（入れ子の読み方。EL3）
                Expr::Call(Func::Sqrt, _) => tex(a),
                _ => wrap_tex(tex(a)),
            };
            format!("{base}^{{{}}}", tex(b))
        }
        Expr::Call(f, args) => call_tex(*f, args),
        Expr::Index { name, index } => format!("{}_{{{}}}", var_tex(name), tex(index)),
        Expr::Apply { name, args, .. } => format!("{}{}", var_tex(name), wrap_tex(args.iter().map(tex).collect::<Vec<_>>().join(","))),
        Expr::Tuple(items) => wrap_tex(items.iter().map(tex).collect::<Vec<_>>().join(",")),
        Expr::Binder { op, var, args, body } if (op == "sum" || op == "prod") && args.len() == 2 => {
            let sym = if op == "sum" { "\\sum" } else { "\\prod" };
            format!("{sym}_{{{}={}}}^{{{}}}{}", var_tex(var), tex(&args[0]), tex(&args[1]), tex_at(body, 3))
        }
        // 分割の幅 Δx_k（文書 28）
        Expr::Op { op, args } if op == "nodewidth" && args.len() == 1 => format!("\\Delta {}", tex(&args[0])),
        _ => "\\ldots".into(),
    }
}

fn call_tex(f: Func, args: &[Expr]) -> String {
    let one = |name: &str| format!("{name}{}", wrap_tex(tex(&args[0])));
    match (f, args) {
        (Func::Sqrt, [a]) => format!("\\sqrt{{{}}}", tex(a)),
        (Func::Gamma, [a]) => match factorial_arg(a) {
            Some(x) => match &x {
                Expr::Num(v) if *v >= 0.0 => format!("{}!", tex(&x)),
                Expr::Var(_) => format!("{}!", tex(&x)),
                _ => format!("{}!", wrap_tex(tex(&x))),
            },
            None => one("\\Gamma"),
        },
        (Func::Floor, [a]) => format!("\\left\\lfloor {}\\right\\rfloor", tex(a)),
        (Func::Ceil, [a]) => format!("\\left\\lceil {}\\right\\rceil", tex(a)),
        (Func::Abs, [a]) => format!("\\left|{}\\right|", tex(a)),
        (Func::Exp, [a]) => format!("e^{{{}}}", tex(a)),
        (Func::Ln, [_]) => one("\\ln"),
        (Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Sec | Func::Csc | Func::Cot, [_]) => {
            one(&format!("\\{}", f.names()[0]))
        }
        (Func::Asin | Func::Acos | Func::Atan, [_]) => one(&format!("\\arc{}", &f.names()[0][1..])),
        // 場合分けの中だけの関数には名前が無い（書けない形）
        _ => match f.names().first() {
            Some(name) => format!("\\operatorname{{{name}}}{}", wrap_tex(args.iter().map(tex).collect::<Vec<_>>().join(","))),
            None => "\\ldots".into(),
        },
    }
}

// ---------------------------------------------------------------- 文字の式

fn plain_at(e: &Expr, min: u8) -> String {
    let s = plain(e);
    if prec(e) < min {
        format!("({s})")
    } else {
        s
    }
}

/// 名前の文字（a1 → a₁）
fn var_plain(name: &str) -> String {
    const SUB: [char; 10] = ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'];
    let letters: String = name.chars().take_while(|c| c.is_alphabetic()).collect();
    let rest = &name[letters.len()..];
    if !letters.is_empty() && !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()) {
        return letters + &rest.chars().map(|c| SUB[c as usize - '0' as usize]).collect::<String>();
    }
    name.to_string()
}

/// 誤りの文に入れる文字の式（1/2、2^k、(2k+1)!、−1/7）
pub fn plain(e: &Expr) -> String {
    match e {
        Expr::Num(v) => num_text(*v).replace('-', "−"),
        Expr::Const(c) => match c {
            Constant::Pi => "π".into(),
            Constant::E => "e".into(),
            Constant::I => "i".into(),
            Constant::EulerGamma => "γ".into(),
            Constant::Catalan => "G".into(),
        },
        Expr::Var(n) => var_plain(n),
        Expr::Neg(a) => format!("−{}", plain_at(a, 2)),
        Expr::Bin(BinOp::Add, a, b) => match &**b {
            Expr::Neg(bb) => format!("{} − {}", plain(a), plain_at(bb, 2)),
            _ => format!("{} + {}", plain(a), plain(b)),
        },
        Expr::Bin(BinOp::Sub, a, b) => format!("{} − {}", plain(a), plain_at(b, 2)),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (l, r) = (plain_at(a, 2), plain_at(b, 3));
            if needs_dot(a, b) || matches!(**b, Expr::Bin(BinOp::Div, ..)) {
                format!("{l}·{r}")
            } else {
                format!("{l}{r}")
            }
        }
        // 分子の − は分数全体の − と同じ（−1/7）
        Expr::Bin(BinOp::Div, a, b) => format!("{}/{}", plain_at(a, if matches!(**a, Expr::Neg(_)) { 2 } else { 3 }), plain_at(b, 4)),
        Expr::Bin(BinOp::Pow, a, b) => format!("{}^{}", plain_at(a, 4), plain_at(b, 4)),
        Expr::Call(Func::Gamma, args) if args.len() == 1 && factorial_arg(&args[0]).is_some() => {
            let x = factorial_arg(&args[0]).unwrap_or(Expr::Num(0.0));
            format!("{}!", plain_at(&x, 4))
        }
        Expr::Call(Func::Sqrt, args) if args.len() == 1 => format!("√{}", plain_at(&args[0], 4)),
        Expr::Call(Func::Floor, args) if args.len() == 1 => format!("⌊{}⌋", plain(&args[0])),
        Expr::Call(Func::Ceil, args) if args.len() == 1 => format!("⌈{}⌉", plain(&args[0])),
        Expr::Call(f, args) => format!("{}({})", f.names().first().copied().unwrap_or("?"), args.iter().map(plain).collect::<Vec<_>>().join(", ")),
        Expr::Index { name, index } => match &**index {
            Expr::Num(_) | Expr::Var(_) => format!("{}_{}", name, plain(index)),
            _ => format!("{}_({})", name, plain(index)),
        },
        Expr::Apply { name, args, .. } => format!("{}({})", name, args.iter().map(plain).collect::<Vec<_>>().join(", ")),
        _ => "…".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    #[test]
    fn writes_latex_and_text() {
        let e = |s: &str| parse(s).unwrap();
        assert_eq!(tex(&e("1/2^k")), "\\frac{1}{2^{k}}");
        assert_eq!(tex(&e("(-1)^k/(2k+1)")), "\\frac{\\left(-1\\right)^{k}}{2k+1}");
        assert_eq!(tex(&e("x^(2k+1)/(2k+1)!")), "\\frac{x^{2k+1}}{\\left(2k+1\\right)!}");
        assert_eq!(tex(&e("k!")), "k!");
        assert_eq!(tex(&e("2k/(2k-1)*(2k/(2k+1))")), "\\frac{2k}{2k-1}\\cdot \\frac{2k}{2k+1}");
        assert_eq!(tex(&e("cos(x/2^k)")), "\\cos\\left(\\frac{x}{2^{k}}\\right)");
        assert_eq!(plain(&e("-1/7")), "−1/7");
        assert_eq!(plain(&e("x^3/3!")), "x^3/3!");
        assert_eq!(plain(&e("1/(2k+1)")), "1/(2k + 1)");
    }
}
