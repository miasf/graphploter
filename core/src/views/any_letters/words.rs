//! 文を字句に分ける所と、論理の記号（¬・∧・∨・⇒・⇔・括弧）の読み。原子の文（$A\subseteq B$・$P(x)$ など）の読み方は、使う側が渡す。

#[derive(Debug, Clone, PartialEq)]
pub(super) enum T {
    /// 1 文字の名前（番号つき `A_1`・ギリシャ文字 `phi` も）
    Name(String),
    Num(f64),
    /// `@cl`・`@interior`・`@forall`・`@supof`・`max` などの言葉（`conj` は `@cl` と別に残す）
    Word(&'static str),
    /// 逆 `^(-1)`・補集合 `^(c)`・開核 `^(°)` の印
    Inverse,
    Complement,
    Circle,
    Sign(char),
}

const WORDS: [&str; 18] = ["@interior", "@forall", "@exists", "@unique", "@supof", "@infof", "@maxof", "@minof", "@cl", "@ext", "@sup", "@inf", "conj", "{cl}", "{int}", "{id}", "max", "min"];
/// 写像の性質の言葉
const SAID: [(&str, &str); 6] = [("は単射", "単射"), ("が単射", "単射"), ("は全射", "全射"), ("が全射", "全射"), ("は全単射", "全単射"), ("が全単射", "全単射")];
const GREEK: [&str; 14] = ["alpha", "beta", "gamma", "delta", "theta", "lambda", "sigma", "varphi", "phi", "psi", "rho", "tau", "pi", "chi"];
const MARKS: [(&str, T); 8] = [("^(-1)", T::Inverse), ("^(c)", T::Complement), ("^c", T::Complement), ("ᶜ", T::Complement), ("^(C)", T::Complement), ("^(°)", T::Circle), ("^°", T::Circle), ("°", T::Circle)];

/// 知らない字があれば None
pub(super) fn tokens(text: &str) -> Option<Vec<T>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start();
    'next: while let Some(c) = rest.chars().next() {
        for (w, t) in SAID {
            if let Some(r) = rest.strip_prefix(w) {
                out.push(T::Word(t));
                rest = r.trim_start();
                continue 'next;
            }
        }
        for w in WORDS {
            if let Some(r) = rest.strip_prefix(w) {
                // maximum のような、続きのある名前は言葉でない
                if w.starts_with(['@', '{']) || !r.starts_with(|c: char| c.is_ascii_alphanumeric()) {
                    out.push(T::Word(w));
                    rest = r.trim_start();
                    continue 'next;
                }
            }
        }
        for (w, t) in &MARKS {
            if let Some(r) = rest.strip_prefix(w) {
                out.push(t.clone());
                rest = r.trim_start();
                continue 'next;
            }
        }
        if c == '{' {
            let end = rest.find('}')?;
            let name = &rest[1..end];
            if !(name.starts_with("cal_") || GREEK.contains(&name)) {
                return None;
            }
            out.push(T::Name(rest[..=end].into()));
            rest = rest[end + 1..].trim_start();
            continue;
        }
        if c.is_ascii_alphabetic() {
            let run = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
            let len = if GREEK.contains(&&rest[..run]) { run } else { 1 };
            // AB・sin のような続きは、この文でない（xRy は関係の書き方）
            if len < run {
                return None;
            }
            let mut name = rest[..len].to_string();
            rest = &rest[len..];
            if let Some(sub) = rest.strip_prefix('_') {
                let (inner, after) = match sub.strip_prefix('(') {
                    Some(s) => s.split_once(')')?,
                    None => sub.split_at(sub.find(|c: char| !c.is_ascii_digit()).unwrap_or(sub.len())),
                };
                if inner.is_empty() || !inner.chars().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                name = format!("{name}_{inner}");
                rest = after;
            }
            out.push(T::Name(name));
            rest = rest.trim_start();
            continue;
        }
        if c.is_ascii_digit() {
            let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(rest.len());
            out.push(T::Num(rest[..end].parse().ok()?));
            rest = rest[end..].trim_start();
            continue;
        }
        let two = [("<=", '≤'), (">=", '≥')].into_iter().find(|(w, _)| rest.starts_with(w));
        if let Some((_, s)) = two {
            out.push(T::Sign(s));
            rest = rest[2..].trim_start();
            continue;
        }
        if !"()∪∩∖△∅∈∉⊆⊂⊇⊃⊊⊋⊈⊄=≠<>≤≥+-*/∧∨¬⇒⇐⇔,∂∘ℝ∁".contains(c) {
            return None;
        }
        out.push(T::Sign(c));
        rest = rest[c.len_utf8()..].trim_start();
    }
    Some(out)
}

/// 論理の記号でつないだ文。原子は番号
#[derive(Debug, Clone, PartialEq)]
pub(super) enum F {
    Atom(usize),
    Not(Box<F>),
    And(Box<F>, Box<F>),
    Or(Box<F>, Box<F>),
    Then(Box<F>, Box<F>),
    Same(Box<F>, Box<F>),
}

impl F {
    /// 原子 k の真偽が `mask` の k 桁目のときの真偽
    pub fn holds(&self, mask: u32) -> bool {
        match self {
            F::Atom(k) => mask >> k & 1 == 1,
            F::Not(a) => !a.holds(mask),
            F::And(a, b) => a.holds(mask) && b.holds(mask),
            F::Or(a, b) => a.holds(mask) || b.holds(mask),
            F::Then(a, b) => !a.holds(mask) || b.holds(mask),
            F::Same(a, b) => a.holds(mask) == b.holds(mask),
        }
    }

    /// 「（どれも成り立つ文の）かつ ⇒ かつ」の形か。仮定を満たす例を 1 つの連結な空間で作れる
    pub fn plain(&self) -> bool {
        fn all(f: &F) -> bool {
            match f {
                F::Atom(_) => true,
                F::And(a, b) => all(a) && all(b),
                _ => false,
            }
        }
        match self {
            F::Then(a, b) => all(a) && (all(b) || b.plain()),
            F::Same(a, b) => all(a) && all(b),
            F::And(a, b) => a.plain() && b.plain(),
            f => all(f),
        }
    }
}

/// 文の読み手。原子の読み方は `atom`（読めなければ None。位置は読み手が戻す）
pub(super) struct Reader<A> {
    pub t: Vec<T>,
    pub at: usize,
    pub atoms: Vec<A>,
}

impl<A: PartialEq> Reader<A> {
    pub fn new(t: Vec<T>) -> Reader<A> {
        Reader { t, at: 0, atoms: Vec::new() }
    }

    pub fn peek(&self) -> Option<&T> {
        self.t.get(self.at)
    }

    pub fn sign(&mut self, c: char) -> bool {
        let yes = self.peek() == Some(&T::Sign(c));
        self.at += usize::from(yes);
        yes
    }

    pub fn word(&mut self, w: &str) -> bool {
        let yes = matches!(self.peek(), Some(T::Word(x)) if *x == w);
        self.at += usize::from(yes);
        yes
    }

    pub fn put(&mut self, a: A) -> F {
        let k = self.atoms.iter().position(|b| *b == a).unwrap_or_else(|| {
            self.atoms.push(a);
            self.atoms.len() - 1
        });
        F::Atom(k)
    }

    /// 行の全体が 1 つの文なら、その文
    pub fn whole(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        let f = self.formula(atom)?;
        (self.at == self.t.len()).then_some(f)
    }

    fn formula(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        let mut last = self.then(atom)?;
        let mut out: Option<F> = None;
        while self.sign('⇔') {
            let next = self.then(atom)?;
            let link = F::Same(Box::new(last), Box::new(next.clone()));
            out = Some(match out {
                Some(f) => F::And(Box::new(f), Box::new(link)),
                None => link,
            });
            last = next;
        }
        Some(out.unwrap_or(last))
    }

    fn then(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        let a = self.or(atom)?;
        if self.sign('⇒') {
            return Some(F::Then(Box::new(a), Box::new(self.then(atom)?)));
        }
        if self.sign('⇐') {
            return Some(F::Then(Box::new(self.or(atom)?), Box::new(a)));
        }
        Some(a)
    }

    fn or(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        let mut a = self.and(atom)?;
        while self.sign('∨') {
            a = F::Or(Box::new(a), Box::new(self.and(atom)?));
        }
        Some(a)
    }

    fn and(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        let mut a = self.not(atom)?;
        while self.sign('∧') {
            a = F::And(Box::new(a), Box::new(self.not(atom)?));
        }
        Some(a)
    }

    fn not(&mut self, atom: &mut dyn FnMut(&mut Self) -> Option<F>) -> Option<F> {
        if self.sign('¬') {
            return Some(F::Not(Box::new(self.not(atom)?)));
        }
        let from = self.at;
        let known = self.atoms.len();
        if let Some(f) = atom(self) {
            return Some(f);
        }
        self.at = from;
        self.atoms.truncate(known);
        // 文を囲む括弧
        self.sign('(').then_some(())?;
        let f = self.formula(atom)?;
        self.sign(')').then_some(f)
    }
}

/// 画面に出す名前（`A_1` → A₁）
pub(super) fn shown(name: &str) -> String {
    let greek = |n: &str| match n {
        "phi" | "varphi" => "φ",
        "psi" => "ψ",
        "sigma" => "σ",
        "tau" => "τ",
        "pi" => "π",
        "rho" => "ρ",
        "alpha" => "α",
        "beta" => "β",
        "gamma" => "γ",
        "delta" => "δ",
        "theta" => "θ",
        "lambda" => "λ",
        "chi" => "χ",
        _ => "",
    };
    let bare = name.trim_matches(['{', '}']);
    let bare = bare.strip_prefix("cal_").unwrap_or(bare);
    let (head, sub) = bare.split_once('_').unwrap_or((bare, ""));
    let head = if greek(head).is_empty() { head } else { greek(head) };
    let low = |c: char| c.to_digit(10).and_then(|d| char::from_u32(0x2080 + d)).unwrap_or(c);
    format!("{head}{}", sub.chars().map(low).collect::<String>())
}
