//! 公理だけで決めた演算の行の読み手（文書 43 の OP6）。答えと絵は [`super::theory`]。
//!
//! 読む文: 等式 $a\star e=e\star a=a$ と、それを $\land$・コンマ・$\Rightarrow$・$\Leftrightarrow$・$\forall a\in G$・$\exists e\in G$ でつないだもの。
//! 演算は 1 つの文に何個あってもよい（$a\diamond(b\star c)=(a\diamond b)\star(a\diamond c)$）。
//!
//! 1 つの文から、2 つのものを作る:
//!
//! - **聞いた文として** [`goals`]: 頭の $\forall$・前提・残りの量化・等式（[`Goal`]）
//! - **公理として** [`laws`]: 等式の並び（[`Equation`]）。$\exists$ は、名前の付いた定数・関数にする（$\forall a\,\exists b\ a\star b=e$ は、$b$ を $a$ で決まる
//!   $b(a)$ と書いた $a\star b(a)=e$）。どちらでも、同じ記号の表があることは変わらない

use super::models::{Equation, Goal, Shape, Tree};

/// 1 変数・2 変数の関数の書き方
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Face {
    /// 後ろの $^{-1}$
    Inverse,
    /// 前の −
    Minus,
    /// ∃ から作った $b(a)$・$x(a,b)$
    Named(String),
}

/// 演算の記号 1 つ
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Sign {
    /// 画面での記号
    pub shown: String,
    /// 画面が行の名前に使う字
    pub page: String,
    /// 和の強さ（積より弱い）か
    pub loose: bool,
}

/// 公理の集まりが使う記号の全部
#[derive(Debug, Clone, Default)]
pub(super) struct Words {
    pub consts: Vec<String>,
    pub unary: Vec<Face>,
    /// 演算（初めから書いてある記号の後ろに、∃ から作った 2 変数の関数の名前）
    pub signs: Vec<Sign>,
    pub made: Vec<String>,
}

impl Words {
    pub fn shape(&self) -> Shape {
        Shape { consts: self.consts.len(), unary: self.unary.len(), ops: self.signs.len() + self.made.len() }
    }
}

/// 文の形。変数は、その行の中の通し番号
#[derive(Debug, Clone)]
pub(super) enum Form {
    Eq(Tree, Tree),
    And(Vec<Form>),
    If(Box<Form>, Box<Form>),
    All(Vec<usize>, Box<Form>),
    Some(Vec<usize>, Box<Form>),
}

impl Form {
    /// 等式の全部に
    pub fn each(&self, f: &mut dyn FnMut(&Tree, &Tree)) {
        match self {
            Form::Eq(l, r) => f(l, r),
            Form::And(v) => v.iter().for_each(|x| x.each(f)),
            Form::If(a, b) => {
                a.each(f);
                b.each(f);
            }
            Form::All(_, b) | Form::Some(_, b) => b.each(f),
        }
    }

    fn put(&self, v: usize, t: &Tree) -> Form {
        let one = |x: &Tree| x.put(&|w| if w == v { t.clone() } else { Tree::Var(w) });
        match self {
            Form::Eq(l, r) => Form::Eq(one(l), one(r)),
            Form::And(x) => Form::And(x.iter().map(|x| x.put(v, t)).collect()),
            Form::If(a, b) => Form::If(Box::new(a.put(v, t)), Box::new(b.put(v, t))),
            Form::All(w, b) => Form::All(w.clone(), Box::new(b.put(v, t))),
            Form::Some(w, b) => Form::Some(w.clone(), Box::new(b.put(v, t))),
        }
    }

    fn uses(&self, v: usize) -> bool {
        let mut out = false;
        self.each(&mut |l, r| out |= l.uses(v) || r.uses(v));
        out
    }

    /// 等式だけの並び
    fn plain(&self) -> Option<Vec<(Tree, Tree)>> {
        match self {
            Form::Eq(l, r) => Some(vec![(l.clone(), r.clone())]),
            Form::And(v) => Some(v.iter().map(Form::plain).collect::<Option<Vec<_>>>()?.concat()),
            _ => None,
        }
    }
}

/// 読めた文 1 つ
#[derive(Debug, Clone)]
pub(super) struct Said {
    pub form: Form,
    /// 変数の名前（通し番号の順）
    pub names: Vec<String>,
    /// 束縛していない文字（どの元でも、と読む）
    pub free: Vec<usize>,
    /// 等式 1 つの中の演算の数の、いちばん多いもの・全部の数
    pub most: usize,
    pub ops: usize,
}

/// 演算の記号を見る口: 位置から、演算の番号と、記号の後ろの位置
pub(super) type At<'a> = &'a dyn Fn(&[char], usize) -> Option<(usize, usize)>;

/// 定数と読む名前（束縛していなければ）
fn constant(n: &str) -> bool {
    let base = n.split('_').next().unwrap_or(n);
    matches!(base, "0" | "1") || n == "e" || n.starts_with("e_") || n == "varepsilon" || n == "epsilon"
}

/// 1 文字と読む、つづりの長い名前
const GREEK: [&str; 12] = ["alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "lambda", "mu", "sigma", "tau", "phi", "psi"];

struct Reader<'a> {
    cs: Vec<char>,
    at: usize,
    sign: At<'a>,
    /// ∀a∈G の G を、公理の台と読んでよいか
    carrier: &'a dyn Fn(&str) -> bool,
    words: &'a mut Words,
    names: Vec<String>,
    free: Vec<usize>,
    scope: Vec<(String, usize)>,
    ops: usize,
    most: usize,
}

/// 開き括弧 `at` に対応する閉じ括弧
fn close(cs: &[char], at: usize) -> Option<usize> {
    let mut depth = 0;
    (at..cs.len()).find(|&k| {
        depth += i32::from(cs[k] == '(') - i32::from(cs[k] == ')');
        depth == 0
    })
}

impl Reader<'_> {
    fn skip(&mut self) {
        while self.cs.get(self.at) == Some(&' ') {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip();
        let hit = self.cs.get(self.at) == Some(&c);
        self.at += usize::from(hit);
        hit
    }

    fn name(&mut self) -> Option<String> {
        self.skip();
        let from = self.at;
        if self.cs.get(from).is_some_and(|c| matches!(c, '0' | '1')) {
            self.at += 1;
            if self.cs.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                return None;
            }
        } else {
            while self.cs.get(self.at).is_some_and(|c| c.is_ascii_lowercase()) {
                self.at += 1;
            }
        }
        let word: String = self.cs[from..self.at].iter().collect();
        if word.chars().count() != 1 && !GREEK.contains(&word.as_str()) {
            return None;
        }
        // 添字 e_1・e_(G)
        if self.cs.get(self.at) == Some(&'_') {
            self.at += 1;
            let open = self.cs.get(self.at) == Some(&'(');
            self.at += usize::from(open);
            let start = self.at;
            while self.cs.get(self.at).is_some_and(|c| c.is_ascii_alphanumeric()) {
                self.at += 1;
            }
            let index: String = self.cs[start..self.at].iter().collect();
            if index.is_empty() || open && !self.eat(')') {
                return None;
            }
            return Some(format!("{word}_{index}"));
        }
        Some(word)
    }

    /// 新しい変数
    fn bind(&mut self, n: &str) -> usize {
        self.names.push(n.to_string());
        self.names.len() - 1
    }

    fn unary(&mut self, f: Face) -> usize {
        let v = &mut self.words.unary;
        v.iter().position(|x| *x == f).unwrap_or_else(|| {
            v.push(f);
            v.len() - 1
        })
    }

    fn letter(&mut self) -> Option<Tree> {
        let n = self.name()?;
        if let Some((_, v)) = self.scope.iter().rev().find(|s| s.0 == n) {
            return Some(Tree::Var(*v));
        }
        if let Some(k) = self.words.consts.iter().position(|c| *c == n) {
            return Some(Tree::Const(k));
        }
        if constant(&n) {
            self.words.consts.push(n);
            return Some(Tree::Const(self.words.consts.len() - 1));
        }
        if let Some(v) = self.free.iter().find(|v| self.names[**v] == n) {
            return Some(Tree::Var(*v));
        }
        let v = self.bind(&n);
        self.free.push(v);
        Some(Tree::Var(v))
    }

    fn factor(&mut self) -> Option<Tree> {
        if self.eat('-') || self.eat('−') {
            let t = self.factor()?;
            return Some(Tree::Inv(self.unary(Face::Minus), Box::new(t)));
        }
        let mut t = if self.eat('(') {
            let t = self.expression()?;
            if !self.eat(')') {
                return None;
            }
            t
        } else {
            self.letter()?
        };
        // 後ろの ^(-1)・^(⋆n)
        while self.eat('^') {
            if !self.eat('(') {
                return None;
            }
            if self.eat('-') || self.eat('−') {
                if !self.eat('1') {
                    return None;
                }
                t = Tree::Inv(self.unary(Face::Inverse), Box::new(t));
            } else {
                self.skip();
                let (k, end) = (self.sign)(&self.cs, self.at)?;
                self.at = end;
                self.skip();
                let from = self.at;
                while self.cs.get(self.at).is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
                let n: usize = self.cs[from..self.at].iter().collect::<String>().parse().ok().filter(|n| (1..=12).contains(n))?;
                self.ops += n - 1;
                t = (1..n).fold(t.clone(), |out, _| Tree::Op(k, Box::new(out), Box::new(t.clone())));
            }
            if !self.eat(')') {
                return None;
            }
        }
        Some(t)
    }

    /// 強さが `loose` の演算を、左から順に
    fn level(&mut self, loose: bool) -> Option<Tree> {
        let mut t = if loose { self.level(false)? } else { self.factor()? };
        loop {
            self.skip();
            let Some((k, end)) = (self.sign)(&self.cs, self.at).filter(|(k, _)| self.words.signs[*k].loose == loose) else { return Some(t) };
            self.at = end;
            self.ops += 1;
            let r = if loose { self.level(false)? } else { self.factor()? };
            t = Tree::Op(k, Box::new(t), Box::new(r));
        }
    }

    fn expression(&mut self) -> Option<Tree> {
        self.level(true)
    }

    /// 等式の並び $s=t=u$（最後のものと比べる）
    fn chain(&mut self) -> Option<Form> {
        let mut all = Vec::new();
        let mut from = self.ops;
        loop {
            all.push(self.expression()?);
            // 等式 1 つの演算の数
            if all.len() == 2 {
                self.most = self.most.max(self.ops - from);
            }
            if !self.eat('=') {
                break;
            }
            if all.len() == 1 {
                continue;
            }
            from = self.ops;
        }
        let last = all.pop()?;
        let mut v: Vec<Form> = all.into_iter().map(|t| Form::Eq(t, last.clone())).collect();
        match v.len() {
            0 => None,
            1 => v.pop(),
            _ => Some(Form::And(v)),
        }
    }

    fn unit(&mut self) -> Option<Form> {
        self.skip();
        match self.cs.get(self.at)? {
            '@' => self.formula(),
            '(' => {
                let end = close(&self.cs, self.at)?;
                if !self.cs[self.at..end].contains(&'=') {
                    return self.chain();
                }
                self.at += 1;
                let f = self.formula()?;
                self.eat(')').then_some(f)
            }
            _ => self.chain(),
        }
    }

    fn joined(&mut self) -> Option<Form> {
        let mut v = vec![self.unit()?];
        while self.eat('∧') || self.eat(',') {
            v.push(self.unit()?);
        }
        if v.len() == 1 { v.pop() } else { Some(Form::And(v)) }
    }

    /// 頭の量化 1 つ: ∀ か、文字
    fn quantifier(&mut self) -> Option<(bool, String)> {
        self.skip();
        let rest: String = self.cs[self.at..].iter().collect();
        let every = if rest.starts_with("@forall(") { true } else if rest.starts_with("@exists(") { false } else { return None };
        let open = self.at + 7;
        let end = close(&self.cs, open)?;
        let inner: String = self.cs[open + 1..end].iter().collect();
        let (n, set) = inner.split_once('∈').map_or((inner.as_str(), None), |(n, s)| (n, Some(s)));
        if set.is_some_and(|s| !(self.carrier)(s.trim())) || n.contains(',') {
            return None;
        }
        self.at = end + 1;
        // 文字 1 つだけか
        let mut own = Reader { cs: n.trim().chars().collect(), at: 0, sign: self.sign, carrier: self.carrier, words: &mut Words::default(), names: Vec::new(), free: Vec::new(), scope: Vec::new(), ops: 0, most: 0 };
        let name = own.name().filter(|_| own.at == own.cs.len())?;
        Some((every, name))
    }

    fn formula(&mut self) -> Option<Form> {
        self.skip();
        if self.cs.get(self.at) == Some(&'@') {
            let (every, n) = self.quantifier()?;
            let mut names = vec![n];
            while self.eat(',') {}
            // ∀a,b,c (…) の最後の文字は、画面から、式の前に残って届く
            if let (Some(c), Some(' '), Some(d)) = (self.cs.get(self.at), self.cs.get(self.at + 1), self.cs.get(self.at + 2)) {
                if c.is_ascii_lowercase() && (*d == '(' || d.is_ascii_lowercase()) {
                    names.push(c.to_string());
                    self.at += 2;
                }
            }
            let before = self.scope.len();
            let vs: Vec<usize> = names.iter().map(|n| {
                let v = self.bind(n);
                self.scope.push((n.clone(), v));
                v
            }).collect();
            let body = Box::new(self.formula()?);
            self.scope.truncate(before);
            return Some(if every { Form::All(vs, body) } else { Form::Some(vs, body) });
        }
        let left = self.joined()?;
        if self.eat('⇒') {
            return Some(Form::If(Box::new(left), Box::new(self.formula()?)));
        }
        if self.eat('⇔') {
            let right = self.joined()?;
            return Some(Form::And(vec![Form::If(Box::new(left.clone()), Box::new(right.clone())), Form::If(Box::new(right), Box::new(left))]));
        }
        Some(left)
    }
}

/// 行の文を読む。読めなければ `words` は変えない
pub(super) fn read(text: &str, sign: At, carrier: &dyn Fn(&str) -> bool, words: &mut Words) -> Option<Said> {
    let mut own = words.clone();
    let mut r = Reader { cs: text.chars().collect(), at: 0, sign, carrier, words: &mut own, names: Vec::new(), free: Vec::new(), scope: Vec::new(), ops: 0, most: 0 };
    let form = r.formula()?;
    r.skip();
    if r.at != r.cs.len() {
        return None;
    }
    let said = Said { form, names: r.names, free: r.free, most: r.most, ops: r.ops };
    *words = own;
    Some(said)
}

/// 聞いた文 1 つと、変数の名前（番号の順）
#[derive(Debug, Clone)]
pub(super) struct Asked {
    pub goal: Goal,
    pub names: Vec<String>,
}

/// 通し番号の変数を、`order` の位置の番号に
fn renumbered(t: &Tree, order: &[usize]) -> Tree {
    t.put(&|v| Tree::Var(order.iter().position(|o| *o == v).unwrap_or(0)))
}

/// 前提の等式（通し番号のまま。前提の中の ∀ の変数・条件）
struct Premise {
    own: Vec<usize>,
    given: Vec<(Tree, Tree)>,
    left: Tree,
    right: Tree,
}

/// 前提を等式の並びに。`lead` には、前提の ∃ の変数を足す（頭の ∀ と同じ）
fn premises(f: &Form, own: &[usize], lead: &mut Vec<usize>, out: &mut Vec<Premise>) -> Option<()> {
    match f {
        Form::Eq(l, r) => out.push(Premise { own: own.to_vec(), given: Vec::new(), left: l.clone(), right: r.clone() }),
        Form::And(v) => v.iter().try_for_each(|x| premises(x, own, lead, out))?,
        Form::All(vs, b) => premises(b, &[own, vs].concat(), lead, out)?,
        Form::Some(vs, b) if own.is_empty() => {
            lead.extend(vs);
            premises(b, own, lead, out)?;
        }
        Form::Some(..) => return None,
        Form::If(a, b) => {
            let given = a.plain()?;
            for (l, r) in b.plain()? {
                out.push(Premise { own: own.to_vec(), given: given.clone(), left: l, right: r });
            }
        }
    }
    Some(())
}

/// 聞いた文にする（等式ごと）。この形で調べられなければ None
pub(super) fn goals(s: &Said) -> Option<Vec<Asked>> {
    fn walk(s: &Said, f: &Form, lead: &[usize], given: &[&Form], out: &mut Vec<Asked>) -> Option<()> {
        match f {
            Form::All(vs, b) => walk(s, b, &[lead, vs].concat(), given, out),
            Form::If(a, b) => walk(s, b, lead, &[given, &[&**a]].concat(), out),
            // 前提の後で同じ文の全部を言う（等式だけの並びも、1 つずつ）
            Form::And(v) => v.iter().try_for_each(|x| walk(s, x, lead, given, out)),
            Form::Eq(..) | Form::Some(..) => {
                let (mut lead, mut list) = (lead.to_vec(), Vec::new());
                given.iter().try_for_each(|g| premises(g, &[], &mut lead, &mut list))?;
                let (mut rest, mut body) = (Vec::new(), f);
                let mut order = lead.clone();
                while let Form::All(vs, b) | Form::Some(vs, b) = body {
                    rest.extend(vs.iter().map(|_| matches!(body, Form::All(..))));
                    order.extend(vs);
                    body = b;
                }
                let one = |t: &Tree| renumbered(t, &order);
                let all = body.plain()?.iter().map(|(l, r)| (one(l), one(r))).collect();
                let given = list
                    .iter()
                    .map(|p| {
                        let order = [&lead[..], &p.own].concat();
                        let one = |t: &Tree| renumbered(t, &order);
                        Equation { left: one(&p.left), right: one(&p.right), vars: order.len(), given: p.given.iter().map(|(l, r)| (one(l), one(r))).collect() }
                    })
                    .collect();
                out.push(Asked { goal: Goal { vars: lead.len(), given, rest, all }, names: order.iter().map(|v| s.names[*v].clone()).collect() });
                Some(())
            }
        }
    }
    let mut out = Vec::new();
    walk(s, &s.form, &s.free, &[], &mut out)?;
    Some(out)
}

/// 公理の等式にする。∃ の文字は、`words` に足した定数・関数に。この形を公理にできなければ None（`words` は変えない）
pub(super) fn laws(s: &Said, words: &mut Words) -> Option<Vec<Equation>> {
    fn walk(s: &Said, f: &Form, up: &[usize], words: &mut Words, out: &mut Vec<Equation>) -> Option<()> {
        match f {
            Form::All(vs, b) => walk(s, b, &[up, vs].concat(), words, out),
            Form::And(v) => v.iter().try_for_each(|x| walk(s, x, up, words, out)),
            Form::Some(vs, b) => {
                let mut b = (**b).clone();
                for v in vs {
                    let of: Vec<Tree> = up.iter().filter(|u| b.uses(**u)).map(|u| Tree::Var(*u)).collect();
                    let n = &s.names[*v];
                    let t = match &of[..] {
                        [] => {
                            words.consts.push(n.clone());
                            Tree::Const(words.consts.len() - 1)
                        }
                        [a] => {
                            words.unary.push(Face::Named(n.clone()));
                            Tree::Inv(words.unary.len() - 1, Box::new(a.clone()))
                        }
                        [a, c] => {
                            words.made.push(n.clone());
                            Tree::Op(words.signs.len() + words.made.len() - 1, Box::new(a.clone()), Box::new(c.clone()))
                        }
                        _ => return None,
                    };
                    b = b.put(*v, &t);
                }
                walk(s, &b, up, words, out)
            }
            Form::If(a, b) => {
                let given = a.plain()?;
                for (l, r) in b.plain()? {
                    out.push(equation(&l, &r, &given, up));
                }
                Some(())
            }
            Form::Eq(l, r) => {
                out.push(equation(l, r, &[], up));
                Some(())
            }
        }
    }
    let mut own = words.clone();
    let mut out = Vec::new();
    walk(s, &s.form, &s.free, &mut own, &mut out)?;
    *words = own;
    Some(out)
}

/// 出てくる文字だけの等式
fn equation(l: &Tree, r: &Tree, given: &[(Tree, Tree)], up: &[usize]) -> Equation {
    let used: Vec<usize> = up.iter().copied().filter(|v| l.uses(*v) || r.uses(*v) || given.iter().any(|(a, b)| a.uses(*v) || b.uses(*v))).collect();
    let one = |t: &Tree| renumbered(t, &used);
    Equation { left: one(l), right: one(r), vars: used.len(), given: given.iter().map(|(a, b)| (one(a), one(b))).collect() }
}

/// 演算 `k` の、単位元の式 $a\star c=a$（`c` は定数）・逆元の式 $a\star f(a)=c$ か
pub(super) fn unit_like(e: &Equation) -> Option<usize> {
    let one = |l: &Tree, r: &Tree| match l {
        Tree::Op(k, a, b) if matches!((&**a, &**b, r), (Tree::Var(v), Tree::Const(_), Tree::Var(w)) | (Tree::Const(_), Tree::Var(v), Tree::Var(w)) if v == w) => Some(*k),
        _ => None,
    };
    one(&e.left, &e.right).or_else(|| one(&e.right, &e.left))
}

/// [`unit_like`] の、逆元の式
pub(super) fn inverse_like(e: &Equation) -> Option<usize> {
    let pair = |a: &Tree, b: &Tree| matches!((a, b), (Tree::Var(v), Tree::Inv(_, t)) | (Tree::Inv(_, t), Tree::Var(v)) if **t == Tree::Var(*v));
    let one = |l: &Tree, r: &Tree| match l {
        Tree::Op(k, a, b) if pair(a, b) && matches!(r, Tree::Const(_)) => Some(*k),
        _ => None,
    };
    one(&e.left, &e.right).or_else(|| one(&e.right, &e.left))
}

/// 文が、∃ を使うか
pub(super) fn exists(f: &Form) -> bool {
    match f {
        Form::Some(..) => true,
        Form::Eq(..) => false,
        Form::And(v) => v.iter().any(exists),
        Form::If(a, b) => exists(a) || exists(b),
        Form::All(_, b) => exists(b),
    }
}

/// 文が、⇒ を使うか
pub(super) fn conditional(f: &Form) -> bool {
    match f {
        Form::If(..) => true,
        Form::Eq(..) => false,
        Form::And(v) => v.iter().any(conditional),
        Form::All(_, b) | Form::Some(_, b) => conditional(b),
    }
}
