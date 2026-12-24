//! 作図の途中の点の札の文（文書 33 の TS5）: 式の木を「M(A, B)」「(A + B)/2」と書く

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 式の文。`name` は置き場所の名前（途中の点の番号など）を文にする。書けない節は「…」
pub fn show(e: &Expr, name: &dyn Fn(&str) -> Option<String>) -> String {
    write(e, name, 0)
}

/// 強さ: 0 どこでも・1 和の項・2 積の因子・3 べきの底
fn write(e: &Expr, name: &dyn Fn(&str) -> Option<String>, level: u8) -> String {
    let list = |v: &[Expr]| v.iter().map(|a| write(a, name, 0)).collect::<Vec<_>>().join(", ");
    let (text, own) = match e {
        Expr::Num(v) => (if *v < 0.0 { format!("−{}", -v) } else { v.to_string() }, if *v < 0.0 { 1 } else { 9 }),
        Expr::Const(c) => (constant(c), 9),
        Expr::Var(v) => (name(v).unwrap_or_else(|| pretty(v)), 9),
        Expr::Neg(a) => (format!("−{}", write(a, name, 2)), 1),
        Expr::Bin(BinOp::Add, a, b) => (format!("{} + {}", write(a, name, 1), write(b, name, 1)), 1),
        Expr::Bin(BinOp::Sub, a, b) => (format!("{} − {}", write(a, name, 1), write(b, name, 2)), 1),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (l, r) = (write(a, name, 2), write(b, name, 2));
            // 点どうしの積は内積
            let point = |e: &Expr| {
                let mut v = Vec::new();
                e.collect_vars(&mut v);
                !matches!(e, Expr::Call(..) | Expr::Op { .. }) && v.iter().any(|v| name(v).is_some())
            };
            if point(a) && point(b) {
                return if level > 2 { format!("({l}·{r})") } else { format!("{l}·{r}") };
            }
            // 2A・t(B − A) は記号なし
            let joined = r.starts_with(|c: char| c.is_alphabetic() || c == '(') && !matches!(**b, Expr::Num(_)) && !l.ends_with(|c: char| c.is_alphabetic() && r.starts_with('('));
            (if joined { format!("{l}{r}") } else { format!("{l}·{r}") }, 2)
        }
        Expr::Bin(BinOp::Div, a, b) => (format!("{}/{}", write(a, name, 2), write(b, name, 3)), 2),
        Expr::Bin(BinOp::Pow, a, b) => (format!("{}^{}", write(a, name, 3), write(b, name, 3)), 3),
        Expr::Tuple(v) => (format!("({})", list(v)), 9),
        Expr::Matrix { cols: 1, items, .. } => (format!("({})", list(items)), 9),
        Expr::Apply { name: f, primes, args } => (format!("{}{}({})", pretty(crate::generic::shown(f)), "′".repeat(usize::from(*primes)), list(args)), 9),
        Expr::Op { op, args } if crate::expand::geometry::is_name(op) => (format!("{op}({})", list(args)), 9),
        Expr::Op { op, args } if op == "dot" && args.len() == 2 => (format!("{}·{}", write(&args[0], name, 2), write(&args[1], name, 2)), 2),
        Expr::Op { op, args } if op == "norm" && args.len() == 1 => (format!("‖{}‖", write(&args[0], name, 0)), 9),
        Expr::Call(Func::Abs, args) => (format!("|{}|", list(args)), 9),
        Expr::Call(f, args) => (format!("{}({})", f.names()[0], list(args)), 9),
        Expr::Index { name: n, index } => (format!("{}[{}]", pretty(n), write(index, name, 0)), 9),
        _ => ("…".into(), 9),
    };
    if own < level { format!("({text})") } else { text }
}

fn constant(c: &Constant) -> String {
    match c {
        Constant::Pi => "π".into(),
        Constant::E => "e".into(),
        Constant::I => "i".into(),
        Constant::EulerGamma => "γ".into(),
        Constant::Catalan => "G".into(),
    }
}

/// 名前: `A1` → `A₁`、`alpha` → `α`
pub fn pretty(v: &str) -> String {
    let (head, digits) = crate::expand::split_subscript(v).unwrap_or((v, ""));
    let head = match head {
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "theta" => "θ",
        "lambda" => "λ",
        "mu" => "μ",
        "phi" => "φ",
        "omega" => "ω",
        h => h,
    };
    let below = |c: char| c.to_digit(10).and_then(|d| char::from_u32(0x2080 + d)).unwrap_or(c);
    format!("{head}{}", digits.chars().map(below).collect::<String>())
}

/// 途中の点の番号: ①〜㊿、その先は (51)
pub fn number(k: usize) -> String {
    let code = match k {
        1..=20 => 0x2460 + k - 1,
        21..=35 => 0x3251 + k - 21,
        36..=50 => 0x32B1 + k - 36,
        _ => return format!("({k})"),
    };
    char::from_u32(code as u32).map_or_else(|| format!("({k})"), String::from)
}

/// 札の幅（字の大きさを 1 として。漢字・丸の番号は 1、ほかはおよそ 0.6）
pub fn width(text: &str) -> f64 {
    text.chars().map(|c| if c as u32 >= 0x2460 { 1.0 } else { 0.6 }).sum()
}
