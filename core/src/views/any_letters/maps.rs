//! 決めていない写像の像と逆像の文: $f(A\cap B)\subseteq f(A)\cap f(B)$・$f^{-1}(Y\setminus B)=X\setminus f^{-1}(B)$・$(g\circ f)^{-1}(C)=f^{-1}(g^{-1}(C))$・
//! $f(A)\subseteq B\Leftrightarrow A\subseteq f^{-1}(B)$・「$f$ は単射 $\Rightarrow\dots$」。
//!
//! 点 $y$ について要るのは「どの文字の集合に入るか」と「どの像 $f(S)$ に入るか」（点の型）だけ。$y\in f(S)$ なら、$y$ に写る点のどれかが $S$ に入り、
//! そうでなければどれも入らない。写る点の側も、同じように型で調べる。型は有限個なので、全部の場合が調べ終わる（証明）。
//! 偽のときは、小さい有限集合の写像で反例を作る

use super::words::{shown, Reader, F, T};
use super::Found;

#[derive(Debug, Clone, PartialEq)]
enum S {
    Name(usize),
    Empty,
    Room,
    Not(Box<S>),
    Meet(Box<S>, Box<S>),
    Image(usize, Box<S>),
    Pre(usize, Box<S>),
}

#[derive(Debug, Clone, PartialEq)]
enum Atom {
    Within(S, S),
    Same(S, S),
    Injective(usize),
    Surjective(usize),
}

/// 決めていない写像の性質（ほかの行「$f$ は単射」）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Word {
    Injective,
    Surjective,
    Bijective,
}

/// 式の一覧から分かること
pub(super) struct Given<'a> {
    pub known: &'a dyn Fn(&str) -> bool,
    /// 宣言 f:X→Y の行の (f, X, Y)
    pub declared: Vec<(String, String, String)>,
    /// 「f は単射」の行
    pub words: Vec<(String, Word)>,
}

/// 宣言が無くても写像と読む文字
const MAPS: [&str; 9] = ["f", "g", "h", "phi", "varphi", "psi", "pi", "sigma", "tau"];

struct Page<'a> {
    given: &'a Given<'a>,
    sets: Vec<String>,
    maps: Vec<String>,
    /// 宣言の無い X・Y を、始域・終域と読むか
    rooms: bool,
}

fn not(a: S) -> S {
    match a {
        S::Not(a) => *a,
        S::Empty => S::Room,
        S::Room => S::Empty,
        a => S::Not(Box::new(a)),
    }
}

fn meet(a: S, b: S) -> S {
    S::Meet(Box::new(a), Box::new(b))
}

fn join(a: S, b: S) -> S {
    not(meet(not(a), not(b)))
}

fn lower(n: &str) -> bool {
    n.starts_with(|c: char| c.is_ascii_lowercase()) || n.starts_with('{') && !n.starts_with("{cal_")
}

impl Page<'_> {
    fn map(&mut self, n: &str) -> Option<usize> {
        // 宣言の無い n(A)・μ(A)・p(A) は、個数・測度・確率のことが多い
        let said = self.given.declared.iter().any(|d| d.0 == n) || self.given.words.iter().any(|w| w.0 == n);
        if !lower(n) || (self.given.known)(n) || !said && !MAPS.contains(&n.trim_matches(['{', '}'])) {
            return None;
        }
        Some(self.maps.iter().position(|m| m == n).unwrap_or_else(|| {
            self.maps.push(n.into());
            self.maps.len() - 1
        }))
    }

    /// 写像の合成 `f`・`(g∘f)`（右から使う順）
    fn chain(&mut self, r: &mut Reader<Atom>) -> Option<Vec<usize>> {
        let from = r.at;
        let mut go = || -> Option<Vec<usize>> {
            let mut out = Vec::new();
            if let Some(T::Name(n)) = r.peek().cloned() {
                r.at += 1;
                return Some(vec![self.map(&n)?]);
            }
            r.sign('(').then_some(())?;
            loop {
                let T::Name(n) = r.peek()?.clone() else { return None };
                r.at += 1;
                out.push(self.map(&n)?);
                if r.sign(')') {
                    break;
                }
                r.sign('∘').then_some(())?;
            }
            out.reverse();
            Some(out)
        };
        let made = go();
        // 後ろに引数の括弧か、逆の印と括弧
        let next = |k: usize| r.t.get(r.at + k).cloned();
        let used = next(0) == Some(T::Sign('(')) || next(0) == Some(T::Inverse) && next(1) == Some(T::Sign('('));
        match made {
            Some(v) if used => Some(v),
            _ => {
                r.at = from;
                None
            }
        }
    }

    fn set(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = self.meets(r)?;
        let mut first = None;
        while let Some(T::Sign(c @ ('∪' | '∖' | '△'))) = r.peek().cloned() {
            if first.is_some_and(|f| f != c) {
                return None;
            }
            first = Some(c);
            r.at += 1;
            let b = self.meets(r)?;
            // A∖B∩C は、順で意味が変わる
            if c == '∖' && matches!(b, S::Meet(..)) && r.t.get(r.at - 1) != Some(&T::Sign(')')) {
                return None;
            }
            a = match c {
                '∪' => join(a, b),
                '∖' => meet(a, not(b)),
                _ => join(meet(a.clone(), not(b.clone())), meet(not(a), b)),
            };
        }
        Some(a)
    }

    fn meets(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = self.post(r)?;
        while r.sign('∩') {
            a = meet(a, self.post(r)?);
        }
        Some(a)
    }

    fn post(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = if let Some(maps) = self.chain(r) {
            let back = r.peek() == Some(&T::Inverse);
            r.at += usize::from(back);
            r.sign('(').then_some(())?;
            let inner = self.set(r)?;
            r.sign(')').then_some(())?;
            if back { maps.iter().rev().fold(inner, |s, f| S::Pre(*f, Box::new(s))) } else { maps.iter().fold(inner, |s, f| S::Image(*f, Box::new(s))) }
        } else {
            let t = r.peek()?.clone();
            r.at += 1;
            match t {
                T::Name(n) if self.given.declared.iter().any(|d| d.1 == n || d.2 == n) || self.rooms && matches!(n.as_str(), "X" | "Y") => S::Room,
                T::Name(n) if !lower(&n) && !(self.given.known)(&n) => {
                    let k = self.sets.iter().position(|s| *s == n).unwrap_or_else(|| {
                        self.sets.push(n);
                        self.sets.len() - 1
                    });
                    S::Name(k)
                }
                T::Sign('∅') => S::Empty,
                T::Sign('(') => {
                    let a = self.set(r)?;
                    r.sign(')').then_some(a)?
                }
                _ => return None,
            }
        };
        while r.peek() == Some(&T::Complement) {
            r.at += 1;
            a = not(a);
        }
        Some(a)
    }
}

fn atom(r: &mut Reader<Atom>, page: &mut Page) -> Option<F> {
    let mut a = page.set(r)?;
    let mut out: Option<F> = None;
    while let Some(T::Sign(c @ ('=' | '≠' | '⊆' | '⊂' | '⊇' | '⊃' | '⊈' | '⊄'))) = r.peek().cloned() {
        r.at += 1;
        let b = page.set(r)?;
        let (x, y) = if matches!(c, '⊇' | '⊃') { (b.clone(), a) } else { (a, b.clone()) };
        let f = r.put(if matches!(c, '=' | '≠') { Atom::Same(x, y) } else { Atom::Within(x, y) });
        let f = if matches!(c, '≠' | '⊈' | '⊄') { F::Not(Box::new(f)) } else { f };
        out = Some(match out {
            Some(g) => F::And(Box::new(g), Box::new(f)),
            None => f,
        });
        a = b;
    }
    out
}

// ---------------------------------------------------------------------------
// 点の種類（始域・終域）
// ---------------------------------------------------------------------------

/// 文字と写像の、いる所の番号を決める（同じ所と分かったものをまとめる）
struct Places {
    up: Vec<usize>,
}

impl Places {
    fn new(&mut self) -> usize {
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
    fn of(&mut self, s: &S, sets: &[usize], maps: &[(usize, usize)]) -> usize {
        match s {
            S::Name(k) => sets[*k],
            S::Empty | S::Room => self.new(),
            S::Not(a) => self.of(a, sets, maps),
            S::Meet(a, b) => {
                let (a, b) = (self.of(a, sets, maps), self.of(b, sets, maps));
                self.join(a, b);
                a
            }
            S::Image(f, a) => {
                let a = self.of(a, sets, maps);
                self.join(a, maps[*f].0);
                maps[*f].1
            }
            S::Pre(f, a) => {
                let a = self.of(a, sets, maps);
                self.join(a, maps[*f].1);
                maps[*f].0
            }
        }
    }
}

/// 場所 1 つ: 文字・そこへの像の式・出ていく写像と入ってくる写像
#[derive(Default, Clone)]
struct Place {
    sets: Vec<usize>,
    images: Vec<(usize, S)>,
    out: Option<usize>,
    into: Vec<usize>,
}

fn uses(s: &S, n: usize) -> bool {
    match s {
        S::Name(k) => *k == n,
        S::Empty | S::Room => false,
        S::Not(a) | S::Image(_, a) | S::Pre(_, a) => uses(a, n),
        S::Meet(a, b) => uses(a, n) || uses(b, n),
    }
}

fn images(s: &S, out: &mut Vec<(usize, S)>) {
    match s {
        S::Not(a) | S::Pre(_, a) => images(a, out),
        S::Meet(a, b) => {
            images(a, out);
            images(b, out);
        }
        S::Image(f, a) => {
            images(a, out);
            if !out.iter().any(|(g, b)| g == f && b == &**a) {
                out.push((*f, (**a).clone()));
            }
        }
        _ => {}
    }
}

/// 点の型: 場所・文字と像の桁・写った先の型
#[derive(Clone)]
struct Point<'a> {
    place: usize,
    bits: u32,
    next: Option<&'a Point<'a>>,
}

struct Case<'a> {
    places: &'a [Place],
    maps: &'a [(usize, usize)],
    atoms: &'a [(usize, Atom)],
    mask: u32,
    /// まだ見つからない、破れるはずの文
    left: u32,
    /// 調べた型の数の残り
    budget: u64,
}

impl Case<'_> {
    fn at(&self, s: &S, p: &Point) -> bool {
        match s {
            S::Name(k) => self.places[p.place].sets.iter().position(|n| n == k).is_some_and(|j| p.bits >> j & 1 == 1),
            S::Empty => false,
            S::Room => true,
            S::Not(a) => !self.at(a, p),
            S::Meet(a, b) => self.at(a, p) && self.at(b, p),
            S::Image(f, a) => {
                let own = &self.places[p.place];
                own.images.iter().position(|(g, b)| g == f && *b == **a).is_some_and(|j| p.bits >> (own.sets.len() + j) & 1 == 1)
            }
            S::Pre(_, a) => p.next.is_some_and(|q| self.at(a, q)),
        }
    }

    fn assumed(&self, a: &Atom) -> bool {
        self.atoms.iter().enumerate().any(|(k, b)| b.1 == *a && self.mask >> k & 1 == 1)
    }

    /// 型 `p` の点があり得るか。あり得れば、破れた文を数える（`p` に写る点の側も）
    fn live(&mut self, p: &Point) -> Option<bool> {
        self.budget = self.budget.checked_sub(1)?;
        let mut broken = 0u32;
        for (k, (place, a)) in self.atoms.iter().enumerate() {
            let ok = match a {
                _ if *place != p.place => continue,
                Atom::Within(x, y) => !self.at(x, p) || self.at(y, p),
                Atom::Same(x, y) => self.at(x, p) == self.at(y, p),
                _ => continue,
            };
            if !ok {
                if self.mask >> k & 1 == 1 {
                    return Some(false);
                }
                broken |= 1 << k;
            }
        }
        let own = self.places[p.place].clone();
        let kept = self.left;
        for f in &own.into {
            let from = self.maps[*f].0;
            let wanted: Vec<(bool, &S)> = own.images.iter().enumerate().filter(|(_, i)| i.0 == *f).map(|(j, i)| (p.bits >> (own.sets.len() + j) & 1 == 1, &i.1)).collect();
            let (one, onto) = (self.assumed(&Atom::Injective(*f)), self.assumed(&Atom::Surjective(*f)));
            let mut seen = vec![false; wanted.len()];
            let mut any = false;
            let w = &self.places[from];
            for bits in 0..1u32 << (w.sets.len() + w.images.len()) {
                let q = Point { place: from, bits, next: Some(p) };
                // 単射なら、写る点は 1 つだけなので、書いた像の全部をその点が決める
                if wanted.iter().any(|(yes, s)| self.at(s, &q) && !yes || one && *yes && !self.at(s, &q)) {
                    continue;
                }
                if !self.live(&q)? {
                    continue;
                }
                any = true;
                wanted.iter().zip(&mut seen).for_each(|((_, s), hit)| *hit |= self.at(s, &q));
            }
            if wanted.iter().zip(&seen).any(|(w, s)| w.0 && !s) || onto && !any {
                self.left = kept;
                return Some(false);
            }
            for (k, (_, a)) in self.atoms.iter().enumerate() {
                if any && *a == Atom::Injective(*f) || wanted.iter().all(|w| !w.0) && *a == Atom::Surjective(*f) {
                    broken |= 1 << k;
                }
            }
        }
        self.left &= !broken;
        Some(true)
    }
}

/// どの写像・集合でも成り立つか。場所のつながりが 1 列でなければ None
fn always(f: &F, atoms: &[Atom], sets: usize, maps: usize) -> Option<bool> {
    let mut u = Places { up: Vec::new() };
    let set_at: Vec<usize> = (0..sets).map(|_| u.new()).collect();
    let map_at: Vec<(usize, usize)> = (0..maps).map(|_| (u.new(), u.new())).collect();
    let mut placed: Vec<usize> = Vec::new();
    for a in atoms {
        placed.push(match a {
            Atom::Within(x, y) | Atom::Same(x, y) => {
                let (x, y) = (u.of(x, &set_at, &map_at), u.of(y, &set_at, &map_at));
                u.join(x, y);
                x
            }
            Atom::Injective(f) | Atom::Surjective(f) => map_at[*f].1,
        });
    }
    let mut roots: Vec<usize> = Vec::new();
    let mut number = |k: usize| {
        let r = u.root(k);
        roots.iter().position(|x| *x == r).unwrap_or_else(|| {
            roots.push(r);
            roots.len() - 1
        })
    };
    let set_at: Vec<usize> = set_at.into_iter().map(&mut number).collect();
    let map_at: Vec<(usize, usize)> = map_at.into_iter().map(|(a, b)| (number(a), number(b))).collect();
    let atoms: Vec<(usize, Atom)> = placed.into_iter().zip(atoms).map(|(p, a)| (number(p), a.clone())).collect();
    let mut places = vec![Place::default(); roots.len()];
    set_at.iter().enumerate().for_each(|(k, p)| places[*p].sets.push(k));
    let mut all = Vec::new();
    for (_, a) in &atoms {
        if let Atom::Within(x, y) | Atom::Same(x, y) = a {
            images(x, &mut all);
            images(y, &mut all);
        }
    }
    all.into_iter().for_each(|(f, s)| places[map_at[f].1].images.push((f, s)));
    for (f, (a, b)) in map_at.iter().enumerate() {
        // 出ていく写像は 1 つまで
        if places[*a].out.replace(f).is_some() {
            return None;
        }
        places[*b].into.push(f);
    }
    // 輪になっていないか
    for k in 0..places.len() {
        let (mut p, mut steps) = (k, 0);
        while let Some(f) = places[p].out {
            p = map_at[f].1;
            steps += 1;
            if steps > places.len() {
                return None;
            }
        }
    }
    if atoms.len() > 7 || places.iter().any(|p| p.sets.len() + p.images.len() > 9) {
        return None;
    }
    let mut budget = 3_000_000;
    for mask in (0..1u32 << atoms.len()).filter(|m| !f.holds(*m)) {
        let mut case = Case { places: &places, maps: &map_at, atoms: &atoms, mask, left: !mask & ((1 << atoms.len()) - 1), budget };
        let mut any = false;
        for (k, p) in places.iter().enumerate().filter(|(_, p)| p.out.is_none()) {
            for bits in 0..1u32 << (p.sets.len() + p.images.len()) {
                any |= case.live(&Point { place: k, bits, next: None })?;
            }
        }
        if any && case.left == 0 {
            return Some(false);
        }
        budget = case.budget;
    }
    Some(true)
}

// ---------------------------------------------------------------------------
// 小さい反例
// ---------------------------------------------------------------------------

/// 有限集合 {1, …, n} の間の写像の反例。写像が 1 つか、2 つの列のとき
fn example(f: &F, atoms: &[Atom], page: &Page) -> Option<String> {
    let (s, m) = (page.sets.len(), page.maps.len());
    for n in 1..=3usize {
        // 始域と終域の大きさ（全部の場所を同じ n までの大きさに）
        let ways = |n: usize| n.pow(n as u32);
        let count = (0..m).map(|_| ways(n) as u64).product::<u64>().checked_mul(1u64.checked_shl((s * n) as u32)?)?;
        if s * n > 20 || count > 400_000 {
            return None;
        }
        for code in 0..count {
            let mut c = code;
            let sets: Vec<u32> = (0..s).map(|_| {
                let v = (c & ((1 << n) - 1)) as u32;
                c >>= n;
                v
            }).collect();
            let maps: Vec<Vec<usize>> = (0..m).map(|_| {
                (0..n).map(|_| {
                    let v = (c % n as u64) as usize;
                    c /= n as u64;
                    v
                }).collect()
            }).collect();
            let room = (1u32 << n) - 1;
            fn value(a: &S, sets: &[u32], maps: &[Vec<usize>], room: u32) -> u32 {
                let go = |a: &S| value(a, sets, maps, room);
                match a {
                    S::Name(k) => sets[*k],
                    S::Empty => 0,
                    S::Room => room,
                    S::Not(a) => room & !go(a),
                    S::Meet(a, b) => go(a) & go(b),
                    S::Image(f, a) => {
                        let v = go(a);
                        maps[*f].iter().enumerate().filter(|(x, _)| v >> x & 1 == 1).fold(0, |o, (_, y)| o | 1 << y)
                    }
                    S::Pre(f, a) => {
                        let v = go(a);
                        maps[*f].iter().enumerate().filter(|(_, y)| v >> **y & 1 == 1).fold(0, |o, (x, _)| o | 1 << x)
                    }
                }
            }
            let v = |a: &S| value(a, &sets, &maps, room);
            let hit = |f: usize| maps[f].iter().fold(0u32, |o, y| o | 1 << y) == room;
            let mask = atoms.iter().enumerate().fold(0u32, |o, (k, a)| {
                let yes = match a {
                    Atom::Within(x, y) => v(x) & !v(y) == 0,
                    Atom::Same(x, y) => v(x) == v(y),
                    // 同じ大きさの有限集合では、単射と全射は同じ
                    Atom::Injective(f) | Atom::Surjective(f) => hit(*f),
                };
                o | u32::from(yes) << k
            });
            if !f.holds(mask) {
                let list = |v: u32| if v == 0 { "∅".to_string() } else { format!("{{{}}}", (0..n).filter(|x| v >> x & 1 == 1).map(|x| (x + 1).to_string()).collect::<Vec<_>>().join(", ")) };
                let mut out = vec![format!("始域と終域が {}", list(room))];
                for (name, m) in page.maps.iter().zip(&maps) {
                    out.extend(m.iter().enumerate().map(|(x, y)| format!("{}({}) = {}", shown(name), x + 1, y + 1)));
                }
                out.extend(page.sets.iter().zip(&sets).map(|(n, v)| format!("{} = {}", shown(n), list(*v))));
                return Some(out.join("、"));
            }
        }
    }
    None
}

/// 行の答え。写像の像・逆像の入った、決めていない文字の文でなければ None
pub(super) fn answer(t: &[T], given: &Given) -> Option<Found> {
    let plain = told(t, given, false)?;
    // 宣言の無い X・Y は、f: X → Y の始域・終域と読めば成り立つなら、そう読む: f⁻¹(Y∖B) = X∖f⁻¹(B)
    let named = |w: &str| matches!(t.iter().find(|t| matches!(t, T::Name(n) if n == w)), Some(_)) && !(given.known)(w);
    if plain.truth == Some(false) && given.declared.is_empty() && (named("X") || named("Y")) {
        if let Some(mut found) = told(t, given, true).filter(|f| f.truth == Some(true)) {
            found.notes.push("X は写像の始域、Y は終域と読みました（f: X → Y）".into());
            return Some(found);
        }
    }
    Some(plain)
}

fn told(t: &[T], given: &Given, rooms: bool) -> Option<Found> {
    let mut page = Page { given, sets: Vec::new(), maps: Vec::new(), rooms };
    let mut r = Reader::new(t.to_vec());
    // 「f は単射 ⇒ …」は、印の字句にして渡される
    let f = r.whole(&mut |r| {
        if let (Some(T::Name(n)), Some(T::Word(w))) = (r.t.get(r.at).cloned(), r.t.get(r.at + 1).cloned()) {
            let k = page.map(&n)?;
            r.at += 2;
            return match w {
                "単射" => Some(r.put(Atom::Injective(k))),
                "全射" => Some(r.put(Atom::Surjective(k))),
                "全単射" => {
                    let a = r.put(Atom::Injective(k));
                    Some(F::And(Box::new(a), Box::new(r.put(Atom::Surjective(k)))))
                }
                _ => None,
            };
        }
        atom(r, &mut page)
    })?;
    if page.maps.is_empty() || r.atoms.iter().all(|a| matches!(a, Atom::Injective(_) | Atom::Surjective(_))) {
        return None;
    }
    // f(A) = g(B) のような、集合の文字だけの写像の値は、像と決まらない
    if page.sets.is_empty() && given.declared.is_empty() && !t.contains(&T::Sign('∅')) {
        return None;
    }
    // B = f(A) は、B を決める行
    if let (F::Atom(_), [Atom::Same(S::Name(k), y)]) = (&f, &r.atoms[..]) {
        if !uses(y, *k) {
            return None;
        }
    }
    let mut f = f;
    let mut said: Vec<String> = Vec::new();
    for (name, w) in &given.words {
        let Some(k) = page.maps.iter().position(|m| m == name) else { continue };
        let (one, onto) = (matches!(w, Word::Injective | Word::Bijective), matches!(w, Word::Surjective | Word::Bijective));
        for (yes, a) in [(one, Atom::Injective(k)), (onto, Atom::Surjective(k))] {
            if yes {
                f = F::Then(Box::new(r.put(a)), Box::new(f));
            }
        }
        said.push(format!("{} は{}（ほかの行）", shown(name), match w { Word::Injective => "単射", Word::Surjective => "全射", Word::Bijective => "全単射" }));
    }
    let list = |v: &[String]| v.iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ");
    let every = if page.sets.is_empty() { format!("どの写像 {} でも", list(&page.maps)) } else { format!("どの写像 {} と集合 {} でも", list(&page.maps), list(&page.sets)) };
    let mut notes = said;
    let truth = always(&f, &r.atoms, page.sets.len(), page.maps.len());
    // 終域の点に写る点の型まで調べた答えと、有限集合の反例
    let found = if truth == Some(true) { None } else { example(&f, &r.atoms, &page) };
    let truth = match (truth, &found) {
        (_, Some(e)) => {
            notes.push(format!("反例: {e}"));
            Some(false)
        }
        (Some(true), None) => {
            notes.push("終域の点ごとに、その点に写る点がどの集合に入るかの全部の場合を調べました（証明）".into());
            Some(true)
        }
        (t, None) => {
            if t.is_none() {
                notes.push("写像が 1 列につながった文（f: X → Y、g: Y → Z）を調べられます".into());
            }
            t
        }
    };
    Some(Found { truth, every, notes })
}
