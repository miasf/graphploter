//! 添字の式と、座標によらない記法の読み手。エンジンの文（`latexToText` の出力）を [`Node`] にする。
//!
//! 添字の並び `_(ijkl)` は 1 字ずつの番号と読む（式の読み手は `li` を対数積分と読むので、字句から自分で分ける）。
//! 読めない字が 1 つでもあれば None（今までの道に任せる）

/// 番号 1 つ: 名前（数字は `#場所.値`）と、上付きか（δ の番号は上下どちらの役もする）
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Slot {
    pub name: String,
    pub up: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Link {
    Near,
    Dot,
    Wedge,
    Tensor,
    Cross,
    Over,
}

/// 後ろの式 1 つに掛かる演算
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Op {
    Partial(Slot),
    Nabla(Slot),
    Along(Box<Node>),
    Lie(Box<Node>),
    Inside(Box<Node>),
    D,
    Star,
    Pull(Box<Node>),
    Div,
    Rot,
    Grad,
    Lap,
    Tr,
    Det,
    Abs,
    Sqrt,
    Ln,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum Node {
    Num(i64, i64),
    Sym(String, Vec<Slot>),
    Delta(Slot, Slot),
    Add(Vec<(bool, Node)>),
    /// 掛け合わせの並び。1 つ目のつなぎは使わない
    Term(Vec<(Link, Node)>),
    Pow(Box<Node>, Box<Node>),
    Turned(Box<Node>),
    Pre(Op, Box<Node>),
    /// 相手の書いていない演算
    Bare(Op),
    Bracket(Box<Node>, Box<Node>),
    Call(Box<Node>, Vec<Node>),
    Inner(Box<Node>, Box<Node>),
    After(Box<Node>, Box<Node>),
    Sum(String, Option<usize>, Box<Node>),
    Part(Box<Node>, Vec<Slot>),
    /// 形式の積分: 範囲の名前・境界か
    Int(String, bool, Box<Node>),
    Degree(Box<Node>),
    /// 正方の表（行列式の中身だけ）: 大きさと升
    Table(usize, Vec<Node>),
    /// $\sin$・$e^{\cdot}$ など
    Func(String, Box<Node>),
}

#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Name(String),
    Num(i64, i64),
    Op(String),
    Low(String),
    High(String),
    Sym(char),
}

const GREEK: [&str; 26] = [
    "alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "theta", "eta", "iota", "kappa", "lambda", "mu", "nu", "xi", "rho", "sigma", "tau", "upsilon", "varphi", "phi", "chi", "psi", "omega", "pi", "Gamma",
];
const WORDS: [&str; 5] = ["sqrt", "abs", "ln", "log", "dirac"];
/// 読まない関数の名前（字の並びを掛け算と読まないため）
const OTHERS: [&str; 8] = ["arcsin", "arccos", "arctan", "arsinh", "min", "max", "mod", "gcd"];
/// 座標の決まった一覧でだけ読む関数
const FUNCTIONS: [&str; 11] = ["sin", "cos", "tan", "cot", "sec", "csc", "exp", "sinh", "cosh", "tanh", "coth"];

pub(super) fn greek(n: &str) -> bool {
    GREEK.contains(&n)
}

fn matching(c: &[char], from: usize) -> Option<usize> {
    let mut depth = 0;
    for (k, x) in c.iter().enumerate().skip(from) {
        match x {
            '(' | '[' | '{' | '⟦' | '⦃' => depth += 1,
            ')' | ']' | '}' | '⟧' | '⦄' => {
                depth -= 1;
                if depth == 0 {
                    return Some(k);
                }
            }
            _ => {}
        }
    }
    None
}

fn tokens(text: &str) -> Option<Vec<Tok>> {
    let c: Vec<char> = text.chars().collect();
    let (mut k, mut out) = (0, Vec::new());
    while k < c.len() {
        let x = c[k];
        if x.is_whitespace() {
            k += 1;
        } else if x == '{' {
            let e = matching(&c, k)?;
            out.push(Tok::Name(c[k + 1..e].iter().collect()));
            k = e + 1;
        } else if x == '@' {
            let e = (k + 1..c.len()).find(|j| !c[*j].is_ascii_alphabetic()).unwrap_or(c.len());
            out.push(Tok::Op(c[k + 1..e].iter().collect()));
            k = e;
        } else if x.is_ascii_digit() {
            let e = (k..c.len()).find(|j| !c[*j].is_ascii_digit()).unwrap_or(c.len());
            if c.get(e) == Some(&'.') {
                return None;
            }
            out.push(Tok::Num(c[k..e].iter().collect::<String>().parse().ok()?, 1));
            k = e;
        } else if x == '_' || x == '^' {
            let inside = if c.get(k + 1) == Some(&'(') {
                let e = matching(&c, k + 1)?;
                let t: String = c[k + 2..e].iter().collect();
                k = e + 1;
                t
            } else {
                let e = (k + 1..c.len()).find(|j| !c[*j].is_ascii_digit()).unwrap_or(c.len());
                let t: String = c[k + 1..e].iter().collect();
                k = e;
                t
            };
            if inside.trim().is_empty() {
                return None;
            }
            out.push(if x == '_' { Tok::Low(inside) } else { Tok::High(inside) });
        } else if x.is_ascii_alphabetic() {
            let e = (k..c.len()).find(|j| !c[*j].is_ascii_alphabetic()).unwrap_or(c.len());
            let run: String = c[k..e].iter().collect();
            if OTHERS.iter().any(|w| run.contains(w)) {
                return None;
            }
            let word = WORDS.iter().chain(&GREEK).chain(&FUNCTIONS).filter(|w| run.starts_with(**w)).max_by_key(|w| w.len());
            let n = word.map_or(1, |w| w.len());
            out.push(Tok::Name(run[..n].to_string()));
            k += n;
        } else {
            out.push(Tok::Sym(x));
            k += 1;
        }
    }
    Some(out)
}

/// 番号の並びの 1 区切り
#[derive(Clone, Debug)]
struct Labels {
    slots: Vec<String>,
    /// 対称化（偽）・反対称化（真）する範囲
    groups: Vec<(bool, usize, usize)>,
    /// `,k`（真なら `;k`）の微分の番号
    derived: Vec<(bool, String)>,
}

fn labels(text: &str, count: &mut usize) -> Option<Labels> {
    let mut out = Labels { slots: Vec::new(), groups: Vec::new(), derived: Vec::new() };
    let c: Vec<char> = text.chars().collect();
    let commas = c.iter().filter(|x| **x == ',').count();
    let mut mark: Option<bool> = None;
    let mut k = 0;
    while k < c.len() {
        let x = c[k];
        let add = |n: String, out: &mut Labels| match mark {
            Some(m) => out.derived.push((m, n)),
            None => out.slots.push(n),
        };
        if x.is_whitespace() {
            k += 1;
        } else if x == ',' || x == ';' {
            mark = Some(x == ';');
            k += 1;
        } else if x == '{' {
            let e = matching(&c, k)?;
            let n: String = c[k + 1..e].iter().collect();
            greek(&n).then_some(())?;
            add(n, &mut out);
            k = e + 1;
        } else if x == '(' || x == '@' {
            let anti = x == '@';
            let at = if anti { k + 6 } else { k };
            (!anti || c[k..].starts_with(&['@', 'g', 'a', 'u', 's', 's', '('])).then_some(())?;
            let e = matching(&c, at)?;
            let within = labels(&c[at + 1..e].iter().collect::<String>(), count)?;
            (within.groups.is_empty() && within.derived.is_empty() && within.slots.len() > 1 && mark.is_none()).then_some(())?;
            out.groups.push((anti, out.slots.len(), out.slots.len() + within.slots.len()));
            out.slots.extend(within.slots);
            k = e + 1;
        } else if x.is_ascii_digit() {
            *count += 1;
            add(format!("#{count}.{x}"), &mut out);
            k += 1;
        } else if x.is_ascii_alphabetic() {
            let rest: String = c[k..].iter().take_while(|x| x.is_ascii_alphabetic()).collect();
            let word = GREEK.iter().filter(|w| rest.starts_with(**w) && **w != "pi").max_by_key(|w| w.len());
            let n = word.map_or(1, |w| w.len());
            k += n;
            let mut name = rest[..n].to_string();
            while matches!(c.get(k), Some('\'' | 'ʹ' | '′')) {
                name.push('\'');
                k += 1;
            }
            add(name, &mut out);
        } else {
            return None;
        }
    }
    // T_(i,j)・C_(n,k) は、番号を区切っただけ（微分の番号は、前に番号が 2 つ以上あるか、場の成分 u_(i,j)）
    if commas > 1 || out.slots.is_empty() && !out.derived.is_empty() {
        return None;
    }
    (!out.slots.is_empty()).then_some(out)
}

struct Reader<'a> {
    t: Vec<Tok>,
    k: usize,
    count: &'a mut usize,
    /// 右肩の数字を、番号と読む名前（ほかの所で上付きの番号を持つ）
    raised: Vec<String>,
    /// 座標の名前（決まった一覧だけ）
    chart: &'a [String],
    /// 計量の 2 次式の中か（`dr` は文字 `∆r`）
    square: bool,
}

impl Reader<'_> {
    fn peek(&self) -> Option<&Tok> {
        self.t.get(self.k)
    }

    fn sym(&self, c: char) -> bool {
        self.peek() == Some(&Tok::Sym(c))
    }

    fn eat(&mut self, c: char) -> Option<()> {
        self.sym(c).then(|| self.k += 1)
    }

    fn sum(&mut self) -> Option<Node> {
        let mut out = Vec::new();
        let mut minus = false;
        if self.sym('+') || self.sym('-') {
            minus = self.sym('-');
            self.k += 1;
        }
        loop {
            out.push((minus, self.term()?));
            if self.sym('+') || self.sym('-') {
                minus = self.sym('-');
                self.k += 1;
            } else {
                break;
            }
        }
        Some(if out.len() == 1 && !out[0].0 { out.remove(0).1 } else { Node::Add(out) })
    }

    fn stops(&self) -> bool {
        match self.peek() {
            None => true,
            Some(Tok::Sym(c)) => matches!(c, ')' | ']' | '⟧' | ';' | ',' | '+' | '-' | '=' | '∧' | '⊗' | '×' | '*' | '·' | '∘' | '/'),
            _ => false,
        }
    }

    fn term(&mut self) -> Option<Node> {
        let mut out = vec![(Link::Near, self.factor()?)];
        loop {
            let link = match self.peek() {
                Some(Tok::Sym('*' | '·')) => Link::Dot,
                Some(Tok::Sym('∧')) => Link::Wedge,
                Some(Tok::Sym('⊗')) => Link::Tensor,
                Some(Tok::Sym('×')) => Link::Cross,
                Some(Tok::Sym('/')) => Link::Over,
                Some(Tok::Sym('∘')) => {
                    self.k += 1;
                    let g = self.factor()?;
                    let f = out.pop()?;
                    out.push((f.0, Node::After(Box::new(f.1), Box::new(g))));
                    continue;
                }
                _ if self.stops() => break,
                _ => {
                    out.push((Link::Near, self.factor()?));
                    continue;
                }
            };
            self.k += 1;
            out.push((link, self.factor()?));
        }
        Some(if out.len() == 1 { out.remove(0).1 } else { Node::Term(out) })
    }

    /// 演算 `op` と、後ろの相手
    fn prefixed(&mut self, op: Op) -> Option<Node> {
        if self.stops() {
            return Some(Node::Bare(op));
        }
        let geometric = matches!(op, Op::D | Op::Lie(_) | Op::Inside(_) | Op::Along(_) | Op::Star | Op::Pull(_));
        // ι_Xω(Y) は (ι_Xω)(Y)
        let x = if geometric { self.chain()? } else { self.factor()? };
        let out = if matches!(x, Node::Bare(_)) { Node::Term(vec![(Link::Near, Node::Bare(op)), (Link::Near, x)]) } else { Node::Pre(op, Box::new(x)) };
        if geometric { self.after(out) } else { Some(out) }
    }

    /// 幾何の演算の相手: 引数の括弧は、演算の結果に掛かる
    fn chain(&mut self) -> Option<Node> {
        if let (Some(Tok::Name(n)), Some(Tok::Sym('('))) = (self.peek().cloned(), self.t.get(self.k + 1)) {
            if !matches!(n.as_str(), "g" | "R" | "Ric" | "d" | "i_X" | "sqrt" | "abs" | "ln" | "log") && !n.starts_with("cal_L") && !n.starts_with("iota") {
                self.k += 1;
                return Some(Node::Sym(n, Vec::new()));
            }
        }
        self.factor()
    }

    fn list(&mut self, close: char) -> Option<Vec<Node>> {
        let mut out = vec![self.sum()?];
        while self.sym(',') {
            self.k += 1;
            out.push(self.sum()?);
        }
        self.eat(close)?;
        Some(out)
    }

    fn inner(&mut self, text: &str) -> Option<Node> {
        let mut r = Reader { t: tokens(text)?, k: 0, count: self.count, raised: self.raised.clone(), chart: self.chart, square: self.square };
        let out = r.sum()?;
        (r.k == r.t.len()).then_some(out)
    }

    /// 分数で書いた偏微分 `((∂v_(i))/(∂x_(j)))`
    fn ratio(&mut self) -> Option<Node> {
        let from = self.k;
        let found = self.ratio_at();
        if found.is_none() {
            self.k = from;
        }
        found
    }

    fn ratio_at(&mut self) -> Option<Node> {
        self.eat('(')?;
        self.eat('(')?;
        self.eat('∂')?;
        let twice = matches!(self.peek(), Some(Tok::High(t)) if t.trim() == "2");
        self.k += usize::from(twice);
        let x = if self.sym(')') { None } else { Some(self.sum()?) };
        self.eat(')')?;
        self.eat('/')?;
        self.eat('(')?;
        let mut by = Vec::new();
        while self.sym('∂') {
            self.k += 1;
            let Some(Tok::Name(n)) = self.peek().cloned() else { return None };
            (n == "x").then_some(())?;
            self.k += 1;
            let ((Some(Tok::Low(t)), up) | (Some(Tok::High(t)), up)) = (self.peek().cloned(), matches!(self.peek(), Some(Tok::High(_)))) else { return None };
            self.k += 1;
            let l = labels(&t, self.count)?;
            (l.slots.len() == 1 && l.derived.is_empty()).then_some(())?;
            // 直交座標の ∂/∂x_i は ∂_i。時空の番号の ∂/∂x_μ だけ ∂^μ
            let name = l.slots[0].clone();
            by.push(Slot { up: !up && greek(&name), name });
        }
        self.eat(')')?;
        self.eat(')')?;
        (by.len() == if twice { 2 } else { 1 }).then_some(())?;
        match x {
            Some(x) => Some(by.into_iter().rev().fold(x, |x, s| Node::Pre(Op::Partial(s), Box::new(x)))),
            None => {
                let s = by.pop().filter(|_| by.is_empty())?;
                self.prefixed(Op::Partial(s))
            }
        }
    }

    fn factor(&mut self) -> Option<Node> {
        let x = self.primary()?;
        self.after(x)
    }

    /// 後ろに付くもの: 引数・番号・累乗・転置
    fn after(&mut self, mut x: Node) -> Option<Node> {
        loop {
            match self.peek().cloned() {
                Some(Tok::Sym('(')) if matches!(&x, Node::Sym(_, s) if s.is_empty()) || matches!(x, Node::Pre(Op::D | Op::Lie(_) | Op::Inside(_) | Op::Along(_) | Op::Pull(_), _)) || self.applied(&x) => {
                    // 数の文字と括弧の積 K(a+b) も同じ字で届く。引数が 1 つなら、評価のときに型で決める
                    self.k += 1;
                    let args = self.list(')')?;
                    x = Node::Call(Box::new(x), args);
                }
                Some(Tok::High(t)) if t.trim() == "T" || t.trim() == "⊤" => {
                    self.k += 1;
                    x = Node::Turned(Box::new(x));
                }
                Some(Tok::High(t)) if t.trim() == "∗" => {
                    self.k += 1;
                    return self.prefixed(Op::Pull(Box::new(x)));
                }
                Some(Tok::High(t)) if !self.index_like(&t, &x) => {
                    self.k += 1;
                    let e = self.inner(&t)?;
                    x = Node::Pow(Box::new(x), Box::new(e));
                }
                Some(Tok::High(_) | Tok::Low(_)) => {
                    let (slots, rest) = self.slots()?;
                    x = match mixed(&x, &slots, &rest) {
                        Some(y) => y,
                        None => rest.wrap(Node::Part(Box::new(x), slots))?,
                    };
                }
                _ => break,
            }
        }
        Some(x)
    }

    /// `(α∧β)(X,Y)`・`(ι_Xω)(Y)`・`ω_x(X)` の括弧が、引数か（中に座標によらない場だけが並ぶ）
    fn applied(&self, x: &Node) -> bool {
        if !matches!(x, Node::Term(_) | Node::Pre(..) | Node::Add(_) | Node::Bracket(..)) || self.k == 0 || !matches!(self.t.get(self.k - 1), Some(Tok::Sym(')' | ']'))) {
            return false;
        }
        let mut k = self.k + 1;
        while let Some(t) = self.t.get(k) {
            match t {
                Tok::Sym(')') => return true,
                Tok::Sym(',') => {}
                Tok::Name(n) if field_letter(n) => {}
                _ => return false,
            }
            k += 1;
        }
        false
    }

    /// 右肩の文字が番号か（累乗でなく）
    fn index_like(&self, t: &str, x: &Node) -> bool {
        let t = t.trim();
        if t.starts_with('-') || t.contains(['+', '-', '*', '/', '(']) && !t.starts_with('(') && !t.contains("@gauss") {
            return false;
        }
        if t.bytes().all(|b| b.is_ascii_digit()) {
            return matches!(x, Node::Sym(n, s) if s.is_empty() && self.raised.contains(n));
        }
        !(matches!(x, Node::Num(..)) || matches!(x, Node::Add(v) if v.iter().all(|(_, n)| matches!(n, Node::Num(..)))))
    }

    fn slots(&mut self) -> Option<(Vec<Slot>, Rest)> {
        let mut parts: Vec<(bool, Labels)> = Vec::new();
        let mut staggered = false;
        loop {
            // T_i{}^j: 番号の順を書いてある
            if self.sym('(') && self.t.get(self.k + 1) == Some(&Tok::Sym(')')) && matches!(self.t.get(self.k + 2), Some(Tok::Low(_) | Tok::High(_))) {
                self.k += 2;
                staggered = true;
            }
            let Some(Tok::Low(t) | Tok::High(t)) = self.peek().cloned() else { break };
            let up = matches!(self.peek(), Some(Tok::High(_)));
            let short = t.trim();
            // A_(ij)^(T)・{ε}_(kk)^(2)・A^(-1)
            if up && !parts.is_empty() && (short == "T" || short == "∗" || short.bytes().all(|b| b.is_ascii_digit()) || short.contains(['+', '-', '/'])) || parts.iter().any(|p| p.0 == up) {
                break;
            }
            self.k += 1;
            parts.push((up, labels(&t, self.count)?));
        }
        // 上の番号を先に（R^i_{jkl}）
        if !staggered {
            parts.sort_by_key(|p| !p.0);
        }
        let mut slots: Vec<Slot> = Vec::new();
        let mut rest = Rest::default();
        for (up, l) in parts {
            rest.groups.extend(l.groups.iter().map(|g| (g.0, g.1 + slots.len(), g.2 + slots.len())));
            slots.extend(l.slots.into_iter().map(|name| Slot { name, up }));
            rest.derived.extend(l.derived.into_iter().map(|(m, name)| (m, Slot { name, up })));
        }
        Some((slots, rest))
    }

    fn primary(&mut self) -> Option<Node> {
        let t = self.peek()?.clone();
        match t {
            Tok::Num(a, b) => {
                self.k += 1;
                Some(Node::Num(a, b))
            }
            Tok::Sym('(') => {
                if let Some(x) = self.ratio() {
                    return Some(x);
                }
                self.k += 1;
                let x = self.sum()?;
                self.eat(')')?;
                // 括弧の後ろの引数を見分けるため、1 つだけの名前も項に包む
                Some(x)
            }
            Tok::Sym('[') => {
                self.k += 1;
                let mut v = self.list(']')?;
                (v.len() == 2).then_some(())?;
                let b = v.pop()?;
                Some(Node::Bracket(Box::new(v.pop()?), Box::new(b)))
            }
            Tok::Sym('⋆') => {
                self.k += 1;
                self.prefixed(Op::Star)
            }
            Tok::Sym('∂') => {
                self.k += 1;
                let (s, rest) = self.slots()?;
                (s.len() == 1 && rest.plain()).then_some(())?;
                self.prefixed(Op::Partial(s.into_iter().next()?))
            }
            Tok::Op(o) => {
                self.k += 1;
                self.operator(&o)
            }
            Tok::Name(n) => {
                self.k += 1;
                self.name(n)
            }
            _ => None,
        }
    }

    fn operator(&mut self, o: &str) -> Option<Node> {
        match o {
            "diff" | "bdiff" | "backdiff" => {
                self.eat('(')?;
                let from = self.k;
                let mut depth = 1;
                while depth > 0 {
                    match self.peek()? {
                        Tok::Sym('(' | '[') => depth += 1,
                        Tok::Sym(')' | ']') => depth -= 1,
                        _ => {}
                    }
                    self.k += 1;
                }
                let within = self.t[from..self.k - 1].to_vec();
                if let [Tok::Name(n)] = &within[..] {
                    if (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && (!matches!(n.as_str(), "x" | "y" | "z" | "t") || self.chart.contains(n))) || greek(n) {
                        let s = Slot { name: n.clone(), up: o == "backdiff" };
                        return self.prefixed(if o == "diff" { Op::Partial(s) } else { Op::Nabla(s) });
                    }
                }
                (o == "bdiff").then_some(())?;
                let mut r = Reader { t: within, k: 0, count: self.count, raised: self.raised.clone(), chart: self.chart, square: false };
                let x = r.sum().filter(|_| r.k == r.t.len())?;
                self.prefixed(Op::Along(Box::new(x)))
            }
            "cdiff" => {
                self.eat('(')?;
                let mut text = String::new();
                while let Some(t) = self.peek().cloned() {
                    self.k += 1;
                    match t {
                        Tok::Name(n) => text += &format!(" {n}"),
                        Tok::Num(a, 1) => text += &a.to_string(),
                        Tok::Sym('\'') => text.push('\''),
                        Tok::Sym(')') => break,
                        _ => return None,
                    }
                }
                let l = labels(&text, self.count)?;
                let [a, b] = &l.slots[..] else { return None };
                Some(Node::Delta(Slot { name: a.clone(), up: true }, Slot { name: b.clone(), up: false }))
            }
            "falling" | "dot" => {
                self.eat('(')?;
                let a = self.sum()?;
                self.eat(',')?;
                if o == "dot" {
                    let b = self.sum()?;
                    self.eat(')')?;
                    return Some(Node::Inner(Box::new(a), Box::new(b)));
                }
                let mut text = String::new();
                let whole = self.sym('[');
                self.k += usize::from(whole);
                while let Some(t) = self.peek().cloned() {
                    self.k += 1;
                    match t {
                        Tok::Name(n) => text += &format!(" {n}"),
                        Tok::Num(a, 1) => text += &a.to_string(),
                        Tok::Sym(']') if whole => {}
                        Tok::Sym(')') => break,
                        _ => return None,
                    }
                }
                let l = labels(&text, self.count)?;
                if whole {
                    let slots: Vec<Slot> = l.slots.iter().map(|name| Slot { name: name.clone(), up: false }).collect();
                    let rest = Rest { groups: vec![(true, 0, slots.len())], derived: Vec::new() };
                    return mixed(&a, &slots, &rest).or_else(|| rest.wrap(Node::Part(Box::new(a.clone()), slots)));
                }
                (l.groups.is_empty() && l.derived.is_empty()).then_some(())?;
                Some(Node::Part(Box::new(a), l.slots.into_iter().map(|name| Slot { name, up: false }).collect()))
            }
            "sum" | "sumset" => {
                self.eat('(')?;
                let Some(Tok::Name(i)) = self.peek().cloned() else { return None };
                self.k += 1;
                let mut most = None;
                if o == "sum" {
                    self.eat(',')?;
                    matches!(self.peek(), Some(Tok::Num(1, 1))).then_some(())?;
                    self.k += 1;
                    self.eat(',')?;
                    match self.peek()? {
                        Tok::Num(n, 1) => most = Some(*n as usize),
                        Tok::Name(n) if matches!(n.as_str(), "n" | "N" | "m" | "d") => {}
                        _ => return None,
                    }
                    self.k += 1;
                } else {
                    // Σ_{i} と、いくつも並べた Σ_{i,j}
                    while !self.sym(')') {
                        matches!(self.peek()?, Tok::Sym(';' | '⊤')).then_some(())?;
                        self.k += 1;
                    }
                }
                self.eat(')')?;
                Some(Node::Sum(i, most, Box::new(self.term()?)))
            }
            "intset" => {
                self.eat('(')?;
                let mut depth = 1;
                let mut head = String::new();
                while depth > 0 {
                    let t = self.peek()?.clone();
                    match &t {
                        Tok::Sym('(') => depth += 1,
                        Tok::Sym(')') => depth -= 1,
                        _ => {}
                    }
                    match t {
                        Tok::Name(n) => head += &n,
                        Tok::Sym(c) => head.push(c),
                        _ => return None,
                    }
                    self.k += 1;
                }
                let domain = head.split_once('∈')?.1.split_once(';')?.0.to_string();
                head.contains("form").then_some(())?;
                let whole = domain.trim_start_matches('∂').trim_matches(['(', ')']).to_string();
                (whole.chars().count() == 1).then_some(())?;
                self.eat('(')?;
                let body = self.sum()?;
                self.eat(')')?;
                Some(Node::Int(whole, domain.starts_with('∂'), Box::new(body)))
            }
            "deg" => Some(Node::Degree(Box::new(self.primary()?))),
            "div" => self.prefixed(Op::Div),
            "rot" => self.prefixed(Op::Rot),
            "grad" => self.prefixed(Op::Grad),
            "lap" => self.prefixed(Op::Lap),
            "tr" => self.prefixed(Op::Tr),
            "det" if self.sym('⟦') => {
                self.k += 1;
                let mut rows = vec![Vec::new()];
                loop {
                    rows.last_mut()?.push(self.sum()?);
                    match self.peek()? {
                        Tok::Sym(',') => {}
                        Tok::Sym(';') => rows.push(Vec::new()),
                        Tok::Sym('⟧') => break,
                        _ => return None,
                    }
                    self.k += 1;
                }
                self.k += 1;
                let size = rows.len();
                (size < 6 && rows.iter().all(|r| r.len() == size)).then_some(())?;
                Some(Node::Pre(Op::Det, Box::new(Node::Table(size, rows.concat()))))
            }
            "det" => self.prefixed(Op::Det),
            "norm" => self.prefixed(Op::Abs),
            _ => None,
        }
    }

    /// 関数の頭の後ろ: `^(2)` の累乗と、括弧か「数 名前」の中身
    fn function(&mut self, n: String) -> Option<Node> {
        (!self.chart.is_empty()).then_some(())?;
        let mut power = None;
        if let Some(Tok::High(t)) = self.peek().cloned() {
            power = Some(t.trim().parse::<i64>().ok().filter(|k| (1..=8).contains(k))?);
            self.k += 1;
        }
        let x = if self.sym('(') {
            self.k += 1;
            let x = self.sum()?;
            self.eat(')')?;
            x
        } else {
            let times = if let Some(Tok::Num(a, 1)) = self.peek() { Some(*a) } else { None };
            self.k += usize::from(times.is_some());
            let Some(Tok::Name(v)) = self.peek().cloned() else { return None };
            self.chart.contains(&v).then_some(())?;
            self.k += 1;
            let v = Node::Sym(v, Vec::new());
            match times {
                Some(a) => Node::Term(vec![(Link::Near, Node::Num(a, 1)), (Link::Near, v)]),
                None => v,
            }
        };
        let f = Node::Func(n, Box::new(x));
        Some(match power {
            Some(k) => Node::Pow(Box::new(f), Box::new(Node::Num(k, 1))),
            None => f,
        })
    }

    fn name(&mut self, mut n: String) -> Option<Node> {
        while matches!(self.peek(), Some(Tok::Sym('\'' | 'ʹ' | '′'))) {
            n.push('\'');
            self.k += 1;
        }
        let call = matches!(self.peek(), Some(Tok::Sym('(')));
        match n.as_str() {
            "sqrt" | "abs" if call => {
                self.k += 1;
                let x = self.sum()?;
                self.eat(')')?;
                return Some(Node::Pre(if n == "sqrt" { Op::Sqrt } else { Op::Abs }, Box::new(x)));
            }
            _ if FUNCTIONS.contains(&n.as_str()) => return self.function(n),
            "e" if matches!(self.peek(), Some(Tok::High(_))) && !self.chart.is_empty() => {
                let Some(Tok::High(t)) = self.peek().cloned() else { return None };
                self.k += 1;
                return Some(Node::Func("exp".into(), Box::new(self.inner(&t)?)));
            }
            "d" if self.square => {
                let Some(Tok::Name(c)) = self.peek().cloned() else { return None };
                self.chart.contains(&c).then_some(())?;
                self.k += 1;
                return Some(Node::Sym(format!("∆{c}"), Vec::new()));
            }
            "ln" | "log" => return self.prefixed(Op::Ln),
            "sqrt" | "abs" | "dirac" => return None,
            // 自然対数の底・虚数単位
            "e" | "i" if !matches!(self.peek(), Some(Tok::Low(_))) => return None,
            "d" if !matches!(self.peek(), Some(Tok::Low(_))) && !self.stops() || n == "d" && matches!(self.peek(), None | Some(Tok::High(_))) || n == "d" && self.stops() => {
                if matches!(self.peek(), Some(Tok::High(_))) {
                    return Some(Node::Bare(Op::D));
                }
                return self.prefixed(Op::D);
            }
            _ => {}
        }
        // 𝓛_X・ι_X（添字が 1 つの名前に入って届く {iota_X} も）
        for (head, lie) in [("cal_L", true), ("iota", false), ("i_", false)] {
            let Some(tail) = n.strip_prefix(head) else { continue };
            let tail = tail.trim_start_matches('_').to_string();
            let along = if !tail.is_empty() {
                field_letter(&tail).then(|| Node::Sym(tail, Vec::new()))?
            } else if let Some(Tok::Low(t)) = self.peek().cloned() {
                self.k += 1;
                self.inner(&t)?
            } else {
                return None;
            };
            return self.prefixed(if lie { Op::Lie(Box::new(along)) } else { Op::Inside(Box::new(along)) });
        }
        if let Some(v) = n.strip_prefix("vec_") {
            n = v.to_string();
        }
        // X⌟ω
        if self.sym('⌟') {
            self.k += 1;
            return self.prefixed(Op::Inside(Box::new(Node::Sym(n, Vec::new()))));
        }
        // 1 つの名前に入った番号 {A_mu}
        if let Some((base, tail)) = n.clone().split_once('_') {
            (greek(tail) && (base.chars().count() == 1 || greek(base))).then_some(())?;
            let mut slots = vec![Slot { name: tail.into(), up: false }];
            // {F_nu}()^(alpha)
            if self.sym('(') && self.t.get(self.k + 1) == Some(&Tok::Sym(')')) && matches!(self.t.get(self.k + 2), Some(Tok::High(_))) {
                let (more, rest) = self.slots()?;
                rest.plain().then_some(())?;
                slots.extend(more);
            } else if let Some(Tok::High(t)) = self.peek() {
                // T^μ_ν は {T_nu}^(mu) で届く。上の番号を先に
                let t = t.trim();
                if greek(t) || t.chars().count() == 1 && t.chars().all(|c| c.is_ascii_lowercase()) {
                    let (more, rest) = self.slots()?;
                    rest.plain().then_some(())?;
                    slots.splice(0..0, more);
                }
            }
            return Some(Node::Sym(base.into(), slots));
        }
        let fine = n.trim_end_matches('\'').chars().count() == 1 || greek(n.trim_end_matches('\'')) || matches!(n.as_str(), "Ric" | "Riem" | "Omega" | "Lambda");
        fine.then_some(())?;
        // X^i・T_{ij}・g^{ij}。右肩の累乗は後で読む
        let index = match self.peek() {
            Some(Tok::Sym('(')) => self.t.get(self.k + 1) == Some(&Tok::Sym(')')) && matches!(self.t.get(self.k + 2), Some(Tok::Low(_) | Tok::High(_))),
            Some(Tok::Low(_)) => true,
            Some(Tok::High(t)) => {
                let t = t.trim();
                t != "T" && t != "⊤" && t != "∗" && self.index_like(t, &Node::Sym(n.clone(), Vec::new()))
            }
            _ => false,
        };
        if !index {
            return Some(Node::Sym(n, Vec::new()));
        }
        let (slots, rest) = self.slots()?;
        rest.wrap(Node::Sym(n, slots))
    }
}

/// 番号の対称化と、`,k` の微分
#[derive(Default)]
struct Rest {
    groups: Vec<(bool, usize, usize)>,
    derived: Vec<(bool, Slot)>,
}

impl Rest {
    fn plain(&self) -> bool {
        self.groups.is_empty() && self.derived.is_empty()
    }

    fn wrap(self, x: Node) -> Option<Node> {
        let mut out = vec![(false, x)];
        for (anti, a, b) in &self.groups {
            let mut next = Vec::new();
            for (order, odd) in orders(b - a) {
                for (minus, n) in &out {
                    let mut n = n.clone();
                    let (Node::Sym(_, s) | Node::Part(_, s)) = &mut n else { return None };
                    let old = s.clone();
                    order.iter().enumerate().for_each(|(k, o)| s[a + k].name = old[a + o].name.clone());
                    next.push((*minus != (*anti && odd), n));
                }
            }
            out = next;
        }
        let count = out.len() as i64;
        let x = if count == 1 { out.remove(0).1 } else { Node::Term(vec![(Link::Near, Node::Num(1, count)), (Link::Near, Node::Add(out))]) };
        Some(self.derived.into_iter().fold(x, |x, (covariant, s)| Node::Pre(if covariant { Op::Nabla(s) } else { Op::Partial(s) }, Box::new(x))))
    }
}

/// 式の中の番号をまたぐ（反）対称化 $\partial_{[i}F_{jk]}$。画面は `(@diff(i) F_(jk))_(@gauss(ijk))` と書く: 番号がどれも式の中にある
fn mixed(x: &Node, slots: &[Slot], rest: &Rest) -> Option<Node> {
    let [(anti, 0, size)] = rest.groups[..] else { return None };
    let free = super::eval::letters(x, false).ok()?.free;
    (size == slots.len() && rest.derived.is_empty() && slots.iter().all(|s| free.iter().any(|f| f.0 == s.name))).then_some(())?;
    let all = orders(size);
    let count = all.len() as i64;
    let terms = all.into_iter().map(|(p, odd)| {
        let mut y = x.clone();
        super::change(&mut y, &mut |n| {
            let put = |s: &mut Slot| {
                if let Some(k) = slots.iter().position(|t| t.name == s.name) {
                    s.name.clone_from(&slots[p[k]].name);
                }
            };
            match n {
                Node::Sym(_, s) | Node::Part(_, s) => s.iter_mut().for_each(put),
                Node::Delta(a, b) => [a, b].into_iter().for_each(put),
                Node::Pre(Op::Partial(s) | Op::Nabla(s), _) | Node::Bare(Op::Partial(s) | Op::Nabla(s)) => put(s),
                _ => {}
            }
        });
        (anti && odd, y)
    }).collect();
    Some(Node::Term(vec![(Link::Near, Node::Num(1, count)), (Link::Near, Node::Add(terms))]))
}

/// 並べ替えの全部と、奇置換か
pub(super) fn orders(n: usize) -> Vec<(Vec<usize>, bool)> {
    if n == 0 {
        return vec![(Vec::new(), false)];
    }
    orders(n - 1).into_iter().flat_map(|(p, odd)| (0..n).map(move |at| {
        let mut q = p.clone();
        q.insert(at, n - 1);
        (q, odd != ((n - 1 - at) % 2 == 1))
    })).collect()
}

/// ベクトル場に使う文字
pub(super) fn field_letter(n: &str) -> bool {
    matches!(n.trim_end_matches('\''), "X" | "Y" | "Z" | "V" | "W" | "U")
}

/// 計量の 2 次式の、座標の並び（`dr` の r。出た順）
pub(super) fn differentials(text: &str) -> Option<Vec<String>> {
    let mut out: Vec<String> = Vec::new();
    for w in tokens(text)?.windows(2) {
        if let [Tok::Name(d), Tok::Name(c)] = w {
            if d == "d" && !out.contains(c) {
                out.push(c.clone());
            }
        }
    }
    Some(out)
}

/// 計量の 2 次式（$dr$ は文字 `∆r`）
pub(super) fn quadratic(text: &str, chart: &[String]) -> Option<Node> {
    let mut count = 0;
    let mut r = Reader { t: tokens(text)?, k: 0, count: &mut count, raised: Vec::new(), chart, square: true };
    let x = r.sum()?;
    (r.k == r.t.len()).then_some(x)
}

/// 関数の行の左辺 `X(x,y)` の、名前と引数
pub(super) fn head(text: &str) -> Option<(String, Vec<String>)> {
    let t = tokens(text)?;
    let [Tok::Name(n), Tok::Sym('('), args @ .., Tok::Sym(')')] = &t[..] else { return None };
    let args = args.iter().enumerate().map(|(k, t)| match (k % 2, t) {
        (0, Tok::Name(a)) => Some(Some(a.clone())),
        (1, Tok::Sym(',')) => Some(None),
        _ => None,
    }).collect::<Option<Vec<_>>>()?;
    Some((n.clone(), args.into_iter().flatten().collect()))
}

/// 成分の並び `(a,b)`（括弧の無い式は 1 つ）
pub(super) fn list_on(text: &str, count: &mut usize, chart: &[String]) -> Option<Vec<Node>> {
    let mut r = Reader { t: tokens(text)?, k: 0, count, raised: Vec::new(), chart, square: false };
    if r.sym('(') {
        r.k += 1;
        if let Some(v) = r.list(')').filter(|v| v.len() > 1) {
            if r.k == r.t.len() {
                return v.into_iter().map(settled).collect();
            }
        }
        r.k = 0;
    }
    let x = r.sum()?;
    (r.k == r.t.len()).then(|| settled(x)).flatten().map(|x| vec![x])
}

/// 等号でつないだ式の並び
pub(super) fn sides(text: &str, count: &mut usize) -> Option<Vec<Node>> {
    sides_on(text, count, &[])
}

/// 座標 `chart` の決まった一覧の、等号でつないだ式の並び
pub(super) fn sides_on(text: &str, count: &mut usize, chart: &[String]) -> Option<Vec<Node>> {
    if text.contains('⟦') && text.matches('⟦').count() != text.matches("@det ⟦").count() {
        return None;
    }
    if text.contains(['<', '>', '≤', '≥', '≠', '≈', '∈', '⇒', '⇔', '∀', '∃', '⦃', '…', '⋯', ':', '≡', '∼', '|']) && !text.contains("@intset(") {
        return None;
    }
    let all = tokens(text)?;
    // 上付きの番号を持つ名前 V^i の V^2 は、2 番目の成分
    let raised: Vec<String> = all.windows(2).filter_map(|w| match w {
        [Tok::Name(n), Tok::High(t)] if t.trim().len() == 1 && t.trim().bytes().all(|b| b.is_ascii_lowercase()) || matches!(w, [_, Tok::High(t)] if greek(t.trim())) => Some(n.clone()),
        _ => None,
    }).collect();
    let (mut depth, mut from, mut parts) = (0, 0, Vec::new());
    for (k, t) in all.iter().enumerate() {
        match t {
            Tok::Sym('(' | '[') => depth += 1,
            Tok::Sym(')' | ']') => depth -= 1,
            Tok::Sym('=') if depth == 0 => {
                parts.push(all[from..k].to_vec());
                from = k + 1;
            }
            _ => {}
        }
    }
    parts.push(all[from..].to_vec());
    (parts.len() > 1).then_some(())?;
    parts.into_iter().map(|t| {
        let mut r = Reader { t, k: 0, count, raised: raised.clone(), chart, square: false };
        let x = r.sum()?;
        (r.k == r.t.len()).then(|| settled(x)).flatten()
    }).collect()
}

/// 相手の書いていない演算か
pub(super) fn bare(n: &Node) -> bool {
    match n {
        Node::Bare(_) => true,
        Node::Add(v) => v.iter().all(|x| bare(&x.1)),
        Node::Term(v) => v.last().is_some_and(|x| bare(&x.1)),
        Node::Bracket(a, b) => bare(a) && bare(b),
        Node::Pow(a, e) => bare(a) && matches!(**e, Node::Num(..)),
        Node::After(a, b) => bare(a) && bare(b),
        _ => false,
    }
}

/// 演算 `op` を式 `x` に掛ける
pub(super) fn apply(op: &Node, x: Node) -> Option<Node> {
    Some(match op {
        Node::Bare(o) => Node::Pre(o.clone(), Box::new(x)),
        Node::Add(v) => Node::Add(v.iter().map(|(m, n)| Some((*m, apply(n, x.clone())?))).collect::<Option<_>>()?),
        Node::Term(v) => {
            let (last, rest) = v.split_last()?;
            let x = apply(&last.1, x)?;
            rest.iter().rev().try_fold(x, |x, (_, n)| if bare(n) { apply(n, x) } else { Some(Node::Term(vec![(Link::Near, n.clone()), (Link::Near, x)])) })?
        }
        Node::Bracket(a, b) => Node::Add(vec![(false, apply(a, apply(b, x.clone())?)?), (true, apply(b, apply(a, x)?)?)]),
        Node::Pow(a, e) => {
            let Node::Num(n, 1) = **e else { return None };
            (1..=4).contains(&n).then_some(())?;
            (0..n).try_fold(x, |x, _| apply(a, x))?
        }
        Node::After(a, b) => apply(a, apply(b, x)?)?,
        _ => return None,
    })
}

/// 項の中の、相手が後ろに並ぶ演算を掛ける
fn settled(n: Node) -> Option<Node> {
    let each = |n: Box<Node>| settled(*n).map(Box::new);
    Some(match n {
        Node::Add(v) => Node::Add(v.into_iter().map(|(m, n)| Some((m, settled(n)?))).collect::<Option<_>>()?),
        Node::Term(v) => {
            let mut out: Vec<(Link, Node)> = Vec::new();
            for (link, n) in v.into_iter().rev() {
                let n = settled(n)?;
                match out.last().cloned() {
                    Some((Link::Near, x)) if bare(&n) && !bare(&x) => {
                        out.pop();
                        out.push((link, apply(&n, x)?));
                    }
                    _ => out.push((link, n)),
                }
            }
            out.reverse();
            if out.len() == 1 { out.remove(0).1 } else { Node::Term(out) }
        }
        Node::Pow(a, b) => Node::Pow(each(a)?, each(b)?),
        Node::Turned(a) => Node::Turned(each(a)?),
        Node::Pre(o, a) => Node::Pre(o, each(a)?),
        Node::Call(f, v) => Node::Call(each(f)?, v.into_iter().map(settled).collect::<Option<_>>()?),
        Node::Bracket(a, b) => Node::Bracket(each(a)?, each(b)?),
        Node::Inner(a, b) => Node::Inner(each(a)?, each(b)?),
        Node::Sum(i, n, a) => Node::Sum(i, n, each(a)?),
        Node::Part(a, s) => Node::Part(each(a)?, s),
        Node::Int(d, b, a) => Node::Int(d, b, each(a)?),
        Node::Func(f, a) => Node::Func(f, each(a)?),
        Node::Table(k, v) => Node::Table(k, v.into_iter().map(settled).collect::<Option<_>>()?),
        n => n,
    })
}
