//! 決めていない数の集合の、上限・下限の文: $\sup(A\cup B)=\max(\sup A,\sup B)$・$\sup(A+B)=\sup A+\sup B$・$A\subseteq B\Rightarrow\sup A\le\sup B$。
//!
//! 空でない有界な集合について: $\sup$・$\inf$ は、∪・和・定数倍なら文字の集合の端 $\inf A\le\sup A$ だけで決まる。∩・∖ は、端の間の不等式だけが残る。
//! 端の文字の 1 次式と max・min だけの不等式になるので、どの max・min がどの側かを決めて分けると、1 次不等式の組に解があるか（フーリエ・モツキンの消去。
//! 整数のまま計算する）で決まる。偽のときは、小さい整数の集合で反例を作る

use super::words::{shown, Reader, F, T};
use super::Found;

#[derive(Debug, Clone, PartialEq)]
enum S {
    Name(usize),
    Union(Box<S>, Box<S>),
    Meet(Box<S>, Box<S>),
    Minus(Box<S>, Box<S>),
    Sum(Box<S>, Box<S>),
    Times(i64, Box<S>),
}

#[derive(Debug, Clone, PartialEq)]
enum V {
    Num(i64),
    /// 上限か
    End(bool, S),
    Add(Box<V>, Box<V>),
    Times(i64, Box<V>),
    /// 最大か
    Best(bool, Vec<V>),
}

#[derive(Debug, Clone, PartialEq)]
enum Atom {
    /// 左 ≤ 右
    Below(V, V),
    Within(S, S),
}

struct Page<'a> {
    known: &'a dyn Fn(&str) -> bool,
    sets: Vec<String>,
}

impl Page<'_> {
    fn set(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = self.meet(r)?;
        let mut first = None;
        while let Some(T::Sign(c @ ('∪' | '∖' | '+' | '-'))) = r.peek().cloned() {
            // + と - は続けてよい。ほかは、違う記号の並びの順で意味が変わる
            let kind = if c == '-' { '+' } else { c };
            if first.is_some_and(|f| f != kind) {
                return None;
            }
            first = Some(kind);
            r.at += 1;
            let b = Box::new(self.meet(r)?);
            let l = Box::new(a);
            a = match c {
                '∪' => S::Union(l, b),
                '∖' => S::Minus(l, b),
                '+' => S::Sum(l, b),
                _ => S::Sum(l, Box::new(S::Times(-1, b))),
            };
        }
        Some(a)
    }

    fn meet(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        let mut a = self.one(r)?;
        while r.sign('∩') {
            a = S::Meet(Box::new(a), Box::new(self.one(r)?));
        }
        Some(a)
    }

    fn one(&mut self, r: &mut Reader<Atom>) -> Option<S> {
        if r.sign('-') {
            return Some(S::Times(-1, Box::new(self.one(r)?)));
        }
        if let Some(k) = whole(r) {
            return Some(S::Times(k, Box::new(self.one(r)?)));
        }
        if r.sign('(') {
            let a = self.set(r)?;
            return r.sign(')').then_some(a);
        }
        let T::Name(n) = r.peek()?.clone() else { return None };
        if !n.starts_with(|c: char| c.is_ascii_uppercase()) || (self.known)(&n) {
            return None;
        }
        r.at += 1;
        Some(S::Name(self.sets.iter().position(|s| *s == n).unwrap_or_else(|| {
            self.sets.push(n);
            self.sets.len() - 1
        })))
    }

    fn value(&mut self, r: &mut Reader<Atom>) -> Option<V> {
        let mut a = self.term(r)?;
        loop {
            let less = r.peek() == Some(&T::Sign('-'));
            if !less && r.peek() != Some(&T::Sign('+')) {
                return Some(a);
            }
            r.at += 1;
            let b = self.term(r)?;
            a = V::Add(Box::new(a), Box::new(if less { V::Times(-1, Box::new(b)) } else { b }));
        }
    }

    fn term(&mut self, r: &mut Reader<Atom>) -> Option<V> {
        if r.sign('-') {
            return Some(V::Times(-1, Box::new(self.term(r)?)));
        }
        if let Some(k) = whole(r) {
            r.sign('*');
            return Some(match self.term_ahead(r) {
                true => V::Times(k, Box::new(self.term(r)?)),
                false => V::Num(k),
            });
        }
        if r.sign('(') {
            let a = self.value(r)?;
            return r.sign(')').then_some(a);
        }
        let T::Word(w) = r.peek()?.clone() else { return None };
        r.at += 1;
        r.sign('(').then_some(())?;
        let out = match w {
            "@supof" | "@infof" | "@maxof" | "@minof" => V::End(matches!(w, "@supof" | "@maxof"), self.set(r)?),
            "max" | "min" => {
                let mut v = vec![self.value(r)?];
                while r.sign(',') {
                    v.push(self.value(r)?);
                }
                V::Best(w == "max", v)
            }
            _ => return None,
        };
        r.sign(')').then_some(out)
    }

    fn term_ahead(&self, r: &Reader<Atom>) -> bool {
        matches!(r.peek(), Some(T::Word(_) | T::Sign('(')))
    }

    fn atom(&mut self, r: &mut Reader<Atom>) -> Option<F> {
        let from = r.at;
        if let Some(a) = self.value(r) {
            return self.compare(r, a);
        }
        r.at = from;
        let a = self.set(r)?;
        let Some(T::Sign(c @ ('⊆' | '⊂' | '⊇' | '⊃'))) = r.peek().cloned() else { return None };
        r.at += 1;
        let b = self.set(r)?;
        Some(r.put(if matches!(c, '⊆' | '⊂') { Atom::Within(a, b) } else { Atom::Within(b, a) }))
    }

    fn compare(&mut self, r: &mut Reader<Atom>, mut a: V) -> Option<F> {
        let mut out: Option<F> = None;
        while let Some(T::Sign(c @ ('=' | '≠' | '≤' | '≥' | '<' | '>'))) = r.peek().cloned() {
            r.at += 1;
            let b = self.value(r)?;
            let mut below = |x: &V, y: &V| r.put(Atom::Below(x.clone(), y.clone()));
            let both = |f: F, g: F| F::And(Box::new(f), Box::new(g));
            let f = match c {
                '≤' => below(&a, &b),
                '≥' => below(&b, &a),
                '<' => F::Not(Box::new(below(&b, &a))),
                '>' => F::Not(Box::new(below(&a, &b))),
                '=' => both(below(&a, &b), below(&b, &a)),
                _ => F::Not(Box::new(both(below(&a, &b), below(&b, &a)))),
            };
            out = Some(match out {
                Some(g) => both(g, f),
                None => f,
            });
            a = b;
        }
        out
    }
}

fn whole(r: &mut Reader<Atom>) -> Option<i64> {
    let Some(T::Num(v)) = r.peek() else { return None };
    let v = *v;
    (v.fract() == 0.0 && v.abs() < 1000.0).then(|| {
        r.at += 1;
        v as i64
    })
}

// ---------------------------------------------------------------------------
// 端の文字の 1 次式
// ---------------------------------------------------------------------------

/// 係数の並びと、最後に定数
type Line = Vec<i64>;

/// 1 次不等式 `row·v ≤ 0`（`strict` なら <）
#[derive(Clone, PartialEq)]
struct Row {
    line: Line,
    strict: bool,
}

/// 解があるか。1 文字ずつ消す
fn feasible(mut rows: Vec<Row>, letters: usize) -> Option<bool> {
    for k in 0..letters {
        let (mut up, mut down, mut rest) = (Vec::new(), Vec::new(), Vec::new());
        for r in rows {
            match r.line[k].signum() {
                1 => up.push(r),
                -1 => down.push(r),
                _ => rest.push(r),
            }
        }
        for u in &up {
            for d in &down {
                let (p, q) = (-d.line[k], u.line[k]);
                let mut line = u.line.iter().zip(&d.line).map(|(x, y)| x.checked_mul(p)?.checked_add(y.checked_mul(q)?)).collect::<Option<Line>>()?;
                let g = line.iter().fold(0, |g, x| gcd(g, x.abs()));
                if g > 1 {
                    line.iter_mut().for_each(|x| *x /= g);
                }
                let new = Row { line, strict: u.strict || d.strict };
                if !rest.contains(&new) {
                    rest.push(new);
                }
            }
        }
        if rest.len() > 4000 {
            return None;
        }
        rows = rest;
    }
    // 残りは定数だけ
    Some(rows.iter().all(|r| r.line[letters] < 0 || r.line[letters] == 0 && !r.strict))
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// 分けながら読む端の計算。文字 k の集合の下限・上限は 2k・2k+1 番目。∩・∖ には新しい 2 つの文字を足す
struct Ends {
    letters: usize,
    /// ∩・∖ の式と、端の文字の番号
    extra: Vec<(S, usize)>,
}

impl Ends {
    fn letter(&self, k: usize) -> Line {
        let mut v = vec![0; self.letters + 1];
        v[k] = 1;
        v
    }

    fn collect(&mut self, s: &S) {
        match s {
            S::Name(_) => {}
            S::Union(a, b) | S::Sum(a, b) => {
                self.collect(a);
                self.collect(b);
            }
            S::Times(_, a) => self.collect(a),
            S::Meet(a, b) | S::Minus(a, b) => {
                self.collect(a);
                self.collect(b);
                if !self.extra.iter().any(|e| e.0 == *s) {
                    self.extra.push((s.clone(), self.letters));
                    self.letters += 2;
                }
            }
        }
    }

    /// 端（`up` なら上限）の、場合ごとの（条件・1 次式）
    fn end(&self, s: &S, up: bool) -> Vec<(Vec<Row>, Line)> {
        match s {
            S::Name(k) => vec![(Vec::new(), self.letter(2 * k + usize::from(up)))],
            S::Meet(..) | S::Minus(..) => {
                let k = self.extra.iter().find(|e| e.0 == *s).map_or(0, |e| e.1);
                vec![(Vec::new(), self.letter(k + usize::from(up)))]
            }
            S::Union(a, b) => best(up, vec![self.end(a, up), self.end(b, up)]),
            S::Sum(a, b) => sum(&self.end(a, up), &self.end(b, up)),
            S::Times(c, a) => self.end(a, up == (*c > 0)).into_iter().map(|(w, l)| (w, l.iter().map(|x| x * c).collect())).collect(),
        }
    }

    fn value(&self, v: &V) -> Vec<(Vec<Row>, Line)> {
        match v {
            V::Num(c) => {
                let mut l = vec![0; self.letters + 1];
                l[self.letters] = *c;
                vec![(Vec::new(), l)]
            }
            V::End(up, s) => self.end(s, *up),
            V::Add(a, b) => sum(&self.value(a), &self.value(b)),
            V::Times(c, a) => self.value(a).into_iter().map(|(w, l)| (w, l.iter().map(|x| x * c).collect())).collect(),
            V::Best(most, v) => best(*most, v.iter().map(|v| self.value(v)).collect()),
        }
    }
}

fn sum(a: &[(Vec<Row>, Line)], b: &[(Vec<Row>, Line)]) -> Vec<(Vec<Row>, Line)> {
    a.iter().flat_map(|x| b.iter().map(|y| ([x.0.clone(), y.0.clone()].concat(), x.1.iter().zip(&y.1).map(|(p, q)| p + q).collect())).collect::<Vec<_>>()).collect()
}

fn minus(a: &Line, b: &Line) -> Line {
    a.iter().zip(b).map(|(p, q)| p - q).collect()
}

/// 最大（最小）: どれが勝つかで分ける
fn best(most: bool, all: Vec<Vec<(Vec<Row>, Line)>>) -> Vec<(Vec<Row>, Line)> {
    all.into_iter().reduce(|a, b| {
        let mut out = Vec::new();
        for (wa, x) in &a {
            for (wb, y) in &b {
                for (win, lose) in [(x, y), (y, x)] {
                    let line = if most { minus(lose, win) } else { minus(win, lose) };
                    let mut w = [wa.clone(), wb.clone()].concat();
                    w.push(Row { line, strict: false });
                    out.push((w, win.clone()));
                }
            }
        }
        out
    }).unwrap_or_default()
}

/// 端の不等式だけで、どの集合でも成り立つと言えるか
fn proved(f: &F, atoms: &[Atom], sets: usize) -> bool {
    let mut ends = Ends { letters: 2 * sets, extra: Vec::new() };
    fn values(v: &V, ends: &mut Ends) {
        match v {
            V::Num(_) => {}
            V::End(_, s) => ends.collect(s),
            V::Add(a, b) => {
                values(a, ends);
                values(b, ends);
            }
            V::Times(_, a) => values(a, ends),
            V::Best(_, v) => v.iter().for_each(|v| values(v, ends)),
        }
    }
    for a in atoms {
        match a {
            Atom::Below(x, y) => {
                values(x, &mut ends);
                values(y, &mut ends);
            }
            Atom::Within(x, y) => {
                ends.collect(x);
                ends.collect(y);
            }
        }
    }
    let n = ends.letters;
    // x ⊆ y なら inf y ≤ inf x・sup x ≤ sup y（max・min の入った端は、分けて）
    let inside = |x: &S, y: &S| -> Vec<Vec<Row>> {
        let mut out = vec![Vec::new()];
        for up in [false, true] {
            let (a, b) = (ends.end(x, up), ends.end(y, up));
            let mut next = Vec::new();
            for (wa, p) in &a {
                for (wb, q) in &b {
                    let row = Row { line: if up { minus(p, q) } else { minus(q, p) }, strict: false };
                    next.extend(out.iter().map(|o: &Vec<Row>| [o.clone(), wa.clone(), wb.clone(), vec![row.clone()]].concat()));
                }
            }
            out = next;
        }
        out
    };
    let mut base: Vec<Row> = (0..n / 2).map(|k| Row { line: minus(&ends.letter(2 * k), &ends.letter(2 * k + 1)), strict: false }).collect();
    let mut cases: Vec<Vec<Row>> = vec![Vec::new()];
    let cross = |cases: Vec<Vec<Row>>, more: Vec<Vec<Row>>| -> Vec<Vec<Row>> { cases.iter().flat_map(|c| more.iter().map(|m| [c.clone(), m.clone()].concat()).collect::<Vec<_>>()).collect() };
    for (s, _) in &ends.extra {
        if let S::Meet(a, b) = s {
            cases = cross(cases, inside(s, a));
            cases = cross(cases, inside(s, b));
        } else if let S::Minus(a, _) = s {
            cases = cross(cases, inside(s, a));
        }
    }
    base.dedup_by(|a, b| a == b);
    // 文が破れる、原子の真偽の組のどれにも、端の値が無ければ真
    (0..1u32 << atoms.len()).filter(|m| !f.holds(*m)).all(|mask| {
        let mut own = cases.clone();
        for (k, a) in atoms.iter().enumerate() {
            let yes = mask >> k & 1 == 1;
            match a {
                Atom::Below(x, y) => {
                    let mut more = Vec::new();
                    for (wa, p) in ends.value(x) {
                        for (wb, q) in ends.value(y) {
                            let row = if yes { Row { line: minus(&p, &q), strict: false } } else { Row { line: minus(&q, &p), strict: true } };
                            more.push([wa.clone(), wb.clone(), vec![row]].concat());
                        }
                    }
                    own = cross(own, more);
                }
                // 含まれないことからは、端について何も言えない
                Atom::Within(x, y) if yes => own = cross(own, inside(x, y)),
                Atom::Within(..) => {}
            }
            if own.len() > 3000 {
                return false;
            }
        }
        own.into_iter().all(|rows| feasible([base.clone(), rows].concat(), n) == Some(false))
    })
}

/// −2 から 2 の整数の集合の反例（空でない集合だけ）
fn example(f: &F, atoms: &[Atom], sets: &[String]) -> Option<String> {
    type Few = std::collections::BTreeSet<i64>;
    fn set(s: &S, own: &[Few]) -> Few {
        match s {
            S::Name(k) => own[*k].clone(),
            S::Union(a, b) => set(a, own).union(&set(b, own)).copied().collect(),
            S::Meet(a, b) => set(a, own).intersection(&set(b, own)).copied().collect(),
            S::Minus(a, b) => set(a, own).difference(&set(b, own)).copied().collect(),
            S::Sum(a, b) => {
                let b = set(b, own);
                set(a, own).iter().flat_map(|x| b.iter().map(|y| x + y).collect::<Vec<_>>()).collect()
            }
            S::Times(c, a) => set(a, own).iter().map(|x| c * x).collect(),
        }
    }
    /// 空の集合の端があれば None
    fn value(v: &V, own: &[Few]) -> Option<i64> {
        Some(match v {
            V::Num(c) => *c,
            V::End(up, s) => {
                let s = set(s, own);
                *(if *up { s.last() } else { s.first() })?
            }
            V::Add(a, b) => value(a, own)? + value(b, own)?,
            V::Times(c, a) => c * value(a, own)?,
            V::Best(most, v) => {
                let v = v.iter().map(|v| value(v, own)).collect::<Option<Vec<_>>>()?;
                if *most { v.into_iter().max()? } else { v.into_iter().min()? }
            }
        })
    }
    let span: &[i64] = if sets.len() <= 2 { &[0, 1, -1, 2] } else { &[0, 1, 2] };
    let mut all: Vec<Few> = (1..1u32 << span.len()).map(|m| span.iter().enumerate().filter(|(k, _)| m >> k & 1 == 1).map(|(_, v)| *v).collect()).collect();
    all.sort_by_key(|s: &Few| (s.len(), s.iter().map(|v| v.abs()).sum::<i64>()));
    if sets.len() > 4 {
        return None;
    }
    let count = all.len().pow(sets.len() as u32);
    for code in 0..count {
        let mut c = code;
        let own: Vec<Few> = sets.iter().map(|_| {
            let k = c % all.len();
            c /= all.len();
            all[k].clone()
        }).collect();
        let mask = atoms.iter().enumerate().try_fold(0u32, |m, (k, a)| {
            let yes = match a {
                Atom::Below(x, y) => value(x, &own)? <= value(y, &own)?,
                Atom::Within(x, y) => set(x, &own).is_subset(&set(y, &own)),
            };
            Some(m | u32::from(yes) << k)
        });
        if mask.is_some_and(|m| !f.holds(m)) {
            let list = |s: &Few| format!("{{{}}}", s.iter().map(|v| v.to_string().replace('-', "−")).collect::<Vec<_>>().join(", "));
            return Some(sets.iter().zip(&own).map(|(n, s)| format!("{} = {}", shown(n), list(s))).collect::<Vec<_>>().join("、"));
        }
    }
    None
}

/// 行の答え。集合の文字の上限・下限の文でなければ None
pub(super) fn answer(t: &[T], known: &dyn Fn(&str) -> bool) -> Option<Found> {
    if !t.iter().any(|t| matches!(t, T::Word("@supof" | "@infof" | "@maxof" | "@minof"))) {
        return None;
    }
    let largest = t.iter().any(|t| matches!(t, T::Word("@maxof" | "@minof")));
    let mut page = Page { known, sets: Vec::new() };
    let mut r = Reader::new(t.to_vec());
    let f = r.whole(&mut |r| page.atom(r))?;
    if page.sets.is_empty() || r.atoms.len() > 8 {
        return None;
    }
    let names = page.sets.iter().map(|n| shown(n)).collect::<Vec<_>>().join(", ");
    let mut notes = Vec::new();
    let truth = if let Some(e) = example(&f, &r.atoms, &page.sets) {
        notes.push(format!("反例: {e}"));
        Some(false)
    } else if proved(&f, &r.atoms, page.sets.len()) {
        notes.push("上限・下限を、もとの集合の端の値の 1 次式と最大・最小にして、どの値でも成り立つことを確かめました（証明）".into());
        Some(true)
    } else {
        notes.push("∪・∩・和・整数倍だけの集合の上限・下限を、1 次式と max・min で比べる文を調べられます".into());
        None
    };
    notes.push(if largest { format!("{names} は、最大・最小のある、空でない集合と読みました") } else { format!("{names} は、空でなく有界な、数の集合と読みました（両端が決まる集合だけ。∩ なども空でないとき）") });
    Some(Found { truth, every: format!("どの集合 {names} でも"), notes })
}
