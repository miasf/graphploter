//! 決めていない連続写像の像・逆像と、閉包・内部・開集合・閉集合の文: 「$f$ は連続」の下の $f(\overline A)\subset\overline{f(A)}$・
//! $\overline{f^{-1}(B)}\subset f^{-1}(\overline B)$・「$U$ は開集合 $\Rightarrow f^{-1}(U)$ は開集合」。
//!
//! - 偽: 点が 3 個までの位相空間（開集合は、点ごとのいちばん小さい近傍で決まる）と連続写像で、成り立たないもの
//! - 真: 点の型（文字の集合に入るか・どの内部に入るか）を、始域では写った先の型と組にして並べ、成り立たない型を無くなるまで捨てる。
//!   残った型はそのまま有限の位相空間と連続写像になるので、主張を破る型が残らなければ、どの連続写像でも成り立つ（証明）
//!
//! 像 $f(S)$ は、左辺の全体なら $S\subset f^{-1}(\cdot)$ に直す。右辺で閉包・∪・∩ の中にあれば、$S\subset f^{-1}(C)$ の文字 $C$ に直す
//! （大きいほうが成り立ちやすい所なので、どの $C$ でも成り立つことと同じ）。ほかの所の像は、反例だけを探す

use super::words::{shown, Reader, F, T};
use super::Found;

#[derive(Debug, Clone, PartialEq)]
enum S {
    Name(String),
    Empty,
    Room,
    Not(Box<S>),
    Meet(Box<S>, Box<S>),
    Inner(Box<S>),
    Image(Box<S>),
    Pre(Box<S>),
}

#[derive(Debug, Clone, PartialEq)]
enum Atom {
    /// 終域の集合の文か・左辺・右辺
    Within(bool, S, S),
    Same(bool, S, S),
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

fn inner(a: S) -> S {
    S::Inner(Box::new(a))
}

fn closure(a: S) -> S {
    not(inner(not(a)))
}

struct Page<'a> {
    map: String,
    rooms: [Option<String>; 2],
    known: &'a dyn Fn(&str) -> bool,
    /// 集合の名前と、終域の集合か
    names: Vec<(String, Option<bool>)>,
}

impl Page<'_> {
    fn set(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = self.meets(r)?;
        let mut first = None;
        while let Some(T::Sign(c @ ('∪' | '∖'))) = r.peek().cloned() {
            if first.is_some_and(|f| f != c) {
                return None;
            }
            first = Some(c);
            r.at += 1;
            let b = self.meets(r)?;
            a = if c == '∪' { join(a, b) } else { meet(a, not(b)) };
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

    fn group(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        r.sign('(').then_some(())?;
        let a = self.set(r)?;
        r.sign(')').then_some(a)
    }

    fn post(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let t = r.peek()?.clone();
        let mut a = match t {
            T::Word("@cl" | "conj" | "{cl}") => {
                r.at += 1;
                closure(self.group(r)?)
            }
            T::Word("@interior" | "{int}") => {
                r.at += 1;
                inner(if r.peek() == Some(&T::Sign('(')) { self.group(r)? } else { self.post(r)? })
            }
            T::Sign('∂') => {
                r.at += 1;
                let a = if r.peek() == Some(&T::Sign('(')) { self.group(r)? } else { self.post(r)? };
                meet(closure(a.clone()), not(inner(a)))
            }
            T::Sign('∅') => {
                r.at += 1;
                S::Empty
            }
            T::Sign('(') => self.group(r)?,
            T::Name(n) if n == self.map => {
                r.at += 1;
                let back = r.peek() == Some(&T::Inverse);
                r.at += usize::from(back);
                let a = Box::new(self.group(r)?);
                if back { S::Pre(a) } else { S::Image(a) }
            }
            T::Name(n) if n.starts_with(|c: char| c.is_ascii_uppercase()) => {
                r.at += 1;
                if self.rooms.iter().flatten().any(|x| *x == n) {
                    S::Room
                } else if (self.known)(&n) {
                    return None;
                } else {
                    if !self.names.iter().any(|m| m.0 == n) {
                        self.names.push((n.clone(), None));
                    }
                    S::Name(n)
                }
            }
            _ => return None,
        };
        loop {
            a = match r.peek() {
                Some(T::Complement) => not(a),
                Some(T::Circle) => inner(a),
                _ => return Some(a),
            };
            r.at += 1;
        }
    }

    /// 集合の文字が、始域と終域のどちらにあるかを決める。合わなければ None
    fn place(&mut self, s: &S, high: Option<bool>) -> Option<Option<bool>> {
        Some(match s {
            S::Name(n) => {
                let own = self.names.iter_mut().find(|m| m.0 == *n)?;
                if let (Some(a), Some(b)) = (own.1, high) {
                    (a == b).then_some(())?;
                }
                own.1 = own.1.or(high);
                own.1
            }
            S::Empty | S::Room => high,
            S::Not(a) | S::Inner(a) => self.place(a, high)?,
            S::Meet(a, b) => {
                let side = self.place(a, high)?;
                let side = self.place(b, side)?;
                self.place(a, side)?
            }
            S::Image(a) => {
                self.place(a, Some(false))?;
                (high != Some(false)).then_some(Some(true))?
            }
            S::Pre(a) => {
                self.place(a, Some(true))?;
                (high != Some(true)).then_some(Some(false))?
            }
        })
    }

    fn atom(&mut self, r: &mut Reader<Atom>) -> Option<F> {
        let a = self.set(r)?;
        let t = r.peek()?.clone();
        r.at += 1;
        match t {
            T::Word("開") => Some(r.put(Atom::Same(false, a.clone(), inner(a)))),
            T::Word("閉") => Some(r.put(Atom::Same(false, a.clone(), closure(a)))),
            T::Sign(c @ ('=' | '≠' | '⊂' | '⊆' | '⊃' | '⊇' | '⊄' | '⊈')) => {
                let b = self.set(r)?;
                let f = match c {
                    '=' | '≠' => r.put(Atom::Same(false, a, b)),
                    '⊃' | '⊇' => r.put(Atom::Within(false, b, a)),
                    _ => r.put(Atom::Within(false, a, b)),
                };
                Some(if matches!(c, '≠' | '⊄' | '⊈') { F::Not(Box::new(f)) } else { f })
            }
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// 小さい位相空間の反例
// ---------------------------------------------------------------------------

/// 点ごとのいちばん小さい近傍
type Near = Vec<u32>;

/// n 点の位相の全部（前順序）
fn spaces(n: usize) -> Vec<Near> {
    let pairs: Vec<(usize, usize)> = (0..n).flat_map(|a| (0..n).filter(move |b| *b != a).map(move |b| (a, b))).collect();
    (0..1u32 << pairs.len())
        .map(|m| (0..n).map(|a| pairs.iter().enumerate().filter(|(k, p)| p.0 == a && m >> k & 1 == 1).fold(1 << a, |s, (_, p)| s | 1 << p.1)).collect::<Near>())
        .filter(|v| (0..n).all(|a| (0..n).all(|b| v[a] >> b & 1 == 0 || v[b] & !v[a] == 0)))
        .collect()
}

struct World<'a> {
    low: &'a Near,
    high: &'a Near,
    map: &'a [usize],
    sets: Vec<(&'a str, u32)>,
}

impl World<'_> {
    fn of(&self, s: &S, high: bool) -> u32 {
        let near = if high { self.high } else { self.low };
        let all = (1u32 << near.len()) - 1;
        match s {
            S::Name(n) => self.sets.iter().find(|m| m.0 == n).map_or(0, |m| m.1),
            S::Empty => 0,
            S::Room => all,
            S::Not(a) => all & !self.of(a, high),
            S::Meet(a, b) => self.of(a, high) & self.of(b, high),
            S::Inner(a) => {
                let a = self.of(a, high);
                near.iter().enumerate().filter(|(_, v)| **v & !a == 0).fold(0, |o, (k, _)| o | 1 << k)
            }
            S::Image(a) => {
                let a = self.of(a, false);
                self.map.iter().enumerate().filter(|(x, _)| a >> x & 1 == 1).fold(0, |o, (_, y)| o | 1 << y)
            }
            S::Pre(a) => {
                let a = self.of(a, true);
                self.map.iter().enumerate().filter(|(_, y)| a >> **y & 1 == 1).fold(0, |o, (x, _)| o | 1 << x)
            }
        }
    }

    fn mask(&self, atoms: &[Atom]) -> u32 {
        atoms.iter().enumerate().fold(0, |o, (k, a)| {
            let yes = match a {
                Atom::Within(h, x, y) => self.of(x, *h) & !self.of(y, *h) == 0,
                Atom::Same(h, x, y) => self.of(x, *h) == self.of(y, *h),
            };
            o | u32::from(yes) << k
        })
    }
}

fn counter(f: &F, atoms: &[Atom], page: &Page) -> Option<String> {
    let list = |s: u32, n: usize| if s == 0 { "∅".to_string() } else { format!("{{{}}}", (0..n).filter(|k| s >> k & 1 == 1).map(|k| (k + 1).to_string()).collect::<Vec<_>>().join(", ")) };
    for (n, m) in [(1, 1), (1, 2), (2, 1), (2, 2), (3, 2), (2, 3)] {
        for low in spaces(n) {
            for high in spaces(m) {
                for code in 0..m.pow(n as u32) {
                    let map: Vec<usize> = (0..n).map(|k| code / m.pow(k as u32) % m).collect();
                    // 連続: 近傍が近傍に写る
                    if !(0..n).all(|a| (0..n).all(|b| low[a] >> b & 1 == 0 || high[map[a]] >> map[b] & 1 == 1)) {
                        continue;
                    }
                    let widths: Vec<usize> = page.names.iter().map(|s| if s.1 == Some(true) { m } else { n }).collect();
                    for bits in 0..1u32 << widths.iter().sum::<usize>() {
                        let mut left = bits;
                        let sets = page.names.iter().zip(&widths).map(|(s, w)| {
                            let own = left & ((1 << w) - 1);
                            left >>= w;
                            (s.0.as_str(), own)
                        }).collect();
                        let w = World { low: &low, high: &high, map: &map, sets };
                        if f.holds(w.mask(atoms)) {
                            continue;
                        }
                        let opens = |v: &Near| (0..1u32 << v.len()).filter(|s| (0..v.len()).all(|k| s >> k & 1 == 0 || v[k] & !s == 0)).map(|s| list(s, v.len())).collect::<Vec<_>>().join(", ");
                        let (x, y) = (page.rooms[0].as_deref().unwrap_or("X"), page.rooms[1].as_deref().unwrap_or("Y"));
                        let mut out = vec![format!("{x} = {}（開集合は {}）", list((1 << n) - 1, n), opens(&low)), format!("{y} = {}（開集合は {}）", list((1 << m) - 1, m), opens(&high))];
                        out.extend(map.iter().enumerate().map(|(a, b)| format!("{}({}) = {}", shown(&page.map), a + 1, b + 1)));
                        out.extend(w.sets.iter().zip(&widths).map(|(s, n)| format!("{} = {}", shown(s.0), list(s.1, *n))));
                        return Some(out.join("、"));
                    }
                }
            }
        }
    }
    None
}

// ---------------------------------------------------------------------------
// 点の型
// ---------------------------------------------------------------------------

/// 右辺で大きくなるほど成り立ちやすい所の像を、文字 C に替える。ほかの所に像があれば None
fn lifted(s: &S, up: bool, made: &mut Vec<S>) -> Option<S> {
    Some(match s {
        S::Image(a) if up => {
            let a = lifted(a, true, made).filter(|b| b == &**a)?;
            let k = made.iter().position(|b| *b == a).unwrap_or_else(|| {
                made.push(a);
                made.len() - 1
            });
            S::Name(format!("#{k}"))
        }
        S::Image(_) => return None,
        S::Not(a) => S::Not(Box::new(lifted(a, !up, made)?)),
        S::Meet(a, b) => S::Meet(Box::new(lifted(a, up, made)?), Box::new(lifted(b, up, made)?)),
        S::Inner(a) => S::Inner(Box::new(lifted(a, up, made)?)),
        S::Pre(a) => S::Pre(Box::new(lifted(a, up, made)?)),
        a => a.clone(),
    })
}

/// 始域・終域ごとの、文字と内部の並び（型の桁）
#[derive(Default)]
struct Bits {
    names: [Vec<String>; 2],
    inner: [Vec<S>; 2],
}

impl Bits {
    fn note(&mut self, s: &S, high: bool) {
        let h = usize::from(high);
        match s {
            S::Name(n) => {
                if !self.names[h].contains(n) {
                    self.names[h].push(n.clone());
                }
            }
            S::Not(a) => self.note(a, high),
            S::Meet(a, b) => {
                self.note(a, high);
                self.note(b, high);
            }
            S::Inner(a) => {
                self.note(a, high);
                if !self.inner[h].contains(a) {
                    self.inner[h].push((**a).clone());
                }
            }
            S::Pre(a) | S::Image(a) => self.note(a, matches!(s, S::Pre(_))),
            _ => {}
        }
    }

    fn width(&self, h: usize) -> usize {
        self.names[h].len() + self.inner[h].len()
    }

    /// 型 `own`（写った先の型 `to`）の点が集合に入るか
    fn has(&self, s: &S, high: bool, own: u32, to: u32) -> bool {
        let h = usize::from(high);
        match s {
            S::Name(n) => self.names[h].iter().position(|m| m == n).is_some_and(|k| own >> k & 1 == 1),
            S::Empty | S::Image(_) => false,
            S::Room => true,
            S::Not(a) => !self.has(a, high, own, to),
            S::Meet(a, b) => self.has(a, high, own, to) && self.has(b, high, own, to),
            S::Inner(a) => self.inner[h].iter().position(|b| *b == **a).is_some_and(|k| own >> (self.names[h].len() + k) & 1 == 1),
            S::Pre(a) => self.has(a, true, to, 0),
        }
    }
}

/// 主張が、どの連続写像でも成り立つか（成り立つと証明できたときだけ真）
fn proved(f: &F, atoms: &[Atom]) -> bool {
    let F::Then(given, goal) = f else { return proved(&F::Then(Box::new(F::Atom(31)), Box::new(f.clone())), atoms) };
    // 主張は関係 1 つ
    let F::Atom(k) = **goal else { return false };
    let Some(goal) = atoms.get(k) else { return false };
    let mut made: Vec<S> = Vec::new();
    let sides: Vec<(bool, S, S)> = match goal {
        Atom::Within(h, a, b) => vec![(*h, a.clone(), b.clone())],
        Atom::Same(h, a, b) => vec![(*h, a.clone(), b.clone()), (*h, b.clone(), a.clone())],
    };
    // 条件は、「かつ」で結んだ関係だけ
    fn conditions(f: &F, out: &mut Vec<usize>) -> bool {
        match f {
            F::Atom(31) => true,
            F::Atom(k) => {
                out.push(*k);
                true
            }
            F::And(a, b) => conditions(a, out) && conditions(b, out),
            _ => false,
        }
    }
    let mut given_at = Vec::new();
    if !conditions(given, &mut given_at) {
        return false;
    }
    let mut assumed: Vec<Atom> = Vec::new();
    for k in given_at {
        let Some(a) = atoms.get(k) else { return false };
        let (Atom::Within(h, x, y) | Atom::Same(h, x, y)) = a;
        assumed.push(match (a, x) {
            (Atom::Within(..), S::Image(s)) => Atom::Within(false, (**s).clone(), S::Pre(Box::new(y.clone()))),
            _ => a.clone(),
        });
        let _ = h;
    }
    sides.into_iter().all(|(h, a, b)| {
        made.clear();
        let (h, a, b) = match a {
            S::Image(s) => (false, *s, S::Pre(Box::new(b))),
            a => (h, a, b),
        };
        let (Some(a), Some(b)) = (lifted(&a, false, &mut made), lifted(&b, true, &mut made)) else { return false };
        let mut all = assumed.clone();
        all.extend(made.iter().enumerate().map(|(k, s)| Atom::Within(false, s.clone(), S::Pre(Box::new(S::Name(format!("#{k}")))))));
        kept(&all, (h, &a, &b))
    })
}

fn image(s: &S) -> bool {
    match s {
        S::Image(_) => true,
        S::Not(a) | S::Inner(a) | S::Pre(a) => image(a),
        S::Meet(a, b) => image(a) || image(b),
        _ => false,
    }
}

/// 条件の下で、どの点も「左なら右」を満たすか
fn kept(assumed: &[Atom], goal: (bool, &S, &S)) -> bool {
    let mut bits = Bits::default();
    for a in assumed {
        let (Atom::Within(h, x, y) | Atom::Same(h, x, y)) = a;
        if image(x) || image(y) {
            return false;
        }
        bits.note(x, *h);
        bits.note(y, *h);
    }
    bits.note(goal.1, goal.0);
    bits.note(goal.2, goal.0);
    let (x, y) = (bits.width(0), bits.width(1));
    if x + y > 12 {
        return false;
    }
    let fits = |high: bool, own: u32, to: u32| {
        let h = usize::from(high);
        let n = bits.names[h].len();
        bits.inner[h].iter().enumerate().all(|(k, s)| own >> (n + k) & 1 == 0 || bits.has(s, high, own, to))
            && assumed.iter().all(|a| match a {
                Atom::Within(g, a, b) => *g != high || !bits.has(a, high, own, to) || bits.has(b, high, own, to),
                Atom::Same(g, a, b) => *g != high || bits.has(a, high, own, to) == bits.has(b, high, own, to),
            })
    };
    // 近い点ほど、入る内部が多い
    let above = |h: usize, a: u32, b: u32| {
        let n = bits.names[h].len();
        (a >> n) & !(b >> n) == 0
    };
    let mut top: Vec<u32> = (0..1u32 << y).filter(|t| fits(true, *t, 0)).collect();
    loop {
        let n = bits.names[1].len();
        let before = top.len();
        let old = top.clone();
        top.retain(|t| bits.inner[1].iter().enumerate().all(|(k, s)| t >> (n + k) & 1 == 1 || old.iter().any(|u| above(1, *t, *u) && !bits.has(s, true, *u, 0))));
        if top.len() == before {
            break;
        }
    }
    let mut low: Vec<(u32, u32)> = top.iter().flat_map(|t| (0..1u32 << x).map(move |p| (p, *t))).filter(|(p, t)| fits(false, *p, *t)).collect();
    loop {
        let n = bits.names[0].len();
        let before = low.len();
        let old = low.clone();
        low.retain(|(p, t)| bits.inner[0].iter().enumerate().all(|(k, s)| p >> (n + k) & 1 == 1 || old.iter().any(|(q, u)| above(0, *p, *q) && above(1, *t, *u) && !bits.has(s, false, *q, *u))));
        if low.len() == before {
            break;
        }
    }
    if goal.0 { top.iter().all(|t| !bits.has(goal.1, true, *t, 0) || bits.has(goal.2, true, *t, 0)) } else { low.iter().all(|(p, t)| !bits.has(goal.1, false, *p, *t) || bits.has(goal.2, false, *p, *t)) }
}

/// 行の答え。`said` は、ほかの行で連続と言った写像、`declared` は宣言 f: X → Y
pub(super) fn answer(t: &[T], known: &dyn Fn(&str) -> bool, said: &[String], declared: &[(String, String, String)]) -> Option<Found> {
    // この行の「f は連続 ⇒ …」
    let own = t.windows(3).position(|w| matches!(w, [T::Name(_), T::Word("連続"), T::Sign('⇒' | '∧')]));
    let (map, body): (String, Vec<T>) = match own {
        Some(0) => {
            let T::Name(n) = &t[0] else { return None };
            (n.clone(), t[3..].to_vec())
        }
        Some(_) => return None,
        None => (said.iter().find(|n| t.contains(&T::Name((*n).clone())))?.clone(), t.to_vec()),
    };
    if known(&map) {
        return None;
    }
    let rooms = declared.iter().find(|d| d.0 == map).map_or([None, None], |d| [Some(d.1.clone()), Some(d.2.clone())]);
    let mut page = Page { map, rooms, known, names: Vec::new() };
    let mut r = Reader::new(body);
    let f = r.whole(&mut |r| page.atom(r))?;
    let mut atoms = r.atoms.clone();
    // 同じ文字の側が後で決まることがあるので、2 回
    for _ in 0..2 {
        for a in &mut atoms {
            let (Atom::Within(h, x, y) | Atom::Same(h, x, y)) = a;
            let side = page.place(x, None)?;
            let side = page.place(y, side)?;
            page.place(x, side)?;
            *h = side == Some(true);
        }
    }
    // 写像の像も逆像も無い文は、位相だけの文
    if !atoms.iter().any(|a| matches!(a, Atom::Within(_, x, y) | Atom::Same(_, x, y) if uses(x) || uses(y))) || page.names.len() > 4 {
        return None;
    }
    let every = format!("どの連続写像 {}{} でも", shown(&page.map), if page.names.is_empty() { String::new() } else { format!(" と集合 {}", page.names.iter().map(|n| shown(&n.0)).collect::<Vec<_>>().join(", ")) });
    let condition = format!("{} が連続であることを条件にしました", shown(&page.map));
    if let Some(e) = counter(&f, &atoms, &page) {
        return Some(Found { truth: Some(false), every, notes: vec![condition, format!("反例: {e}")] });
    }
    if proved(&f, &atoms) {
        return Some(Found { truth: Some(true), every, notes: vec![condition, "点がどの集合とその内部に入るかの全部の場合を、写った先の点と組にして調べました（証明）".into()] });
    }
    Some(Found { truth: None, every, notes: vec![condition, "点が 3 個までの位相空間に、反例はありません".into()] })
}

fn uses(s: &S) -> bool {
    match s {
        S::Image(_) | S::Pre(_) => true,
        S::Not(a) | S::Inner(a) => uses(a),
        S::Meet(a, b) => uses(a) || uses(b),
        _ => false,
    }
}
