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
        "()∘=≠∼∈∩∅∧∨¬⇒⇐⇔,]".contains(c).then_some(())?;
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

    fn atom(&mut self) -> Option<Form> {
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

pub(super) fn claim(row: &str, sheet: &Sheet) -> Option<Made> {
    let t = tokens(row)?;
    let logic = t.iter().any(|t| matches!(t, T::Quant(_) | T::Sign('⇒' | '⇔' | '⇐' | '∧' | '∨' | '¬')));
    let words = t.iter().any(|t| matches!(t, T::Word(..) | T::Same | T::Inverse | T::Class(_) | T::Sign('∘')));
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
    let mut r = Reader { t: Vec::new(), at: 0, sheet, row, up: Vec::new(), named: Vec::new(), vars: Vec::new(), scope: Vec::new(), free: Vec::new(), maps: Vec::new(), axioms: Vec::new(), related: None, classes: false };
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
    let goal = r.whole(t)?;
    (!r.maps.is_empty() || r.related.is_some()).then_some(())?;
    let mut given = Vec::new();
    let mut count = linked;
    for l in sheet.lines[..end].iter().map(|l| l.trim()) {
        let Some(t) = tokens(l) else { continue };
        let shared = t.iter().any(|t| matches!(t, T::Name(n) if r.maps.iter().any(|m| m.0 == *n)));
        if !shared || matches!(t[..], [T::Name(_), T::Sign('='), ..]) && !t.contains(&T::Same) {
            continue;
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
    let related = r.related.map(|s| place(s, &r));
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
    let every = match (plain.is_empty(), related.is_some()) {
        (false, _) => format!("どの{}写像 {} でも", if inverted.is_empty() { "" } else { "全単射の" }, plain.join(", ")),
        (true, true) => "どの同値関係 ∼ でも".to_string(),
        _ => String::new(),
    };
    Some(Made { claim: Claim { given, goal, vars, maps, spaces, related }, short: !logic && !t_busy(row) || !words, notes, every })
}

/// 両側とも合成・逆のある等式は、条件のつもりでない公式
fn t_busy(row: &str) -> bool {
    row.split_once('=').is_some_and(|(l, r)| [l, r].iter().all(|s| s.contains('∘') || s.contains("^(-1)")))
}
