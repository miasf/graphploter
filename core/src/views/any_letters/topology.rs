//! 閉包・内部・境界・補集合の入った、中身を決めていない集合の文: $\overline{A\cup B}=\overline A\cup\overline B$・$\partial(\partial A)\subseteq\partial A$・
//! $A\subseteq B\Rightarrow\overline A\subseteq\overline B$。
//!
//! 点 $x$ について要るのは「どの文字の集合に入るか」と「どの部分の式の内部に入るか」だけ（点の型）。内部の決まり
//! $\operatorname{int}S\subseteq S$・$\operatorname{int}\operatorname{int}S=\operatorname{int}S$ と、「内部に入らない点の、どの近傍にも $S$ の外の点がある」を満たさない型を、
//! 無くなるまで捨てる。残った型で成り立てば、どの位相空間でも成り立つ（証明）。残った型は、そのまま有限の位相空間（開集合は、内部の条件が増える向きに
//! 閉じた集まり）なので、成り立たなければ反例がある。
//!
//! 反例は $\mathbb R$ の部分集合で見せる: 点 0・1 と、その間・外の区間の有理数・無理数の 8 つに分けた集合から探す

use super::words::{shown, Reader, F, T};
use super::Found;

#[derive(Debug, Clone, PartialEq)]
enum S {
    Name(usize),
    Empty,
    Room,
    Not(Box<S>),
    Meet(Box<S>, Box<S>),
    /// 内部（番号は [`Page::inner`]）
    Inner(usize),
    /// 上線。閉包か補集合かは、後で決める
    Bar(Box<S>),
}

#[derive(Debug, Clone, PartialEq)]
enum Atom {
    Within(S, S),
    Same(S, S),
}

#[derive(Default)]
struct Page {
    sets: Vec<String>,
    /// 内部を取る式
    inner: Vec<S>,
    /// 位相の記号（上線のほか）・補集合の記号・上線があるか
    marked: bool,
    /// ∂ のほかの位相の記号・上線があるか
    more: bool,
    complement: bool,
    bar: bool,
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

impl Page {
    fn interior(&mut self, a: S) -> S {
        let k = self.inner.iter().position(|b| *b == a).unwrap_or_else(|| {
            self.inner.push(a);
            self.inner.len() - 1
        });
        S::Inner(k)
    }

    fn closure(&mut self, a: S) -> S {
        let i = self.interior(not(a));
        not(i)
    }

    fn set(&mut self, r: &mut Reader<Atom>, known: &dyn Fn(&str) -> bool, room: &dyn Fn(&str) -> bool) -> Option<S> {
        let mut a = self.meets(r, known, room)?;
        let mut first = None;
        while let Some(T::Sign(c @ ('∪' | '∖' | '△'))) = r.peek().cloned() {
            // 違う記号の並びは、順で意味が変わる
            if first.is_some_and(|f| f != c) {
                return None;
            }
            first = Some(c);
            r.at += 1;
            let from = r.at;
            let b = self.meets(r, known, room)?;
            // A∖B∩C も、順で意味が変わる
            if c == '∖' && outer(&r.t[from..r.at], '∩') {
                return None;
            }
            a = match c {
                '∪' => join(a, b),
                '∖' => {
                    self.complement |= a == S::Room;
                    meet(a, not(b))
                }
                _ => join(meet(a.clone(), not(b.clone())), meet(not(a), b)),
            };
        }
        Some(a)
    }

    fn meets(&mut self, r: &mut Reader<Atom>, known: &dyn Fn(&str) -> bool, room: &dyn Fn(&str) -> bool) -> Option<S> {
        let mut a = self.post(r, known, room)?;
        while r.sign('∩') {
            a = meet(a, self.post(r, known, room)?);
        }
        Some(a)
    }

    fn post(&mut self, r: &mut Reader<Atom>, known: &dyn Fn(&str) -> bool, room: &dyn Fn(&str) -> bool) -> Option<S> {
        let t = r.peek()?.clone();
        r.at += 1;
        let mut a = match t {
            T::Name(n) if room(&n) => S::Room,
            T::Name(n) if !known(&n) && (n.starts_with(|c: char| c.is_ascii_uppercase()) || n.starts_with("{cal_")) => {
                let k = self.sets.iter().position(|s| *s == n).unwrap_or_else(|| {
                    self.sets.push(n);
                    self.sets.len() - 1
                });
                S::Name(k)
            }
            T::Sign('∅') => S::Empty,
            T::Sign('ℝ') => S::Room,
            T::Sign('(') => {
                let a = self.set(r, known, room)?;
                r.sign(')').then_some(a)?
            }
            T::Sign('∂') => {
                self.marked = true;
                let a = self.post(r, known, room)?;
                let (i, c) = (self.interior(a.clone()), self.closure(a));
                meet(c, not(i))
            }
            T::Sign('∁') => {
                self.complement = true;
                not(self.post(r, known, room)?)
            }
            T::Word(w @ ("@cl" | "conj" | "{cl}" | "@interior" | "{int}" | "@ext")) => {
                self.more = true;
                let a = self.post(r, known, room)?;
                match w {
                    "@cl" | "conj" => {
                        self.bar = true;
                        S::Bar(Box::new(a))
                    }
                    "{cl}" => {
                        self.marked = true;
                        self.closure(a)
                    }
                    "@ext" => {
                        self.marked = true;
                        self.interior(not(a))
                    }
                    _ => {
                        self.marked = true;
                        self.interior(a)
                    }
                }
            }
            _ => return None,
        };
        loop {
            match r.peek() {
                Some(T::Complement) => {
                    self.complement = true;
                    a = not(a);
                }
                Some(T::Circle) => {
                    self.marked = true;
                    self.more = true;
                    a = self.interior(a);
                }
                _ => return Some(a),
            }
            r.at += 1;
        }
    }

    /// 上線を閉包（`closed`）か補集合に決めた式
    fn settle(&mut self, a: &S, from: &[S], closed: bool) -> S {
        match a {
            S::Not(a) => {
                let a = self.settle(a, from, closed);
                not(a)
            }
            S::Meet(a, b) => {
                let (a, b) = (self.settle(a, from, closed), self.settle(b, from, closed));
                meet(a, b)
            }
            S::Inner(k) => {
                let a = self.settle(&from[*k], from, closed);
                self.interior(a)
            }
            S::Bar(a) => {
                let a = self.settle(a, from, closed);
                if closed { self.closure(a) } else { not(a) }
            }
            a => a.clone(),
        }
    }
}

/// 括弧の外に `c` があるか
fn outer(t: &[T], c: char) -> bool {
    let mut depth = 0;
    t.iter().any(|t| {
        match t {
            T::Sign('(') => depth += 1,
            T::Sign(')') => depth -= 1,
            _ => {}
        }
        depth == 0 && *t == T::Sign(c)
    })
}

fn atom(r: &mut Reader<Atom>, page: &mut Page, known: &dyn Fn(&str) -> bool, room: &dyn Fn(&str) -> bool) -> Option<F> {
    let mut a = page.set(r, known, room)?;
    // 「A は開集合」は A = int A、「閉集合」は A = cl A
    if let Some(T::Word(w @ ("開" | "閉"))) = r.peek().cloned() {
        r.at += 1;
        (page.marked, page.more) = (true, true);
        let b = if w == "開" { page.interior(a.clone()) } else { page.closure(a.clone()) };
        return Some(r.put(Atom::Same(a, b)));
    }
    let mut out: Option<F> = None;
    while let Some(T::Sign(c @ ('=' | '≠' | '⊆' | '⊂' | '⊇' | '⊃' | '⊊' | '⊋' | '⊈' | '⊄'))) = r.peek().cloned() {
        r.at += 1;
        let b = page.set(r, known, room)?;
        let (x, y) = if matches!(c, '⊇' | '⊃' | '⊋') { (b.clone(), a) } else { (a, b.clone()) };
        let f = match c {
            '=' => r.put(Atom::Same(x, y)),
            '≠' => F::Not(Box::new(r.put(Atom::Same(x, y)))),
            '⊊' | '⊋' => {
                let same = r.put(Atom::Same(x.clone(), y.clone()));
                F::And(Box::new(r.put(Atom::Within(x, y))), Box::new(F::Not(Box::new(same))))
            }
            '⊈' | '⊄' => F::Not(Box::new(r.put(Atom::Within(x, y)))),
            _ => r.put(Atom::Within(x, y)),
        };
        out = Some(match out {
            Some(g) => F::And(Box::new(g), Box::new(f)),
            None => f,
        });
        a = b;
    }
    out
}

/// 点の型: 文字の集合に入るか（下の桁）と、内部に入るか（上の桁）
fn at(a: &S, point: u32, sets: usize) -> bool {
    match a {
        S::Name(k) => point >> k & 1 == 1,
        S::Empty => false,
        S::Room => true,
        S::Not(a) => !at(a, point, sets),
        S::Meet(a, b) => at(a, point, sets) && at(b, point, sets),
        S::Inner(k) => point >> (sets + k) & 1 == 1,
        S::Bar(_) => false,
    }
}

fn fits(a: &Atom, point: u32, sets: usize) -> bool {
    match a {
        Atom::Within(x, y) => !at(x, point, sets) || at(y, point, sets),
        Atom::Same(x, y) => at(x, point, sets) == at(y, point, sets),
    }
}

/// 成り立つ空間の広さ
#[derive(Clone, Copy, PartialEq)]
enum Holds {
    /// どの位相空間でも
    Everywhere,
    /// どの連結な空間でも（連結でなければ、成り立たないことがある）
    Connected,
    /// 連結な空間でも成り立たないことがある
    No,
}

/// どの位相空間で成り立つか。文字・内部が多すぎれば None
fn always(f: &F, atoms: &[Atom], page: &Page) -> Option<Holds> {
    let (n, b) = (page.sets.len(), page.inner.len());
    if n + b > 14 || atoms.len() > 6 {
        return None;
    }
    // int S ⊆ S だけは、型 1 つで決まる
    let first: Vec<u32> = (0..1u32 << (n + b)).filter(|p| page.inner.iter().enumerate().all(|(k, s)| p >> (n + k) & 1 == 0 || at(s, *p, n))).collect();
    let inside: Vec<Vec<bool>> = page.inner.iter().map(|s| (0..1u32 << (n + b)).map(|p| at(s, p, n)).collect()).collect();
    let mut apart = false;
    for mask in (0..1u32 << atoms.len()).filter(|m| !f.holds(*m)) {
        // mask の文がどの点でも成り立つ、いちばん大きい型の集まり
        let mut live: Vec<u32> = first.iter().copied().filter(|p| atoms.iter().enumerate().all(|(k, a)| mask >> k & 1 == 0 || fits(a, *p, n))).collect();
        loop {
            // 内部の組 I 以上の組を持つ点で、S_k の外にあるもの（k の桁）
            let mut out = vec![0u32; 1 << b];
            for p in &live {
                (0..b).filter(|k| !inside[*k][*p as usize]).for_each(|k| out[(p >> n) as usize] |= 1 << k);
            }
            for k in 0..b {
                for i in (0..1usize << b).filter(|i| i >> k & 1 == 0) {
                    out[i] |= out[i | 1 << k];
                }
            }
            let before = live.len();
            live.retain(|p| {
                let i = (p >> n) as usize;
                (0..b).all(|k| i >> k & 1 == 1 || out[i] >> k & 1 == 1)
            });
            if live.len() == before {
                break;
            }
        }
        let breaks = |own: &[u32]| !own.is_empty() && atoms.iter().enumerate().all(|(k, a)| mask >> k & 1 == 1 || own.iter().any(|p| !fits(a, *p, n)));
        if !breaks(&live) {
            continue;
        }
        apart = true;
        // つながった部分だけでも破れるか（内部の組が含まれる 2 点は、つながっている）
        let mut left = live.clone();
        while let Some(p) = left.pop() {
            let mut part = vec![p];
            let mut k = 0;
            while k < part.len() {
                let i = part[k] >> n;
                let near = |q: &u32| {
                    let j = q >> n;
                    i & j == i || i & j == j
                };
                part.extend(left.iter().copied().filter(|q| near(q)));
                left.retain(|q| !near(q));
                k += 1;
            }
            if breaks(&part) {
                return Some(Holds::No);
            }
        }
    }
    Some(if apart { Holds::Connected } else { Holds::Everywhere })
}

// ---------------------------------------------------------------------------
// 数直線の反例
// ---------------------------------------------------------------------------

/// 数直線を分けた 8 つ: 左から (−∞,0)・0・(0,1)・1・(1,∞)。区間は有理数（偶数の桁）と無理数に分ける
const CELLS: [(u8, u8); 3] = [(0b0000_0011, 0b0100_0000), (0b0000_1100, 0b1100_0000), (0b0011_0000, 0b1000_0000)];

fn closed(a: u8) -> u8 {
    CELLS.iter().fold(a, |out, (own, ends)| if a & own != 0 { out | own | ends } else { out })
}

fn value(a: &S, sets: &[u8], page: &Page) -> u8 {
    match a {
        S::Name(k) => sets[*k],
        S::Empty => 0,
        S::Room => !0,
        S::Not(a) => !value(a, sets, page),
        S::Meet(a, b) => value(a, sets, page) & value(b, sets, page),
        S::Inner(k) => !closed(!value(&page.inner[*k], sets, page)),
        S::Bar(_) => 0,
    }
}

/// 集合の書き方と、その長さ（短いものから探す）
fn line_set(a: u8) -> (String, usize) {
    if a == 0 {
        return ("∅".into(), 1);
    }
    let (zero, one) = (a & 0b0100_0000 != 0, a & 0b1000_0000 != 0);
    let part = |k: usize| a >> (2 * k) & 0b11;
    // 有理数だけ・無理数だけの区間があるときは、区間ごとに書く
    if (0..3).any(|k| matches!(part(k), 1 | 2)) {
        let q = |bits: u8| (0..3).all(|k| part(k) == bits);
        if q(1) && zero && one {
            return ("ℚ".into(), 2);
        }
        if q(2) && !zero && !one {
            return ("ℝ∖ℚ".into(), 3);
        }
        let names = ["(−∞, 0)", "(0, 1)", "(1, ∞)"];
        let mut out: Vec<String> = Vec::new();
        for (k, name) in names.iter().enumerate() {
            match part(k) {
                1 => out.push(format!("(ℚ ∩ {name})")),
                2 => out.push(format!("({name} ∖ ℚ)")),
                3 => out.push((*name).into()),
                _ => {}
            }
        }
        let points: Vec<&str> = [(zero, "0"), (one, "1")].into_iter().filter(|p| p.0).map(|p| p.1).collect();
        if !points.is_empty() {
            out.push(format!("{{{}}}", points.join(", ")));
        }
        let n = out.len();
        return (out.join(" ∪ "), 4 + 3 * n);
    }
    // 5 つの場所（区間・点・区間・点・区間）の続きを、1 つの区間に
    let on = [part(0) == 3, zero, part(1) == 3, one, part(2) == 3];
    let mut out: Vec<String> = Vec::new();
    let mut k = 0;
    while k < 5 {
        if !on[k] {
            k += 1;
            continue;
        }
        let from = k;
        while k < 5 && on[k] {
            k += 1;
        }
        let to = k - 1;
        let place = ["0", "1"];
        if from == to && from % 2 == 1 {
            out.push(format!("{{{}}}", place[from / 2]));
            continue;
        }
        let low = if from == 0 { "(−∞".into() } else if from % 2 == 1 { format!("[{}", place[from / 2]) } else { format!("({}", place[from / 2 - 1]) };
        let high = if to == 4 { "∞)".into() } else if to % 2 == 1 { format!("{}]", place[to / 2]) } else { format!("{})", place[to / 2]) };
        out.push(format!("{low}, {high}"));
    }
    let far = usize::from(on[0]) + usize::from(on[4]);
    if out == ["(−∞, ∞)"] {
        return ("ℝ".into(), 2);
    }
    let n = out.len();
    (out.join(" ∪ "), 1 + 2 * n + far)
}

/// 数直線の部分集合の反例
fn example(f: &F, atoms: &[Atom], page: &Page) -> Option<String> {
    let n = page.sets.len();
    let mut all: Vec<(u8, usize)> = (0..=255u8).map(|a| (a, line_set(a).1)).collect();
    all.sort_by_key(|a| a.1);
    let few = match n {
        0..=2 => 256,
        3 => 60,
        4 => 16,
        _ => return None,
    };
    all.truncate(few);
    // 書き方の長さの和の、短い順
    let most = all.last()?.1 * n.max(1);
    let mut pick = vec![0usize; n];
    let mut best: Option<(usize, Vec<u8>)> = None;
    loop {
        let size: usize = pick.iter().map(|k| all[*k].1).sum();
        if best.as_ref().is_none_or(|b| size < b.0) && size <= most {
            let sets: Vec<u8> = pick.iter().map(|k| all[*k].0).collect();
            let mask = atoms.iter().enumerate().fold(0u32, |m, (k, a)| {
                let yes = match a {
                    Atom::Within(x, y) => value(x, &sets, page) & !value(y, &sets, page) == 0,
                    Atom::Same(x, y) => value(x, &sets, page) == value(y, &sets, page),
                };
                m | u32::from(yes) << k
            });
            if !f.holds(mask) {
                best = Some((size, sets));
            }
        }
        // 次の組
        let mut j = 0;
        while j < n {
            pick[j] += 1;
            if pick[j] < all.len() {
                break;
            }
            pick[j] = 0;
            j += 1;
        }
        if j == n {
            break;
        }
    }
    best.map(|(_, v)| page.sets.iter().zip(v).map(|(n, a)| format!("{} = {}", shown(n), line_set(a).0)).collect::<Vec<_>>().join("、"))
}

/// 行の答え。この形の文でなければ None。
///
/// 上線は閉包とも補集合とも読める。補集合の別の記号・∂・int があれば閉包。上線だけの文は、補集合として成り立てば補集合の道（ここでは None）、
/// 閉包としてだけ成り立てば閉包
pub(super) fn answer(t: &[T], known: &dyn Fn(&str) -> bool, room: &dyn Fn(&str) -> bool) -> Option<Found> {
    let mut page = Page::default();
    let mut r = Reader::new(t.to_vec());
    let f = r.whole(&mut |r| atom(r, &mut page, known, room))?;
    if !(page.marked || page.bar) || page.sets.is_empty() {
        return None;
    }
    // B = ∂A は B を決める行で、A = ∂A∪D は自分を使う定義の誤り
    if matches!((&f, &r.atoms[..]), (F::Atom(_), [Atom::Same(S::Name(_), _)])) {
        return None;
    }
    // ∂M = ∅・∂∂M = ∅ は、縁の無い図形・向きつきの境界の話のこともあるので、M を決める行を待つ
    if !page.more && matches!((&f, &r.atoms[..]), (F::Atom(_), [Atom::Same(_, S::Empty)])) {
        return None;
    }
    let settled = |closed: bool| {
        let mut p = Page { sets: page.sets.clone(), ..Page::default() };
        let atoms: Vec<Atom> = r.atoms.iter().map(|a| {
            let mut put = |s: &S| p.settle(s, &page.inner, closed);
            match a {
                Atom::Within(x, y) => Atom::Within(put(x), put(y)),
                Atom::Same(x, y) => Atom::Same(put(x), put(y)),
            }
        }).collect();
        (p, atoms)
    };
    let (p, atoms) = settled(true);
    let truth = always(&f, &atoms, &p);
    // 全体を ℝ と書いた文だけが、連結な空間の話
    let line = t.contains(&T::Sign('ℝ'));
    let mut notes = Vec::new();
    if page.bar && !page.marked && !page.complement {
        let (q, bare) = settled(false);
        if truth != Some(Holds::Everywhere) || always(&f, &bare, &q) == Some(Holds::Everywhere) {
            return None;
        }
        notes.push("上線は閉包と読みました（補集合と読むと成り立ちません。補集合は Aᶜ と書けます）".to_string());
    } else if page.bar {
        notes.push("上線は閉包と読みました".into());
    }
    let names = page.sets.iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ");
    let shown_truth = match truth {
        Some(Holds::Everywhere) => {
            notes.push(format!("{names} は、どの集合でもよい文字と読みました。点ごとに、どの集合とどの内部に入るかの全部の場合を調べたので、ℝ だけでなく、どの位相空間でも成り立ちます（証明）"));
            Some(true)
        }
        Some(Holds::Connected) if line => {
            notes.push(format!("{names} は、どの集合でもよい文字と読みました。ℝ が連結なことを使って確かめました（証明）"));
            Some(true)
        }
        Some(Holds::Connected) => {
            notes.push("連結な空間（ℝ など）では成り立ちますが、連結でない空間では成り立たないことがあります。全体を ℝ と書けば答えられます".into());
            None
        }
        Some(Holds::No) => match example(&f, &atoms, &p) {
            Some(e) => {
                notes.push(format!("反例（ℝ の部分集合）: {e}"));
                notes.push(format!("{names} は、どの集合でもよい文字と読みました"));
                Some(false)
            }
            None => {
                notes.push(format!("{names} は、どの集合でもよい文字と読みました。成り立たない位相空間があります（短い書き方の反例は見つかりませんでした）"));
                Some(false)
            }
        },
        None => {
            notes.push("集合の文字と、内部・閉包を取る式が、合わせて 14 個までの文を調べられます".into());
            None
        }
    };
    Some(Found { truth: shown_truth, every: format!("どの集合 {names} でも"), notes })
}
