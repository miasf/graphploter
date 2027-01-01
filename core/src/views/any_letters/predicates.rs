//! 決めていない述語の文: $\neg\forall x\,P(x)\Leftrightarrow\exists x\,\neg P(x)$・$\exists y\forall x\,P(x,y)\Rightarrow\forall x\exists y\,P(x,y)$・
//! $\exists x\,(P(x)\land Q(x))\Leftrightarrow\exists x\,P(x)\land\exists x\,Q(x)$。
//!
//! 偽は、元が少ない世界の反例で示す。真と言うのは、反例があるなら元が $N$ 個までの世界にもある、と言える 2 つの場合に、$N$ 個まで全部調べたとき:
//!
//! - どの述語も引数が 1 つまで: 元の違いは「どの述語が成り立つか」の $2^k$ 種類だけ
//! - 否定した文を ¬ の無い形にすると、∀ の中に ∃ が無い: 反例に要る元は、∃ の数と、動かない文字の数だけ

use super::words::{shown, T};
use super::Found;

#[derive(Debug, Clone, PartialEq)]
enum G {
    Is(usize, Vec<usize>),
    Equal(usize, usize),
    Not(Box<G>),
    And(Box<G>, Box<G>),
    Or(Box<G>, Box<G>),
    Same(Box<G>, Box<G>),
    /// ∃ か・変数
    Quant(bool, usize, Box<G>),
}

fn not(a: G) -> G {
    G::Not(Box::new(a))
}

fn then(a: G, b: G) -> G {
    G::Or(Box::new(not(a)), Box::new(b))
}

struct Page<'a> {
    t: &'a [T],
    at: usize,
    known: &'a dyn Fn(&str) -> bool,
    /// 述語と、引数の数
    preds: Vec<(String, usize)>,
    scope: Vec<(String, usize)>,
    /// 動かない文字（どの元でもよい）
    free: Vec<(String, usize)>,
    count: usize,
    /// 動く範囲の名前（書いてあれば、どれも同じでなければならない）
    room: Option<String>,
    quantified: bool,
    equal: bool,
    /// ∀・∃ が、括弧なしで ⇒ の右まで掛かった所を、手前までと読むか
    short: bool,
    wide: bool,
}

impl Page<'_> {
    fn sign(&mut self, c: char) -> bool {
        let yes = self.t.get(self.at) == Some(&T::Sign(c));
        self.at += usize::from(yes);
        yes
    }

    fn name(&mut self) -> Option<String> {
        let Some(T::Name(n)) = self.t.get(self.at) else { return None };
        self.at += 1;
        Some(n.clone())
    }

    fn letter(&mut self) -> Option<usize> {
        let n = self.name()?;
        // {varepsilon} も元の文字
        if !n.trim_start_matches('{').starts_with(|c: char| c.is_ascii_lowercase()) {
            return None;
        }
        if let Some(s) = self.scope.iter().rev().chain(&self.free).find(|s| s.0 == n) {
            return Some(s.1);
        }
        if (self.known)(&n) {
            return None;
        }
        self.free.push((n, self.count));
        self.count += 1;
        Some(self.count - 1)
    }

    fn formula(&mut self) -> Option<G> {
        let mut last = self.then()?;
        let mut out: Option<G> = None;
        while self.sign('⇔') {
            let next = self.then()?;
            let link = G::Same(Box::new(last), Box::new(next.clone()));
            out = Some(match out {
                Some(o) => G::And(Box::new(o), Box::new(link)),
                None => link,
            });
            last = next;
        }
        Some(out.unwrap_or(last))
    }

    fn then(&mut self) -> Option<G> {
        let a = self.or()?;
        if self.sign('⇒') {
            return Some(then(a, self.then()?));
        }
        if self.sign('⇐') {
            return Some(then(self.or()?, a));
        }
        Some(a)
    }

    fn or(&mut self) -> Option<G> {
        let mut a = self.and()?;
        while self.sign('∨') {
            a = G::Or(Box::new(a), Box::new(self.and()?));
        }
        Some(a)
    }

    fn and(&mut self) -> Option<G> {
        let mut a = self.unit()?;
        while self.sign('∧') {
            a = G::And(Box::new(a), Box::new(self.unit()?));
        }
        Some(a)
    }

    /// 位置 `from` から、囲む括弧の終わりまでの `mark` の位置
    fn ahead(&self, from: usize, mark: char) -> Option<usize> {
        let mut depth = 0;
        for (k, t) in self.t.iter().enumerate().skip(from) {
            match t {
                T::Sign('(') => depth += 1,
                T::Sign(')') if depth == 0 => return None,
                T::Sign(')') => depth -= 1,
                T::Sign(c) if depth == 0 && *c == mark => return Some(k),
                _ => {}
            }
        }
        None
    }

    /// 位置 `from` から囲む括弧の終わりまでに、変数 `v` が、そこで束縛し直されずに出るか
    fn uses(&self, from: usize, v: &str) -> bool {
        let mut depth = 0;
        let mut own: Vec<i32> = Vec::new();
        for k in from..self.t.len() {
            match &self.t[k] {
                T::Sign('(') => depth += 1,
                T::Sign(')') if depth == 0 => return false,
                T::Sign(')') => {
                    depth -= 1;
                    own.retain(|d| *d <= depth);
                }
                T::Word("@forall" | "@exists" | "@unique") if self.t.get(k + 2) == Some(&T::Name(v.into())) => own.push(depth),
                T::Name(n) if n == v && own.is_empty() => return true,
                _ => {}
            }
        }
        false
    }

    fn unit(&mut self) -> Option<G> {
        if self.sign('¬') {
            return Some(not(self.unit()?));
        }
        if let Some(T::Word(w @ ("@forall" | "@exists" | "@unique"))) = self.t.get(self.at).cloned() {
            self.quantified = true;
            self.at += 1;
            self.sign('(').then_some(())?;
            let n = self.name().filter(|n| n.trim_start_matches('{').starts_with(|c: char| c.is_ascii_lowercase()) && !n.starts_with("{cal_"))?;
            if self.sign('∈') {
                let room = match self.t.get(self.at)? {
                    T::Name(r) if !(self.known)(r) => r.clone(),
                    T::Sign('ℝ') => "ℝ".into(),
                    // ∀ε>0 の範囲 (0,∞)
                    T::Sign('(') if self.t[self.at..].starts_with(&[T::Sign('('), T::Num(0.0), T::Sign(','), T::Sign('∞'), T::Sign(')')]) => {
                        self.at += 4;
                        "(0,∞)".into()
                    }
                    _ => return None,
                };
                self.at += 1;
                if self.room.get_or_insert_with(|| room.clone()) != &room {
                    return None;
                }
            }
            self.sign(')').then_some(())?;
            let v = self.count;
            self.count += 1;
            self.scope.push((n.clone(), v));
            // 本体は、ふつう囲む括弧の終わりまで。⇔ の右で使っていなければ、⇔ がいちばん弱い
            let start = self.at;
            let closed = |page: &Self, k: usize| !page.scope.iter().any(|s| page.uses(k + 1, &s.0));
            let body = if self.ahead(start, '⇔').is_some_and(|k| closed(self, k)) {
                if self.ahead(start, '⇒').is_some_and(|k| closed(self, k) && self.narrow(k)) { self.or() } else { self.then() }
            } else if self.ahead(start, '⇒').is_some_and(|k| closed(self, k) && self.narrow(k)) {
                self.or()
            } else {
                self.formula()
            };
            self.scope.pop();
            let body = Box::new(body?);
            return Some(match w {
                "@forall" => G::Quant(false, v, body),
                "@exists" => G::Quant(true, v, body),
                // ∃!x φ は、∃x (φ ∧ ∀y (φ(y) ⇒ y = x))
                _ => {
                    self.equal = true;
                    let y = self.count;
                    self.count += 1;
                    let other = renamed(&body, v, y);
                    G::Quant(true, v, Box::new(G::And(body, Box::new(G::Quant(false, y, Box::new(then(other, G::Equal(y, v))))))))
                }
            });
        }
        let from = self.at;
        if let Some(n) = self.name() {
            if n.starts_with(|c: char| c.is_ascii_uppercase()) && !(self.known)(&n) {
                let mut args = Vec::new();
                if self.sign('(') {
                    loop {
                        args.push(self.letter()?);
                        if self.sign(')') {
                            break;
                        }
                        self.sign(',').then_some(())?;
                    }
                }
                let k = match self.preds.iter().position(|p| p.0 == n) {
                    Some(k) if self.preds[k].1 != args.len() => return None,
                    Some(k) => k,
                    None => {
                        self.preds.push((n, args.len()));
                        self.preds.len() - 1
                    }
                };
                return Some(G::Is(k, args));
            }
            self.at = from;
            let a = self.letter()?;
            let no = self.sign('≠');
            (no || self.sign('=')).then_some(())?;
            let b = self.letter()?;
            self.equal = true;
            let g = G::Equal(a, b);
            return Some(if no { not(g) } else { g });
        }
        self.sign('(').then_some(())?;
        let g = self.formula()?;
        self.sign(')').then_some(g)
    }

    /// ⇒ の右で、同じ文字をまた ∀・∃ で束縛しているか（$\exists y\forall x\,P(x,y)\Rightarrow\forall x\exists y\,P(x,y)$）。
    /// していなければ [`Page::short`] のときだけ、手前までと読む
    fn narrow(&mut self, k: usize) -> bool {
        let again = (k..self.t.len()).any(|j| matches!(self.t[j], T::Word("@forall" | "@exists" | "@unique")) && matches!(self.t.get(j + 2), Some(T::Name(n)) if self.scope.iter().any(|s| s.0 == *n)));
        self.wide |= !again;
        again || self.short
    }
}

fn renamed(g: &G, from: usize, to: usize) -> G {
    let put = |k: &usize| if *k == from { to } else { *k };
    let go = |a: &G| Box::new(renamed(a, from, to));
    match g {
        G::Is(p, v) => G::Is(*p, v.iter().map(put).collect()),
        G::Equal(a, b) => G::Equal(put(a), put(b)),
        G::Not(a) => G::Not(go(a)),
        G::And(a, b) => G::And(go(a), go(b)),
        G::Or(a, b) => G::Or(go(a), go(b)),
        G::Same(a, b) => G::Same(go(a), go(b)),
        G::Quant(e, v, a) => G::Quant(*e, *v, go(a)),
    }
}

/// 元が n 個の世界の、述語の表（桁の並び）での真偽
fn holds(g: &G, n: usize, tables: &[u64], own: &mut Vec<usize>) -> bool {
    match g {
        G::Is(p, v) => tables[*p] >> v.iter().fold(0, |k, a| k * n + own[*a]) & 1 == 1,
        G::Equal(a, b) => own[*a] == own[*b],
        G::Not(a) => !holds(a, n, tables, own),
        G::And(a, b) => holds(a, n, tables, own) && holds(b, n, tables, own),
        G::Or(a, b) => holds(a, n, tables, own) || holds(b, n, tables, own),
        G::Same(a, b) => holds(a, n, tables, own) == holds(b, n, tables, own),
        G::Quant(some, v, a) => {
            let before = own[*v];
            let out = (0..n).any(|x| {
                own[*v] = x;
                holds(a, n, tables, own) == *some
            }) == *some;
            own[*v] = before;
            out
        }
    }
}

/// 否定した文の反例に要る元の数（∀ の中に ∃ があれば None）。`yes` は、そのままの向きか
fn needed(g: &G, yes: bool, under: bool) -> Option<usize> {
    match g {
        G::Is(..) | G::Equal(..) => Some(0),
        G::Not(a) => needed(a, !yes, under),
        G::And(a, b) | G::Or(a, b) => Some(needed(a, yes, under)? + needed(b, yes, under)?),
        G::Same(a, b) => Some([(a, true), (a, false), (b, true), (b, false)].into_iter().map(|(g, y)| needed(g, y, under)).collect::<Option<Vec<_>>>()?.iter().sum()),
        G::Quant(some, _, a) => {
            if *some == yes {
                (!under).then_some(())?;
                Some(1 + needed(a, yes, under)?)
            } else {
                needed(a, yes, true)
            }
        }
    }
}

struct World {
    n: usize,
    tables: Vec<u64>,
    free: Vec<usize>,
}

/// 元がちょうど n 個の反例。調べる数が多すぎれば Err
fn counter(g: &G, n: usize, page: &Page) -> Result<Option<World>, ()> {
    let sizes: Vec<u32> = page.preds.iter().map(|p| (n as u32).pow(p.1 as u32)).collect();
    let bits: u32 = sizes.iter().sum();
    let places = (n as u64).pow(page.free.len() as u32);
    if bits > 16 || (1u64 << bits) * places > 200_000 {
        return Err(());
    }
    let mut own = vec![0; page.count];
    for code in 0..1u64 << bits {
        let mut c = code;
        let tables: Vec<u64> = sizes.iter().map(|s| {
            let v = c & ((1u64 << s) - 1);
            c >>= s;
            v
        }).collect();
        for p in 0..places {
            let mut p = p;
            let free: Vec<usize> = page.free.iter().map(|_| {
                let v = (p % n as u64) as usize;
                p /= n as u64;
                v
            }).collect();
            page.free.iter().zip(&free).for_each(|(f, v)| own[f.1] = *v);
            if !holds(g, n, &tables, &mut own) {
                return Ok(Some(World { n, tables, free }));
            }
        }
    }
    Ok(None)
}

fn quantifiers(g: &G) -> usize {
    match g {
        G::Is(..) | G::Equal(..) => 0,
        G::Not(a) => quantifiers(a),
        G::And(a, b) | G::Or(a, b) | G::Same(a, b) => quantifiers(a).max(quantifiers(b)),
        G::Quant(_, _, a) => 1 + quantifiers(a),
    }
}

/// ¬ を述語のすぐ前まで入れ、束縛の変数を外側からの番号にした形（$\neg\forall x\exists y\,P$ と $\exists x\forall y\,\neg P$ は同じ形）
fn inward(g: &G, yes: bool, own: &mut Vec<usize>) -> G {
    let name = |k: &usize, own: &Vec<usize>| own.iter().rposition(|v| v == k).map_or(*k + 1000, |p| p);
    let two = |a: &G, b: &G, yes: bool, own: &mut Vec<usize>| (Box::new(inward(a, yes, own)), Box::new(inward(b, yes, own)));
    let turn = |g: G| if yes { g } else { not(g) };
    match g {
        G::Is(p, v) => turn(G::Is(*p, v.iter().map(|k| name(k, own)).collect())),
        G::Equal(a, b) => turn(G::Equal(name(a, own), name(b, own))),
        G::Not(a) => inward(a, !yes, own),
        G::And(a, b) | G::Or(a, b) => {
            let (x, y) = two(a, b, yes, own);
            if matches!(g, G::And(..)) == yes { G::And(x, y) } else { G::Or(x, y) }
        }
        G::Same(a, b) => {
            let (x, y) = two(a, b, true, own);
            turn(G::Same(x, y))
        }
        G::Quant(some, v, a) => {
            own.push(*v);
            let a = Box::new(inward(a, yes, own));
            own.pop();
            G::Quant(*some == yes, 0, a)
        }
    }
}

/// 真か、偽ならその世界。決まらなければ None
fn decide(g: &G, page: &Page) -> Option<Result<(), World>> {
    let same = |a: &G, b: &G| inward(a, true, &mut Vec::new()) == inward(b, true, &mut Vec::new());
    match g {
        G::Same(a, b) if same(a, b) => return Some(Ok(())),
        G::Or(a, b) if matches!(&**a, G::Not(a) if same(a, b)) => return Some(Ok(())),
        _ => {}
    }
    // ⇔ は、2 つの ⇒ に分けると、要る元の数が分かることがある
    if let G::Same(a, b) = g {
        let parts = [then((**a).clone(), (**b).clone()), then((**b).clone(), (**a).clone())];
        let each: Vec<Option<Result<(), World>>> = parts.iter().map(|p| decide(p, page)).collect();
        let open = each.iter().any(Option::is_none);
        if let Some(w) = each.into_iter().flatten().find_map(Result::err) {
            return Some(Err(w));
        }
        return (!open).then_some(Ok(()));
    }
    let single = page.preds.iter().filter(|p| p.1 == 1).count() as u32;
    let monadic = page.preds.iter().all(|p| p.1 <= 1);
    let kinds = 2usize.checked_pow(single)?;
    let enough = match needed(g, false, false) {
        Some(k) => Some((k + page.free.len()).max(1)),
        None if monadic && !page.equal => Some(kinds),
        None if monadic => Some(kinds * (quantifiers(g) + page.free.len()).max(1)),
        None => None,
    };
    for n in 1..=enough.unwrap_or(3) {
        match counter(g, n, page) {
            Ok(Some(w)) => return Some(Err(w)),
            Ok(None) => {}
            Err(()) => return None,
        }
    }
    enough.map(|_| Ok(()))
}

fn told(w: &World, page: &Page) -> String {
    let mut out = vec![if w.n == 1 { "元が 1 だけの世界".to_string() } else { format!("元が {} の世界", (1..=w.n).map(|k| k.to_string()).collect::<Vec<_>>().join("・")) }];
    for ((name, arity), table) in page.preds.iter().zip(&w.tables) {
        let name = shown(name);
        if *arity == 0 {
            out.push(format!("{name} は{}", if *table == 1 { "真" } else { "偽" }));
            continue;
        }
        let all = w.n.pow(*arity as u32);
        let hits: Vec<String> = (0..all).filter(|k| table >> k & 1 == 1).map(|k| {
            let mut k = k;
            let mut v: Vec<String> = (0..*arity).map(|_| {
                let a = k % w.n + 1;
                k /= w.n;
                a.to_string()
            }).collect();
            v.reverse();
            format!("{name}({})", v.join(", "))
        }).collect();
        out.push(match hits.len() {
            0 => format!("{name} はどこでも偽"),
            k if k == all => format!("{name} はどこでも真"),
            _ => format!("{} だけが真", hits.join("・")),
        });
    }
    out.extend(page.free.iter().zip(&w.free).map(|(f, v)| format!("{} = {}", f.0, v + 1)));
    out.join("、")
}

fn read<'a>(t: &'a [T], known: &'a dyn Fn(&str) -> bool, short: bool) -> Option<(G, Page<'a>)> {
    let mut page = Page { t, at: 0, known, preds: Vec::new(), scope: Vec::new(), free: Vec::new(), count: 0, room: None, quantified: false, equal: false, short, wide: false };
    let g = page.formula()?;
    // P(x) の形の述語があって、論理の記号でつないだ文だけ
    let busy = !matches!(g, G::Is(..) | G::Equal(..));
    (page.at == t.len() && page.quantified && busy && page.preds.iter().any(|p| p.1 > 0)).then_some((g, page))
}

/// 行の答え。決めていない述語の文でなければ None
pub(super) fn answer(t: &[T], known: &dyn Fn(&str) -> bool) -> Option<Found> {
    let (g, page) = read(t, known, false)?;
    let made = decide(&g, &page);
    let mut notes = Vec::new();
    let truth = match &made {
        Some(Ok(())) => Some(true),
        // 数の範囲を書いた文で = を使うときは、元の数の少ない世界の反例は使えない
        Some(Err(_)) if page.equal && page.room.as_deref().is_some_and(|r| !r.starts_with(|c: char| c.is_ascii_uppercase())) => None,
        Some(Err(_)) => Some(false),
        None => None,
    };
    match (&made, truth) {
        (Some(Ok(())), _) => notes.push("反例があれば小さい世界にもある形の文なので、小さい世界の全部の場合を調べました（証明）".to_string()),
        (Some(Err(w)), Some(false)) => notes.push(format!("反例: {}", told(w, &page))),
        _ => notes.push("引数が 1 つの述語だけの文と、否定した形で ∀ の中に ∃ が来ない文を調べられます".into()),
    }
    if page.wide {
        let other = read(t, known, true).and_then(|(g, p)| decide(&g, &p).map(|r| r.is_ok()));
        if other != truth {
            notes.push("∀・∃ は、⇒ の右まで掛けて読みました。手前だけに掛けるなら (∃x P(x)) ⇒ … とかっこを付けてください".into());
        }
    }
    let list = |v: Vec<String>| v.join(", ");
    let every = format!("どの条件 {} でも", list(page.preds.iter().map(|p| shown(&p.0)).collect()));
    Some(Found { truth, every, notes })
}
