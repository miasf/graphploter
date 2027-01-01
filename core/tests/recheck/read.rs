//! 検算の読み手: 計算エンジンの文を、エンジンの読み手を使わずに式の木にする。読めない書き方は理由つきで断る（推し量らない）。
//! 依存は標準のものだけ（`rustc` 1 つで組み立てられる）

use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub enum Tok {
    Num(f64),
    Name(String),
    Cmd(String),
    Sym(char),
    Prime,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rel {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    In,
    NotIn,
    Sub,
    Divides,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fold {
    Sum,
    Prod,
    Int,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Quant {
    All,
    Any,
    One,
}

pub type B = Box<Ex>;

#[derive(Clone, Debug, PartialEq)]
pub enum Ex {
    Num(f64),
    Inf,
    Var(String),
    /// 添字のある名前 a_(n+1)
    Sub(String, Vec<Ex>, String),
    /// 関数の値（名前・プライムの数・引数）
    Call(String, usize, Vec<Ex>),
    /// 知っている関数
    Fun(&'static str, Vec<Ex>),
    Neg(B),
    Add(B, B),
    Take(B, B),
    Mul(B, B),
    Dot(B, B),
    Cross(B, B),
    Div(B, B),
    Pow(B, B),
    Fact(B),
    Tuple(Vec<Ex>),
    Mat(Vec<Vec<Ex>>),
    Cases(Vec<(Ex, Option<Ex>)>),
    Folded(Fold, String, B, B, B),
    /// 条件を満たす整数の和
    Over(Fold, Vec<String>, B, B),
    /// 円の上の複素線積分（文字・条件・中身）
    Circle(String, B, B),
    Diff(String, usize, B),
    /// 留数（文字・点・中身）
    Res(String, B, B),
    /// 偏導関数 f_(xy)（関数・微分する文字・引数。無ければ関数を決めたときの文字）
    Partial(String, Vec<String>, Vec<Ex>),
    /// ∇f・∇·F・∇×F・Δf
    Nabla(&'static str, B),
    /// 極限（文字・行き先・側・中身）
    Lim(String, B, i8, B),
    /// 最大・最小（最大か・束縛・範囲・中身）
    Best(bool, String, B, B),
    Chain(B, Vec<(Rel, Ex)>),
    Not(B),
    And(B, B),
    Or(B, B),
    Imp(B, B),
    Iff(B, B),
    Quant(Quant, String, Option<B>, B),
    Interval(bool, B, B, bool),
    Set(Vec<Ex>),
    /// 内包（元の形・条件）
    Such(B, B),
    Base(char),
    Cup(B, B),
    Cap(B, B),
    Minus(B, B),
    /// n 行 m 列の行列の全体
    Mats(B, B, char),
}

const WORDS: &[&str] = &[
    "arcsin", "arccos", "arctan", "arcsinh", "arccosh", "arctanh", "arsinh", "arcosh", "artanh", "asin", "acos", "atan", "sinh", "cosh", "tanh", "sech", "csch", "coth", "sin", "cos", "tan", "sec", "csc", "cot", "log", "ln", "exp", "sqrt", "surd", "abs", "conj", "gcd", "lcm", "max", "min", "mod", "floor",
    "ceil", "round", "sgn", "sign", "erf", "nCr", "nPr", "Re", "Im", "arg", "varepsilon", "epsilon", "lambda", "omega", "alpha", "beta", "gamma", "delta", "theta", "sigma", "kappa", "zeta", "iota", "phi", "psi", "chi", "rho", "tau", "eta", "xi", "nu", "mu", "pi", "in", "dirac", "heaviside", "fib", "cis", "sinc", "jacobi", "isprime", "elliptic", "bessel", "legendre", "airy", "hermite", "chebyshev", "laguerre", "lambert", "disc", "prime", "stirling",
    "cl", "at",
];

/// 1 変数の関数（かっこが無ければ、後ろの積を引数にする）
const ONE: &[&str] = &[
    "arcsin", "arccos", "arctan", "arcsinh", "arccosh", "arctanh", "arsinh", "arcosh", "artanh", "asin", "acos", "atan", "sinh", "cosh", "tanh", "sech", "csch", "coth", "sin", "cos", "tan", "sec", "csc", "cot", "log", "ln", "exp", "Re", "Im", "sgn", "sign",
];
/// 引数をかっこで書く関数
const PAREN: &[&str] = &["sqrt", "surd", "abs", "conj", "gcd", "lcm", "max", "min", "mod", "floor", "ceil", "round", "nCr", "nPr", "arg", "cis"];
/// 中身を決めていなければ、決まった意味で読む関数（かっこが続くときだけ）
const KNOWN: &[&str] = &["gamma", "zeta", "phi", "mu", "tau", "sigma", "omega"];
/// この道具が意味を知らない名前
const STRANGE: &[&str] = &["wp", "adj", "ord", "Log", "Arg", "vec", "Cov", "Var", "count", "polys", "Exp", "scalars", "argmin", "argmax", "erf", "sinc", "log", "Gal", "Aut", "End", "Hom", "Dec", "Inc", "jacobi", "isprime", "elliptic", "bessel", "legendre", "airy", "hermite", "chebyshev", "laguerre", "lambert", "disc", "prime", "stirling"];

pub type R<T> = Result<T, String>;

fn no<T>(why: impl Into<String>) -> R<T> {
    Err(why.into())
}

pub fn lex(s: &str) -> R<Vec<Tok>> {
    let c: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let ch = c[i];
        if ch.is_whitespace() {
            i += 1;
        } else if ch.is_ascii_digit() {
            let a = i;
            while i < c.len() && (c[i].is_ascii_digit() || (c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit))) {
                i += 1;
            }
            out.push(Tok::Num(c[a..i].iter().collect::<String>().parse().map_err(|_| "数")?));
        } else if ch == '{' {
            let e = (i..c.len()).find(|k| c[*k] == '}').ok_or("かっこ")?;
            let n: String = c[i + 1..e].iter().collect();
            if !n.chars().all(|c| c.is_alphanumeric() || c == '_') {
                return no("{ } の書き方");
            }
            out.push(Tok::Name(n));
            i = e + 1;
        } else if ch == '@' {
            let a = i + 1;
            i = a;
            while i < c.len() && c[i].is_ascii_alphabetic() {
                i += 1;
            }
            out.push(Tok::Cmd(c[a..i].iter().collect()));
        } else if ch.is_ascii_alphabetic() {
            let rest: String = c[i..c.len().min(i + 12)].iter().collect();
            let w = WORDS.iter().filter(|w| rest.starts_with(**w)).max_by_key(|w| w.len());
            match w {
                Some(w) if *w != "in" && *w != "at" => {
                    out.push(Tok::Name(w.to_string()));
                    i += w.len();
                }
                _ => {
                    out.push(Tok::Name(ch.to_string()));
                    i += 1;
                }
            }
        } else if ch == '\'' || ch == '′' {
            out.push(Tok::Prime);
            i += 1;
        } else if "⦃⦄⟦⟧()[]+-*/^_!=<>≠∈∉⊂⊆⊇∣∪∩∖×∧∨¬⇒⇔,;ℝℤℕℂℚ∞∅≤≥…†".contains(ch) {
            let two = c.get(i + 1).copied();
            let (t, n) = match (ch, two) {
                ('<', Some('=')) => ('≤', 2),
                ('>', Some('=')) => ('≥', 2),
                _ => (ch, 1),
            };
            out.push(Tok::Sym(t));
            i += n;
        } else if ch == '⋅' || ch == '·' {
            out.push(Tok::Sym('*'));
            i += 1;
        } else {
            return no(if ch as u32 >= 0x3040 && (ch as u32) < 0xA000 { "文で書いた性質".to_string() } else { format!("記号 {ch}") });
        }
    }
    Ok(out)
}

/// 行の全部に通じる、名前の役（関数か・行列か）
#[derive(Default, Clone)]
pub struct Names {
    pub funcs: HashSet<String>,
    /// 行の中で、値か集合を決めた名前
    pub given: HashSet<String>,
}

pub struct Reader<'a> {
    t: Vec<Tok>,
    k: usize,
    names: &'a Names,
    /// 束縛している名前（関数の名前より優先する）
    bound: Vec<String>,
    /// 内包の中の縦棒を割り切れると読まない深さ
    bar: bool,
}

/// 2 つの字の並びを 1 つに書く（添字の控え）
fn raw(t: &[Tok]) -> String {
    t.iter()
        .map(|t| match t {
            Tok::Num(n) => format!("{n}"),
            Tok::Name(n) | Tok::Cmd(n) => n.clone(),
            Tok::Sym(c) => c.to_string(),
            Tok::Prime => "'".into(),
        })
        .collect()
}

pub fn read(src: &str, names: &Names) -> R<Ex> {
    let mut r = Reader { t: lex(src)?, k: 0, names, bound: vec![], bar: false };
    let mut e = r.logic()?;
    while r.eat(',') {
        let b = r.logic()?;
        if matches!(e, Ex::Imp(..) | Ex::Iff(..) | Ex::Quant(..)) || matches!(b, Ex::Imp(..) | Ex::Iff(..)) {
            return no("コンマの切れ目が 2 通りに読める");
        }
        e = Ex::And(Box::new(e), Box::new(b));
    }
    if r.k < r.t.len() {
        return no(format!("読み残し {}", raw(&r.t[r.k..r.t.len().min(r.k + 3)])));
    }
    Ok(e)
}

impl Reader<'_> {
    fn sym(&self, c: char) -> bool {
        self.t.get(self.k) == Some(&Tok::Sym(c))
    }
    fn eat(&mut self, c: char) -> bool {
        let y = self.sym(c);
        self.k += y as usize;
        y
    }
    fn need(&mut self, c: char) -> R<()> {
        if self.eat(c) {
            Ok(())
        } else {
            no(format!("{c} が無い"))
        }
    }
    fn name(&mut self) -> R<String> {
        let Some(Tok::Name(n)) = self.t.get(self.k).cloned() else { return no("束縛する文字の書き方") };
        if n.starts_with("bar_") || n == "pi" {
            return no("束縛する文字の書き方");
        }
        self.k += 1;
        if self.eat('_') {
            let t = self.t.get(self.k).cloned();
            self.k += 1;
            return match t {
                Some(t @ (Tok::Num(_) | Tok::Name(_))) => Ok(format!("{n}_{}", raw(&[t]))),
                Some(Tok::Sym('(')) => {
                    let a = self.k;
                    while !self.sym(')') {
                        self.k += 1;
                        if self.k >= self.t.len() {
                            return no("添字");
                        }
                    }
                    self.k += 1;
                    Ok(format!("{n}_{}", raw(&self.t[a..self.k - 1])))
                }
                _ => no("添字"),
            };
        }
        Ok(n)
    }

    fn logic(&mut self) -> R<Ex> {
        let mut a = self.implies()?;
        while self.eat('⇔') {
            let b = self.implies()?;
            a = Ex::Iff(Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn implies(&mut self) -> R<Ex> {
        let a = self.or()?;
        if self.eat('⇒') {
            let b = self.implies()?;
            return Ok(Ex::Imp(Box::new(a), Box::new(b)));
        }
        Ok(a)
    }
    fn or(&mut self) -> R<Ex> {
        let mut a = self.and()?;
        while self.eat('∨') {
            a = Ex::Or(Box::new(a), Box::new(self.and()?));
        }
        Ok(a)
    }
    fn and(&mut self) -> R<Ex> {
        let mut a = self.not()?;
        while self.eat('∧') {
            a = Ex::And(Box::new(a), Box::new(self.not()?));
        }
        Ok(a)
    }
    fn not(&mut self) -> R<Ex> {
        if self.eat('¬') {
            return Ok(Ex::Not(Box::new(self.not()?)));
        }
        if let Some(Tok::Cmd(c)) = self.t.get(self.k).cloned() {
            let q = match c.as_str() {
                "forall" => Some(Quant::All),
                "exists" => Some(Quant::Any),
                "unique" => Some(Quant::One),
                _ => None,
            };
            if let Some(q) = q {
                self.k += 1;
                return self.quantified(q);
            }
        }
        self.relation()
    }
    fn quantified(&mut self, q: Quant) -> R<Ex> {
        self.need('(')?;
        let n = self.name()?;
        let bar = std::mem::replace(&mut self.bar, false);
        let dom = if self.eat(',') {
            let a = self.sum()?;
            self.need(',')?;
            let b = self.sum()?;
            Some(Ex::Interval(true, Box::new(a), Box::new(b), true))
        } else if self.eat('∈') {
            Some(self.set()?)
        } else if self.sym('>') || self.sym('≥') || self.sym('<') || self.sym('≤') {
            let Some(Tok::Sym(c)) = self.t.get(self.k).cloned() else { unreachable!() };
            self.k += 1;
            let a = self.sum()?;
            let (lo, hi) = (Ex::Neg(Box::new(Ex::Inf)), Ex::Inf);
            Some(match c {
                '>' => Ex::Interval(false, Box::new(a), Box::new(hi), false),
                '≥' => Ex::Interval(true, Box::new(a), Box::new(hi), false),
                '<' => Ex::Interval(false, Box::new(lo), Box::new(a), false),
                _ => Ex::Interval(false, Box::new(lo), Box::new(a), true),
            })
        } else {
            None
        };
        self.need(')')?;
        self.bar = bar;
        self.bound.push(n.clone());
        // ∀ の作用域は行の終わりまで。∃ の後に ⇒・⇔ が続く行は、切れ目が書き手による
        let body = if q == Quant::All { self.logic() } else { self.not() };
        let body = body?;
        let body = if q == Quant::All {
            body
        } else {
            let mut a = body;
            while self.eat('∧') {
                a = Ex::And(Box::new(a), Box::new(self.not()?));
            }
            if self.sym('⇒') || self.sym('⇔') || self.sym('∨') {
                return no("量化の作用域が 2 通りに読める");
            }
            a
        };
        self.bound.pop();
        Ok(Ex::Quant(q, n, dom.map(Box::new), Box::new(body)))
    }

    fn rel(&mut self) -> Option<Rel> {
        let Some(Tok::Sym(c)) = self.t.get(self.k) else { return None };
        let r = match c {
            '=' => Rel::Eq,
            '≠' => Rel::Ne,
            '<' => Rel::Lt,
            '≤' => Rel::Le,
            '>' => Rel::Gt,
            '≥' => Rel::Ge,
            '∈' => Rel::In,
            '∉' => Rel::NotIn,
            '⊂' | '⊆' => Rel::Sub,
            '∣' if !self.bar => Rel::Divides,
            _ => return None,
        };
        self.k += 1;
        Some(r)
    }
    fn relation(&mut self) -> R<Ex> {
        // かっこで囲んだ主張
        let at = self.k;
        if self.eat('(') {
            let bar = std::mem::replace(&mut self.bar, false);
            let inner = self.logic();
            self.bar = bar;
            if let Ok(e) = inner {
                if truth(&e) && self.eat(')') && !matches!(self.t.get(self.k), Some(Tok::Sym('=' | '+' | '-' | '*' | '/' | '^' | '<' | '>' | '≤' | '≥' | '≠'))) {
                    return Ok(e);
                }
            }
            self.k = at;
        }
        let a = self.set()?;
        let mut more = vec![];
        while let Some(r) = self.rel() {
            let b = self.set()?;
            more.push((r, b));
        }
        if more.is_empty() {
            return Ok(a);
        }
        Ok(Ex::Chain(Box::new(a), more))
    }
    fn set(&mut self) -> R<Ex> {
        let mut a = self.sum()?;
        loop {
            let c = match self.t.get(self.k) {
                Some(Tok::Sym(c @ ('∪' | '∩' | '∖'))) => *c,
                _ => return Ok(a),
            };
            self.k += 1;
            let b = Box::new(self.sum()?);
            a = match c {
                '∪' => Ex::Cup(Box::new(a), b),
                '∩' => Ex::Cap(Box::new(a), b),
                _ => Ex::Minus(Box::new(a), b),
            };
        }
    }
    fn sum(&mut self) -> R<Ex> {
        let mut a = self.term()?;
        loop {
            if self.eat('+') {
                if self.sym('…') {
                    return no("… の和");
                }
                a = Ex::Add(Box::new(a), Box::new(self.term()?));
            } else if self.eat('-') {
                a = Ex::Take(Box::new(a), Box::new(self.term()?));
            } else {
                return Ok(a);
            }
        }
    }
    /// 積（並べた積・* ・/ ・×）
    fn term(&mut self) -> R<Ex> {
        if self.eat('-') {
            return Ok(Ex::Neg(Box::new(self.term()?)));
        }
        if self.eat('+') {
            return self.term();
        }
        let mut a = self.power()?;
        loop {
            if self.eat('*') {
                let b = self.signed()?;
                a = Ex::Dot(Box::new(a), Box::new(b));
            } else if self.eat('×') {
                let b = self.signed()?;
                a = Ex::Cross(Box::new(a), Box::new(b));
            } else if self.eat('/') {
                let bare = !self.sym('(');
                let b = self.signed()?;
                // x^2/4kt は、分母が 4 か 4kt か
                if bare && matches!(self.t.get(self.k), Some(Tok::Name(_))) {
                    return no("割り算の後ろの並べた積");
                }
                a = Ex::Div(Box::new(a), Box::new(b));
            } else if self.starts() {
                let b = self.power()?;
                a = Ex::Mul(Box::new(a), Box::new(b));
            } else {
                return Ok(a);
            }
        }
    }
    fn signed(&mut self) -> R<Ex> {
        if self.eat('-') {
            return Ok(Ex::Neg(Box::new(self.signed()?)));
        }
        self.power()
    }
    /// 並べた積の次の因子が始まるか
    fn starts(&self) -> bool {
        match self.t.get(self.k) {
            Some(Tok::Num(_) | Tok::Name(_)) => true,
            Some(Tok::Cmd(c)) => !matches!(c.as_str(), "forall" | "exists" | "unique"),
            Some(Tok::Sym(c)) => matches!(c, '(' | '⟦'),
            _ => false,
        }
    }
    fn power(&mut self) -> R<Ex> {
        let a = self.postfix()?;
        self.raised(a)
    }
    fn raised(&mut self, mut a: Ex) -> R<Ex> {
        while self.eat('^') {
            if self.sym('(') && matches!(self.t.get(self.k + 1), Some(Tok::Name(n)) if matches!(n.as_str(), "mu" | "nu")) && matches!(self.t.get(self.k + 2), Some(Tok::Name(_)) | Some(Tok::Sym(')'))) {
                return no("上付きの添字");
            }
            let b = match (self.t.get(self.k).cloned(), self.t.get(self.k + 1).cloned(), self.t.get(self.k + 2).cloned()) {
                (Some(Tok::Sym('(')), Some(Tok::Name(n)), Some(Tok::Sym(')'))) if n == "T" => {
                    self.k += 3;
                    a = Ex::Fun("transpose", vec![a]);
                    continue;
                }
                (Some(Tok::Sym('(')), Some(Tok::Sym('†' | '*')), Some(Tok::Sym(')'))) => {
                    self.k += 3;
                    a = Ex::Fun("adjoint", vec![a]);
                    continue;
                }
                (Some(Tok::Name(n)), ..) if n == "T" => {
                    self.k += 1;
                    a = Ex::Fun("transpose", vec![a]);
                    continue;
                }
                (Some(Tok::Sym('†')), ..) => {
                    self.k += 1;
                    a = Ex::Fun("adjoint", vec![a]);
                    continue;
                }
                (Some(Tok::Sym('(')), Some(Tok::Name(n)), Some(Tok::Sym(')'))) if n == "c" && matches!(a, Ex::Var(ref v) if v.chars().all(char::is_uppercase)) => return no("補集合か冪か"),
                (Some(Tok::Sym('-')), ..) => {
                    self.k += 1;
                    let b = self.postfix()?;
                    Ex::Neg(Box::new(self.raised(b)?))
                }
                _ => {
                    let b = self.postfix()?;
                    self.raised(b)?
                }
            };
            a = Ex::Pow(Box::new(a), Box::new(b));
        }
        Ok(a)
    }
    fn postfix(&mut self) -> R<Ex> {
        let mut a = self.atom()?;
        loop {
            if self.eat('!') {
                a = Ex::Fact(Box::new(a));
            } else if self.sym('_') && !matches!(a, Ex::Var(_)) {
                return no("式に付いた添字");
            } else if self.t.get(self.k) == Some(&Tok::Prime) {
                return no("式に付いたプライム");
            } else {
                return Ok(a);
            }
        }
    }
    fn args(&mut self) -> R<Vec<Ex>> {
        let bar = std::mem::replace(&mut self.bar, false);
        self.need('(')?;
        let mut v = vec![];
        if !self.eat(')') {
            loop {
                v.push(self.set()?);
                if self.eat(')') {
                    break;
                }
                self.need(',')?;
            }
        }
        self.bar = bar;
        Ok(v)
    }
    fn bind<T>(&mut self, n: &str, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        self.bound.push(n.into());
        let r = f(self);
        self.bound.pop();
        r
    }

    fn atom(&mut self) -> R<Ex> {
        let Some(t) = self.t.get(self.k).cloned() else { return no("式の終わり") };
        self.k += 1;
        match t {
            Tok::Num(n) => Ok(Ex::Num(n)),
            Tok::Prime => no("プライム"),
            Tok::Sym('∞') => Ok(Ex::Inf),
            Tok::Sym('∅') => Ok(Ex::Set(vec![])),
            Tok::Sym(c @ ('ℝ' | 'ℤ' | 'ℕ' | 'ℂ' | 'ℚ')) => {
                if self.sym('_') {
                    return no("添字のある数の集合");
                }
                if self.sym('^') && self.t.get(self.k + 1) == Some(&Tok::Sym('(')) {
                    let at = self.k;
                    self.k += 2;
                    if let Ok(a) = self.power() {
                        if self.eat('×') {
                            let b = self.power()?;
                            self.need(')')?;
                            return Ok(Ex::Mats(Box::new(a), Box::new(b), c));
                        }
                    }
                    self.k = at;
                }
                Ok(Ex::Base(c))
            }
            Tok::Sym('(') => {
                // (((a)/(p))) はルジャンドルの記号、(1 2 3) は巡回置換
                if self.sym('(') && self.t.get(self.k + 1) == Some(&Tok::Sym('(')) {
                    let mut d = 0;
                    let end = (self.k..self.t.len()).find(|j| {
                        d += (self.t[*j] == Tok::Sym('(')) as i32 - (self.t[*j] == Tok::Sym(')')) as i32;
                        d == 0
                    });
                    if end.is_some_and(|e| self.t.get(e + 1) == Some(&Tok::Sym(')')) && self.t[self.k..e].contains(&Tok::Sym('/')) && matches!(self.t.get(e + 2), None | Some(Tok::Sym('=' | '(')))) {
                        return no("平方剰余の記号か分数か");
                    }
                }
                if matches!((self.t.get(self.k), self.t.get(self.k + 1)), (Some(Tok::Num(_)), Some(Tok::Num(_)))) {
                    return no("巡回置換");
                }
                let bar = std::mem::replace(&mut self.bar, false);
                let mut v = vec![self.logic()?];
                while self.eat(',') {
                    v.push(self.logic()?);
                }
                self.bar = bar;
                if v.len() == 2 && self.eat(']') {
                    let b = v.pop().unwrap();
                    return Ok(Ex::Interval(false, Box::new(v.pop().unwrap()), Box::new(b), true));
                }
                self.need(')')?;
                Ok(if v.len() == 1 { v.pop().unwrap() } else { Ex::Tuple(v) })
            }
            Tok::Sym('[') => {
                let a = self.sum()?;
                if !self.eat(',') {
                    return no("角かっこの書き方");
                }
                let b = self.sum()?;
                if self.eat(']') {
                    return Ok(Ex::Interval(true, Box::new(a), Box::new(b), true));
                }
                self.need(')')?;
                Ok(Ex::Interval(true, Box::new(a), Box::new(b), false))
            }
            Tok::Sym('⦃') => {
                if self.eat('⦄') {
                    return Ok(Ex::Set(vec![]));
                }
                let bar = std::mem::replace(&mut self.bar, true);
                let first = self.set()?;
                self.bar = bar;
                // ⦃x∈A∣…⦄
                let (first, dom) = if self.eat('∈') {
                    let b = std::mem::replace(&mut self.bar, true);
                    let s = self.set()?;
                    self.bar = b;
                    (first.clone(), Some(Ex::Chain(Box::new(first), vec![(Rel::In, s)])))
                } else {
                    (first, None)
                };
                if self.eat('∣') {
                    let bar = std::mem::replace(&mut self.bar, false);
                    let mut c = self.logic()?;
                    while self.eat(',') {
                        c = Ex::And(Box::new(c), Box::new(self.logic()?));
                    }
                    self.bar = bar;
                    self.need('⦄')?;
                    if let Some(d) = dom {
                        c = Ex::And(Box::new(d), Box::new(c));
                    }
                    return Ok(Ex::Such(Box::new(first), Box::new(c)));
                }
                if dom.is_some() {
                    return no("集合の書き方");
                }
                let mut v = vec![first];
                while self.eat(',') {
                    if self.sym('…') {
                        return no("… の集合");
                    }
                    v.push(self.sum()?);
                }
                self.need('⦄')?;
                Ok(Ex::Set(v))
            }
            Tok::Sym('⟦') => {
                let mut rows = vec![vec![]];
                loop {
                    let e = self.sum()?;
                    rows.last_mut().unwrap().push(e);
                    if self.eat('⟧') {
                        break;
                    }
                    if self.eat(';') {
                        rows.push(vec![]);
                    } else {
                        self.need(',')?;
                    }
                }
                let m = rows[0].len();
                if rows.iter().any(|r| r.len() != m) {
                    return no("行列の形");
                }
                Ok(Ex::Mat(rows))
            }
            Tok::Sym(c) => no(format!("{c} の位置")),
            Tok::Cmd(c) => self.command(&c),
            Tok::Name(n) => self.named(n),
        }
    }

    /// 関数の引数: かっこ、または後ろに並べた積（次の関数の前まで）
    fn argument(&mut self) -> R<Ex> {
        if self.sym('(') {
            let mut a = self.args()?;
            if a.len() != 1 {
                return no("関数の引数の数");
            }
            // sin (x)^2 の形は読み方が 2 通り
            if self.sym('^') || self.sym('!') {
                return no("関数の引数の後ろの冪");
            }
            // sin (n+1)x は sin((n+1)x) か sin(n+1)·x か
            if matches!(a[0], Ex::Add(..) | Ex::Take(..)) && matches!(self.t.get(self.k), Some(Tok::Name(n)) if !ONE.contains(&n.as_str()) && !PAREN.contains(&n.as_str())) {
                return no("関数の引数の切れ目");
            }
            return Ok(a.pop().unwrap());
        }
        if self.eat('-') {
            return Ok(Ex::Neg(Box::new(self.argument()?)));
        }
        let mut a = self.power()?;
        loop {
            let go = match self.t.get(self.k) {
                Some(Tok::Num(_)) => true,
                Some(Tok::Name(n)) => !ONE.contains(&n.as_str()) && !PAREN.contains(&n.as_str()) && !(self.names.funcs.contains(n) && !self.bound.contains(n)),
                _ => false,
            };
            if !go {
                break;
            }
            a = Ex::Mul(Box::new(a), Box::new(self.power()?));
        }
        // sin x/2 は読み方が 2 通り
        if self.sym('/') {
            return no("関数の引数の後ろの割り算");
        }
        Ok(a)
    }

    fn named(&mut self, n: String) -> R<Ex> {
        let free = !self.bound.contains(&n);
        if STRANGE.contains(&n.as_str()) || ["bar_", "cal_", "d_", "one_"].iter().any(|p| n.starts_with(p)) || n.strip_prefix("vec_").is_some_and(|v| v.len() > 1) || n.ends_with("_theta") || n.ends_with("_phi") {
            return no(format!("名前 {n}"));
        }
        if let Some(f) = ONE.iter().find(|f| **f == n) {
            let mut power = None;
            if self.eat('^') {
                let p = self.postfix()?;
                if p == Ex::Neg(Box::new(Ex::Num(1.0))) {
                    return no("逆関数か逆数か");
                }
                power = Some(p);
            }
            if self.sym('_') || self.t.get(self.k) == Some(&Tok::Prime) {
                return no("関数に付いた添字・プライム");
            }
            let a = self.argument()?;
            let e = Ex::Fun(f, vec![a]);
            return Ok(match power {
                Some(p) => Ex::Pow(Box::new(e), Box::new(p)),
                None => e,
            });
        }
        if let Some(f) = PAREN.iter().find(|f| **f == n) {
            if !self.sym('(') {
                return no(format!("{n} の書き方"));
            }
            return Ok(Ex::Fun(f, self.args()?));
        }
        if n == "M" && self.sym('_') {
            // M_2(ℝ)・M_(2,3)(ℝ)
            let at = self.k;
            if let Some(m) = self.matrices()? {
                return Ok(m);
            }
            self.k = at;
        }
        if self.sym('(') && free && ["Omega", "Theta", "Phi", "chi", "rho", "Psi", "Gamma", "Lambda", "Delta"].contains(&n.as_str()) && !self.names.funcs.contains(&n) {
            return no(format!("{n}( ) の意味"));
        }
        if self.sym('(') && !self.names.funcs.contains(&n) && free {
            if let Some(f) = KNOWN.iter().find(|f| **f == n) {
                return Ok(Ex::Fun(f, self.args()?));
            }
            // B(p,q)・ρ(X,Y): 決めていない名前の後ろの組は、関数の値
            if !self.names.given.contains(&n) && n.chars().next().is_some_and(|c| c.is_uppercase()) || n == "rho" {
                let mut d = 0;
                let pair = self.t[self.k..].iter().find_map(|t| {
                    d += matches!(t, Tok::Sym('(')) as i32 - matches!(t, Tok::Sym(')')) as i32;
                    (d == 0 || d == 1 && *t == Tok::Sym(',')).then_some(d == 1)
                });
                if pair == Some(true) {
                    return no(format!("{n}( , ) の意味"));
                }
            }
            // y(0)・a(x): かっこの中が 1 つの字句だけなら、掛け算でなく関数の値
            if matches!(self.t.get(self.k + 1), Some(Tok::Num(_) | Tok::Name(_))) && self.t.get(self.k + 2) == Some(&Tok::Sym(')')) || matches!(n.as_str(), "O" | "o") {
                return no(format!("{n}( ) の意味"));
            }
        }
        if n == "d" && free && matches!(self.t.get(self.k), Some(Tok::Name(m)) if matches!(m.as_str(), "x" | "y" | "z" | "t" | "s" | "u" | "v" | "f" | "omega" | "alpha" | "theta" | "r")) {
            return no("微分の d か文字の d か");
        }
        if matches!(self.t.get(self.k), Some(Tok::Sym('['))) && !self.bar && n.chars().next().is_some_and(char::is_uppercase) {
            return no("[ ] の書き方（期待値・汎関数・拡大の次数など）");
        }
        let mut primes = 0;
        if self.sym('_') {
            self.k += 1;
            let (subs, text) = self.subscript()?;
            if self.t.get(self.k) == Some(&Tok::Prime) {
                return no("添字とプライム");
            }
            if self.sym('(') && self.names.funcs.contains(&format!("{n}_")) {
                return no("添字のある関数");
            }
            if free && n == "zeta" && subs.len() == 1 {
                return Ok(Ex::Fun("root", subs));
            }
            let by: Vec<String> = text.chars().map(String::from).collect();
            if free && self.names.funcs.contains(&n) && !by.is_empty() && by.iter().all(|c| matches!(c.as_str(), "x" | "y" | "z" | "t" | "u" | "v" | "r" | "s")) && !text.contains(',') {
                let args = if self.sym('(') { self.args()? } else { vec![] };
                return Ok(Ex::Partial(n, by, args));
            }
            if free && self.sym('(') {
                return no("番号のある関数");
            }
            if let [Ex::Num(k)] = subs[..] {
                return self.maybe_call(format!("{n}_{k}"), 0);
            }
            if free && subs.len() == 1 && text.chars().all(|c| matches!(c, 'x' | 'y' | 'z' | 't' | 'u' | 'v' | 's' | 'r')) && text.chars().all(|c| !self.bound.contains(&c.to_string())) {
                return no("偏導関数の添字");
            }
            return Ok(Ex::Sub(n, subs, text));
        }
        while self.t.get(self.k) == Some(&Tok::Prime) {
            if n.starts_with("vec") {
                return no("ベクトルの導関数");
            }
            primes += 1;
            self.k += 1;
        }
        if free || primes > 0 {
            return self.maybe_call(n, primes);
        }
        Ok(Ex::Var(n))
    }
    fn maybe_call(&mut self, n: String, primes: usize) -> R<Ex> {
        let f = self.names.funcs.contains(&n) && !self.bound.contains(&n);
        if self.sym('(') && (f || primes > 0) {
            let a = self.args()?;
            return Ok(Ex::Call(n, primes, a));
        }
        if primes > 0 || f {
            // f^(2)(x) は合成・冪・2 階の導関数の 3 通り
            if self.sym('^') && f {
                return no("関数の冪か合成か");
            }
            return Ok(Ex::Call(n, primes, vec![]));
        }
        Ok(Ex::Var(n))
    }
    fn subscript(&mut self) -> R<(Vec<Ex>, String)> {
        let a = self.k;
        if self.eat('(') {
            let mut v = vec![];
            loop {
                v.push(self.sum()?);
                if self.eat(')') {
                    break;
                }
                self.need(',')?;
            }
            return Ok((v, raw(&self.t[a + 1..self.k - 1])));
        }
        let t = self.t.get(self.k).cloned();
        self.k += 1;
        match t {
            Some(Tok::Num(n)) => Ok((vec![Ex::Num(n)], format!("{n}"))),
            Some(Tok::Name(n)) => Ok((vec![Ex::Var(n.clone())], n)),
            _ => no("添字"),
        }
    }
    fn matrices(&mut self) -> R<Option<Ex>> {
        self.need('_')?;
        let (s, _) = self.subscript()?;
        if !(self.sym('(') && matches!(self.t.get(self.k + 1), Some(Tok::Sym('ℝ' | 'ℂ' | 'ℤ' | 'ℚ'))) && self.t.get(self.k + 2) == Some(&Tok::Sym(')'))) {
            return Ok(None);
        }
        let Some(Tok::Sym(f)) = self.t.get(self.k + 1).cloned() else { unreachable!() };
        self.k += 3;
        Ok(match &s[..] {
            [n] => Some(Ex::Mats(Box::new(n.clone()), Box::new(n.clone()), f)),
            [n, m] => Some(Ex::Mats(Box::new(n.clone()), Box::new(m.clone()), f)),
            _ => None,
        })
    }

    /// 命令の後ろの中身: 掛け算のまとまり 1 つ
    fn body(&mut self) -> R<Ex> {
        self.term()
    }
    fn command(&mut self, c: &str) -> R<Ex> {
        match c {
            "sum" | "prod" | "int" => {
                let f = match c {
                    "sum" => Fold::Sum,
                    "prod" => Fold::Prod,
                    _ => Fold::Int,
                };
                self.need('(')?;
                let n = self.name()?;
                if !self.eat(',') {
                    return no("範囲の書き方");
                }
                let a = self.sum()?;
                if !self.eat(',') {
                    return no("範囲の書き方");
                }
                let b = self.sum()?;
                self.need(')')?;
                let body = self.bind(&n, |s| s.body())?;
                let mut again = false;
                body.each(&mut |e| again |= matches!(e, Ex::Folded(_, m, ..) if *m == n));
                if again {
                    return no("同じ文字の和が続く切れ目");
                }
                Ok(Ex::Folded(f, n, Box::new(a), Box::new(b), Box::new(body)))
            }
            "sumset" | "prodset" => {
                let f = if c == "sumset" { Fold::Sum } else { Fold::Prod };
                self.need('(')?;
                let mut v = vec![];
                if self.eat('(') {
                    while !self.eat(')') {
                        v.push(self.name()?);
                        self.eat(',');
                    }
                } else {
                    v.push(self.name()?);
                }
                self.need(';')?;
                let n = self.bound.len();
                self.bound.extend(v.clone());
                let c = self.logic()?;
                self.need(')')?;
                let body = self.body()?;
                self.bound.truncate(n);
                Ok(Ex::Over(f, v, Box::new(c), Box::new(body)))
            }
            "intset" => {
                self.need('(')?;
                self.need('(')?;
                let z = self.name()?;
                self.need(')')?;
                self.need(',')?;
                self.bound.push(z.clone());
                let c = self.logic()?;
                if !(self.eat(';') && self.t.get(self.k) == Some(&Tok::Name("d_z".into()))) {
                    return no("領域の積分");
                }
                self.k += 1;
                self.need(')')?;
                let body = self.body()?;
                self.bound.pop();
                Ok(Ex::Circle(z, Box::new(c), Box::new(body)))
            }
            "diff" => {
                self.need('(')?;
                let n = self.name()?;
                if matches!(n.as_str(), "i" | "j" | "k" | "l" | "m") {
                    return no("添字での微分");
                }
                let mut k = 1;
                if self.eat(',') {
                    let Some(Tok::Num(d)) = self.t.get(self.k).cloned() else { return no("階数が文字の微分") };
                    self.k += 1;
                    k = d as usize;
                }
                self.need(')')?;
                let body = self.bind(&n, |s| s.body())?;
                Ok(Ex::Diff(n, k, Box::new(body)))
            }
            "res" => {
                self.need('(')?;
                let n = self.name()?;
                self.need(',')?;
                let a = self.sum()?;
                self.need(')')?;
                let body = self.bind(&n, |s| s.body())?;
                Ok(Ex::Res(n, Box::new(a), Box::new(body)))
            }
            "grad" | "div" | "rot" | "lap" => {
                let k = ["grad", "div", "rot", "lap"].into_iter().find(|k| *k == c).unwrap();
                // ∇fg は 2 通りに読める: かっこか、1 つの名前だけ
                let body = if self.sym('(') {
                    let mut a = self.args()?;
                    if a.len() != 1 {
                        return no("∇ の引数");
                    }
                    a.pop().unwrap()
                } else {
                    self.power()?
                };
                if matches!(self.t.get(self.k), Some(Tok::Name(_))) || self.sym('(') {
                    return no("∇ の掛かる所の切れ目");
                }
                Ok(Ex::Nabla(k, Box::new(body)))
            }
            "lim" | "toward" => {
                self.need('(')?;
                let n = self.name()?;
                self.need(',')?;
                let a = self.sum()?;
                let side = if self.eat(',') {
                    match self.t.get(self.k).cloned() {
                        Some(Tok::Sym('+')) => 1,
                        Some(Tok::Sym('-')) => -1,
                        _ => return no("極限の側"),
                    }
                } else {
                    0
                };
                self.k += (side != 0) as usize;
                self.need(')')?;
                let body = self.bind(&n, |s| s.body())?;
                Ok(Ex::Lim(n, Box::new(a), side, Box::new(body)))
            }
            "max" | "min" | "sup" | "inf" => {
                self.need('(')?;
                let n = self.name()?;
                let dom = if self.eat(',') {
                    let a = self.sum()?;
                    self.need(',')?;
                    let b = self.sum()?;
                    Ex::Interval(true, Box::new(a), Box::new(b), true)
                } else if self.eat('∈') {
                    self.set()?
                } else {
                    return no("最大・最小の範囲");
                };
                self.need(')')?;
                let body = self.bind(&n, |s| s.body())?;
                Ok(Ex::Best(c == "max" || c == "sup", n, Box::new(dom), Box::new(body)))
            }
            "cases" => {
                self.need('(')?;
                let mut v = vec![];
                loop {
                    let e = self.set()?;
                    let c = if self.eat(',') { Some(self.logic()?) } else { None };
                    v.push((e, c));
                    if self.eat(')') {
                        break;
                    }
                    self.need(';')?;
                }
                Ok(Ex::Cases(v))
            }
            "det" | "tr" | "rank" | "norm" => {
                let f = match c {
                    "det" => "det",
                    "tr" => "tr",
                    "rank" => "rank",
                    _ => "norm",
                };
                if self.sym('(') {
                    let mut a = self.args()?;
                    if a.len() != 1 {
                        return no("命令の引数の数");
                    }
                    if self.sym('^') && f != "norm" {
                        return no("命令の後ろの冪");
                    }
                    // @tr (A)B は tr(A)·B か tr(AB) か
                    return Ok(Ex::Fun(f, vec![a.pop().unwrap()]));
                }
                let a = self.power()?;
                if matches!(self.t.get(self.k), Some(Tok::Name(n)) if n.chars().next().is_some_and(char::is_uppercase)) || self.sym('⟦') {
                    return no("命令の引数の切れ目");
                }
                Ok(Ex::Fun(f, vec![a]))
            }
            "logbase" => {
                let b = self.args()?;
                let [b] = &b[..] else { return no("対数の底") };
                if self.eat('^') {
                    let p = self.postfix()?;
                    let a = self.argument()?;
                    return Ok(Ex::Pow(Box::new(Ex::Fun("logbase", vec![b.clone(), a])), Box::new(p)));
                }
                let a = self.argument()?;
                Ok(Ex::Fun("logbase", vec![b.clone(), a]))
            }
            _ => no(format!("命令 @{c}")),
        }
    }
}

/// 真偽になる式か
pub fn truth(e: &Ex) -> bool {
    matches!(e, Ex::Chain(..) | Ex::Not(_) | Ex::And(..) | Ex::Or(..) | Ex::Imp(..) | Ex::Iff(..) | Ex::Quant(..))
}

impl Ex {
    /// 束縛していない文字 n を x に置き替える
    pub fn put(&self, n: &str, x: &Ex) -> Ex {
        let b = |e: &B| Box::new(e.put(n, x));
        let v = |v: &[Ex]| v.iter().map(|e| e.put(n, x)).collect::<Vec<_>>();
        match self {
            Ex::Var(m) if m == n => x.clone(),
            Ex::Num(_) | Ex::Inf | Ex::Var(_) | Ex::Base(_) => self.clone(),
            Ex::Sub(m, s, t) => {
                let s = v(s);
                let t = if let [Ex::Num(k)] = s[..] { format!("{k}") } else { t.clone() };
                Ex::Sub(m.clone(), s, t)
            }
            Ex::Call(f, p, a) => Ex::Call(f.clone(), *p, v(a)),
            Ex::Fun(f, a) => Ex::Fun(f, v(a)),
            Ex::Tuple(a) => Ex::Tuple(v(a)),
            Ex::Set(a) => Ex::Set(v(a)),
            Ex::Neg(a) => Ex::Neg(b(a)),
            Ex::Fact(a) => Ex::Fact(b(a)),
            Ex::Not(a) => Ex::Not(b(a)),
            Ex::Add(p, q) => Ex::Add(b(p), b(q)),
            Ex::Take(p, q) => Ex::Take(b(p), b(q)),
            Ex::Mul(p, q) => Ex::Mul(b(p), b(q)),
            Ex::Dot(p, q) => Ex::Dot(b(p), b(q)),
            Ex::Cross(p, q) => Ex::Cross(b(p), b(q)),
            Ex::Div(p, q) => Ex::Div(b(p), b(q)),
            Ex::Pow(p, q) => Ex::Pow(b(p), b(q)),
            Ex::Chain(a, r) => Ex::Chain(b(a), r.iter().map(|(r, e)| (*r, e.put(n, x))).collect()),
            Ex::Folded(f, m, p, q, e) if m != n => Ex::Folded(*f, m.clone(), b(p), b(q), b(e)),
            // ほかの形は置き替えない（呼ぶ側は、残っていれば断る）
            _ => self.clone(),
        }
    }
    pub fn each<'a>(&'a self, f: &mut impl FnMut(&'a Ex)) {
        f(self);
        match self {
            Ex::Num(_) | Ex::Inf | Ex::Var(_) | Ex::Base(_) => {}
            Ex::Sub(_, v, _) | Ex::Call(_, _, v) | Ex::Partial(_, _, v) | Ex::Fun(_, v) | Ex::Tuple(v) | Ex::Set(v) => v.iter().for_each(|e| e.each(f)),
            Ex::Neg(a) | Ex::Fact(a) | Ex::Not(a) | Ex::Diff(_, _, a) | Ex::Nabla(_, a) => a.each(f),
            Ex::Add(a, b) | Ex::Take(a, b) | Ex::Mul(a, b) | Ex::Dot(a, b) | Ex::Cross(a, b) | Ex::Div(a, b) | Ex::Pow(a, b) | Ex::And(a, b) | Ex::Or(a, b) | Ex::Imp(a, b) | Ex::Iff(a, b) | Ex::Such(a, b) | Ex::Cup(a, b) | Ex::Cap(a, b) | Ex::Minus(a, b) | Ex::Mats(a, b, _) | Ex::Interval(_, a, b, _) | Ex::Over(_, _, a, b) | Ex::Circle(_, a, b) | Ex::Res(_, a, b) | Ex::Lim(_, a, _, b) | Ex::Best(_, _, a, b) => {
                a.each(f);
                b.each(f);
            }
            Ex::Mat(r) => r.iter().flatten().for_each(|e| e.each(f)),
            Ex::Cases(v) => v.iter().for_each(|(e, c)| {
                e.each(f);
                if let Some(c) = c {
                    c.each(f);
                }
            }),
            Ex::Folded(_, _, a, b, c) => {
                a.each(f);
                b.each(f);
                c.each(f);
            }
            Ex::Chain(a, v) => {
                a.each(f);
                v.iter().for_each(|(_, e)| e.each(f));
            }
            Ex::Quant(_, _, d, b) => {
                if let Some(d) = d {
                    d.each(f);
                }
                b.each(f);
            }
        }
    }
    pub fn mentions(&self, n: &str) -> bool {
        let mut y = false;
        self.each(&mut |e| y |= matches!(e, Ex::Var(v) | Ex::Call(v, ..) | Ex::Partial(v, ..) | Ex::Sub(v, ..) if v == n));
        y
    }
}
