//! 有限の群の行の読み手: 計算エンジンの文 → 構文木 [`E`]。知らない書き方があれば None（ほかの機能の行）。
//!
//! 弱い順: ∀・∃ → ⇔ → ⇒ → ∨ → ∧ → ¬ → 関係 → ∪∩∖ → +− → 積（並べた字・∘・·・×・/）→ べき

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum E {
    Num(i64),
    Name(String),
    /// 巡回の書き方 $(1\ 2\ 3)$・2 行の書き方の、番号の行き先
    Perm(Vec<usize>),
    Tuple(Vec<E>),
    /// `+ - * × / ^ ∪ ∩ ∖`
    Bin(char, Box<E>, Box<E>),
    Neg(Box<E>),
    /// 後ろに括弧の付いた形 `f(x)`・`g(a+b)`。写像か積かは、名前の中身で決める
    Call(Box<E>, Vec<E>),
    /// 添字 `G_(x)`・`C_(G)`
    Sub(Box<E>, Box<E>),
    /// 言葉の命令（ord・Sub・ker・im・abs・sgn・…）と、添字の名前
    Word(&'static str, Option<Box<E>>, Vec<E>),
    /// $[G:H]$
    Index(Box<E>, Box<E>),
    /// $[a,b]$
    Bracket(Box<E>, Box<E>),
    /// $\langle a,b\rangle$（`true` なら、内積とも読める 2 つの書き方）
    Gen(Vec<E>, bool),
    List(Vec<E>),
    /// `⦃頭∣条件⦄`
    Such(Box<E>, Vec<E>),
    Rel(char, Box<E>, Box<E>),
    And(Vec<E>),
    Or(Vec<E>),
    Imp(Box<E>, Box<E>),
    Iff(Box<E>, Box<E>),
    Not(Box<E>),
    /// `∀ ∃ !`・文字・範囲・中身
    Quant(char, String, Box<E>, Box<E>),
    /// $\sum_{g\in G}$
    Sum(String, Box<E>, Box<E>),
    /// $\mathbb Z/n\mathbb Z$（`Integers` は ℤ と ℕ。べき・倍の番号の範囲）
    Residues(Box<E>),
    /// 言葉 `{Orb_G}` の添字は文字のまま
    Integers,
}

#[derive(Debug, Clone, PartialEq)]
enum T {
    Num(i64),
    Name(String),
    Word(&'static str),
    At(String),
    C(char),
    Sub,
}

/// 行 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Line {
    /// `名前=右辺`・`名前(文字,…)=右辺`
    Def(String, Option<Vec<String>>, E),
    /// 写像の宣言 $f:G\to H$（と、$x\mapsto$ の規則）
    Map(String, E, E, Option<(Vec<String>, E)>),
    /// 作用の宣言 $G\curvearrowright X$
    Acts(E, E),
    /// 作用の決め方 $g\cdot x=\dots$
    Rule(String, E, E),
    Row(E),
    /// 番号つきの名前 `D_n=…`・`A_1=…` を、ほかの意味で決めている行の字
    Taken(char),
}

/// 立体の名前と、演算子の名前
const WORDS: &[(&str, &str)] = &[
    ("ord", "ord"), ("gen", "gen"), ("Sub", "Sub"), ("Im", "im"), ("im", "im"), ("abs", "abs"), ("count", "abs"), ("sign", "sgn"), ("sgn", "sgn"), ("Orb", "Orb"), ("orb", "Orb"), ("Stab", "Stab"), ("stab", "Stab"),
    ("Fix", "Fix"), ("fix", "Fix"), ("Cl", "Cl"), ("cl", "Cl"), ("Conj", "Cl"), ("Sym", "Sym"), ("ker", "ker"), ("Cen", "Z"), ("lcm", "lcm"), ("gcd", "gcd"), ("id", "id"), ("Id", "id"), ("Aut", "Aut"),
];
const GREEK: &[&str] = &[
    "varsigma", "varphi", "alpha", "beta", "gamma", "delta", "zeta", "eta", "theta", "iota", "kappa", "lambda", "sigma", "tau", "rho", "phi", "chi", "psi", "omega", "pi", "mu", "nu", "xi", "epsilon", "varepsilon", "Gamma", "Delta", "Theta", "Lambda", "Sigma", "Phi", "Psi", "Omega", "Pi",
];

fn word(t: &str) -> Option<&'static str> {
    WORDS.iter().find(|w| w.0 == t).map(|w| w.1)
}

fn lex(src: &str) -> Option<Vec<T>> {
    let cs: Vec<char> = src.chars().collect();
    let mut out: Vec<T> = Vec::new();
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        let rest: String = cs[i..].iter().take(12).collect();
        if c.is_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let from = i;
            while i < cs.len() && cs[i].is_ascii_digit() {
                i += 1;
            }
            if cs.get(i) == Some(&'.') {
                return None;
            }
            out.push(T::Num(cs[from..i].iter().collect::<String>().parse().ok()?));
        } else if c == '{' {
            let end = cs[i..].iter().position(|c| *c == '}')? + i;
            let t: String = cs[i + 1..end].iter().collect();
            i = end + 1;
            match t.split_once('_') {
                Some((w, sub)) if word(w).is_some() => {
                    out.push(T::Word(word(w)?));
                    out.extend([T::Sub, T::C('('), T::Name(sub.replace('_', "")), T::C(')')]);
                }
                _ => match word(&t) {
                    Some(w) => out.push(T::Word(w)),
                    None => i = digits(&cs, i, t, &mut out),
                },
            }
        } else if c == '@' {
            let len = cs[i + 1..].iter().take_while(|c| c.is_ascii_alphabetic()).count();
            let t: String = cs[i + 1..i + 1 + len].iter().collect();
            i += len + 1;
            out.push(match t.as_str() {
                "ker" => T::Word("ker"),
                "cl" => T::Word("Cl"),
                _ => T::At(t),
            });
        } else if c.is_ascii_alphabetic() {
            if let Some((w, name)) = ["sign", "abs", "Im"].iter().find(|w| rest.starts_with(**w)).and_then(|w| Some((*w, word(w)?))) {
                out.push(T::Word(name));
                i += w.len();
                continue;
            }
            let name = GREEK.iter().filter(|g| rest.starts_with(**g)).max_by_key(|g| g.len()).map_or(c.to_string(), |g| g.to_string());
            i += name.len();
            i = digits(&cs, i, name, &mut out);
        } else if c == '_' && cs.get(i + 1) == Some(&'(') {
            out.push(T::Sub);
            i += 1;
        } else {
            let two = |a: &str, to: char| rest.starts_with(a).then_some(to);
            if let Some(t) = two("<=", '≤').or(two(">=", '≥')) {
                out.push(T::C(t));
                i += 2;
                continue;
            }
            out.push(T::C(match c {
                '−' => '-',
                '·' | '∘' | '•' => '*',
                '⊲' | '◁' => '⊴',
                '⊊' => '⊊',
                '⊂' => '⊆',
                '+' | '-' | '*' | '×' | '/' | '^' | '(' | ')' | '[' | ']' | ',' | ';' | ':' | '=' | '≠' | '≤' | '≥' | '<' | '>' | '∈' | '∉' | '⊆' | '⊈' | '⊴' | '⋬' | '≅' | '≇' | '⦃' | '⦄' | '∣' | '∤' | '⟦' | '⟧' | '∪' | '∩' | '∖' | '∧' | '∨' | '¬' | '⇒' | '⇔' | 'ℤ' | 'ℕ' | '→'
                | '↦' | '↷' | '∅' | '±' => c,
                _ => return None,
            }));
            i += 1;
        }
    }
    Some(out)
}

/// 名前と、後ろの数の添字 `_12` を 1 つの名前に
fn digits(cs: &[char], mut i: usize, mut name: String, out: &mut Vec<T>) -> usize {
    if cs.get(i) == Some(&'_') && cs.get(i + 1).is_some_and(char::is_ascii_digit) {
        i += 1;
        while i < cs.len() && cs[i].is_ascii_digit() {
            name.push(cs[i]);
            i += 1;
        }
    }
    out.push(T::Name(name));
    i
}

struct P {
    t: Vec<T>,
    i: usize,
    /// `∣` が区切りになる深さ（条件つきの集合の頭の中）
    depth: usize,
}

type R<X = E> = Option<X>;

fn bx(e: E) -> Box<E> {
    Box::new(e)
}

impl P {
    fn at(&self, c: char) -> bool {
        self.t.get(self.i) == Some(&T::C(c))
    }

    fn eat(&mut self, c: char) -> bool {
        let hit = self.at(c);
        self.i += usize::from(hit);
        hit
    }

    fn need(&mut self, c: char) -> R<()> {
        self.eat(c).then_some(())
    }

    fn peek(&self) -> Option<&T> {
        self.t.get(self.i)
    }

    fn end(&self) -> bool {
        self.i >= self.t.len()
    }

    /// 文
    fn statement(&mut self) -> R {
        // 途中の字に関係の無い深い入れ子で落ちないように
        self.depth += 1;
        if self.depth > 60 {
            return None;
        }
        let mut a = self.implication()?;
        while self.eat('⇔') {
            a = E::Iff(bx(a), bx(self.implication()?));
        }
        self.depth -= 1;
        Some(a)
    }

    fn implication(&mut self) -> R {
        let a = self.either()?;
        Some(if self.eat('⇒') { E::Imp(bx(a), bx(self.implication()?)) } else { a })
    }

    fn either(&mut self) -> R {
        let mut v = vec![self.both()?];
        while self.eat('∨') {
            v.push(self.both()?);
        }
        Some(if v.len() == 1 { v.remove(0) } else { E::Or(v) })
    }

    fn both(&mut self) -> R {
        let mut v = vec![self.negated()?];
        while self.eat('∧') {
            v.push(self.negated()?);
        }
        Some(if v.len() == 1 { v.remove(0) } else { E::And(v) })
    }

    fn negated(&mut self) -> R {
        if self.eat('¬') {
            return Some(E::Not(bx(self.negated()?)));
        }
        if let Some(T::At(q)) = self.peek().cloned() {
            let sign = match q.as_str() {
                "forall" => '∀',
                "exists" => '∃',
                "unique" => '!',
                _ => return self.relation(),
            };
            self.i += 1;
            self.need('(')?;
            let Some(T::Name(v)) = self.peek().cloned() else { return None };
            self.i += 1;
            self.need('∈')?;
            let over = self.sets()?;
            self.need(')')?;
            return Some(E::Quant(sign, v, bx(over), bx(self.statement()?)));
        }
        self.relation()
    }

    fn relation(&mut self) -> R {
        let mut left = self.sets()?;
        let mut out = Vec::new();
        // ord(g)∣|G|（集合の {… ∣ …} の縦の棒は、頭を `sets` で読むので、ここへ来ない）
        if self.at('∣') || self.at('∤') {
            let not = self.at('∤');
            self.i += 1;
            let e = E::Rel('∣', bx(left), bx(self.sets()?));
            return Some(if not { E::Not(bx(e)) } else { e });
        }
        while let Some(T::C(c @ ('=' | '≠' | '≤' | '≥' | '<' | '>' | '∈' | '∉' | '⊆' | '⊈' | '⊊' | '⊴' | '⋬' | '≅' | '≇'))) = self.peek().cloned() {
            self.i += 1;
            let right = self.sets()?;
            out.push(E::Rel(c, bx(left), bx(right.clone())));
            left = right;
        }
        Some(match out.len() {
            0 => left,
            1 => out.remove(0),
            _ => E::And(out),
        })
    }

    fn sets(&mut self) -> R {
        let mut a = self.sum()?;
        while let Some(T::C(c @ ('∪' | '∩' | '∖'))) = self.peek().cloned() {
            self.i += 1;
            a = E::Bin(c, bx(a), bx(self.sum()?));
        }
        Some(a)
    }

    fn sum(&mut self) -> R {
        let mut a = if self.eat('-') { E::Neg(bx(self.product()?)) } else { self.product()? };
        loop {
            let c = if self.eat('+') { '+' } else if self.eat('-') { '-' } else { return Some(a) };
            a = E::Bin(c, bx(a), bx(self.product()?));
        }
    }

    /// 積になる字が続くか
    fn starts(&self) -> bool {
        matches!(self.peek(), Some(T::Num(_) | T::Name(_) | T::Word(_) | T::C('(' | '[' | '⦃' | '⟦' | 'ℤ'))) || matches!(self.peek(), Some(T::At(a)) if matches!(a.as_str(), "dot" | "gen" | "gauss" | "relcl" | "sumset"))
    }

    fn product(&mut self) -> R {
        let mut a = self.power()?;
        loop {
            let c = match self.peek() {
                Some(T::C(c @ ('*' | '×' | '/'))) => {
                    let c = *c;
                    self.i += 1;
                    c
                }
                _ if self.starts() => '*',
                _ => return Some(a),
            };
            let b = self.power()?;
            a = E::Bin(c, bx(a), bx(b));
        }
    }

    fn power(&mut self) -> R {
        let mut a = self.atom()?;
        while self.eat('^') {
            // G^(×)
            if self.at('(') && self.t.get(self.i + 1) == Some(&T::C('×')) {
                self.i += 2;
                self.need(')')?;
                a = E::Word("units", None, vec![a]);
                continue;
            }
            let k = if self.eat('(') {
                let k = self.sum()?;
                self.need(')')?;
                k
            } else {
                self.atom()?
            };
            a = E::Bin('^', bx(a), bx(k));
        }
        Some(a)
    }

    fn list(&mut self, end: char) -> R<Vec<E>> {
        let mut v = Vec::new();
        if self.eat(end) {
            return Some(v);
        }
        loop {
            v.push(self.sets()?);
            if self.eat(end) {
                return Some(v);
            }
            self.need(',')?;
        }
    }

    /// `(` の後ろが巡回の書き方か
    fn cycle(&mut self) -> R {
        let from = self.i;
        let mut ring = Vec::new();
        while let Some(T::Num(k)) = self.t.get(from + ring.len()) {
            ring.push(usize::try_from(*k).ok().filter(|k| (1..=crate::permutation::MAX).contains(k))?);
        }
        if ring.len() < 2 || self.t.get(from + ring.len()) != Some(&T::C(')')) || ring.iter().enumerate().any(|(k, v)| ring[..k].contains(v)) {
            return None;
        }
        self.i = from + ring.len() + 1;
        let mut p: Vec<usize> = (1..=*ring.iter().max()?).collect();
        (0..ring.len()).for_each(|k| p[ring[k] - 1] = ring[(k + 1) % ring.len()]);
        Some(E::Perm(p))
    }

    fn atom(&mut self) -> R {
        let t = self.peek()?.clone();
        self.i += 1;
        let base = match t {
            T::Num(k) => return Some(E::Num(k)),
            T::Name(n) => E::Name(n),
            T::Word(w) => return self.command(w),
            T::Sub => return None,
            T::At(name) => match name.as_str() {
                "dot" | "gen" => {
                    self.need('(')?;
                    E::Gen(self.list(')')?, name == "dot")
                }
                "gauss" => {
                    self.need('(')?;
                    let e = self.sum()?;
                    self.need(')')?;
                    return Some(E::Word("class", None, vec![e]));
                }
                // 元を動かした最大・最小 max_{σ∈S_n} ord(σ)
                "choicemax" | "choicemin" => {
                    self.need('(')?;
                    let Some(T::Name(v)) = self.peek().cloned() else { return None };
                    self.i += 1;
                    self.need('∈')?;
                    let over = self.sets()?;
                    self.need(')')?;
                    let body = self.product()?;
                    return Some(E::Word(if name == "choicemax" { "max" } else { "min" }, None, vec![E::Such(bx(body), vec![E::Rel('∈', bx(E::Name(v)), bx(over))])]));
                }
                // 1 要素の集合 {0}・{e}（群の行では、小数部分ではない）
                "fracpart" => {
                    self.need('(')?;
                    return Some(E::List(self.list(')')?));
                }
                "relcl" => {
                    self.need('(')?;
                    let g = self.sets()?;
                    self.need(')')?;
                    self.need('(')?;
                    return Some(E::Word("Cl", Some(bx(g)), self.list(')')?));
                }
                "sumset" => {
                    self.need('(')?;
                    let Some(T::Name(v)) = self.peek().cloned() else { return None };
                    self.i += 1;
                    self.need(';')?;
                    if self.peek() != Some(&T::Name(v.clone())) {
                        return None;
                    }
                    self.i += 1;
                    self.need('∈')?;
                    let over = self.sets()?;
                    self.need(')')?;
                    return Some(E::Sum(v, bx(over), bx(self.product()?)));
                }
                _ => return None,
            },
            T::C('(') => {
                if let Some(p) = self.cycle() {
                    p
                } else {
                    // 文を囲む括弧（中が関係なら、文のまま）
                    let e = self.statement()?;
                    if self.eat(',') {
                        let mut v = vec![e];
                        v.extend(self.list(')')?);
                        E::Tuple(v)
                    } else {
                        self.need(')')?;
                        e
                    }
                }
            }
            T::C('[') => {
                let a = self.sets()?;
                if self.eat(':') {
                    let b = self.sets()?;
                    self.need(']')?;
                    return Some(E::Index(bx(a), bx(b)));
                }
                if self.eat(']') {
                    return Some(E::Word("class", None, vec![a]));
                }
                self.need(',')?;
                let b = self.sets()?;
                self.need(']')?;
                return Some(E::Bracket(bx(a), bx(b)));
            }
            T::C('⟦') => {
                let mut rows = vec![Vec::new()];
                loop {
                    match self.peek()?.clone() {
                        T::Num(k) => rows.last_mut()?.push(usize::try_from(k).ok()?),
                        T::C(',') => {}
                        T::C(';') => rows.push(Vec::new()),
                        T::C('⟧') => break,
                        _ => return None,
                    }
                    self.i += 1;
                }
                self.i += 1;
                let [top, bottom] = rows.as_slice() else { return None };
                if top.len() < 2 || top.len() != bottom.len() || crate::permutation::rank(top).is_none() || crate::permutation::rank(bottom).is_none() {
                    return None;
                }
                let mut p = vec![0; top.len()];
                top.iter().zip(bottom).for_each(|(a, b)| p[a - 1] = *b);
                E::Perm(p)
            }
            T::C('⦃') => {
                if self.eat('⦄') {
                    return Some(E::List(Vec::new()));
                }
                if self.eat('±') {
                    let e = self.product()?;
                    self.need('⦄')?;
                    return Some(E::List(vec![e.clone(), E::Neg(bx(e))]));
                }
                let head = self.sets()?;
                if self.eat('∣') {
                    let mut conds = Vec::new();
                    loop {
                        match self.statement()? {
                            E::And(v) => conds.extend(v),
                            e => conds.push(e),
                        }
                        if !self.eat(',') {
                            break;
                        }
                    }
                    self.need('⦄')?;
                    return Some(E::Such(bx(head), conds));
                }
                let mut v = vec![head];
                while self.eat(',') {
                    v.push(self.sets()?);
                }
                self.need('⦄')?;
                return Some(E::List(v));
            }
            T::C('∅') => return Some(E::List(Vec::new())),
            T::C('ℕ') => return Some(E::Integers),
            T::C('ℤ') => {
                if !self.eat('/') {
                    return Some(E::Integers);
                }
                let n = match self.peek()?.clone() {
                    T::C('(') => {
                        self.i += 1;
                        let n = self.sum()?;
                        self.need(')')?;
                        n
                    }
                    T::Num(k) => { self.i += 1; E::Num(k) }
                    T::Name(v) => { self.i += 1; E::Name(v) }
                    _ => return None,
                };
                self.need('ℤ')?;
                return Some(E::Residues(bx(n)));
            }
            _ => return None,
        };
        self.suffixes(base)
    }

    /// 添字と、後ろの括弧
    fn suffixes(&mut self, mut e: E) -> R {
        while self.peek() == Some(&T::Sub) {
            self.i += 1;
            self.need('(')?;
            let s = self.sets()?;
            self.need(')')?;
            e = E::Sub(bx(e), bx(s));
        }
        let named = matches!(&e, E::Name(_) | E::Sub(..) | E::Perm(_)) || matches!(self.t.get(self.i.wrapping_sub(1)), Some(T::C(')')));
        while named && self.at('(') {
            let from = self.i;
            self.i += 1;
            if let Some(p) = self.cycle() {
                e = E::Call(bx(e), vec![p]);
                continue;
            }
            match self.list(')') {
                Some(v) if !v.is_empty() => e = E::Call(bx(e), v),
                _ => {
                    self.i = from;
                    break;
                }
            }
        }
        Some(e)
    }

    /// 言葉の命令: 添字と、括弧の引数（ker・im・sgn は括弧なしでも）
    fn command(&mut self, w: &'static str) -> R {
        let mut sub = None;
        if self.peek() == Some(&T::Sub) {
            self.i += 1;
            self.need('(')?;
            sub = Some(bx(self.sets()?));
            self.need(')')?;
        }
        if w == "id" {
            return Some(E::Word("id", None, Vec::new()));
        }
        if !self.at('(') {
            // ker sgn・sgn σ。ひとりの sgn は写像の名前
            if w == "sgn" && !matches!(self.peek(), Some(T::Name(_))) {
                return Some(E::Name("sgn".into()));
            }
            let e = self.power()?;
            return Some(E::Word(w, sub, vec![e]));
        }
        self.i += 1;
        if let Some(p) = self.cycle() {
            // ord(1 2 3) と sgn(1 2)(2 3)
            let mut e = p;
            while w == "sgn" && self.at('(') {
                self.i += 1;
                e = E::Bin('*', bx(e), bx(self.cycle()?));
            }
            return Some(E::Word(w, sub, vec![e]));
        }
        Some(E::Word(w, sub, self.list(')')?))
    }
}

fn parser(text: &str) -> Option<P> {
    Some(P { t: lex(text)?, i: 0, depth: 0 })
}

/// 文か式の全部
pub(crate) fn expression(text: &str) -> Option<E> {
    let mut p = parser(text)?;
    let e = p.statement()?;
    p.end().then_some(e)
}

fn letter(e: &E) -> Option<String> {
    if let E::Name(n) = e { Some(n.clone()) } else { None }
}

/// 番号つきの名前 `D_(n)=⦃…⦄`・`A_1=(1,2)`・`S_n(x)=…` を決めている行なら、その字（どの群かは決めない）
pub(crate) fn taken(line: &str) -> Option<Line> {
    let t = line.trim().trim_start_matches("@arrow").trim_start();
    // A=…（行列。A_13 はその成分）・q(A):⇔…（引数の文字。A_1 はその成分）
    let head = t.split(['=', '⇔']).next().unwrap_or("").trim_end_matches(':').trim();
    let given = head.strip_suffix(')').and_then(|h| h.rsplit_once('(')).map_or(head, |x| x.1);
    if let Some(c) = given.split(',').find_map(|p| match p.trim() { "A" => Some('A'), "D" => Some('D'), "Q" => Some('Q'), "V" => Some('V'), _ => None }) {
        return Some(Line::Taken(c));
    }
    let c = t.chars().next().filter(|c| "SADQV".contains(*c))?;
    let rest = t[1..].strip_prefix('_')?;
    let after = match rest.strip_prefix('(') {
        Some(r) => &r[r.find(')')? + 1..],
        None => rest.trim_start_matches(|c: char| c.is_ascii_digit()),
    };
    // 引数の付いた S_n(x)=… も
    let after = after.trim_start();
    let after = if after.starts_with('(') { after[after.find(')')? + 1..].trim_start() } else { after };
    after.starts_with(['=', ':', '∼']).then_some(Line::Taken(c))
}

/// 定義の形でも、左辺がもう決まっている群のもの（中心 $Z(G)=\dots$・$A_4=\ker\operatorname{sgn}$）なら、等しいかを聞く文に
pub(crate) fn settled(l: Line, all: &[Line]) -> Line {
    let made = |n: &str| all.iter().any(|l| matches!(l, Line::Def(m, None, _) if m == n));
    match l {
        Line::Def(n, Some(vars), e) if n == "Z" && matches!(vars.as_slice(), [v] if made(v) || super::eval::named(&E::Name(v.clone())).is_some()) => {
            let args = vars.into_iter().map(E::Name).collect();
            Line::Row(E::Rel('=', bx(E::Call(bx(E::Name(n)), args)), bx(e)))
        }
        Line::Def(n, None, e) if super::eval::named(&E::Name(n.clone())).is_some() && (matches!(e, E::Word("ker" | "Z", ..) | E::Bracket(..)) || matches!(&e, E::Gen(v, _) if v.iter().any(|x| matches!(x, E::Perm(_))))) => {
            Line::Row(E::Rel('=', bx(E::Name(n)), bx(e)))
        }
        // もう $H=\langle4\rangle$ と決めた名前の $H=\{0,4,8\}$
        Line::Def(n, None, e @ (E::List(_) | E::Gen(..))) if all.iter().any(|l| matches!(l, Line::Def(m, None, d @ (E::Gen(..) | E::Word("ker" | "im" | "Z" | "C" | "N", ..) | E::Bracket(..))) if *m == n && *d != e)) => {
            Line::Row(E::Rel('=', bx(E::Name(n)), bx(e)))
        }
        l => l,
    }
}

/// 行 1 つを読む
pub(crate) fn line(text: &str) -> Option<Line> {
    let text = text.trim();
    // 矢印の写像 `@arrow f=⦃(x,y)∣((x,y)∈A×B)∧(y=…)⦄`
    if let Some(rest) = text.strip_prefix("@arrow") {
        let (name, body) = rest.split_once('=')?;
        let body = body.trim().strip_prefix("⦃(x,y)∣((x,y)∈")?.strip_suffix(")⦄")?;
        let (sets, rule) = body.split_once(")∧(y=")?;
        let E::Bin('×', a, b) = expression(sets)? else { return None };
        return Some(Line::Map(letter(&expression(name)?)?, *a, *b, Some((vec!["x".into()], expression(rule)?))));
    }
    // 宣言 `@groupmap(f;A;B)`・`@groupmap(f;A;B;x,y;式)`・`@op(sign;S_4;⦃1,-1⦄)`
    if let Some(rest) = text.strip_prefix("@groupmap(").or(text.strip_prefix("@op(")).and_then(|r| r.strip_suffix(')')) {
        let parts: Vec<&str> = rest.split(';').collect();
        let name = letter(&expression(parts[0])?)?;
        let rule = match parts.as_slice() {
            [_, _, _] => None,
            [_, _, _, vars, body] => Some((vars.split(',').map(|v| letter(&expression(v)?)).collect::<Option<Vec<_>>>()?, expression(body)?)),
            _ => return None,
        };
        return Some(Line::Map(name, expression(parts[1])?, expression(parts[2])?, rule));
    }
    if let Some((name, rest)) = text.split_once(':').filter(|(_, r)| r.contains('→')) {
        let (a, b) = rest.split_once('→')?;
        return Some(Line::Map(letter(&expression(name)?)?, expression(a)?, expression(b)?, None));
    }
    if let Some((a, b)) = text.split_once('↷') {
        return Some(Line::Acts(expression(a)?, expression(b)?));
    }
    let e = expression(text)?;
    if let E::Rel('=', a, b) = &e {
        match &**a {
            E::Name(n) => return Some(Line::Def(n.clone(), None, (**b).clone())),
            E::Call(f, args) => {
                if let (E::Name(n), Some(vars)) = (&**f, args.iter().map(letter).collect::<Option<Vec<_>>>()) {
                    return Some(Line::Def(n.clone(), Some(vars), (**b).clone()));
                }
            }
            E::Bin('*', g, x) => {
                if let E::Name(g) = &**g {
                    let point = match &**x {
                        E::Name(_) => true,
                        E::Tuple(v) => v.iter().all(|e| matches!(e, E::Name(_))),
                        _ => false,
                    };
                    // g*x と書いた行だけ（並べた字 gx の等式は、方程式）
                    if point && text.split('=').next().is_some_and(|l| l.contains(['*', '·'])) {
                        return Some(Line::Rule(g.clone(), (**x).clone(), (**b).clone()));
                    }
                }
            }
            _ => {}
        }
    }
    Some(Line::Row(e))
}
