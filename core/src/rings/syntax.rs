//! 有限の環の行の文を読む（字句と構文木）。式・集合・文を 1 つの木にし、丸括弧が数の括弧かイデアルかは、値を計算するときに相手で決める。

use crate::views::unwritten;

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Node {
    Num(i128),
    Name(String),
    /// ℕ・ℤ・ℚ・ℝ・ℂ
    Board(char),
    /// 丸括弧。中が 2 つ以上なら、組か、イデアルの生成元の並び
    Paren(Vec<Node>),
    /// $\{a,b\}$
    List(Vec<Node>),
    /// $\{h\mid c\}$
    Build(Box<Node>, Vec<Node>),
    /// $[a]$
    Class(Box<Node>),
    Neg(Box<Node>),
    /// `+`・`-`・`*`・`/`・`×`・`∪`・`∩`・`∖`・`△`。`juxt` は並べただけの積
    Op { op: char, a: Box<Node>, b: Box<Node>, juxt: bool },
    Pow(Box<Node>, Box<Node>),
    /// $R^\times$
    Units(Box<Node>),
    /// $M[4]$
    Index(Box<Node>, Box<Node>),
    /// `abs`・`sqrt`・`conj`・`Spec`・`Max`・`ideals`・`ord`・`N`・`Tr`・`gcd`・`diff`（$f'$）
    Call(&'static str, Box<Node>),
    /// $\mathbb Z/n\mathbb Z$
    Mod(Box<Node>),
    /// $\mathbb F_p$
    Field(Box<Node>),
    /// ∀（`true`）・∃（`false`）・∃!
    Quant { sign: Sign, vars: Vec<String>, over: Box<Node>, body: Box<Node> },
    /// $\sum_{x\in K}$・$\prod_{x\in K^\times}$（条件の並びと、中身）
    Fold { sum: bool, vars: Vec<String>, conds: Vec<Node>, body: Box<Node> },
    Not(Box<Node>),
    Logic(char, Box<Node>, Box<Node>),
    Rel(Vec<Node>, Vec<char>),
    /// 言葉の述語 $I$ は $R$ の素イデアル（相手の文があれば）
    Said(Box<Node>, Option<Box<Node>>, &'static str),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sign {
    All,
    Some,
    One,
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(i128),
    Name(String),
    Word(&'static str),
    Sym(char),
}

/// 言葉の述語（長いものから）
pub(super) const SAID: [&str; 11] = ["自由加群", "素イデアル", "極大イデアル", "イデアル", "べき零元", "べき等元", "零因子", "整域", "既約", "単元", "体"];
const CALLS: [(&str, &str); 10] = [("gcd", "gcd"),("sqrt(", "sqrt"), ("abs(", "abs"), ("conj(", "conj"), ("{Spec}", "Spec"), ("{Max}", "Max"), ("{ideals}", "ideals"), ("{ord}", "ord"), ("{norm}", "N"), ("{trace}", "Tr")];
const MARKS: [(&str, &str); 8] = [("@diff(", "along"),("@sumset(", "sumset"), ("@prodset(", "prodset"), ("@gauss(", "gauss"), ("@fracpart(", "one"), ("@forall(", "forall"), ("@exists(", "exists"), ("@unique(", "unique")];
const RELATIONS: [char; 16] = ['=', '≠', '∈', '∉', '⊆', '⊂', '⊊', '⊈', '⊄', '⊇', '⊃', '<', '>', '≤', '≥', '⊴'];

/// 元の名前に使うギリシャ文字のうち、計算エンジンの文で波括弧の付かないもの（π は円周率）
const GREEK: [&str; 11] = ["theta", "sigma", "omega", "rho", "tau", "phi", "psi", "chi", "eta", "mu", "nu"];

/// `text` の頭がギリシャ文字の名前なら、その名前
pub(super) fn greek(text: &str) -> Option<&'static str> {
    GREEK.into_iter().find(|g| text.strip_prefix(g).is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_alphabetic() || c == '_')))
}

/// 字句と、文の中の位置
fn tokens(text: &str) -> Option<Vec<(Tok, usize)>> {
    let mut out = Vec::new();
    let mut at = 0;
    while at < text.len() {
        let rest = &text[at..];
        let c = rest.chars().next()?;
        let from = at;
        if c.is_whitespace() {
            at += c.len_utf8();
            continue;
        }
        if let Some((w, n)) = MARKS.iter().find(|w| rest.starts_with(w.0)) {
            out.push((Tok::Word(n), from));
            at += w.len() - 1;
            continue;
        }
        if let Some((w, n)) = CALLS.iter().find(|w| rest.starts_with(w.0)) {
            out.push((Tok::Word(n), from));
            at += w.trim_end_matches('(').len();
            continue;
        }
        if rest.starts_with("{vec_F}_") {
            out.push((Tok::Word("F"), from));
            at += "{vec_F}_".len();
            // 𝔽_p[t] の p は、ここで 1 つの数か括弧
            continue;
        }
        if c.is_ascii_digit() {
            let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
            if rest[end..].starts_with('.') {
                return None;
            }
            out.push((Tok::Num(rest[..end].parse().ok()?), from));
            at += end;
            continue;
        }
        if c == '@' {
            return None;
        }
        // 波括弧の付かないギリシャ文字 theta（画面の \theta は、文では theta）
        if let Some(g) = greek(rest) {
            out.push((Tok::Name(g.into()), from));
            at += g.len();
            continue;
        }
        if c == '{' || c.is_ascii_alphabetic() || ('α'..='ω').contains(&c) {
            let mut end = if c == '{' { rest.find('}')? + 1 } else { c.len_utf8() };
            if let Some(sub) = rest[end..].strip_prefix('_') {
                let digits = sub.find(|c: char| !c.is_ascii_digit()).unwrap_or(sub.len());
                if digits == 0 {
                    return None;
                }
                end += 1 + digits;
            }
            out.push((Tok::Name(unwritten(&rest[..end])), from));
            at += end;
            continue;
        }
        let c = match c {
            '<' if rest.starts_with("<=") => { at += 1; '≤' }
            '>' if rest.starts_with(">=") => { at += 1; '≥' }
            '−' => '-',
            c => c,
        };
        out.push((Tok::Sym(c), from));
        at += text[at..].chars().next()?.len_utf8();
    }
    Some(out)
}

struct Reader<'a> {
    text: &'a str,
    toks: Vec<(Tok, usize)>,
    at: usize,
    /// いちばん近い `a∈S` の S。範囲を略した ∃b は、その環（$R^\times$ なら $R$）を動く
    near: Option<Node>,
}

/// 文の全体を読む。ここの書き方でなければ None
pub(super) fn parse(text: &str) -> Option<Node> {
    let mut r = Reader { text, toks: tokens(text)?, at: 0, near: None };
    let n = r.statement()?;
    (r.at == r.toks.len()).then_some(n)
}

fn op(op: char, a: Node, b: Node, juxt: bool) -> Node {
    Node::Op { op, a: Box::new(a), b: Box::new(b), juxt }
}

impl Reader<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.at).map(|t| &t.0)
    }

    fn sym(&self) -> Option<char> {
        if let Some(Tok::Sym(c)) = self.peek() { Some(*c) } else { None }
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.sym() == Some(c);
        self.at += usize::from(hit);
        hit
    }

    fn statement(&mut self) -> Option<Node> {
        let mut a = self.implied()?;
        while self.eat('⇔') {
            a = Node::Logic('⇔', Box::new(a), Box::new(self.implied()?));
        }
        Some(a)
    }

    fn implied(&mut self) -> Option<Node> {
        let a = self.either()?;
        if self.eat('⇒') {
            return Some(Node::Logic('⇒', Box::new(a), Box::new(self.implied()?)));
        }
        Some(a)
    }

    fn either(&mut self) -> Option<Node> {
        let mut a = self.both()?;
        while self.eat('∨') {
            a = Node::Logic('∨', Box::new(a), Box::new(self.both()?));
        }
        Some(a)
    }

    fn both(&mut self) -> Option<Node> {
        let mut a = self.single()?;
        while self.eat('∧') {
            a = Node::Logic('∧', Box::new(a), Box::new(self.single()?));
        }
        Some(a)
    }

    fn single(&mut self) -> Option<Node> {
        if self.eat('¬') {
            return Some(Node::Not(Box::new(self.single()?)));
        }
        let sign = match self.peek() {
            Some(Tok::Word("forall")) => Sign::All,
            Some(Tok::Word("exists")) => Sign::Some,
            Some(Tok::Word("unique")) => Sign::One,
            _ => return self.related(),
        };
        self.at += 1;
        if !self.eat('(') {
            return None;
        }
        let pair = self.eat('(');
        let mut vars = Vec::new();
        loop {
            let Some(Tok::Name(v)) = self.peek().cloned() else { return None };
            vars.push(v);
            self.at += 1;
            if !self.eat(',') {
                break;
            }
        }
        if pair && !self.eat(')') {
            return None;
        }
        let over = if self.eat('∈') { self.sets()? } else { self.near.clone().filter(|_| !pair)? };
        self.near = Some(match &over {
            Node::Units(r) => (**r).clone(),
            r => r.clone(),
        });
        if !self.eat(')') {
            return None;
        }
        // 組 (x,y)∈S は、組のまま動かす
        let vars = if pair { vec![format!("({})", vars.join(","))] } else { vars };
        let body = self.statement()?;
        Some(Node::Quant { sign, vars, over: Box::new(over), body: Box::new(body) })
    }

    fn related(&mut self) -> Option<Node> {
        let first = self.sets()?;
        if self.eat('は') {
            return self.said(first);
        }
        let (mut sides, mut signs) = (vec![first], Vec::new());
        while let Some(c) = self.sym().filter(|c| RELATIONS.contains(c)) {
            self.at += 1;
            signs.push(c);
            sides.push(self.sets()?);
        }
        if let ([Node::Name(_), s], ['∈']) = (sides.as_slice(), signs.as_slice()) {
            self.near = Some(match s {
                Node::Units(r) => (**r).clone(),
                r => r.clone(),
            });
        }
        Some(if signs.is_empty() { sides.pop()? } else { Node::Rel(sides, signs) })
    }

    /// `… は R の素イデアル`・`… は体`
    fn said(&mut self, of: Node) -> Option<Node> {
        let from = self.toks.get(self.at)?.1;
        let mut end = self.text.len();
        let mut depth = 0;
        let mut stop = self.toks.len();
        for k in self.at..self.toks.len() {
            let (Tok::Sym(c), p) = &self.toks[k] else { continue };
            if depth == 0 && matches!(c, ')' | '⦄' | '∧' | '∨' | '⇒' | '⇔' | ',') {
                (end, stop) = (*p, k);
                break;
            }
            depth += i32::from(matches!(c, '(' | '⦃' | '[')) - i32::from(matches!(c, ')' | '⦄' | ']'));
        }
        self.at = stop;
        let raw = self.text[from..end].trim().trim_end_matches("である").trim_end_matches("です").trim();
        let word = SAID.iter().find(|w| raw.ends_with(*w))?;
        let head = raw[..raw.len() - word.len()].trim();
        if head.is_empty() {
            return Some(Node::Said(Box::new(of), None, word));
        }
        let place = ["の", "で", "上", "の中で"].iter().find_map(|w| head.strip_suffix(w))?;
        Some(Node::Said(Box::new(of), Some(Box::new(parse(place)?)), word))
    }

    fn sets(&mut self) -> Option<Node> {
        let mut a = self.meets()?;
        while let Some(c) = self.sym().filter(|c| matches!(c, '∪' | '∖' | '△')) {
            self.at += 1;
            a = op(c, a, self.meets()?, false);
        }
        Some(a)
    }

    fn meets(&mut self) -> Option<Node> {
        let mut a = self.crossed()?;
        while self.eat('∩') {
            a = op('∩', a, self.crossed()?, false);
        }
        Some(a)
    }

    fn crossed(&mut self) -> Option<Node> {
        let mut a = self.sum()?;
        while self.eat('×') {
            a = op('×', a, self.sum()?, false);
        }
        Some(a)
    }

    fn sum(&mut self) -> Option<Node> {
        let mut a = if self.eat('-') { Node::Neg(Box::new(self.product()?)) } else { self.product()? };
        while let Some(c) = self.sym().filter(|c| matches!(c, '+' | '-')) {
            self.at += 1;
            a = op(c, a, self.product()?, false);
        }
        Some(a)
    }

    fn starts(&self) -> bool {
        match self.peek() {
            Some(Tok::Num(_) | Tok::Name(_)) => true,
            Some(Tok::Word(w)) => !matches!(*w, "forall" | "exists" | "unique"),
            Some(Tok::Sym(c)) => matches!(c, '(' | '⦃' | '[' | 'ℕ' | 'ℤ' | 'ℚ' | 'ℝ' | 'ℂ' | '∅'),
            None => false,
        }
    }

    fn product(&mut self) -> Option<Node> {
        let mut a = self.factor()?;
        loop {
            // 余り a%%b
            if self.sym() == Some('%') && matches!(self.toks.get(self.at + 1), Some((Tok::Sym('%'), _))) {
                self.at += 2;
                a = op('%', a, self.factor()?, false);
            } else if let Some(c) = self.sym().filter(|c| matches!(c, '*' | '/')) {
                self.at += 1;
                let mut b = self.factor()?;
                // M/4M・R/aR の割る側は、大文字の名前までの 1 つの積
                let upper = |n: Option<&Tok>| matches!(n, Some(Tok::Name(m)) if m.starts_with(char::is_uppercase));
                if c == '/' && matches!(&a, Node::Name(m) if m.starts_with(char::is_uppercase)) && matches!(&b, Node::Num(_) | Node::Name(_)) && upper(self.peek()) {
                    b = op('*', b, self.factor()?, true);
                }
                a = op(c, a, b, false);
            } else if self.starts() {
                a = op('*', a, self.factor()?, true);
            } else {
                return Some(a);
            }
        }
    }

    fn factor(&mut self) -> Option<Node> {
        let mut a = self.primary()?;
        loop {
            if self.eat('^') {
                if !self.eat('(') {
                    a = Node::Pow(Box::new(a), Box::new(self.primary()?));
                    continue;
                }
                if self.eat('×') {
                    a = Node::Units(Box::new(a));
                } else {
                    a = Node::Pow(Box::new(a), Box::new(self.sum()?));
                }
                if !self.eat(')') {
                    return None;
                }
            } else if self.eat('\'') {
                a = Node::Call("diff", Box::new(a));
            } else if self.sym() == Some('[') && matches!(a, Node::Name(_) | Node::Mod(_)) {
                self.at += 1;
                a = Node::Index(Box::new(a), Box::new(self.sum()?));
                if !self.eat(']') {
                    return None;
                }
            } else {
                return Some(a);
            }
        }
    }

    /// 括弧の中の、カンマで分けた文（開く括弧は読んだ後）
    fn items(&mut self, close: char) -> Option<Vec<Node>> {
        let mut out = vec![self.statement()?];
        while self.eat(',') {
            out.push(self.statement()?);
        }
        self.eat(close).then_some(out)
    }

    fn primary(&mut self) -> Option<Node> {
        let t = self.peek()?.clone();
        self.at += 1;
        Some(match t {
            Tok::Num(v) => Node::Num(v),
            Tok::Name(n) => Node::Name(n),
            Tok::Word("gauss") => {
                self.eat('(');
                Node::Class(Box::new(self.items(')')?.pop()?))
            }
            // 保存した行の 1 要素の集合 {0}
            Tok::Word("one") => {
                self.eat('(');
                Node::List(self.items(')')?)
            }
            // d/dx の後ろの積
            Tok::Word("along") => {
                self.eat('(');
                let by = self.items(')')?.pop()?;
                op('∂', by, self.product()?, false)
            }
            Tok::Word("F") => match self.peek()?.clone() {
                Tok::Num(p) => {
                    self.at += 1;
                    Node::Field(Box::new(Node::Num(p)))
                }
                Tok::Sym('(') => {
                    self.at += 1;
                    Node::Field(Box::new(self.items(')')?.pop()?))
                }
                Tok::Name(n) => {
                    self.at += 1;
                    Node::Field(Box::new(Node::Name(n)))
                }
                _ => return None,
            },
            Tok::Word(w @ ("sumset" | "prodset")) => {
                if !self.eat('(') {
                    return None;
                }
                let mut vars = Vec::new();
                let pair = self.eat('(');
                loop {
                    let Some(Tok::Name(v)) = self.peek().cloned() else { return None };
                    vars.push(v);
                    self.at += 1;
                    if !self.eat(',') {
                        break;
                    }
                }
                if pair && !self.eat(')') || !self.eat(';') {
                    return None;
                }
                let conds = self.items(')')?;
                Node::Fold { sum: w == "sumset", vars, conds, body: Box::new(self.product()?) }
            }
            Tok::Word(w) if !matches!(w, "forall" | "exists" | "unique") => Node::Call(w, Box::new(if self.sym() == Some('(') { self.primary()? } else { self.factor()? })),
            Tok::Sym('(') => Node::Paren(self.items(')')?),
            Tok::Sym('[') => {
                let mut v = self.items(']')?;
                if v.len() != 1 {
                    return None;
                }
                Node::Class(Box::new(v.pop()?))
            }
            Tok::Sym('∅') => Node::List(Vec::new()),
            Tok::Sym('⦃') => {
                if self.eat('⦄') {
                    return Some(Node::List(Vec::new()));
                }
                let mut head = vec![self.statement()?];
                while self.eat(',') {
                    head.push(self.statement()?);
                }
                if self.eat('∣') {
                    let cond = self.items('⦄')?;
                    if head.len() != 1 {
                        return None;
                    }
                    Node::Build(Box::new(head.pop()?), cond)
                } else if self.eat('⦄') {
                    Node::List(head)
                } else {
                    return None;
                }
            }
            Tok::Sym('ℤ') if self.sym() == Some('/') => {
                let back = self.at;
                self.at += 1;
                let n = match self.peek() {
                    Some(Tok::Num(_) | Tok::Name(_) | Tok::Sym('(')) => self.primary()?,
                    _ => { self.at = back; return Some(Node::Board('ℤ')); }
                };
                if self.eat('ℤ') {
                    Node::Mod(Box::new(n))
                } else {
                    self.at = back;
                    Node::Board('ℤ')
                }
            }
            Tok::Sym(c @ ('ℕ' | 'ℤ' | 'ℚ' | 'ℝ' | 'ℂ')) => Node::Board(c),
            _ => return None,
        })
    }
}

impl Node {
    /// 文の中の名前の全部
    pub fn names(&self, out: &mut Vec<String>) {
        match self {
            Node::Name(n) => {
                if !out.contains(n) {
                    out.push(n.clone());
                }
            }
            Node::Num(_) | Node::Board(_) => {}
            Node::Paren(v) | Node::List(v) | Node::Rel(v, _) => v.iter().for_each(|n| n.names(out)),
            Node::Build(h, c) => {
                h.names(out);
                c.iter().for_each(|n| n.names(out));
            }
            Node::Class(a) | Node::Neg(a) | Node::Units(a) | Node::Call(_, a) | Node::Mod(a) | Node::Field(a) | Node::Not(a) => a.names(out),
            Node::Op { a, b, .. } | Node::Pow(a, b) | Node::Index(a, b) | Node::Logic(_, a, b) => {
                a.names(out);
                b.names(out);
            }
            Node::Quant { over, body, .. } => {
                over.names(out);
                body.names(out);
            }
            Node::Fold { conds, body, .. } => {
                conds.iter().for_each(|n| n.names(out));
                body.names(out);
            }
            Node::Said(a, b, _) => {
                a.names(out);
                b.iter().for_each(|b| b.names(out));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_forms_of_the_page() {
        for ok in [
            "⦃x∣(x∈{vec_F}_5)∧(x^(2)=4)⦄", "⦃(x,y)∣((x,y)∈{vec_F}_5^(2))∧(y^(2)=x^(3)+x+1)⦄", "K= {vec_F}_2 @gauss(t) /(t^(2)+t+1)", "@forall(a∈R^(×)) a^(-1)a=1",
            "⦃I∣I⊴R⦄", "⦃I∣I は R のイデアル⦄", "R/I は体", "ℤ/12ℤは整域", "M[2]∪M[3]", "(4)∩(6)=(0)", "sqrt(I)= ⦃a∣(a∈R)∧(@exists(n∈ℕ) a^(n)∈I)⦄", "{Spec} R",
            "@forall(a∈{vec_F}_5) @forall(b∈{vec_F}_5) b≠0⇒((a)/(b))b=a", "⦃(x,y)∣x,y∈ {vec_F}_5, y^(2)=x^(3)+1⦄", "abs({vec_F}_(p))", "t^(2)+1 は {vec_F}_3 @gauss(t) で既約",
        ] {
            assert!(parse(ok).is_some(), "{ok}");
        }
        for no in ["@span((1,2))", "1.5", "⟦1,2;3,4⟧", "a b)", "x=", "f は連続"] {
            assert!(parse(no).is_none(), "{no}");
        }
    }
}
