//! 行を 1 階の論理の文にする。写像の言葉（単射・全射・∘・逆写像・id）と、同値類 $[a]$ を定義の文に開く

use super::{iff, not, then, Claim, Form, Term};
use crate::textbook::Sheet;

#[derive(Debug, Clone, PartialEq)]
enum T {
    Name(String),
    /// 大文字の集合の名前
    Space(String),
    /// 全単射は 2 つの言葉
    Word(bool, bool),
    /// 関係の性質: 反射・対称・推移・反対称
    Trait([bool; 4]),
    /// `@forall(`・`@exists(`・`@unique(`（開く括弧まで）
    Quant(char),
    /// `@gauss(`・`[`
    Class(char),
    Inverse,
    Same,
    Sign(char),
}

/// 宣言が無くても写像と読む文字
const MAPS: [&str; 7] = ["f", "g", "h", "phi", "varphi", "psi", "k"];
const GREEK: [&str; 6] = ["phi", "varphi", "psi", "alpha", "beta", "gamma"];

fn tokens(text: &str) -> Option<Vec<T>> {
    let s: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let mut rest = s.as_str();
    let mut out = Vec::new();
    'next: while let Some(c) = rest.chars().next() {
        for (word, t) in [
            ("は単射", T::Word(true, false)), ("が単射", T::Word(true, false)), ("は全射", T::Word(false, true)), ("が全射", T::Word(false, true)),
            ("は全単射", T::Word(true, true)), ("が全単射", T::Word(true, true)), ("@forall(", T::Quant('∀')), ("@exists(", T::Quant('∃')), ("@unique(", T::Quant('!')),
            ("は反射的", T::Trait([true, false, false, false])), ("は対称的", T::Trait([false, true, false, false])), ("は推移的", T::Trait([false, false, true, false])), ("は反対称的", T::Trait([false, false, false, true])),
            ("が反射的", T::Trait([true, false, false, false])), ("が対称的", T::Trait([false, true, false, false])), ("が推移的", T::Trait([false, false, true, false])), ("が反対称的", T::Trait([false, false, false, true])),
            ("は同値関係", T::Trait([true, true, true, false])), ("は半順序関係", T::Trait([true, false, true, true])), ("は順序関係", T::Trait([true, false, true, true])), ("は半順序", T::Trait([true, false, true, true])),
            ("@gauss(", T::Class(')')), ("[", T::Class(']')), ("^(-1)", T::Inverse), ("{id}", T::Same),
        ] {
            if let Some(r) = rest.strip_prefix(word) {
                out.push(t);
                rest = r;
                // id_X・「単射である」
                if word == "{id}" {
                    rest = rest.strip_prefix('_').map_or(rest, |r| r.trim_start_matches(|c: char| c.is_ascii_uppercase() || "()".contains(c)));
                }
                rest = rest.strip_prefix("である").unwrap_or(rest);
                continue 'next;
            }
        }
        let braced = c == '{';
        if braced || c.is_ascii_alphabetic() {
            let (name, after) = if braced {
                let end = rest.find('}')?;
                GREEK.contains(&&rest[1..end]).then_some(())?;
                (rest[1..end].to_string(), &rest[end + 1..])
            } else {
                let run = rest.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(rest.len());
                // xRy は (x, y) ∈ R
                let b = rest.as_bytes();
                if run == 3 && b[0].is_ascii_lowercase() && b[1].is_ascii_uppercase() && b[2].is_ascii_lowercase() && !rest[run..].starts_with(['_', '(']) {
                    out.extend([T::Name(rest[..1].into()), T::Space(rest[1..2].into()), T::Name(rest[2..3].into())]);
                    rest = &rest[3..];
                    continue;
                }
                // ab のような並びは、積
                (run == 1 || GREEK.contains(&&rest[..run])).then_some(())?;
                (rest[..run].to_string(), &rest[run..])
            };
            let (mut name, mut after) = (name, after);
            if let Some(sub) = after.strip_prefix('_') {
                let (inner, next) = match sub.strip_prefix('(') {
                    Some(s) => s.split_once(')')?,
                    None => sub.split_at(sub.find(|c: char| !c.is_ascii_digit()).unwrap_or(sub.len())),
                };
                (!inner.is_empty() && inner.chars().all(|c| c.is_ascii_digit())).then_some(())?;
                name = format!("{name}_{inner}");
                after = next;
            }
            // x' は別の文字。f'(x) は微分なので読まない
            while let Some(next) = after.strip_prefix('\'') {
                (!next.starts_with('(')).then_some(())?;
                name.push('\'');
                after = next;
            }
            out.push(if c.is_ascii_uppercase() { T::Space(name) } else { T::Name(name) });
            rest = after;
            continue;
        }
        "()∘=≠∼∈∉∩∪⊂⊆⊃⊇∅∧∨¬⇒⇐⇔,]".contains(c).then_some(())?;
        out.push(T::Sign(c));
        rest = &rest[c.len_utf8()..];
    }
    Some(out)
}

pub(super) struct Made {
    pub claim: Claim,
    /// 条件のつもりかもしれない短い行か（真のときだけ答える）
    pub short: bool,
    pub notes: Vec<String>,
    /// 「どの写像 f, g でも」
    pub every: String,
}

#[derive(Clone)]
struct Reader<'a> {
    t: Vec<T>,
    at: usize,
    sheet: &'a Sheet<'a>,
    row: &'a str,
    /// 集合（同じと分かったものは、番号をまとめる）
    up: Vec<usize>,
    named: Vec<(String, usize)>,
    vars: Vec<usize>,
    scope: Vec<(String, usize)>,
    free: Vec<(String, usize)>,
    maps: Vec<(String, usize, usize)>,
    axioms: Vec<Form>,
    related: Option<usize>,
    classes: bool,
    rels: Vec<(String, usize, usize)>,
    /// 大文字を関係と読むか（(x,y)∈R・xRy・「R は推移的」がある）
    relational: bool,
}

/// 関係の式
#[derive(Clone)]
enum Rex {
    Base(usize),
    Turn(Box<Rex>),
    /// S∘R（左が後）
    After(Box<Rex>, Box<Rex>),
    Any(Vec<Rex>),
    All(Vec<Rex>),
}

/// 大文字を挟む $xRy$ があるか
pub(super) fn infix(row: &str) -> bool {
    let b = row.as_bytes();
    let letter = |k: Option<&u8>| k.is_some_and(u8::is_ascii_alphabetic);
    (0..b.len().saturating_sub(2)).any(|k| b[k].is_ascii_lowercase() && b[k + 1].is_ascii_uppercase() && b[k + 2].is_ascii_lowercase() && !letter(b.get(k + 3)) && (k == 0 || !letter(b.get(k - 1))))
}

/// 関係 `n` を条件で決める行 $xRy\Leftrightarrow\dots$・$(x,y)\in R\Leftrightarrow\dots$ か
pub(in crate::textbook) fn stated(line: &str, n: &str) -> bool {
    let Some((head, _)) = line.split_once('⇔') else { return false };
    let head: String = head.chars().filter(|c| !c.is_whitespace() && *c != ':').collect();
    let b = head.as_bytes();
    let between = b.len() == n.len() + 2 && head[1..].starts_with(n) && b[0].is_ascii_lowercase() && b[b.len() - 1].is_ascii_lowercase();
    between || head.strip_suffix(n).is_some_and(|h| h.ends_with('∈'))
}

/// 関係と読む印があるか
fn relational(t: &[T]) -> bool {
    t.windows(3).any(|w| matches!(w, [T::Name(_), T::Space(_), T::Name(_)] | [T::Sign(')'), T::Sign('∈' | '∉'), T::Space(_) | T::Sign('(')])) || t.windows(2).any(|w| matches!(w, [T::Space(_), T::Trait(_)]))
}

impl Reader<'_> {
    fn space(&mut self) -> usize {
        self.up.push(self.up.len());
        self.up.len() - 1
    }

    fn root(&self, mut k: usize) -> usize {
        while self.up[k] != k {
            k = self.up[k];
        }
        k
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.up[a] = b;
    }

    fn named(&mut self, n: &str) -> usize {
        if let Some(s) = self.named.iter().find(|s| s.0 == n) {
            return s.1;
        }
        let k = self.space();
        self.named.push((n.into(), k));
        k
    }

    fn var(&mut self, space: usize) -> usize {
        self.vars.push(space);
        self.vars.len() - 1
    }

    /// ほかの行か、スライダーで決めた名前か
    fn known(&self, n: &str) -> bool {
        self.sheet.params.contains_key(n) || crate::expand::is_defined(n) || matches!(n, "e" | "i") || self.sheet.lines.iter().any(|l| l.trim() != self.row && !l.contains('→') && crate::views::unnamed_sets::settles(l, n))
    }

    fn sign(&mut self, c: char) -> Option<()> {
        (self.t.get(self.at) == Some(&T::Sign(c))).then(|| self.at += 1)
    }

    fn attempt<X>(&mut self, f: impl FnOnce(&mut Self) -> Option<X>) -> Option<X> {
        let kept = self.clone();
        let out = f(self);
        if out.is_none() {
            *self = kept;
        }
        out
    }

    fn map(&mut self, n: &str) -> Option<usize> {
        if let Some(k) = self.maps.iter().position(|m| m.0 == n) {
            return Some(k);
        }
        if self.scope.iter().any(|s| s.0 == n) || !MAPS.contains(&n.split(['_', '\'']).next()?) || self.known(n) {
            return None;
        }
        let (a, b) = (self.space(), self.space());
        self.maps.push((n.into(), a, b));
        Some(self.maps.len() - 1)
    }

    /// 逆写像（$f$ は全単射と読む）
    fn inverse(&mut self, k: usize) -> usize {
        let (n, a, b) = self.maps[k].clone();
        let name = format!("{n}⁻¹");
        if let Some(k) = self.maps.iter().position(|m| m.0 == name) {
            return k;
        }
        self.maps.push((name, b, a));
        let back = self.maps.len() - 1;
        for (first, second, space) in [(k, back, a), (back, k, b)] {
            let v = self.var(space);
            self.axioms.push(Form::Each(true, v, Box::new(Form::Equal(Term::App(second, Box::new(Term::App(first, Box::new(Term::Var(v))))), Term::Var(v)))));
        }
        back
    }

    /// 写像の合成（先に使う順）。恒等写像は空
    fn chain(&mut self) -> Option<Vec<usize>> {
        let mut out: Vec<Vec<usize>> = Vec::new();
        loop {
            let mut one = match self.t.get(self.at)?.clone() {
                T::Name(n) => {
                    self.at += 1;
                    vec![self.map(&n)?]
                }
                T::Same => {
                    self.at += 1;
                    Vec::new()
                }
                T::Sign('(') => {
                    self.at += 1;
                    let v = self.chain()?;
                    self.sign(')')?;
                    v
                }
                _ => return None,
            };
            if self.t.get(self.at) == Some(&T::Inverse) {
                self.at += 1;
                one = one.into_iter().rev().map(|k| self.inverse(k)).collect();
            }
            out.push(one);
            if self.sign('∘').is_none() {
                break;
            }
        }
        let chain: Vec<usize> = out.into_iter().rev().flatten().collect();
        for w in chain.windows(2) {
            self.join(self.maps[w[0]].2, self.maps[w[1]].1);
        }
        Some(chain)
    }

    fn apply(chain: &[usize], t: Term) -> Term {
        chain.iter().fold(t, |t, f| Term::App(*f, Box::new(t)))
    }

    fn sort(&self, t: &Term) -> usize {
        match t {
            Term::Var(v) => self.vars[*v],
            Term::App(f, _) => self.maps[*f].2,
        }
    }

    fn term(&mut self) -> Option<Term> {
        if let Some(t) = self.attempt(|r| {
            let chain = r.chain()?;
            (r.sign('(').is_some() && !chain.is_empty()).then_some(())?;
            let inner = r.term()?;
            r.sign(')')?;
            r.join(r.sort(&inner), r.maps[chain[0]].1);
            Some(Reader::apply(&chain, inner))
        }) {
            return Some(t);
        }
        let T::Name(n) = self.t.get(self.at)?.clone() else { return None };
        self.at += 1;
        if let Some(s) = self.scope.iter().rev().chain(&self.free).find(|s| s.0 == n) {
            return Some(Term::Var(s.1));
        }
        if self.maps.iter().any(|m| m.0 == n) || matches!(n.as_str(), "f" | "g" | "h") || self.known(&n) {
            return None;
        }
        let space = self.space();
        let v = self.var(space);
        self.free.push((n, v));
        Some(Term::Var(v))
    }

    fn near(&mut self, a: Term, b: Term) -> Form {
        let space = match self.related {
            Some(s) => s,
            None => {
                let s = self.space();
                self.related = Some(s);
                s
            }
        };
        self.join(self.sort(&a), space);
        self.join(self.sort(&b), space);
        Form::Related(a, b)
    }

    /// 同値類 $[a]$ の代表
    fn class(&mut self) -> Option<Term> {
        let Some(T::Class(end)) = self.t.get(self.at).cloned() else { return None };
        self.at += 1;
        let t = self.term()?;
        self.sign(end)?;
        self.classes = true;
        Some(t)
    }

    /// 類の等式は、同じ元を持つこと。∼ は同値関係なので、定義のまま書く
    fn same_class(&mut self, a: &Term, b: &Term) -> Form {
        let space = self.sort(a);
        let v = self.var(space);
        let (x, y) = (self.near(Term::Var(v), a.clone()), self.near(Term::Var(v), b.clone()));
        Form::Each(true, v, Box::new(iff(x, y)))
    }

    fn relation(&mut self, n: &str) -> Option<usize> {
        if let Some(k) = self.rels.iter().position(|r| r.0 == n) {
            return Some(k);
        }
        if self.named.iter().any(|s| s.0 == n) || self.known(n) || self.sheet.lines.iter().any(|l| l.trim() != self.row && stated(l, n)) {
            return None;
        }
        // 1 つの集合の上の関係とは限らない（S∘R の途中の集合）
        let (a, b) = (self.space(), self.space());
        self.rels.push((n.into(), a, b));
        Some(self.rels.len() - 1)
    }

    fn rex_unit(&mut self) -> Option<Rex> {
        let mut out = match self.t.get(self.at)?.clone() {
            T::Space(n) => {
                self.at += 1;
                Rex::Base(self.relation(&n)?)
            }
            T::Sign('(') => {
                self.at += 1;
                let r = self.rex()?;
                self.sign(')')?;
                r
            }
            _ => return None,
        };
        while self.t.get(self.at) == Some(&T::Inverse) {
            self.at += 1;
            out = Rex::Turn(Box::new(out));
        }
        Some(out)
    }

    fn rex(&mut self) -> Option<Rex> {
        let first = self.rex_unit()?;
        let Some(T::Sign(c @ ('∘' | '∪' | '∩'))) = self.t.get(self.at).cloned() else { return Some(first) };
        let mut all = vec![first];
        while self.sign(c).is_some() {
            all.push(self.rex_unit()?);
        }
        // 違う演算を並べた式は、順が決まらない
        if matches!(self.t.get(self.at), Some(T::Sign('∘' | '∪' | '∩'))) {
            return None;
        }
        Some(match c {
            '∪' => Rex::Any(all),
            '∩' => Rex::All(all),
            _ => all.into_iter().reduce(|s, r| Rex::After(Box::new(s), Box::new(r)))?,
        })
    }

    /// 関係の式の、両側の集合
    fn ends(&mut self, r: &Rex) -> (usize, usize) {
        match r {
            Rex::Base(k) => (self.rels[*k].1, self.rels[*k].2),
            Rex::Turn(r) => {
                let (a, b) = self.ends(r);
                (b, a)
            }
            Rex::After(s, r) => {
                let ((a, b), (c, d)) = (self.ends(r), self.ends(s));
                self.join(b, c);
                (a, d)
            }
            Rex::Any(v) | Rex::All(v) => {
                let all: Vec<(usize, usize)> = v.iter().map(|r| self.ends(r)).collect();
                for w in all.windows(2) {
                    self.join(w[0].0, w[1].0);
                    self.join(w[0].1, w[1].1);
                }
                all[0]
            }
        }
    }

    /// $(a,b)$ が関係の式に入る文
    fn linked(&mut self, r: &Rex, a: &Term, b: &Term) -> Form {
        match r {
            Rex::Base(k) => Form::Holds(*k, a.clone(), b.clone()),
            Rex::Turn(r) => self.linked(r, b, a),
            Rex::After(s, r) => {
                let (_, middle) = self.ends(r);
                let q = self.var(middle);
                let both = vec![self.linked(r, a, &Term::Var(q)), self.linked(s, &Term::Var(q), b)];
                Form::Each(false, q, Box::new(Form::And(both)))
            }
            Rex::Any(v) => Form::Or(v.iter().map(|r| self.linked(r, a, b)).collect()),
            Rex::All(v) => Form::And(v.iter().map(|r| self.linked(r, a, b)).collect()),
        }
    }

    /// 関係の文: (x,y)∈R・xRy・「R は推移的」・R∘R ⊂ R
    fn about_relations(&mut self) -> Option<Form> {
        if let Some(f) = self.attempt(|r| {
            let pair = r.sign('(').is_some();
            let a = r.term()?;
            if !pair {
                let T::Space(n) = r.t.get(r.at)?.clone() else { return None };
                r.at += 1;
                let b = r.term()?;
                let k = r.relation(&n)?;
                let (x, y) = (r.rels[k].1, r.rels[k].2);
                r.join(r.sort(&a), x);
                r.join(r.sort(&b), y);
                return Some(Form::Holds(k, a, b));
            }
            r.sign(',')?;
            let b = r.term()?;
            r.sign(')')?;
            let Some(T::Sign(c @ ('∈' | '∉'))) = r.t.get(r.at).cloned() else { return None };
            r.at += 1;
            let rex = r.rex()?;
            let (x, y) = r.ends(&rex);
            r.join(r.sort(&a), x);
            r.join(r.sort(&b), y);
            let f = r.linked(&rex, &a, &b);
            Some(if c == '∉' { not(f) } else { f })
        }) {
            return Some(f);
        }
        let left = self.rex()?;
        if let Some(T::Trait([reflexive, symmetric, transitive, anti])) = self.t.get(self.at).cloned() {
            self.at += 1;
            let (x, y) = self.ends(&left);
            self.join(x, y);
            let v: Vec<usize> = (0..8).map(|_| self.var(x)).collect();
            let t = |k: usize| Term::Var(v[k]);
            let each = |k: usize, f: Form| Form::Each(true, v[k], Box::new(f));
            let mut all = Vec::new();
            if reflexive {
                all.push(each(0, self.linked(&left, &t(0), &t(0))));
            }
            if symmetric {
                all.push(each(1, each(2, then(self.linked(&left, &t(1), &t(2)), self.linked(&left, &t(2), &t(1))))));
            }
            if transitive {
                let both = Form::And(vec![self.linked(&left, &t(3), &t(4)), self.linked(&left, &t(4), &t(5))]);
                all.push(each(3, each(4, each(5, then(both, self.linked(&left, &t(3), &t(5)))))));
            }
            if anti {
                let both = Form::And(vec![self.linked(&left, &t(6), &t(7)), self.linked(&left, &t(7), &t(6))]);
                all.push(each(6, each(7, then(both, Form::Equal(t(6), t(7))))));
            }
            return Some(if all.len() == 1 { all.pop()? } else { Form::And(all) });
        }
        let Some(T::Sign(c @ ('=' | '≠' | '⊂' | '⊆' | '⊃' | '⊇'))) = self.t.get(self.at).cloned() else { return None };
        self.at += 1;
        let right = self.rex()?;
        let ((a, b), (c1, d1)) = (self.ends(&left), self.ends(&right));
        self.join(a, c1);
        self.join(b, d1);
        let (x, y) = (self.var(a), self.var(b));
        let (l, r) = (self.linked(&left, &Term::Var(x), &Term::Var(y)), self.linked(&right, &Term::Var(x), &Term::Var(y)));
        let body = match c {
            '⊂' | '⊆' => then(l, r),
            '⊃' | '⊇' => then(r, l),
            _ => iff(l, r),
        };
        let all = Form::Each(true, x, Box::new(Form::Each(true, y, Box::new(body))));
        Some(if c == '≠' { not(all) } else { all })
    }

    fn atom(&mut self) -> Option<Form> {
        if self.relational {
            if let Some(f) = self.attempt(Self::about_relations) {
                return Some(f);
            }
        }
        let yes = |f: Form, c: char| if c == '≠' { not(f) } else { f };
        if let Some(f) = self.attempt(|r| {
            let a = r.class()?;
            if r.sign('∩').is_some() {
                let b = r.class()?;
                let Some(T::Sign(c @ ('=' | '≠'))) = r.t.get(r.at).cloned() else { return None };
                r.at += 1;
                r.sign('∅')?;
                let space = r.sort(&a);
                let v = r.var(space);
                let both = Form::And(vec![r.near(Term::Var(v), a), r.near(Term::Var(v), b)]);
                return Some(yes(not(Form::Each(false, v, Box::new(both))), c));
            }
            let Some(T::Sign(c @ ('=' | '≠'))) = r.t.get(r.at).cloned() else { return None };
            r.at += 1;
            let b = r.class()?;
            Some(yes(r.same_class(&a, &b), c))
        }) {
            return Some(f);
        }
        if let Some(f) = self.attempt(|r| {
            let chain = r.chain()?;
            match r.t.get(r.at)?.clone() {
                T::Word(one, onto) if !chain.is_empty() => {
                    r.at += 1;
                    let (from, to) = (r.maps[chain[0]].1, r.maps[chain[chain.len() - 1]].2);
                    let mut all = Vec::new();
                    if one {
                        let (a, b) = (r.var(from), r.var(from));
                        let of = |v| Reader::apply(&chain, Term::Var(v));
                        all.push(Form::Each(true, a, Box::new(Form::Each(true, b, Box::new(then(Form::Equal(of(a), of(b)), Form::Equal(Term::Var(a), Term::Var(b))))))));
                    }
                    if onto {
                        let (y, x) = (r.var(to), r.var(from));
                        all.push(Form::Each(true, y, Box::new(Form::Each(false, x, Box::new(Form::Equal(Reader::apply(&chain, Term::Var(x)), Term::Var(y)))))));
                    }
                    Some(if all.len() == 1 { all.pop()? } else { Form::And(all) })
                }
                // 写像の等式は、どの元でも値が等しいこと
                T::Sign(c @ ('=' | '≠')) => {
                    r.at += 1;
                    let other = r.chain()?;
                    (r.t.get(r.at) != Some(&T::Sign('(')) && !(chain.is_empty() && other.is_empty())).then_some(())?;
                    let space = r.space();
                    for side in [&chain, &other] {
                        if let Some(f) = side.first() {
                            r.join(space, r.maps[*f].1);
                        }
                    }
                    let v = r.var(space);
                    let (a, b) = (Reader::apply(&chain, Term::Var(v)), Reader::apply(&other, Term::Var(v)));
                    r.join(r.sort(&a), r.sort(&b));
                    Some(yes(Form::Each(true, v, Box::new(Form::Equal(a, b))), c))
                }
                _ => None,
            }
        }) {
            return Some(f);
        }
        let a = self.term()?;
        let T::Sign(c) = self.t.get(self.at)?.clone() else { return None };
        self.at += 1;
        match c {
            '=' | '≠' => {
                let b = self.term()?;
                self.join(self.sort(&a), self.sort(&b));
                Some(yes(Form::Equal(a, b), c))
            }
            '∼' => {
                let b = self.term()?;
                Some(self.near(a, b))
            }
            // c ∈ [a]・c ∈ [a] ∩ [b]
            '∈' => {
                let b = self.class()?;
                let mut all = vec![self.near(a.clone(), b)];
                while self.sign('∩').is_some() {
                    let b = self.class()?;
                    all.push(self.near(a.clone(), b));
                }
                Some(if all.len() == 1 { all.pop()? } else { Form::And(all) })
            }
            _ => None,
        }
    }

    /// 位置 `from` から、囲む括弧の終わり（か `end`）までの、括弧の外の `mark` の位置
    fn ahead(&self, from: usize, end: usize, mark: char) -> Option<usize> {
        let mut depth = 0;
        for k in from..end {
            match &self.t[k] {
                T::Sign('(') | T::Quant(_) | T::Class(')') => depth += 1,
                T::Sign(')') if depth == 0 => return None,
                T::Sign(')') => depth -= 1,
                T::Sign(c) if depth == 0 && *c == mark => return Some(k),
                _ => {}
            }
        }
        None
    }

    /// 囲む括弧の終わり
    fn limit(&self, from: usize) -> usize {
        let mut depth = 0;
        for k in from..self.t.len() {
            match &self.t[k] {
                T::Sign('(') | T::Quant(_) | T::Class(')') => depth += 1,
                T::Sign(')') if depth == 0 => return k,
                T::Sign(')') => depth -= 1,
                _ => {}
            }
        }
        self.t.len()
    }

    fn unit(&mut self) -> Option<Form> {
        if self.sign('¬').is_some() {
            return Some(not(self.unit()?));
        }
        if let Some(T::Quant(q)) = self.t.get(self.at).cloned() {
            self.at += 1;
            let T::Name(n) = self.t.get(self.at)?.clone() else { return None };
            self.at += 1;
            let space = if self.sign('∈').is_some() {
                let T::Space(s) = self.t.get(self.at)?.clone() else { return None };
                self.at += 1;
                (!self.known(&s)).then_some(())?;
                self.named(&s)
            } else {
                self.space()
            };
            self.sign(')')?;
            let v = self.var(space);
            self.scope.push((n.clone(), v));
            // ∀x … ⇔ 右 の右に x が無ければ、手前だけに掛ける
            let end = self.limit(self.at);
            let used = |from: usize, to: usize| self.t[from..to].contains(&T::Name(n.clone()));
            let same = self.ahead(self.at, end, '⇔');
            let wide = same.is_some_and(|k| used(k, end));
            let imply = self.ahead(self.at, same.filter(|_| !wide).unwrap_or(end), '⇒');
            let body = if wide {
                self.formula()
            } else if imply.is_some_and(|k| used(k, same.unwrap_or(end))) {
                self.then()
            } else {
                self.or()
            };
            self.scope.pop();
            let body = body?;
            return Some(match q {
                '∀' => Form::Each(true, v, Box::new(body)),
                '∃' => Form::Each(false, v, Box::new(body)),
                // ただ 1 つ: ある v で、どの w でも φ(w) ⇔ w = v
                _ => {
                    let w = self.var(space);
                    let only = iff(body, Form::Equal(Term::Var(v), Term::Var(w)));
                    Form::Each(false, w, Box::new(Form::Each(true, v, Box::new(only))))
                }
            });
        }
        if let Some(f) = self.attempt(Self::atom) {
            return Some(f);
        }
        self.sign('(')?;
        let f = self.formula()?;
        self.sign(')')?;
        Some(f)
    }

    fn and(&mut self) -> Option<Form> {
        let mut v = vec![self.unit()?];
        while self.sign('∧').is_some() {
            v.push(self.unit()?);
        }
        Some(if v.len() == 1 { v.pop()? } else { Form::And(v) })
    }

    fn or(&mut self) -> Option<Form> {
        let mut v = vec![self.and()?];
        while self.sign('∨').is_some() {
            v.push(self.and()?);
        }
        Some(if v.len() == 1 { v.pop()? } else { Form::Or(v) })
    }

    fn then(&mut self) -> Option<Form> {
        let a = self.or()?;
        if self.sign('⇒').is_some() {
            return Some(then(a, self.then()?));
        }
        if self.sign('⇐').is_some() {
            return Some(then(self.or()?, a));
        }
        Some(a)
    }

    fn formula(&mut self) -> Option<Form> {
        let mut last = self.then()?;
        let mut links = Vec::new();
        while self.sign('⇔').is_some() {
            let next = self.then()?;
            links.push(iff(last, next.clone()));
            last = next;
        }
        Some(match links.len() {
            0 => last,
            1 => links.pop()?,
            _ => Form::And(links),
        })
    }

    /// 行の全体を 1 つの文に。動かない文字は、どの元でも
    fn whole(&mut self, t: Vec<T>) -> Option<Form> {
        (self.t, self.at) = (t, 0);
        let f = self.formula()?;
        (self.at == self.t.len()).then_some(())?;
        Some(std::mem::take(&mut self.free).into_iter().rev().fold(f, |f, (_, v)| Form::Each(true, v, Box::new(f))))
    }
}

/// 宣言 `f:X→Y`
fn declaration(line: &str) -> Option<(String, String, String)> {
    let (f, x, y) = if let Some(r) = line.strip_prefix("@groupmap(").and_then(|r| r.strip_suffix(')')) {
        let v: Vec<&str> = r.split(';').collect();
        let [f, x, y] = v[..] else { return None };
        (f, x, y)
    } else {
        let (f, sides) = line.split_once(':')?;
        let (x, y) = sides.split_once('→')?;
        (f, x, y)
    };
    let [T::Name(f)] = &tokens(f)?[..] else { return None };
    Some((f.clone(), x.trim().into(), y.trim().into()))
}

/// 上の行「R は推移的」などで、関係と分かる大文字があるか
fn spoken(t: &[T], others: &[&str]) -> bool {
    others.iter().filter(|l| l.contains('的') || l.contains("関係") || l.contains("順序")).filter_map(|l| tokens(l)).any(|l| relational(&l) && l.iter().any(|n| matches!(n, T::Space(_)) && t.contains(n)))
}

pub(super) fn claim(row: &str, sheet: &Sheet) -> Option<Made> {
    let t = tokens(row)?;
    let logic = t.iter().any(|t| matches!(t, T::Quant(_) | T::Sign('⇒' | '⇔' | '⇐' | '∧' | '∨' | '¬')));
    let words = t.iter().any(|t| matches!(t, T::Word(..) | T::Same | T::Inverse | T::Class(_) | T::Sign('∘') | T::Trait(_))) || relational(&t) || t.iter().any(|t| matches!(t, T::Space(_))) && sheet.lines.iter().any(|l| l.contains('的') || l.contains("関係"));
    // $h=g\circ f$ は h の定義
    if !logic && matches!(t[..], [T::Name(_), T::Sign('='), ..]) && !t.contains(&T::Same) {
        return None;
    }
    let others: Vec<&str> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != row).collect();
    // ∼ を決めた行があれば、その関係の話
    if others.iter().any(|l| l.contains('∼') && l.contains('⇔')) {
        return None;
    }
    let equivalence = others.iter().any(|l| l.starts_with('∼') && l.contains("同値関係"));
    if t.contains(&T::Sign('∼')) && !equivalence && !t.iter().any(|t| matches!(t, T::Class(_))) {
        return None;
    }
    let mut r = Reader { t: Vec::new(), at: 0, sheet, row, up: Vec::new(), named: Vec::new(), vars: Vec::new(), scope: Vec::new(), free: Vec::new(), maps: Vec::new(), axioms: Vec::new(), related: None, classes: false, rels: Vec::new(), relational: relational(&t) || spoken(&t, &others) };
    for l in &others {
        let Some((f, x, y)) = declaration(l) else { continue };
        if !t.contains(&T::Name(f.clone())) || r.maps.iter().any(|m| m.0 == f) {
            continue;
        }
        // 決めた集合 ℝ・{1, 2} の上の写像は、ほかの道
        for s in [&x, &y] {
            (matches!(tokens(s)?[..], [T::Space(_)]) && !r.known(s)).then_some(())?;
        }
        if crate::expand::is_defined(&f) || others.iter().any(|l| !l.contains('→') && crate::views::unnamed_sets::settles(l, &f)) {
            return None;
        }
        let (a, b) = (r.named(&x), r.named(&y));
        r.maps.push((f, a, b));
    }
    // 「∼ は同値関係」の下の a ∼ b・b ∼ c は、同じ文字の条件
    let end = sheet.lines.iter().position(|l| l.trim() == row).unwrap_or(sheet.lines.len());
    let mut linked = 0;
    let mut t = t;
    if equivalence && t.iter().any(|t| matches!(t, T::Sign('∼') | T::Class(_))) {
        let mut before = Vec::new();
        for l in sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| l.contains('∼') && !l.contains("同値関係")) {
            let Some(p) = tokens(l).filter(|p| !p.iter().any(|t| matches!(t, T::Quant(_)))) else { continue };
            if !before.is_empty() {
                before.push(T::Sign('∧'));
            }
            before.push(T::Sign('('));
            before.extend(p);
            before.push(T::Sign(')'));
            linked += 1;
        }
        if linked > 0 {
            before.extend([T::Sign('⇒'), T::Sign('(')]);
            before.append(&mut t);
            before.push(T::Sign(')'));
            t = before;
        }
    }
    let named: Vec<T> = t.iter().filter(|t| matches!(t, T::Name(_))).cloned().collect();
    let goal = r.whole(t)?;
    (!r.maps.is_empty() || r.related.is_some() || !r.rels.is_empty()).then_some(())?;
    let mut given = Vec::new();
    let mut count = linked;
    for l in sheet.lines[..end].iter().map(|l| l.trim()) {
        let Some(t) = tokens(l) else { continue };
        let shared = t.iter().any(|t| matches!(t, T::Name(n) if r.maps.iter().any(|m| m.0 == *n)) || matches!(t, T::Space(n) if r.rels.iter().any(|m| m.0 == *n)));
        if !shared || matches!(t[..], [T::Name(_), T::Sign('='), ..]) && !t.contains(&T::Same) {
            continue;
        }
        // 条件にするのは、性質「f は単射」「R は推移的」と、短い等式 g∘f=id・R∘R ⊂ R だけ。「ならば」の主張は、成り立つとは限らない
        let plain = !t.iter().any(|t| matches!(t, T::Quant(_) | T::Sign('⇒' | '⇔' | '⇐' | '∧' | '∨' | '¬')));
        let said = matches!(t.last(), Some(T::Word(..) | T::Trait(_)));
        let inverses = t.iter().filter(|t| matches!(t, T::Inverse)).count();
        if !plain || !said && !t.contains(&T::Same) && inverses + t.iter().filter(|t| matches!(t, T::Sign('∘' | '∪' | '∩'))).count() > 2 {
            continue;
        }
        // この行と同じ文字の条件 f(a)=b・xRy は、「どの a でも」の条件でない
        let own = t.iter().any(|t| matches!(t, T::Name(n) if named.contains(&T::Name(n.clone())) && !r.maps.iter().any(|m| m.0 == *n)));
        if own {
            return None;
        }
        let mut next = r.clone();
        if let Some(f) = next.whole(t) {
            given.push(f);
            r = next;
            count += 1;
        }
    }
    given.extend(std::mem::take(&mut r.axioms));
    // 集合の番号を詰める
    let mut roots: Vec<usize> = Vec::new();
    let mut place = |k: usize, r: &Reader| {
        let k = r.root(k);
        roots.iter().position(|x| *x == k).unwrap_or_else(|| {
            roots.push(k);
            roots.len() - 1
        })
    };
    let maps: Vec<(String, usize, usize)> = r.maps.iter().map(|(n, a, b)| (crate::expand::pretty_name(n), place(*a, &r), place(*b, &r))).collect();
    let vars: Vec<usize> = r.vars.iter().map(|v| place(*v, &r)).collect();
    // 決めていない R の ∀x xRx は、R の定義を待つ行
    let open = !r.rels.is_empty() && !row.contains(['⇒', '⇔', '的']) && !row.contains("関係") && !row.contains("順序");
    let related = r.related.map(|s| place(s, &r));
    let rels: Vec<(String, usize, usize)> = r.rels.iter().map(|(n, a, b)| (n.clone(), place(*a, &r), place(*b, &r))).collect();
    let named: Vec<(String, usize)> = r.named.iter().map(|(n, s)| (n.clone(), place(*s, &r))).collect();
    let spaces: Vec<Option<String>> = (0..roots.len()).map(|k| {
        let v: Vec<&str> = named.iter().filter(|n| n.1 == k).map(|n| n.0.as_str()).collect();
        (!v.is_empty()).then(|| v.join(" = "))
    }).collect();
    let mut notes = Vec::new();
    if count > 0 {
        notes.push(if count == 1 { "上の行を条件にしました".to_string() } else { format!("上の {count} 行を条件にしました") });
    }
    let plain: Vec<&str> = maps.iter().map(|m| m.0.as_str()).filter(|n| !n.ends_with("⁻¹")).collect();
    let inverted: Vec<&str> = maps.iter().filter_map(|m| m.0.strip_suffix("⁻¹")).collect();
    if !inverted.is_empty() {
        notes.push(format!("逆写像があるので、{} は全単射と読みました", inverted.join("・")));
    }
    if related.is_some() && !equivalence {
        notes.push("∼ は同値関係、[a] は a の同値類 {x ∣ x ∼ a} と読みました".into());
    }
    if !rels.is_empty() {
        notes.push(format!("{} は、どの関係でもよい文字と読みました", rels.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join("・")));
    }
    let every = match (plain.is_empty(), related.is_some()) {
        _ if !rels.is_empty() => format!("どの関係 {} でも", rels.iter().map(|r| r.0.as_str()).collect::<Vec<_>>().join(", ")),
        (false, _) => format!("どの{}写像 {} でも", if inverted.is_empty() { "" } else { "全単射の" }, plain.join(", ")),
        (true, true) => "どの同値関係 ∼ でも".to_string(),
        _ => String::new(),
    };
    Some(Made { claim: Claim { given, goal, vars, maps, spaces, related, rels }, short: !logic && !t_busy(row) || !words || open, notes, every })
}

/// 両側とも合成・逆のある、逆写像の等式は、条件のつもりでない公式（$f\circ g=g\circ f$ は、条件のことが多い）
fn t_busy(row: &str) -> bool {
    (row.contains("^(-1)") || row.matches('∘').count() > 2) && row.split_once('=').is_some_and(|(l, r)| [l, r].iter().all(|s| s.contains('∘') || s.contains("^(-1)")))
}
