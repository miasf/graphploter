//! 条件と主張の否定から、矛盾を導く（分けて調べる証明）。
//!
//! - ∃ は新しい元の名前、∀ は今までに出てきた項の全部に当てはめる
//! - 「または」は場合に分ける。今の等式から偽と分かる側は捨てる
//! - 等式は、写像に当てはめた項まで同じ組にまとめる（合同閉包）。∼ は同値関係なので、組のまとまりで持つ
//!
//! どの場合も矛盾すれば証明。手数の上限に達したら、証明できなかったと答える（偽とは言わない）

use super::{Claim, Form, Term};

/// 調べる場合の数の上限
const MOST: usize = 1_500;
/// 項の数の上限
const TERMS: usize = 48;
/// 項の入れ子の上限
const DEEP: usize = 4;

/// 否定を、等式・∼ のすぐ前まで入れた形
fn inward(f: &Form, yes: bool) -> Form {
    match f {
        Form::Equal(..) | Form::Related(..) | Form::Holds(..) => if yes { f.clone() } else { Form::Not(Box::new(f.clone())) },
        Form::Not(a) => inward(a, !yes),
        Form::And(v) | Form::Or(v) => {
            let inner = v.iter().map(|a| inward(a, yes)).collect();
            if matches!(f, Form::And(_)) == yes { Form::And(inner) } else { outward(inner) }
        }
        Form::Each(all, v, a) => Form::Each(*all == yes, *v, Box::new(inward(a, yes))),
    }
}

/// $(\forall v\,\varphi)\lor\psi$ は $\forall v\,(\varphi\lor\psi)$（$\psi$ に $v$ が無いとき）。当てはめた後の場合分けが減る
fn outward(list: Vec<Form>) -> Form {
    for k in 0..list.len() {
        if let Form::Each(true, v, body) = &list[k] {
            if list.iter().enumerate().all(|(j, f)| j == k || !mentions(f, *v)) {
                let (v, body) = (*v, (**body).clone());
                let mut rest = list;
                match body {
                    Form::Or(inner) => {
                        rest.remove(k);
                        rest.extend(inner);
                    }
                    body => rest[k] = body,
                }
                return Form::Each(true, v, Box::new(outward(rest)));
            }
        }
    }
    Form::Or(list)
}

/// 中に ∃ があるか
fn grows(f: &Form) -> bool {
    match f {
        Form::Each(all, _, a) => !all || grows(a),
        Form::And(l) | Form::Or(l) => l.iter().any(grows),
        Form::Not(a) => grows(a),
        _ => false,
    }
}

/// 変数 v が出てくるか（束縛の頭も）
fn mentions(f: &Form, v: usize) -> bool {
    fn of(t: &Term, v: usize) -> bool {
        match t {
            Term::Var(w) => *w == v,
            Term::App(_, a) => of(a, v),
        }
    }
    match f {
        Form::Equal(a, b) | Form::Related(a, b) | Form::Holds(_, a, b) => of(a, v) || of(b, v),
        Form::Not(a) => mentions(a, v),
        Form::And(l) | Form::Or(l) => l.iter().any(|a| mentions(a, v)),
        Form::Each(_, w, a) => *w == v || mentions(a, v),
    }
}

fn swap(t: &Term, v: usize, by: &Term) -> Term {
    match t {
        Term::Var(w) => if *w == v { by.clone() } else { t.clone() },
        Term::App(f, a) => Term::App(*f, Box::new(swap(a, v, by))),
    }
}

fn put(f: &Form, v: usize, by: &Term) -> Form {
    match f {
        Form::Equal(a, b) => Form::Equal(swap(a, v, by), swap(b, v, by)),
        Form::Related(a, b) => Form::Related(swap(a, v, by), swap(b, v, by)),
        Form::Holds(r, a, b) => Form::Holds(*r, swap(a, v, by), swap(b, v, by)),
        Form::Not(a) => Form::Not(Box::new(put(a, v, by))),
        Form::And(l) => Form::And(l.iter().map(|a| put(a, v, by)).collect()),
        Form::Or(l) => Form::Or(l.iter().map(|a| put(a, v, by)).collect()),
        // 内側で束縛し直した変数は、読み手が別の番号にしている
        Form::Each(all, w, a) => Form::Each(*all, *w, Box::new(put(a, v, by))),
    }
}

fn depth(t: &Term) -> usize {
    match t {
        Term::Var(_) => 0,
        Term::App(_, a) => 1 + depth(a),
    }
}

/// 同じと分かった項のまとまり
#[derive(Clone, Default)]
struct Facts {
    terms: Vec<Term>,
    /// 項ごとの組の番号と、∼ の組の番号
    same: Vec<usize>,
    near: Vec<usize>,
    apart: Vec<(Term, Term)>,
    far: Vec<(Term, Term)>,
    /// 関係が成り立つ組・成り立たない組
    held: Vec<(usize, Term, Term)>,
    missed: Vec<(usize, Term, Term)>,
}

impl Facts {
    fn add(&mut self, t: &Term) -> usize {
        if let Some(k) = self.terms.iter().position(|s| s == t) {
            return k;
        }
        if let Term::App(_, a) = t {
            self.add(a);
        }
        self.terms.push(t.clone());
        let k = self.terms.len() - 1;
        self.same.push(k);
        self.near.push(k);
        self.close();
        k
    }

    fn merge(list: &mut [usize], a: usize, b: usize) -> bool {
        let (a, b) = (list[a], list[b]);
        if a != b {
            list.iter_mut().filter(|x| **x == b).for_each(|x| *x = a);
        }
        a != b
    }

    /// 引数が同じなら値も同じ・同じ元は ∼ でつながる
    fn close(&mut self) {
        loop {
            let mut moved = false;
            for i in 0..self.terms.len() {
                for j in 0..i {
                    if self.same[i] == self.same[j] {
                        moved |= Facts::merge(&mut self.near, i, j);
                        continue;
                    }
                    if let (Term::App(f, a), Term::App(g, b)) = (&self.terms[i], &self.terms[j]) {
                        let at = |t: &Term| self.terms.iter().position(|s| s == t);
                        if f == g && at(a).zip(at(b)).is_some_and(|(a, b)| self.same[a] == self.same[b]) {
                            moved |= Facts::merge(&mut self.same, i, j);
                        }
                    }
                }
            }
            if !moved {
                return;
            }
        }
    }

    /// 等式・∼ と、その否定の真偽（分からなければ None）
    fn truth(&mut self, f: &Form) -> Option<bool> {
        match f {
            Form::Equal(a, b) | Form::Related(a, b) => {
                let equal = matches!(f, Form::Equal(..));
                let (x, y) = (self.add(a), self.add(b));
                let list = if equal { &self.same } else { &self.near };
                if list[x] == list[y] {
                    return Some(true);
                }
                let split = self.far.iter().chain(if equal { &self.apart[..] } else { &[] }).any(|(p, q)| {
                    let at = |t: &Term| self.terms.iter().position(|s| s == t).unwrap_or(usize::MAX);
                    let (p, q) = (at(p), at(q));
                    let hit = |p: usize, q: usize| list[p] == list[x] && list[q] == list[y];
                    hit(p, q) || hit(q, p)
                });
                split.then_some(false)
            }
            Form::Holds(r, a, b) => {
                let (x, y) = (self.add(a), self.add(b));
                let hit = |list: &[(usize, Term, Term)]| list.iter().any(|(s, p, q)| {
                    let at = |t: &Term| self.terms.iter().position(|s| s == t).map(|k| self.same[k]);
                    s == r && at(p) == Some(self.same[x]) && at(q) == Some(self.same[y])
                });
                if hit(&self.held) { Some(true) } else { hit(&self.missed).then_some(false) }
            }
            Form::Not(a) => self.truth(a).map(|t| !t),
            _ => None,
        }
    }

    /// 事実を足す。矛盾したら偽
    fn know(&mut self, f: &Form) -> bool {
        match f {
            Form::Equal(a, b) | Form::Related(a, b) => {
                let (x, y) = (self.add(a), self.add(b));
                if matches!(f, Form::Equal(..)) {
                    Facts::merge(&mut self.same, x, y);
                }
                Facts::merge(&mut self.near, x, y);
                self.close();
            }
            Form::Holds(r, a, b) => {
                self.add(a);
                self.add(b);
                self.held.push((*r, a.clone(), b.clone()));
            }
            Form::Not(a) => match &**a {
                Form::Holds(r, a, b) => {
                    self.add(a);
                    self.add(b);
                    self.missed.push((*r, a.clone(), b.clone()));
                }
                Form::Equal(a, b) => {
                    self.add(a);
                    self.add(b);
                    self.apart.push((a.clone(), b.clone()));
                }
                Form::Related(a, b) => {
                    self.add(a);
                    self.add(b);
                    self.far.push((a.clone(), b.clone()));
                }
                _ => {}
            },
            _ => {}
        }
        let at = |t: &Term| self.terms.iter().position(|s| s == t).unwrap_or(0);
        let clash = self.held.iter().any(|(r, a, b)| self.missed.iter().any(|(s, c, d)| r == s && self.same[at(a)] == self.same[at(c)] && self.same[at(b)] == self.same[at(d)]));
        !clash && self.apart.iter().all(|(a, b)| self.same[at(a)] != self.same[at(b)]) && self.far.iter().all(|(a, b)| self.near[at(a)] != self.near[at(b)])
    }
}

/// 場合 1 つ
#[derive(Clone)]
struct Branch {
    facts: Facts,
    todo: Vec<Form>,
    ors: Vec<Vec<Form>>,
    /// ∀ の文と、もう当てはめた項
    each: Vec<(usize, Form, Vec<Term>)>,
    /// 前の場合分けの後に、もう当てはめたか（当てはめと場合分けを交互に）
    filled: bool,
}

struct Search<'a> {
    claim: &'a Claim,
    /// 変数の集合（∃ で足した元も）
    sorts: Vec<usize>,
    left: usize,
}

impl Search<'_> {
    fn sort(&self, t: &Term) -> usize {
        match t {
            Term::Var(v) => self.sorts[*v],
            Term::App(f, _) => self.claim.maps[*f].2,
        }
    }

    /// この場合が矛盾するか。手数が尽きたか、矛盾しなければ偽
    fn closes(&mut self, mut b: Branch) -> bool {
        loop {
            if self.left == 0 || b.facts.terms.len() > TERMS {
                return false;
            }
            self.left -= 1;
            while let Some(f) = b.todo.pop() {
                match f {
                    Form::And(v) => b.todo.extend(v),
                    Form::Or(v) => b.ors.push(v),
                    Form::Each(true, v, a) => b.each.push((v, *a, Vec::new())),
                    Form::Each(false, v, a) => {
                        self.sorts.push(self.sorts[v]);
                        let fresh = Term::Var(self.sorts.len() - 1);
                        b.facts.add(&fresh);
                        b.todo.push(put(&a, v, &fresh));
                    }
                    atom => {
                        if !b.facts.know(&atom) {
                            return true;
                        }
                    }
                }
            }
            // 「または」を、今分かっていることで短くする
            let mut moved = false;
            let mut kept: Vec<Vec<Form>> = Vec::new();
            for v in std::mem::take(&mut b.ors) {
                let told: Vec<Option<bool>> = v.iter().map(|f| b.facts.truth(f)).collect();
                if told.contains(&Some(true)) {
                    continue;
                }
                let mut rest: Vec<Form> = v.into_iter().zip(told).filter(|(_, t)| t.is_none()).map(|(f, _)| f).collect();
                match rest.len() {
                    0 => return true,
                    1 => {
                        b.todo.extend(rest.pop());
                        moved = true;
                    }
                    _ => kept.push(rest),
                }
            }
            b.ors = kept;
            if moved {
                continue;
            }
            if let Some(k) = (0..b.ors.len()).min_by_key(|k| b.ors[*k].len()).filter(|_| b.filled) {
                b.filled = false;
                let v = b.ors.swap_remove(k);
                for f in v {
                    let mut c = b.clone();
                    c.todo.push(f);
                    if !self.closes(c) {
                        return false;
                    }
                }
                return true;
            }
            // ∀ を、出てきた項の組ごとに 1 つずつ当てはめる
            let mut new = Vec::new();
            let terms: Vec<(Term, usize)> = b.facts.terms.iter().cloned().zip(b.facts.same.iter().copied()).collect();
            // 中に ∃ のある文は、当てはめるたびに新しい元が増えるので、ほかが全部終わってから
            let opens = b.each.iter().any(|(v, body, used)| !grows(body) && terms.iter().any(|(t, g)| depth(t) < DEEP && self.sort(t) == self.sorts[*v] && !used.iter().any(|u| terms.iter().any(|s| s.0 == *u && s.1 == *g))));
            let late = !opens && b.ors.is_empty();
            for (v, body, used) in b.each.iter_mut().filter(|e| late || !grows(&e.1)) {
                let mut groups: Vec<usize> = used.iter().filter_map(|u| terms.iter().find(|t| t.0 == *u)).map(|t| t.1).collect();
                for (t, g) in &terms {
                    if depth(t) < DEEP && self.sort(t) == self.sorts[*v] && !groups.contains(g) {
                        groups.push(*g);
                        used.push(t.clone());
                        new.push(put(body, *v, t));
                    }
                }
            }
            // ∀x∀y… の内側の ∀ まで当てはめ終わってから、場合に分ける
            b.filled = !new.iter().any(|f| matches!(f, Form::Each(true, ..)));
            if new.is_empty() && b.ors.is_empty() {
                return false;
            }
            b.todo = new;
        }
    }
}

pub(super) fn holds(claim: &Claim) -> bool {
    let mut search = Search { claim, sorts: claim.vars.clone(), left: MOST };
    let mut facts = Facts::default();
    // どの集合にも元がある
    for s in 0..claim.spaces.len() {
        search.sorts.push(s);
        facts.add(&Term::Var(search.sorts.len() - 1));
    }
    let mut todo: Vec<Form> = claim.given.iter().map(|g| inward(g, true)).collect();
    todo.push(inward(&claim.goal, false));
    search.closes(Branch { facts, todo, ors: Vec::new(), each: Vec::new(), filled: false })
}
