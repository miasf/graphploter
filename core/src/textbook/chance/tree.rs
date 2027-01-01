//! 平均・分散・共分散・標準偏差・相関・確率の入った式を、木にする。
//!
//! `E[XY∣Y]`・`sigma (aX+b)`・`@prob(@cases(1,abs(X)>=a;0))` を節 [`Node`] にし、外の式の中では名前 `hat_q9000+番号` で指す（[`super::placeholder`]）。
//! 節の中も同じ木で、入れ子 $E[E[X\mid Y]]$・$P(\lvert X-E[X]\rvert\ge a)$ をそのまま読む

use std::collections::BTreeSet;

use crate::parser::{parse, BinOp, Expr, Rel};
use crate::views::set_of_sets::{bare, matching, outside, split};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Head {
    Mean,
    Var,
    Cov,
    /// 標準偏差 $\sigma(X)$
    Dev,
    /// 相関係数 $\rho(X,Y)$
    Corr,
    Prob,
    /// 密度 $f_X(x)$（中身は X と x）
    Density,
}

/// 関係 1 つ（左・印・右）
pub(super) type Link = (Expr, Rel, Expr);

/// 条件: 確率変数 $\mid Y,Z$ か、起こったこと $\mid X>a$
#[derive(Clone, Default, Debug)]
pub(super) struct Given {
    pub by: Vec<Expr>,
    pub event: Vec<Link>,
}

#[derive(Clone, Debug)]
pub(super) struct Node {
    pub head: Head,
    /// 中身（確率では空）
    pub parts: Vec<Expr>,
    /// 確率の条件（全部が起こる）
    pub event: Vec<Link>,
    pub given: Given,
}

#[derive(Default, Clone)]
pub(super) struct Tree {
    pub nodes: Vec<Node>,
}

const HEADS: [(&str, Head); 26] = [
    ("@mean", Head::Mean),
    ("{E}", Head::Mean),
    ("E", Head::Mean),
    ("@var", Head::Var),
    ("{Var}", Head::Var),
    ("{var}", Head::Var),
    ("Var", Head::Var),
    ("{V}", Head::Var),
    ("V", Head::Var),
    ("{Cov}", Head::Cov),
    ("{cov}", Head::Cov),
    ("@cov", Head::Cov),
    ("Cov", Head::Cov),
    ("{Corr}", Head::Corr),
    ("@corr", Head::Corr),
    ("Corr", Head::Corr),
    ("{rho}", Head::Corr),
    ("rho", Head::Corr),
    ("{sigma}", Head::Dev),
    ("sigma", Head::Dev),
    ("@std", Head::Dev),
    ("{sd}", Head::Dev),
    ("{SD}", Head::Dev),
    ("@prob", Head::Prob),
    ("{Pr}", Head::Prob),
    ("P", Head::Prob),
];

/// 確率変数の名前（大文字 1 つと番号）
pub(super) fn random(n: &str) -> bool {
    let mut c = n.chars();
    c.next().is_some_and(|c| c.is_ascii_uppercase() && !"EVP".contains(c)) && c.all(|c| c.is_ascii_digit() || c == '_')
}

/// 節の番号
pub(super) fn index(name: &str) -> Option<usize> {
    name.strip_prefix("hat_q")?.parse::<usize>().ok()?.checked_sub(9000)
}

/// 番号の節を指す式
pub(super) fn point(k: usize) -> Expr {
    Expr::Var(format!("hat_q{}", 9000 + k))
}

/// 関係の印: 位置・長さ（バイト）・種類
fn signs(text: &str) -> Option<Vec<(usize, usize, Rel)>> {
    let mut out: Vec<(usize, usize, Rel)> = Vec::new();
    for (at, c) in outside(text, |c| "=<>≤≥≠≈".contains(c)) {
        if c == '=' && out.last().is_some_and(|l| l.0 + 1 == at && l.1 == 2) {
            continue;
        }
        let wide = text[at + c.len_utf8()..].starts_with('=');
        out.push(match c {
            '<' if wide => (at, 2, Rel::Le),
            '>' if wide => (at, 2, Rel::Ge),
            '<' => (at, 1, Rel::Lt),
            '>' => (at, 1, Rel::Gt),
            '≤' => (at, c.len_utf8(), Rel::Le),
            '≥' => (at, c.len_utf8(), Rel::Ge),
            '=' => (at, 1, Rel::Eq),
            _ => return None,
        });
    }
    Some(out)
}

impl Tree {
    /// 関係の連なり $a\le X\le b$ を、隣どうしの関係に
    pub fn links(&mut self, text: &str) -> Option<Vec<Link>> {
        let text = bare(text);
        let found = signs(text)?;
        if found.is_empty() {
            return None;
        }
        let mut sides = Vec::new();
        let mut from = 0;
        for (at, len, _) in &found {
            sides.push(self.side(&text[from..*at])?);
            from = at + len;
        }
        sides.push(self.side(&text[from..])?);
        Some(found.iter().enumerate().map(|(k, f)| (sides[k].clone(), f.2, sides[k + 1].clone())).collect())
    }

    /// 起こったこと: `@cases(1,条件;0)` か条件そのもの
    fn event(&mut self, text: &str) -> Option<Vec<Link>> {
        let t = text.trim();
        let t = t.strip_prefix("@cases(1,").and_then(|t| t.strip_suffix(";0)")).unwrap_or(t);
        let mut out = Vec::new();
        for part in split(t, |c| c == '∧' || c == ',') {
            out.extend(self.links(part)?);
        }
        Some(out)
    }

    fn given(&mut self, text: &str) -> Option<Given> {
        if text.trim_start().starts_with("@cases(1,") || !outside(text, |c| "=<>≤≥".contains(c)).is_empty() {
            return Some(Given { by: Vec::new(), event: self.event(text)? });
        }
        Some(Given { by: split(text, |c| c == ',').into_iter().map(|p| self.side(p)).collect::<Option<_>>()?, event: Vec::new() })
    }

    fn node(&mut self, head: Head, body: &str) -> Option<Node> {
        let (inner, given) = match split(body, |c| c == '∣').as_slice() {
            [a] => (*a, None),
            [a, b] => (*a, Some(*b)),
            _ => return None,
        };
        if head == Head::Prob {
            // `@prob(@cases(1,A;0),@cases(1,B;0))` の 2 つ目は条件
            let (own, given) = match split(inner, |c| c == ',').as_slice() {
                [a, b] if a.starts_with("@cases(") && b.starts_with("@cases(") && given.is_none() => (*a, Some(*b)),
                _ => (inner, given),
            };
            let event = self.event(own)?;
            let given = given.map_or(Some(Given::default()), |g| self.given(g))?;
            return Some(Node { head, parts: Vec::new(), event, given });
        }
        if !outside(inner, |c| "=<>≤≥≠;∈∧⇒".contains(c)).is_empty() {
            return None;
        }
        let parts: Vec<Expr> = split(inner, |c| c == ',').into_iter().map(|p| self.side(p)).collect::<Option<_>>()?;
        let two = matches!(head, Head::Cov | Head::Corr);
        (parts.len() == if two { 2 } else { 1 }).then_some(())?;
        Some(Node { head, parts, event: Vec::new(), given: given.map_or(Some(Given::default()), |g| self.given(g))? })
    }

    /// `f_(X)(x)`・`F_(X)(x)`・`p_(X)(k)` の節と長さ
    fn named(&mut self, rest: &str) -> Option<(Node, usize)> {
        let kind = ["f_(", "F_(", "p_("].into_iter().find(|h| rest.starts_with(h))?;
        let end = matching(&rest[2..])? + 2;
        let x = crate::views::set_of_sets::name_of(&rest[3..end]).filter(|n| random(n))?;
        let after = &rest[end + 1..];
        let gap = after.len() - after.trim_start().len();
        let args = after[gap..].starts_with('(').then(|| matching(&after[gap..])).flatten()?;
        let v = self.side(&after[gap + 1..gap + args])?;
        let len = end + 1 + gap + args + 1;
        let x = Expr::Var(x);
        let node = match kind {
            "f_(" => Node { head: Head::Density, parts: vec![x, v], event: Vec::new(), given: Given::default() },
            "F_(" => Node { head: Head::Prob, parts: Vec::new(), event: vec![(x, Rel::Le, v)], given: Given::default() },
            _ => Node { head: Head::Prob, parts: Vec::new(), event: vec![(x, Rel::Eq, v)], given: Given::default() },
        };
        Some((node, len))
    }

    /// 節を名前に替えた文
    pub fn lift(&mut self, text: &str) -> Option<String> {
        let (mut out, mut at) = (String::new(), 0);
        'next: while at < text.len() {
            let rest = &text[at..];
            for (h, head) in HEADS {
                let Some(after) = rest.strip_prefix(h) else { continue };
                // 文字の並びの途中は頭でない。1 文字の頭は、前が大文字（積 $Y\,E[X]$）でもよい
                let before = text[..at].chars().next_back();
                if h.starts_with(|c: char| c.is_ascii_lowercase()) && before.is_some_and(|c| c.is_ascii_alphabetic()) || before == Some('_') {
                    continue;
                }
                let gap = after.len() - after.trim_start().len();
                let body = &after[gap..];
                if !body.starts_with(['(', '[']) {
                    continue;
                }
                let end = matching(body)?;
                let inner = body[1..end].trim();
                // $\sigma(n)$・$\rho(r)$・事象の確率 $P(A\cap B)$ は、ここでは読まない
                let lettered = || inner.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.chars().any(|c| c.is_ascii_uppercase()));
                if matches!(head, Head::Dev | Head::Corr) && !lettered() || head == Head::Prob && outside(inner, |c| "=<>≤≥".contains(c)).is_empty() && !inner.starts_with("@cases(") {
                    return None;
                }
                let node = self.node(head, inner)?;
                out += &format!(" {} ", super::placeholder(self.nodes.len()));
                self.nodes.push(node);
                at += h.len() + gap + end + 1;
                continue 'next;
            }
            // $f_X(x)$・$F_X(x)$・$p_X(k)$
            if let Some((node, len)) = self.named(rest).filter(|_| {
                // `xf_(X)(x)` の x は係数。言葉の途中ではない
                let word = text[..at].len() - text[..at].trim_end_matches(|c: char| c.is_ascii_lowercase()).len();
                word <= 1 && !text[..at].ends_with('_')
            }) {
                out += &format!(" {} ", super::placeholder(self.nodes.len()));
                self.nodes.push(node);
                at += len;
                continue 'next;
            }
            // 波括弧の名前 `{varepsilon}` は、まるごと
            let len = if rest.starts_with('{') { matching(rest)? + 1 } else { rest.chars().next()?.len_utf8() };
            out += &rest[..len];
            at += len;
        }
        Some(out)
    }

    /// 片側の式
    pub fn side(&mut self, text: &str) -> Option<Expr> {
        if text.trim().is_empty() {
            return None;
        }
        let out = self.lift(text)?;
        let e = parse(&out).ok()?;
        // $X_i$ の i は番号（虚数単位ではない）
        let e = e.rewrite(&|x| match x {
            Expr::Index { name, index } if **index == Expr::Const(crate::parser::Constant::I) => Some(Expr::Index { name: name.clone(), index: Box::new(Expr::Var("i".into())) }),
            _ => None,
        });
        plain(&e).then_some(e)
    }

    /// 式に出てくる文字（節の中も）
    pub fn letters(&self, e: &Expr, out: &mut BTreeSet<String>) {
        let mut v = Vec::new();
        names(e, &mut v);
        for n in v {
            match index(&n).and_then(|k| self.nodes.get(k)) {
                Some(node) => {
                    node.parts.iter().chain(&node.given.by).for_each(|p| self.letters(p, out));
                    node.event.iter().chain(&node.given.event).for_each(|(a, _, b)| {
                        self.letters(a, out);
                        self.letters(b, out);
                    });
                }
                None => {
                    out.insert(n);
                }
            }
        }
    }

    /// 節のある式か
    pub fn deep(&self, e: &Expr) -> bool {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().any(|n| index(n).is_some())
    }
}

/// 式の文字（和の番号は除く）
pub(super) fn names(e: &Expr, out: &mut Vec<String>) {
    match e {
        Expr::Binder { var, args, body, .. } => {
            args.iter().for_each(|a| names(a, out));
            let mut inner = Vec::new();
            names(body, &mut inner);
            out.extend(inner.into_iter().filter(|n| n != var));
        }
        Expr::Op { op, args } if op == "sumset" => {
            let mut inner = Vec::new();
            args.iter().skip(2).for_each(|a| names(a, &mut inner));
            out.extend(inner.into_iter().filter(|n| args.first() != Some(&Expr::Var(n.clone()))));
        }
        Expr::Index { name, index } => {
            out.push(name.clone());
            // $X_i$ の i は番号
            if !random(name) {
                names(index, out);
            }
        }
        Expr::Neg(a) => names(a, out),
        Expr::Bin(_, a, b) => {
            names(a, out);
            names(b, out);
        }
        Expr::Call(_, v) => v.iter().for_each(|a| names(a, out)),
        e => e.collect_vars(out),
    }
}

/// 四則・累乗と、ふつうの関数と、番号の和だけの式か
fn plain(e: &Expr) -> bool {
    use crate::functions::Func as F;
    use crate::parser::Constant;
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(c) => matches!(c, Constant::Pi | Constant::E | Constant::I),
        Expr::Var(_) => true,
        Expr::Neg(a) => plain(a),
        Expr::Bin(_, a, b) => plain(a) && plain(b),
        Expr::Index { index, .. } => plain(index),
        Expr::Binder { op, args, body, .. } => op == "sum" && args.iter().all(plain) && plain(body),
        Expr::Op { op, args } => op == "sumset" && args.len() == 3 && matches!(&args[1], Expr::Cond(c) if matches!(**c, crate::parser::Formula::True)) && plain(&args[2]),
        Expr::Call(f, v) => matches!(f, F::Conj | F::Erf | F::Exp | F::Ln | F::Sqrt | F::Abs | F::Min | F::Max | F::Sin | F::Cos) && v.iter().all(plain),
        _ => false,
    }
}

/// 数だけの式（指数に使う）なら、その数
pub(super) fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => number(a).map(|v| -v),
        Expr::Bin(BinOp::Div, a, b) => number(a).zip(number(b)).filter(|v| v.1 != 0.0).map(|(a, b)| a / b),
        _ => None,
    }
}
