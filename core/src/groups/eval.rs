//! 有限の群の式の値。どの元も番号で持ち、文は定義のとおりに全部の元で調べる（途中までで「真」「偽」と言わない）。

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;

use super::read::{Line, E};
use super::table::{cycles, gcd, Defect, Group, Kind, Part};
use crate::eval::Params;
use crate::permutation as perm;

/// 1 行で調べる手間の上限（native で 1 秒ほど）
const WORK: usize = 6_000_000;
/// 作用する集合の元の数の上限
const POINTS: usize = 3000;

/// 式の値
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum V {
    /// 分数（整数は、群の中では類の代表元にもなる）
    Num(i128, i128),
    /// どの群かが決まっていない単位元 $e$
    Unit,
    /// 置換（後ろの動かない番号は落とす）
    Perm(Vec<usize>),
    /// 置換でない群の元
    El(Rc<Group>, usize),
    Tuple(Vec<V>),
    /// 群の部分集合
    Set(Rc<Group>, Part),
    /// ほかの有限集合
    List(Vec<V>),
    /// $G/H$（G・H・左剰余類）
    Quot(Rc<Group>, Part, Part, Vec<Part>),
    Map(Rc<Map>),
    Truth(bool),
}

/// 写像 $f:G\to K$
#[derive(Debug, PartialEq)]
pub(crate) struct Map {
    pub name: String,
    pub from: (Rc<Group>, Part),
    pub to: (Rc<Group>, Part),
    /// 始域の元（`from.1` の順）の行き先
    pub table: Vec<usize>,
}

impl Map {
    pub fn at(&self, x: usize) -> usize {
        self.from.1.binary_search(&x).map_or(self.to.0.unit, |k| self.table[k])
    }

    /// $f(ab)\ne f(a)f(b)$ となる組
    pub fn broken(&self) -> Option<(usize, usize)> {
        let (g, k) = (&self.from.0, &self.to.0);
        // b は生成元だけで足りる（右から 1 つずつ掛ける）。ただし反例は、小さい組を見せる
        let gens = g.generators(&self.from.1);
        let bad = |a: usize, b: usize| self.at(g.op(a, b)) != k.op(self.at(a), self.at(b));
        if self.at(g.unit) == k.unit && !self.from.1.iter().any(|a| gens.iter().any(|b| bad(*a, *b))) {
            return None;
        }
        self.from.1.iter().find_map(|a| self.from.1.iter().find(|b| bad(*a, **b)).map(|b| (*a, *b)))
    }

    pub fn kernel(&self) -> Part {
        self.from.1.iter().copied().filter(|x| self.at(*x) == self.to.0.unit).collect()
    }

    pub fn image(&self) -> Part {
        let mut v = self.table.clone();
        v.sort_unstable();
        v.dedup();
        v
    }
}

/// 作用 $G\curvearrowright X$
#[derive(Debug)]
pub(crate) struct Action {
    pub group: (Rc<Group>, Part),
    pub points: Vec<V>,
    /// 群の元（`group.1` の順）ごとの、点の番号の行き先
    pub moves: Vec<Vec<usize>>,
}

impl Action {
    pub fn orbit(&self, x: usize) -> Vec<usize> {
        let mut v: Vec<usize> = self.moves.iter().map(|m| m[x]).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    pub fn orbits(&self) -> Vec<Vec<usize>> {
        let mut seen = vec![false; self.points.len()];
        let mut out = Vec::new();
        for x in 0..self.points.len() {
            if !seen[x] {
                let o = self.orbit(x);
                o.iter().for_each(|k| seen[*k] = true);
                out.push(o);
            }
        }
        out
    }

    pub fn stabilizer(&self, x: usize) -> Part {
        self.group.1.iter().zip(&self.moves).filter(|(_, m)| m[x] == x).map(|(g, _)| *g).collect()
    }
}

pub(crate) type Env = Vec<(String, V)>;
type R<X = V> = Result<X, String>;
/// 作用の決め方: 群の文字・点の形・式
type Rule = (String, E, E);

pub(crate) struct World<'a> {
    pub params: &'a Params,
    pub defs: BTreeMap<String, (Option<Vec<String>>, E)>,
    pub maps: BTreeMap<String, (E, E, Option<(Vec<String>, E)>)>,
    /// $H\le G$・$H\subseteq G$ と書いた行: H は G の中で読む
    pub inside: BTreeMap<String, E>,
    pub acts: Vec<(E, E)>,
    pub rules: Vec<Rule>,
    /// 名前の付いた群と、名前の無い書き方で出てくる群
    pub groups: Vec<E>,
    /// 番号つきの名前を、ほかの行が決めている字
    heads: Vec<char>,
    /// 群の言葉を使ったか（使わない行は、ほかの機能の行）
    pub strong: Cell<bool>,
    /// どの行も決めていない名前があったか
    pub missing: Cell<bool>,
    pub used: RefCell<Vec<String>>,
    pub notes: RefCell<Vec<String>>,
    values: RefCell<BTreeMap<String, R>>,
    busy: RefCell<Vec<String>>,
    actions: RefCell<BTreeMap<String, Result<Rc<Action>, String>>>,
    work: Cell<usize>,
    /// 一覧の群・作用を調べている途中か（その中でまた一覧を調べて、止まらなくなるのを防ぐ）
    looking: Cell<bool>,
}

pub(crate) fn num(k: i64) -> V {
    V::Num(i128::from(k), 1)
}

fn ratio(n: i128, d: i128) -> R {
    if d == 0 {
        return Err("0 で割ることはできません".into());
    }
    let g = {
        let (mut a, mut b) = (n.unsigned_abs(), d.unsigned_abs());
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.max(1) as i128
    };
    let s = if d < 0 { -1 } else { 1 };
    Ok(V::Num(s * n / g, s * d / g))
}

const BIG: &str = "計算が大きすぎます";

fn trimmed(mut p: Vec<usize>) -> V {
    while p.last() == Some(&p.len()) {
        p.pop();
    }
    V::Perm(p)
}

fn padded(p: &[usize], n: usize) -> Vec<usize> {
    p.iter().copied().chain(p.len() + 1..=n.max(p.len())).collect()
}

/// 群 u の番号 k の元（置換は置換のまま）
pub(crate) fn element(u: &Rc<Group>, k: usize) -> V {
    match u.kind {
        Kind::Symmetric(n) => trimmed(perm::unrank(n, k as u64 + 1).unwrap_or_default()),
        _ => V::El(u.clone(), k),
    }
}

/// 値を、群 u の元の番号に
pub(crate) fn index(u: &Rc<Group>, v: &V) -> R<usize> {
    let bad = || format!("{} は {} の元ではありません", text(v), u.name);
    match (v, &u.kind) {
        (V::Unit, _) => Ok(u.unit),
        (V::El(w, k), _) if w == u => Ok(*k),
        (V::Perm(p), Kind::Symmetric(n)) if p.len() <= *n => perm::rank(&padded(p, *n)).map(|r| r as usize - 1).ok_or_else(bad),
        (V::Num(a, 1), Kind::Residues(n)) => Ok(a.rem_euclid(i128::from(*n)) as usize),
        (V::Num(a, 1), Kind::Units(n)) => {
            let r = a.rem_euclid(i128::from(*n)).to_string();
            u.labels.iter().position(|l| *l == r).ok_or_else(bad)
        }
        (V::Num(a @ (1 | -1), 1), Kind::Signs | Kind::Quaternion) => Ok(usize::from(*a < 0)),
        (V::Num(1, 1), _) if !u.additive() => Ok(u.unit),
        (V::Num(0, 1), _) if u.additive() => Ok(u.unit),
        (V::Tuple(v), Kind::Product(a, b)) if v.len() == 2 => Ok(index(a, &v[0])? * b.len() + index(b, &v[1])?),
        // 3 つ以上の直積は (A×B)×C
        (V::Tuple(v), Kind::Product(a, b)) if v.len() > 2 => Ok(index(a, &V::Tuple(v[..v.len() - 1].to_vec()))? * b.len() + index(b, &v[v.len() - 1])?),
        _ => Err(bad()),
    }
}

/// 2 つの群の元を、同じ群の中に（$S_3$ と $S_4$ は $S_4$）
fn join(a: &Rc<Group>, b: &Rc<Group>) -> R<Rc<Group>> {
    if a == b {
        return Ok(a.clone());
    }
    match (&a.kind, &b.kind) {
        (Kind::Symmetric(m), Kind::Symmetric(n)) => Ok(if m > n { a.clone() } else { b.clone() }),
        _ => Err(format!("{} と {} は別の群なので、1 つの式の中で比べられません（同型かどうかは ≅ で書いてください）", a.name, b.name)),
    }
}

fn moved(u: &Rc<Group>, p: &[usize], to: &Rc<Group>) -> R<Part> {
    if u == to {
        return Ok(p.to_vec());
    }
    let mut v = p.iter().map(|k| index(to, &element(u, *k))).collect::<R<Part>>()?;
    v.sort_unstable();
    Ok(v)
}

/// 値の書き方
pub(crate) fn text(v: &V) -> String {
    let list = |v: &[V]| v.iter().map(text).collect::<Vec<_>>().join(", ");
    match v {
        V::Num(n, 1) => n.to_string().replace('-', "−"),
        V::Num(n, d) => format!("{}/{d}", n.to_string().replace('-', "−")),
        V::Unit => "e".into(),
        V::Perm(p) => cycles(p),
        V::El(u, k) => u.labels[*k].clone(),
        V::Tuple(v) => format!("({})", list(v)),
        V::Set(u, p) => set_text(u, p),
        V::List(v) if v.is_empty() => "∅".into(),
        V::List(v) => format!("{{{}}}", list(v)),
        V::Quot(u, _, _, c) => format!("{{{}}}", c.iter().map(|c| set_text(u, c)).collect::<Vec<_>>().join(", ")),
        V::Map(f) => f.name.clone(),
        V::Truth(true) => "真".into(),
        V::Truth(false) => "偽".into(),
    }
}

pub(crate) fn set_text(u: &Group, p: &[usize]) -> String {
    if p.is_empty() {
        return "∅".into();
    }
    const SHOWN: usize = 24;
    // 単位元を先頭に
    let mut order: Part = p.to_vec();
    order.sort_by_key(|k| (*k != u.unit, *k));
    let more = if p.len() > SHOWN { ", …" } else { "" };
    format!("{{{}{more}}}", order.iter().take(SHOWN).map(|k| u.labels[*k].as_str()).collect::<Vec<_>>().join(", "))
}

/// 部分群でない理由の文
pub(crate) fn defect_text(u: &Group, d: Defect) -> String {
    let (l, plus) = (&u.labels, u.additive());
    match d {
        Defect::Empty => "空集合です".into(),
        Defect::Product(a, b) => {
            let v = &l[u.op(a, b)];
            if plus { format!("{} + {} = {v} が入りません", l[a], l[b]) } else { format!("{} · {} = {v} が入りません", l[a], l[b]) }
        }
        Defect::Inverse(a) => format!("{} の逆元 {} が入りません", l[a], l[u.inv(a)]),
    }
}

impl<'a> World<'a> {
    pub fn new(params: &'a Params, lines: &[Line]) -> World<'a> {
        let mut w = World {
            params,
            defs: BTreeMap::new(),
            maps: BTreeMap::new(),
            inside: BTreeMap::new(),
            acts: Vec::new(),
            rules: Vec::new(),
            groups: Vec::new(),
            heads: lines.iter().filter_map(|l| if let Line::Taken(c) = l { Some(*c) } else { None }).collect(),
            strong: Cell::new(false),
            missing: Cell::new(false),
            used: RefCell::default(),
            notes: RefCell::default(),
            values: RefCell::default(),
            busy: RefCell::default(),
            actions: RefCell::default(),
            work: Cell::new(0),
            looking: Cell::new(false),
        };
        for l in lines {
            match l {
                Line::Def(n, p, e) => {
                    w.defs.entry(n.clone()).or_insert_with(|| (p.clone(), e.clone()));
                }
                Line::Map(n, a, b, rule) => {
                    w.maps.entry(n.clone()).or_insert_with(|| (a.clone(), b.clone(), rule.clone()));
                }
                Line::Acts(g, x) => w.acts.push((g.clone(), x.clone())),
                Line::Rule(g, x, e) => w.rules.push((g.clone(), x.clone(), e.clone())),
                Line::Row(E::Rel('≤' | '<' | '⊆' | '⊊' | '⊴', a, b)) => {
                    if let E::Name(n) = &**a {
                        w.inside.entry(n.clone()).or_insert_with(|| (**b).clone());
                    }
                }
                Line::Row(_) | Line::Taken(_) => {}
            }
        }
        for l in lines {
            match l {
                Line::Def(n, None, e) if matches!(e, E::Residues(_)) || named(e).is_some() || matches!(e, E::Bin('×', ..) | E::Word("units", ..)) => w.groups.push(E::Name(n.clone())),
                Line::Def(_, None, e) | Line::Row(e) => collect(e, &mut w.groups),
                Line::Map(_, a, b, _) => {
                    collect(a, &mut w.groups);
                    collect(b, &mut w.groups);
                }
                Line::Acts(a, _) => collect(a, &mut w.groups),
                _ => {}
            }
        }
        // 番号の名前は、ほかの行が決めていれば群でない
        let own: Vec<E> = w.groups.iter().filter(|e| named(e).is_none_or(|(c, _)| !w.taken(c))).cloned().collect();
        w.groups = own;
        w
    }

    /// `A_2=…`・`A_n=…` のように、番号つきの名前をほかの行が決めているか
    fn taken(&self, c: char) -> bool {
        self.heads.contains(&c) || self.defs.keys().chain(self.params.keys()).any(|n| n.strip_prefix(c).is_some_and(|d| d.bytes().all(|b| b.is_ascii_digit()) && (!d.is_empty() || c != 'S')))
    }

    pub fn note(&self, t: impl Into<String>) {
        let t = t.into();
        let mut n = self.notes.borrow_mut();
        if !n.contains(&t) {
            n.push(t);
        }
    }

    pub fn uses(&self, n: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|x| x == n) {
            u.push(n.into());
        }
    }

    fn group_word(&self) {
        self.strong.set(true);
    }

    fn step(&self, k: usize) -> R<()> {
        crate::effort::pay(20 * k as u64)?;
        self.work.set(self.work.get() + k);
        if self.work.get() > WORK {
            return Err(format!("{BIG}（すべての組を調べることはできません。小さい群で試してください）"));
        }
        Ok(())
    }

    /// 数の値（整数）
    fn integer(&self, e: &E, env: &Env, what: &str) -> R<i64> {
        match self.eval(e, env)? {
            V::Num(n, 1) => i64::try_from(n).map_err(|_| BIG.into()),
            V::El(u, _) if matches!(u.kind, Kind::Residues(_)) => Err(format!("{what}には、{} の類は使えません（代表元の選び方で変わります。使えるのは整数です）", u.name)),
            v => Err(format!("{what}は、整数にしてください（今は {}）", text(&v))),
        }
    }

    /// 番号つきの群の名前 `S_3`・`A_4`・`D_n`・`Q_8`・`V_4`
    fn builtin(&self, c: char, n: i64) -> R<Option<V>> {
        if self.taken(c) {
            return Ok(None);
        }
        let size = usize::try_from(n).unwrap_or(0);
        let whole = |g: Rc<Group>| { let p = g.whole(); Some(V::Set(g, p)) };
        Ok(match c {
            'S' => whole(Group::symmetric(size)?),
            'A' if size > 0 => {
                self.group_word();
                let g = Group::symmetric(size)?;
                let even = (0..g.len()).filter(|k| perm::unrank(size, *k as u64 + 1).is_some_and(|p| perm::inversions(&p) % 2 == 0)).collect();
                Some(V::Set(g, even))
            }
            'D' => {
                self.group_word();
                whole(Group::dihedral(size)?)
            }
            'Q' if n == 8 => {
                self.group_word();
                whole(Group::quaternion())
            }
            'V' if n == 4 => {
                self.group_word();
                let g = Group::symmetric(4)?;
                let mut p = [vec![], vec![2, 1, 4, 3], vec![3, 4, 1, 2], vec![4, 3, 2, 1]].iter().map(|p| index(&g, &V::Perm(p.clone()))).collect::<R<Part>>()?;
                p.sort_unstable();
                Some(V::Set(g, p))
            }
            _ => None,
        })
    }

    /// 一覧を調べる間、もう一度は入らない
    fn once<T>(&self, look: impl FnOnce() -> T) -> Option<T> {
        if self.looking.replace(true) {
            return None;
        }
        let out = look();
        self.looking.set(false);
        Some(out)
    }

    /// 式の一覧に群 D_n・Q_8 があれば、その元の名前 r, s・i, j, k
    fn letter(&self, n: &str) -> Option<V> {
        if !matches!(n, "r" | "s" | "i" | "j" | "k") {
            return None;
        }
        self.once(|| self.generator(n)).flatten()
    }

    fn generator(&self, n: &str) -> Option<V> {
        let has = |f: &dyn Fn(&Kind) -> bool| {
            let mut found: Vec<Rc<Group>> = self.groups.iter().filter_map(|e| self.eval(e, &Vec::new()).ok()).filter_map(|v| if let V::Set(u, _) = v { Some(u) } else { None }).filter(|u| f(&u.kind)).collect();
            found.dedup();
            (found.len() == 1).then(|| found.remove(0))
        };
        match n {
            "r" | "s" => {
                let u = has(&|k| matches!(k, Kind::Dihedral(_)))?;
                let k = if n == "r" { 1 % (u.len() / 2) } else { u.len() / 2 };
                Some(V::El(u, k))
            }
            "i" | "j" | "k" => {
                let u = has(&|k| *k == Kind::Quaternion)?;
                Some(V::El(u, match n { "i" => 2, "j" => 4, _ => 6 }))
            }
            _ => None,
        }
    }

    pub fn name(&self, n: &str, env: &Env) -> R {
        if let Some(v) = env.iter().rev().find(|x| x.0 == n) {
            return Ok(v.1.clone());
        }
        if let Some(v) = self.params.get(n) {
            self.uses(n);
            if v.im != 0.0 || v.re.fract() != 0.0 || v.re.abs() > 1e15 {
                return Err(format!("{} は、整数にしてください（今は {}）", crate::expand::screen_name(n), crate::equation::format_number(v.re)));
            }
            return Ok(num(v.re as i64));
        }
        if let Some((None, e)) = self.defs.get(n) {
            self.uses(n);
            if let Some(v) = self.values.borrow().get(n) {
                return v.clone();
            }
            if self.busy.borrow().iter().any(|b| b == n) {
                return Err(format!("{n} の定義が、自分自身を使っています"));
            }
            self.busy.borrow_mut().push(n.into());
            let mut v = self.eval(e, &Vec::new());
            // H ≤ G と書いた行があれば、数の集合 H を G の中で読む
            if let (Ok(V::List(items)), Some(g)) = (&v, self.inside.get(n)) {
                if let Ok(V::Set(u, _)) = self.eval(g, &Vec::new()) {
                    if items.iter().all(|x| matches!(x, V::Num(..) | V::Tuple(_))) {
                        if let Ok(s) = self.gathered(&u, items) {
                            self.group_word();
                            self.uses(&format!("{n}≤"));
                            let shown = crate::expand::screen_name(n);
                            self.note(format!("{shown} は {} の中で計算しました（{shown} ≤ G か {shown} ⊆ G の行があるため）", u.name));
                            v = Ok(s);
                        }
                    }
                }
            }
            self.busy.borrow_mut().pop();
            self.values.borrow_mut().insert(n.into(), v.clone());
            return v;
        }
        if n == "e" {
            return Ok(V::Unit);
        }
        if let Some((c, d)) = named(&E::Name(n.into())) {
            if let Some(v) = self.builtin(c, d)? {
                return Ok(v);
            }
        }
        if self.maps.contains_key(n) {
            return self.map(n).map(V::Map);
        }
        if let Some(v) = self.letter(n) {
            self.group_word();
            return Ok(v);
        }
        // G_1: 点 1 の固定群
        let head = n.trim_end_matches(|c: char| c.is_ascii_digit());
        if head.len() < n.len() && self.defs.contains_key(head) && !self.acts.is_empty() {
            if let Ok(x) = n[head.len()..].parse() {
                return self.command("Stab", Some(&E::Name(head.into())), &[E::Num(x)], env);
            }
        }
        self.missing.set(true);
        Err(format!("{} が決まっていません", crate::expand::screen_name(n)))
    }

    /// 元の並びを、群 u の部分集合に
    fn gathered(&self, u: &Rc<Group>, items: &[V]) -> R {
        let mut p = items.iter().map(|x| index(u, x)).collect::<R<Part>>()?;
        p.sort_unstable();
        p.dedup();
        Ok(V::Set(u.clone(), p))
    }

    /// 並べた元の集合。置換・群の元が入っていれば、その群の部分集合
    fn listed(&self, mut items: Vec<V>) -> R {
        let mut home: Option<Rc<Group>> = None;
        for v in &items {
            let u = match v {
                V::El(u, _) => u.clone(),
                V::Perm(p) => Group::symmetric(p.len().max(1))?,
                _ => continue,
            };
            home = Some(match home {
                Some(h) => join(&h, &u)?,
                None => u,
            });
        }
        if let Some(u) = home {
            return self.gathered(&u, &items);
        }
        // 元の決まった群が 1 つだけなら e はその単位元
        if items.contains(&V::Unit) {
            if let Some(u) = self.only() {
                return self.gathered(&u, &items);
            }
            return Err("単位元 e が、どの群の元か決まりません（置換を並べるか、群の行 G = … を足してください）".into());
        }
        let mut out: Vec<V> = Vec::new();
        for v in items.drain(..) {
            if !out.contains(&v) {
                out.push(v);
            }
        }
        Ok(V::List(out))
    }

    /// 式の一覧の群が 1 つだけなら、それ
    pub fn only(&self) -> Option<Rc<Group>> {
        self.once(|| self.single()).flatten()
    }

    fn single(&self) -> Option<Rc<Group>> {
        let mut found: Vec<Rc<Group>> = Vec::new();
        // 名前を決める行 H=⟨4⟩ の中では、名前の付いた群 G=ℤ/12ℤ（今読む行の ℤ/4ℤ は、相手の群）
        let named: Vec<&E> = self.groups.iter().filter(|e| matches!(e, E::Name(n) if self.defs.contains_key(n))).collect();
        let defining = !self.busy.borrow().is_empty() && !named.is_empty();
        for e in if defining { named } else { self.groups.iter().collect() } {
            if let Ok(V::Set(u, _)) = self.eval(e, &Vec::new()) {
                if !found.contains(&u) {
                    found.push(u);
                }
            }
        }
        (found.len() == 1).then(|| found.remove(0))
    }

    /// 相手 `like` の群の中で読んだ部分集合
    fn as_set(&self, v: &V, like: &Rc<Group>) -> R<(Rc<Group>, Part)> {
        match v {
            V::Set(u, p) => {
                let to = join(u, like)?;
                Ok((to.clone(), moved(u, p, &to)?))
            }
            V::List(items) => match self.gathered(like, items)? {
                V::Set(u, p) => Ok((u, p)),
                _ => Err(BIG.into()),
            },
            V::Quot(..) => Err("剰余類の集まりは、群の部分集合ではありません".into()),
            v => Err(format!("{} は集合ではありません", text(v))),
        }
    }

    /// 2 つの集合を同じ群の中に。どちらも群の部分集合でなければ None
    fn both_sets(&self, a: &V, b: &V) -> R<Option<(Rc<Group>, Part, Part)>> {
        let like = match (a, b) {
            (V::Set(u, _), V::Set(w, _)) => join(u, w)?,
            (V::Set(u, _), V::List(_)) | (V::List(_), V::Set(u, _)) => u.clone(),
            _ => return Ok(None),
        };
        Ok(Some((like.clone(), self.as_set(a, &like)?.1, self.as_set(b, &like)?.1)))
    }

    fn same(&self, a: &V, b: &V) -> R<bool> {
        if let Some((_, p, q)) = self.both_sets(a, b)? {
            return Ok(p == q);
        }
        let group = |v: &V| if let V::El(u, _) = v { Some(u.clone()) } else { None };
        match (a, b) {
            (V::El(u, k), V::El(w, l)) => { join(u, w)?; Ok(k == l) }
            (V::Unit, V::Perm(p)) | (V::Perm(p), V::Unit) => Ok(p.is_empty()),
            (V::Perm(p), V::Num(1, 1)) | (V::Num(1, 1), V::Perm(p)) => Ok(p.is_empty()),
            (V::Unit | V::Num(..) | V::Tuple(_), V::El(..)) | (V::El(..), V::Unit | V::Num(..) | V::Tuple(_)) => {
                let u = group(a).or(group(b)).ok_or(BIG)?;
                Ok(index(&u, a)? == index(&u, b)?)
            }
            (V::Quot(u, _, _, c), V::Quot(w, _, _, d)) => {
                let to = join(u, w)?;
                let all = |u: &Rc<Group>, c: &[Part]| -> R<Vec<Part>> { let mut v = c.iter().map(|p| moved(u, p, &to)).collect::<R<Vec<_>>>()?; v.sort(); Ok(v) };
                Ok(all(u, c)? == all(w, d)?)
            }
            (V::Quot(u, _, _, c), V::List(items)) | (V::List(items), V::Quot(u, _, _, c)) => {
                let mut mine = c.clone();
                mine.sort();
                let mut theirs = items.iter().map(|x| self.as_set(x, u).map(|s| s.1)).collect::<R<Vec<_>>>()?;
                theirs.sort();
                theirs.dedup();
                Ok(mine == theirs)
            }
            (V::List(x), V::List(y)) => Ok(x.len() == y.len() && x.iter().map(|v| self.among(v, y)).collect::<R<Vec<_>>>()?.into_iter().all(|b| b)),
            (V::Truth(_) | V::Map(_), _) | (_, V::Truth(_) | V::Map(_)) => Err("真偽・写像は、= で比べられません".into()),
            _ => Ok(a == b),
        }
    }

    fn among(&self, v: &V, items: &[V]) -> R<bool> {
        for x in items {
            if self.same(v, x)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn member(&self, v: &V, s: &V) -> R<bool> {
        match s {
            V::Set(u, p) => match v {
                V::Perm(q) if matches!(u.kind, Kind::Symmetric(n) if q.len() > n) => Ok(false),
                // {(1 2)} のような 1 つの集合は、元ではない
                V::Set(..) | V::List(_) => Ok(false),
                _ => Ok(match index(u, v) {
                    Ok(k) => p.binary_search(&k).is_ok(),
                    Err(e) => if matches!((v, &u.kind), (V::Num(..), Kind::Units(_) | Kind::Signs | Kind::Quaternion)) { false } else { return Err(e) },
                }),
            },
            V::List(items) => self.among(v, items),
            V::Quot(u, _, _, c) => {
                let (_, p) = self.as_set(v, u)?;
                Ok(c.contains(&p))
            }
            _ => Err(format!("{} は集合ではありません", text(s))),
        }
    }

    /// 集合の元の全部
    pub fn items(&self, s: &V) -> R<Vec<V>> {
        Ok(match s {
            V::Set(u, p) => p.iter().map(|k| element(u, *k)).collect(),
            V::List(v) => v.clone(),
            V::Quot(u, _, _, c) => c.iter().map(|c| V::Set(u.clone(), c.clone())).collect(),
            _ => return Err(format!("{} は集合ではありません", text(s))),
        })
    }

    /// 元の積（`ring` は ℤ/nℤ の積）
    fn times(&self, a: &V, b: &V) -> R {
        Ok(match (a, b) {
            (V::Num(a, b), V::Num(c, d)) => ratio(a.checked_mul(*c).ok_or(BIG)?, b.checked_mul(*d).ok_or(BIG)?)?,
            (V::Unit, v) | (v, V::Unit) => v.clone(),
            (V::Perm(p), V::Perm(q)) => trimmed(perm::compose(p, q)),
            (V::Perm(_), V::Num(1, 1)) => a.clone(),
            (V::Num(1, 1), V::Perm(_)) => b.clone(),
            // x∘p: 番号の並びの、場所の入れ替え
            (V::Tuple(x), V::Perm(p)) if p.len() <= x.len() => V::Tuple((0..x.len()).map(|i| x[p.get(i).map_or(i, |v| v - 1)].clone()).collect()),
            (V::Tuple(x), V::El(u, k)) if matches!(u.kind, Kind::Dihedral(n) if n == x.len()) => V::Tuple((0..x.len()).map(|i| x[vertex(u, *k, i)].clone()).collect()),
            (V::El(u, _), _) | (_, V::El(u, _)) => {
                // 和の群の中の積: 整数倍と、ℤ/nℤ の積
                if u.additive() {
                    return self.scaled(u, a, b);
                }
                element(u, u.op(index(u, a)?, index(u, b)?))
            }
            _ => return Err(format!("{} と {} の積は決まっていません", text(a), text(b))),
        })
    }

    fn scaled(&self, u: &Rc<Group>, a: &V, b: &V) -> R {
        let (Kind::Residues(n), x, y) = (&u.kind, a, b) else {
            // 直積は、整数倍だけ
            return match (a, b) {
                (V::Num(k, 1), v) | (v, V::Num(k, 1)) => Ok(element(u, u.power(index(u, v)?, i64::try_from(*k).map_err(|_| BIG)?))),
                _ => Err(format!("{} の演算は和です。a + b と書いてください", u.name)),
            };
        };
        Ok(element(u, (index(u, x)? as i64 * index(u, y)? as i64).rem_euclid(*n) as usize))
    }

    fn plus(&self, a: &V, b: &V) -> R {
        Ok(match (a, b) {
            (V::Num(a, b), V::Num(c, d)) => {
                let n = a.checked_mul(*d).zip(c.checked_mul(*b)).and_then(|(x, y)| x.checked_add(y)).ok_or(BIG)?;
                ratio(n, b.checked_mul(*d).ok_or(BIG)?)?
            }
            (V::El(u, _), _) | (_, V::El(u, _)) if u.additive() => element(u, u.op(index(u, a)?, index(u, b)?)),
            (V::Tuple(x), V::Tuple(y)) if x.len() == y.len() => V::Tuple(x.iter().zip(y).map(|(a, b)| self.plus(a, b)).collect::<R<Vec<_>>>()?),
            (V::El(u, _), _) | (_, V::El(u, _)) => return Err(format!("{} の演算は積です。ab と書いてください", u.name)),
            (V::Perm(_), _) | (_, V::Perm(_)) => return Err("置換の演算は合成です。στ と書いてください".into()),
            _ => return Err(format!("{} と {} の和は決まっていません", text(a), text(b))),
        })
    }

    fn negative(&self, a: &V) -> R {
        Ok(match a {
            V::Num(n, d) => V::Num(-n, *d),
            V::El(u, k) if u.additive() => element(u, u.inv(*k)),
            V::El(u, k) if u.kind == Kind::Quaternion => element(u, u.op(1, *k)),
            V::Set(u, p) if u.additive() => { let mut v: Part = p.iter().map(|k| u.inv(*k)).collect(); v.sort_unstable(); V::Set(u.clone(), v) }
            V::Tuple(v) => V::Tuple(v.iter().map(|x| self.negative(x)).collect::<R<Vec<_>>>()?),
            _ => return Err(format!("−({}) は決まっていません（逆元は a^{{-1}} と書いてください）", text(a))),
        })
    }

    /// 元と集合・集合どうしの、元ごとの演算
    fn spread(&self, sign: char, a: &V, b: &V) -> R<Option<V>> {
        let u = match (a, b) {
            (V::Set(u, _), V::Set(w, _)) => join(u, w)?,
            (V::Set(u, _), V::Perm(p)) | (V::Perm(p), V::Set(u, _)) if matches!(u.kind, Kind::Symmetric(_)) => join(u, &Group::symmetric(p.len().max(1))?)?,
            (V::Set(u, _), _) | (_, V::Set(u, _)) => u.clone(),
            // {0,4,8} だけの集合と、類
            (V::El(u, _), V::List(_)) | (V::List(_), V::El(u, _)) => u.clone(),
            (V::List(x), V::List(y)) => {
                let mut out = Vec::new();
                for p in x {
                    for q in y {
                        self.step(1)?;
                        out.push(if sign == '+' { self.plus(p, q)? } else { self.times(p, q)? });
                    }
                }
                return self.listed(out).map(Some);
            }
            (V::List(x), v @ V::Num(..)) => return self.listed(x.iter().map(|x| if sign == '+' { self.plus(x, v) } else { self.times(x, v) }).collect::<R<Vec<_>>>()?).map(Some),
            (v @ V::Num(..), V::List(x)) => return self.listed(x.iter().map(|x| if sign == '+' { self.plus(v, x) } else { self.times(v, x) }).collect::<R<Vec<_>>>()?).map(Some),
            _ => return Ok(None),
        };
        let part = |v: &V| -> R<Part> {
            match v {
                V::Set(..) | V::List(_) => Ok(self.as_set(v, &u)?.1),
                v => Ok(vec![index(&u, v)?]),
            }
        };
        self.group_word();
        let (p, q) = (part(a)?, part(b)?);
        self.step(p.len() * q.len())?;
        if sign == '+' && !u.additive() {
            return Err(format!("{} の演算は積です。gH と書いてください", u.name));
        }
        if sign == '*' && u.additive() {
            // 環の積 {ab}
            let mut out = Vec::new();
            for x in &p {
                for y in &q {
                    out.push(self.scaled(&u, &element(&u, *x), &element(&u, *y))?);
                }
            }
            self.note(format!("{} の並べた積は、類の積です（剰余類は g + H と書きます）", u.name));
            return self.gathered(&u, &out).map(Some);
        }
        Ok(Some(V::Set(u.clone(), u.times(&p, &q))))
    }

    fn power(&self, a: &V, k: &V) -> R {
        // X^g: 動かない点
        if matches!(a, V::Set(..) | V::List(_)) && matches!(k, V::Perm(_) | V::El(..) | V::Unit) {
            let act = self.action(None, Some(a))?;
            let g = act.group.1.binary_search(&index(&act.group.0, k)?).map_err(|_| format!("{} は、作用する群の元ではありません", text(k)))?;
            self.group_word();
            return self.listed(act.points.iter().enumerate().filter(|(x, _)| act.moves[g][*x] == *x).map(|(_, p)| p.clone()).collect());
        }
        let V::Num(k, 1) = k else { return Err(format!("べきの {} は、整数にしてください", text(k))) };
        let k = i64::try_from(*k).map_err(|_| BIG)?;
        Ok(match a {
            V::Num(n, d) => {
                let (n, d) = if k < 0 { (*d, *n) } else { (*n, *d) };
                let e = u32::try_from(k.unsigned_abs()).map_err(|_| BIG)?;
                ratio(n.checked_pow(e).ok_or(BIG)?, d.checked_pow(e).ok_or(BIG)?)?
            }
            V::Unit => V::Unit,
            V::Perm(p) => trimmed(perm::power(p, k)),
            V::El(u, x) => {
                if let Kind::Residues(n) = u.kind {
                    if k < 0 {
                        return Err(format!("{} は和の群なので、a の逆元は −a です（積の逆元 a⁻¹ は、(ℤ/{n}ℤ)^× の中で書いてください）", u.name));
                    }
                    let mut out = 1i64 % n;
                    let mut base = *x as i64;
                    let mut e = k;
                    while e > 0 {
                        if e & 1 == 1 {
                            out = out * base % n;
                        }
                        base = base * base % n;
                        e >>= 1;
                    }
                    return Ok(element(u, out as usize));
                }
                if u.additive() {
                    return Err(format!("{} の演算は和です。{k}a と書いてください", u.name));
                }
                element(u, u.power(*x, k))
            }
            V::Set(u, p) if k == -1 && !u.additive() => { let mut v: Part = p.iter().map(|x| u.inv(*x)).collect(); v.sort_unstable(); V::Set(u.clone(), v) }
            V::Set(..) | V::List(_) if k >= 1 => {
                // 組すべて X^n
                let items = self.items(a)?;
                let total = (items.len() as f64).powi(k as i32);
                if total > POINTS as f64 {
                    return Err(format!("{BIG}: 組は {total} 個あります（{POINTS} 個まで）"));
                }
                let mut out: Vec<Vec<V>> = vec![Vec::new()];
                for _ in 0..k {
                    out = out.into_iter().flat_map(|t| items.iter().map(move |x| t.iter().cloned().chain([x.clone()]).collect())).collect();
                }
                V::List(out.into_iter().map(V::Tuple).collect())
            }
            _ => return Err(format!("{} の {k} 乗は決まっていません", text(a))),
        })
    }

    /// 部分群だと確かめた集合（違えば理由）
    fn subgroup(&self, u: &Rc<Group>, h: &Part, name: &str) -> R<()> {
        match u.defect(h) {
            None => Ok(()),
            Some(d) => Err(format!("{name} は部分群ではありません（{}）", defect_text(u, d))),
        }
    }

    pub fn quotient(&self, g: &V, h: &V) -> R {
        let (u, g, h) = self.both_sets(g, h)?.ok_or("G/H の G と H は、群とその部分群にしてください")?;
        self.group_word();
        self.subgroup(&u, &g, "割られる側")?;
        self.subgroup(&u, &h, "割る側 H ")?;
        if let Some(x) = h.iter().find(|x| g.binary_search(x).is_err()) {
            return Err(format!("H が G に含まれていません（{} は G の元でない）", u.labels[*x]));
        }
        let c = u.cosets(&g, &h, true);
        Ok(V::Quot(u, g, h, c))
    }

    /// 値を 1 つの群として（部分群・商群）
    pub fn as_group(&self, v: &V) -> R<Rc<Group>> {
        match v {
            V::Set(u, p) => {
                self.subgroup(u, p, "この集合")?;
                Ok(u.restricted(p, u.name.clone()))
            }
            V::Quot(u, g, h, c) => {
                if let Some((x, y)) = u.abnormal(h, g) {
                    return Err(format!("G/H は群になりません（H が正規でない: g = {}、h = {} で ghg⁻¹ = {} が H に入らない）", u.labels[x], u.labels[y], u.labels[u.conjugate(x, y)]));
                }
                Ok(u.quotient(c, "G/H".into(), c.iter().map(|c| set_text(u, c)).collect()))
            }
            V::List(items) | V::Tuple(items) if items.len() == 2 && items.contains(&num(1)) && items.contains(&num(-1)) => Ok(Group::signs()),
            _ => Err(format!("{} は群ではありません", text(v))),
        }
    }

    /// 引数を写像の始域の番号に
    fn apply(&self, f: &Map, x: &V) -> R {
        let k = index(&f.from.0, x)?;
        if f.from.1.binary_search(&k).is_err() {
            return Err(format!("{} は {} の始域の元ではありません", text(x), f.name));
        }
        Ok(element(&f.to.0, f.at(k)))
    }

    /// 宣言した写像。代表元の選び方で値が変われば、その例を言って断る
    pub fn map(&self, name: &str) -> R<Rc<Map>> {
        let (from, to, rule) = self.maps.get(name).cloned().ok_or_else(|| format!("{name} の宣言がありません"))?;
        let shown = crate::expand::screen_name(name);
        self.uses(&format!("{name}→"));
        self.uses(name);
        let set = |e: &E, what: &str| -> R<(Rc<Group>, Part)> {
            match self.eval(e, &Vec::new())? {
                V::Set(u, p) => {
                    self.subgroup(&u, &p, what)?;
                    Ok((u, p))
                }
                // 保存した行の {1,-1} は、組 (1,-1) と同じ字
                v @ (V::List(_) | V::Tuple(_)) => self.as_group(&v).map(|g| { let p = g.whole(); (g, p) }),
                _ => Err(format!("{shown} の{what}は、有限の群にしてください")),
            }
        };
        let from = set(&from, "始域")?;
        let to = set(&to, "終域")?;
        let rule = match rule.or_else(|| self.defs.get(name).and_then(|(p, e)| Some((p.clone()?, e.clone())))) {
            Some(r) => r,
            None if name == "sgn" => (vec!["σ".into()], E::Word("sgn", None, vec![E::Name("σ".into())])),
            None => return Err(format!("{shown}(x) = … の行を足してください（{shown} の決め方がまだありません）")),
        };
        self.group_word();
        // 代表元で計算する
        let raw = |u: &Rc<Group>, k: usize| -> V {
            match &u.kind {
                Kind::Residues(_) => num(k as i64),
                Kind::Product(a, b) if u.additive() => match (&a.kind, &b.kind) {
                    (Kind::Residues(_), Kind::Residues(_)) => V::Tuple(vec![num((k / b.len()) as i64), num((k % b.len()) as i64)]),
                    _ => element(u, k),
                },
                Kind::Product(a, b) => V::Tuple(vec![element(a, k / b.len()), element(b, k % b.len())]),
                _ => element(u, k),
            }
        };
        let value = |x: V| -> R<usize> {
            self.step(1)?;
            let env: Env = match (rule.0.as_slice(), x) {
                ([v], x) => vec![(v.clone(), x)],
                (vars, V::Tuple(x)) if vars.len() == x.len() => vars.iter().cloned().zip(x).collect(),
                _ => return Err(format!("{shown} の引数の数が、始域と合いません")),
            };
            let v = self.eval(&rule.1, &env)?;
            let k = index(&to.0, &v).map_err(|_| format!("{shown} の値 {} が、終域 {} に入りません", text(&v), to.0.name))?;
            if to.1.binary_search(&k).is_err() {
                return Err(format!("{shown} の値 {} が、終域に入りません", to.0.labels[k]));
            }
            Ok(k)
        };
        let table = from.1.iter().map(|k| value(raw(&from.0, *k))).collect::<R<Part>>()?;
        // 代表元を替えても同じか: 値は、代表元について L = lcm(終域の法・位数) ごとに繰り返すので、その 1 回りを調べる
        let period = exponent(&to.0);
        let around = |n: i64| -> R<i64> {
            let l = n / gcd(n, period) * period + 64;
            if l > 400_000 { Err(format!("{BIG}（{shown} が代表元の選び方によらないかを調べられません）")) } else { Ok(l) }
        };
        let differs = |a: String, b: String, x: usize, y: usize| Err(format!("{shown} は決まりません: {a} と {b} は {} の同じ元ですが、値が {} と {} で違います（代表元の選び方で変わる）", from.0.name, to.0.labels[x], to.0.labels[y]));
        match &from.0.kind {
            Kind::Residues(n) if from.1.len() == from.0.len() => {
                for x in *n..around(*n)? {
                    let (a, b) = (table[(x % n) as usize], value(num(x))?);
                    if a != b {
                        return differs((x % n).to_string(), x.to_string(), a, b);
                    }
                }
            }
            Kind::Product(a, b) => {
                if let (Kind::Residues(m), Kind::Residues(n), true) = (&a.kind, &b.kind, from.1.len() == from.0.len()) {
                    let (p, q) = (around(*m)?, around(*n)?);
                    if p * q > 400_000 {
                        return Err(format!("{BIG}（{shown} が代表元の選び方によらないかを調べられません）"));
                    }
                    for x in 0..p {
                        for y in 0..q {
                            let (a, b) = (table[((x % m) * n + y % n) as usize], value(V::Tuple(vec![num(x), num(y)]))?);
                            if a != b {
                                return differs(format!("({}, {})", x % m, y % n), format!("({x}, {y})"), a, b);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        Ok(Rc::new(Map { name: shown, from, to, table }))
    }

    /// 作用。`g`・`x` は、書いてある群・集合（無ければ、宣言が 1 つのとき）
    pub fn action(&self, g: Option<&V>, x: Option<&V>) -> R<Rc<Action>> {
        if self.busy.borrow().iter().any(|b| b == "↷") {
            return Err("作用の決め方が、自分自身を使っています（右辺は g·x でなく、g(x)・gxg^{-1}・x + g のように書いてください）".into());
        }
        self.busy.borrow_mut().push("↷".into());
        let out = self.find_action(g, x);
        self.busy.borrow_mut().retain(|b| b != "↷");
        out
    }

    fn find_action(&self, g: Option<&V>, x: Option<&V>) -> R<Rc<Action>> {
        let mut hit = None;
        for (k, (a, b)) in self.acts.iter().enumerate() {
            let fits = |want: Option<&V>, e: &E| -> bool { want.is_none_or(|w| self.eval(e, &Vec::new()).is_ok_and(|v| self.same(&v, w).unwrap_or(false))) };
            if fits(g, a) && fits(x, b) {
                hit = Some((k, a, b));
                break;
            }
        }
        if let Some((k, a, b)) = hit {
            self.uses("↷");
            let key = k.to_string();
            if let Some(v) = self.actions.borrow().get(&key) {
                return v.clone();
            }
            let v = self.acting(&self.eval(a, &Vec::new())?, &self.eval(b, &Vec::new())?, true).map(Rc::new);
            self.actions.borrow_mut().insert(key, v.clone());
            return v;
        }
        // 置換の群は、番号 1, …, n に作用する
        let natural = |v: &V| match v {
            V::Set(u, _) => match u.kind {
                Kind::Symmetric(n) | Kind::Dihedral(n) => Some(n),
                _ => None,
            },
            _ => None,
        };
        if let Some(g) = g {
            if let Some(n) = natural(g) {
                let points = match x {
                    Some(x) => x.clone(),
                    None => V::List((1..=n as i64).map(num).collect()),
                };
                return self.acting(g, &points, false).map(Rc::new);
            }
        }
        Err("どの群が、どの集合に作用するかが決まっていません（G ↷ X の行と、作用の決め方 g·x = … の行を足してください）".into())
    }

    fn acting(&self, g: &V, x: &V, ruled: bool) -> R<Action> {
        let V::Set(u, p) = g else { return Err("作用するものは、有限の群にしてください".into()) };
        self.subgroup(u, p, "作用する側")?;
        self.group_word();
        let points = self.items(x)?;
        if points.len() > POINTS || p.len() * points.len() > 400_000 {
            return Err(format!("{BIG}: 群の元 {} 個 × 点 {} 個を調べられません", p.len(), points.len()));
        }
        let rule = if ruled { self.rules.first() } else { None };
        if let Some((g, ..)) = rule {
            self.uses(&format!("{g}·"));
        }
        let find = |v: &V| -> R<Option<usize>> {
            for (k, q) in points.iter().enumerate() {
                if q == v {
                    return Ok(Some(k));
                }
            }
            for (k, q) in points.iter().enumerate() {
                if std::mem::discriminant(q) != std::mem::discriminant(v) && self.same(q, v).unwrap_or(false) {
                    return Ok(Some(k));
                }
            }
            Ok(None)
        };
        let mut moves = Vec::with_capacity(p.len());
        for k in p {
            let g = element(u, *k);
            let mut row = Vec::with_capacity(points.len());
            for x in &points {
                self.step(1)?;
                let y = match rule {
                    Some((name, pattern, body)) => {
                        let mut env: Env = vec![(name.clone(), g.clone())];
                        match (pattern, x) {
                            (E::Name(n), x) => env.push((n.clone(), x.clone())),
                            (E::Tuple(ns), V::Tuple(xs)) if ns.len() == xs.len() => env.extend(ns.iter().zip(xs).filter_map(|(n, x)| if let E::Name(n) = n { Some((n.clone(), x.clone())) } else { None })),
                            _ => return Err("作用の決め方の点の形が、X の元と合いません".into()),
                        }
                        let plain = matches!(body, E::Bin('*', a, b) if **a == E::Name(name.clone()) && **b == *pattern);
                        if plain { self.moved_point(u, *k, x)? } else { self.eval(body, &env)? }
                    }
                    None => self.moved_point(u, *k, x)?,
                };
                match find(&y)? {
                    Some(j) => row.push(j),
                    None => return Err(format!("作用になっていません: {}·{} = {} が X に入りません", text(&g), text(x), text(&y))),
                }
            }
            moves.push(row);
        }
        // e·x = x と (gh)·x = g·(h·x)（h は生成元だけで足りる）
        let at = |g: usize| &moves[p.binary_search(&g).unwrap_or(0)];
        if let Some(x) = (0..points.len()).find(|x| at(u.unit)[*x] != *x) {
            return Err(format!("作用になっていません: {}·{} = {} で、元に戻りません", u.unit_text(), text(&points[x]), text(&points[at(u.unit)[x]])));
        }
        for h in u.generators(p) {
            for g in p {
                self.step(points.len() / 16 + 1)?;
                if let Some(x) = (0..points.len()).find(|x| at(u.op(*g, h))[*x] != at(*g)[at(h)[*x]]) {
                    return Err(format!("作用になっていません: g = {}、h = {}、x = {} で (gh)·x = {}、g·(h·x) = {}", u.labels[*g], u.labels[h], text(&points[x]), text(&points[at(u.op(*g, h))[x]]), text(&points[at(*g)[at(h)[x]]])));
                }
            }
        }
        Ok(Action { group: (u.clone(), p.clone()), points, moves })
    }

    /// 番号・番号の並びへの、置換と正多角形の動きの作用
    fn moved_point(&self, u: &Rc<Group>, g: usize, x: &V) -> R {
        let n = match u.kind {
            Kind::Symmetric(n) | Kind::Dihedral(n) => n,
            _ => return Err("作用の決め方 g·x = … の行を足してください".into()),
        };
        let image = |i: usize| match u.kind {
            Kind::Dihedral(_) => vertex(u, g, i),
            _ => perm::unrank(n, g as u64 + 1).map_or(i, |p| p[i] - 1),
        };
        match x {
            V::Num(k, 1) if (1..=n as i128).contains(k) => Ok(num(image(*k as usize - 1) as i64 + 1)),
            // 置換は、大きい番号を動かさない
            V::Num(k, 1) if *k > n as i128 && matches!(u.kind, Kind::Symmetric(_)) => Ok(x.clone()),
            V::Tuple(t) if t.len() == n => {
                let mut out = t.clone();
                (0..n).for_each(|i| out[image(i)] = t[i].clone());
                Ok(V::Tuple(out))
            }
            _ => Err(format!("{} への作用の決め方が決まりません（g·x = … の行を足してください）", text(x))),
        }
    }

    pub fn eval(&self, e: &E, env: &Env) -> R {
        self.step(1)?;
        Ok(match e {
            E::Num(k) => num(*k),
            E::Name(n) => self.name(n, env)?,
            E::Perm(p) => trimmed(p.clone()),
            E::Tuple(v) => V::Tuple(v.iter().map(|e| self.eval(e, env)).collect::<R<Vec<_>>>()?),
            E::Integers => return Err("ℤ は有限の群ではありません".into()),
            E::Residues(n) => {
                let n = self.integer(n, env, "ℤ/nℤ の n ")?;
                if n < 1 {
                    return Err("ℤ/nℤ の n は、1 以上の整数にしてください".into());
                }
                let g = Group::residues(n)?;
                let p = g.whole();
                V::Set(g, p)
            }
            E::Neg(a) => self.negative(&self.eval(a, env)?)?,
            E::Bin(c, a, b) => self.binary(*c, a, b, env)?,
            E::Call(f, args) => self.call(f, args, env)?,
            E::Sub(a, b) => self.subscript(a, b, env)?,
            E::Word(w, sub, args) => self.command(w, sub.as_deref(), args, env)?,
            E::Index(g, h) => match self.quotient(&self.eval(g, env)?, &self.eval(h, env)?)? {
                V::Quot(_, _, _, c) => num(c.len() as i64),
                _ => return Err(BIG.into()),
            },
            E::Bracket(a, b) => {
                let (a, b) = (self.eval(a, env)?, self.eval(b, env)?);
                if let Some((u, p, q)) = self.both_sets(&a, &b)? {
                    self.group_word();
                    self.subgroup(&u, &p, "[G, H] の左")?;
                    self.subgroup(&u, &q, "[G, H] の右")?;
                    self.step(p.len() * q.len())?;
                    return Ok(V::Set(u.clone(), u.commutators(&p, &q)));
                }
                match (&a, &b) {
                    (V::Perm(_) | V::El(..) | V::Unit, V::Perm(_) | V::El(..) | V::Unit) => {
                        self.group_word();
                        if let V::El(u, _) = &a {
                            if u.additive() {
                                return Ok(element(u, u.unit));
                            }
                        }
                        let back = self.times(&self.power(&a, &num(-1))?, &self.power(&b, &num(-1))?)?;
                        self.times(&self.times(&a, &b)?, &back)?
                    }
                    _ => return Err("[a, b] は、群の元か部分群の交換子だけです".into()),
                }
            }
            E::Gen(items, _) => {
                let v = items.iter().map(|e| self.eval(e, env)).collect::<R<Vec<_>>>()?;
                self.span(&v)?
            }
            E::List(items) => {
                let v = items.iter().map(|e| self.eval(e, env)).collect::<R<Vec<_>>>()?;
                if v.iter().any(|v| matches!(v, V::Perm(_))) {
                    self.group_word();
                }
                self.listed(v)?
            }
            E::Such(head, conds) => {
                let mut out = Vec::new();
                self.such(head, conds, env, &mut out)?;
                // 条件で選んだだけの {σ∈S_4 ∣ …} は、今までの道が読む
                if !matches!(**head, E::Name(_) | E::Rel(..)) && out.iter().any(|v| matches!(v, V::Perm(_))) {
                    self.group_word();
                }
                // 条件を満たす元が無くても、どの群の部分集合かは決まる
                if out.is_empty() {
                    if let Some(V::Set(u, _)) = conds.iter().find_map(|c| if let E::Rel('∈', _, s) = c { self.eval(s, env).ok() } else { None }) {
                        return Ok(V::Set(u, Vec::new()));
                    }
                }
                self.listed(out)?
            }
            E::Sum(v, over, body) => {
                let mut total = num(0);
                for x in self.items(&self.eval(over, env)?)? {
                    let mut inner = env.clone();
                    inner.push((v.clone(), x));
                    total = self.plus(&total, &self.eval(body, &inner)?)?;
                }
                total
            }
            E::Rel(..) | E::And(_) | E::Or(_) | E::Imp(..) | E::Iff(..) | E::Not(_) | E::Quant(..) => V::Truth(self.truth(e, env, &mut Vec::new())?),
        })
    }

    pub fn span(&self, v: &[V]) -> R {
        self.group_word();
        // 中に集合があれば、その元も生成元
        let mut gens = Vec::new();
        for x in v {
            match x {
                V::Set(..) | V::List(_) => gens.extend(self.items(x)?),
                x => gens.push(x.clone()),
            }
        }
        let mut u: Option<Rc<Group>> = None;
        for g in &gens {
            let own = match g {
                V::El(u, _) => u.clone(),
                V::Perm(p) => Group::symmetric(p.len().max(1))?,
                _ => continue,
            };
            u = Some(match u { Some(h) => join(&h, &own)?, None => own });
        }
        let u = match u.or_else(|| self.only()) {
            Some(u) => u,
            None => return Err("⟨a⟩ をどの群の中で作るかが決まりません（群の行 G = ℤ/12ℤ などを 1 つ足すか、置換で書いてください。内積は ⟨a, b⟩ とベクトルで書きます）".into()),
        };
        let gens = gens.iter().map(|g| index(&u, g)).collect::<R<Part>>()?;
        Ok(V::Set(u.clone(), u.span(&gens)))
    }

    fn such(&self, head: &E, conds: &[E], env: &Env, out: &mut Vec<V>) -> R<()> {
        // (a,b)∈G² は、a∈G と b∈G
        let free = |e: &E| matches!(e, E::Name(n) if !env.iter().any(|v| v.0 == *n));
        let pairs = |c: &E| -> Option<Vec<E>> {
            let E::Rel('∈', a, s) = c else { return None };
            let (E::Tuple(t), E::Bin('^', base, k)) = (&**a, &**s) else { return None };
            (**k == E::Num(t.len() as _) && t.iter().all(free)).then(|| t.iter().map(|n| E::Rel('∈', Box::new(n.clone()), base.clone())).collect())
        };
        if let Some((k, own)) = conds.iter().enumerate().find_map(|(k, c)| Some((k, pairs(c)?))) {
            let all: Vec<E> = own.into_iter().chain(conds.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, c)| c.clone())).collect();
            return self.such(head, &all, env, out);
        }
        // 動く文字の範囲 h∈H を先に
        let ranged = |c: &E| match c {
            E::Rel('∈', a, s) => match &**a {
                E::Name(n) if !env.iter().any(|v| v.0 == *n) => Some((n.clone(), (**s).clone())),
                _ => None,
            },
            _ => None,
        };
        if let Some(k) = conds.iter().position(|c| ranged(c).is_some()) {
            let Some((v, s)) = ranged(&conds[k]) else { return Ok(()) };
            let rest: Vec<E> = conds.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, c)| c.clone()).collect();
            // {σ^k ∣ k∈ℤ}・{3^k ∣ k∈ℕ}: 番号がべき・倍だけなら、群の元はどれも `exponent` 乗で戻るので、そこまでで全部
            if s == E::Integers {
                if rest.iter().any(|c| mentions(c, &v)) || !steps(head, &v) {
                    return Err("ℤ・ℕ を動く番号は、群の元のべき gᵏ か倍 k·g だけで使えます".into());
                }
                let at = |j: i64| {
                    let mut inner = env.clone();
                    inner.push((v.clone(), num(j)));
                    inner
                };
                let first = self.eval(head, &at(1))?;
                let u = match &first {
                    V::El(u, _) => u.clone(),
                    V::Perm(p) => Group::symmetric(p.len().max(1))?,
                    _ => self.only().ok_or("べきを、どの群の中で計算するかが決まりません（群の行 G = … を足してください）")?,
                };
                for j in 1..=exponent(&u) {
                    let inner = at(j);
                    let before = out.len();
                    self.such(head, &rest, &inner, out)?;
                    for x in &mut out[before..] {
                        if matches!(x, V::Num(..)) {
                            *x = element(&u, index(&u, x)?);
                        }
                    }
                }
                out.dedup();
                return Ok(());
            }
            for x in self.items(&self.eval(&s, env)?)? {
                let mut inner = env.clone();
                inner.push((v.clone(), x));
                self.such(head, &rest, &inner, out)?;
            }
            return Ok(());
        }
        // {a∈G ∣ 条件}
        if let E::Rel('∈', a, s) = head {
            let mut all = vec![E::Rel('∈', a.clone(), s.clone())];
            all.extend(conds.iter().cloned());
            return self.such(a, &all, env, out);
        }
        for c in conds {
            if !self.truth(c, env, &mut Vec::new())? {
                return Ok(());
            }
        }
        let v = self.eval(head, env)?;
        if !out.contains(&v) {
            out.push(v);
        }
        Ok(())
    }

    fn binary(&self, c: char, a: &E, b: &E, env: &Env) -> R {
        // 写像の逆像 f^{-1}({0})・1 対 1 の写像の f^{-1}(3)
        if let ('*', E::Bin('^', m, k)) = (c, a) {
            if let (E::Name(n), true) = (&**m, **k == E::Neg(Box::new(E::Num(1)))) {
                if self.maps.contains_key(n) && !env.iter().any(|v| v.0 == *n) {
                    let f = self.map(n)?;
                    let v = self.eval(b, env)?;
                    self.group_word();
                    let set = matches!(v, V::Set(..) | V::List(_));
                    let want = if set { self.items(&v)?.iter().map(|x| index(&f.to.0, x)).collect::<R<Part>>()? } else { vec![index(&f.to.0, &v)?] };
                    let from: Part = f.from.1.iter().copied().filter(|x| want.contains(&f.at(*x))).collect();
                    if set {
                        return Ok(V::Set(f.from.0.clone(), from));
                    }
                    return match from.as_slice() {
                        [x] => Ok(V::El(f.from.0.clone(), *x)),
                        _ => Err(format!("{} に写る元は {} 個なので、逆写像の値は 1 つに決まりません（逆像の集合なら {}⁻¹({{{}}}) と書いてください）", text(&v), from.len(), f.name, text(&v))),
                    };
                }
            }
        }
        // 片方が読めなくても、もう片方が群の言葉かは見ておく
        let (x, y) = (self.eval(a, env), self.eval(b, env));
        let (x, y) = (x?, y?);
        match c {
            '∪' | '∩' | '∖' => {
                if let Some((u, p, q)) = self.both_sets(&x, &y)? {
                    let has = |k: &usize| q.binary_search(k).is_ok();
                    let mut v: Part = match c {
                        '∪' => p.iter().chain(&q).copied().collect(),
                        '∩' => p.into_iter().filter(has).collect(),
                        _ => p.into_iter().filter(|k| !has(k)).collect(),
                    };
                    v.sort_unstable();
                    v.dedup();
                    return Ok(V::Set(u, v));
                }
                let (p, q) = (self.items(&x)?, self.items(&y)?);
                self.listed(match c {
                    '∪' => p.into_iter().chain(q).collect(),
                    _ => {
                        let mut out = Vec::new();
                        for v in p {
                            if self.among(&v, &q)? == (c == '∩') {
                                out.push(v);
                            }
                        }
                        out
                    }
                })
            }
            '×' => match (&x, &y) {
                (V::Set(a, p), V::Set(b, q)) => {
                    self.group_word();
                    let u = Group::product(a, b)?;
                    let v = p.iter().flat_map(|i| q.iter().map(move |j| i * b.len() + j)).collect();
                    Ok(V::Set(u, v))
                }
                (V::Set(..) | V::List(_), V::Set(..) | V::List(_)) => {
                    let (p, q) = (self.items(&x)?, self.items(&y)?);
                    self.step(p.len() * q.len())?;
                    // X×X×X は 3 つ組
                    let long = matches!(a, E::Bin('×', ..));
                    let pair = |a: &V, b: &V| match a {
                        V::Tuple(v) if long => V::Tuple(v.iter().chain([b]).cloned().collect()),
                        a => V::Tuple(vec![a.clone(), b.clone()]),
                    };
                    Ok(V::List(p.iter().flat_map(|a| q.iter().map(move |b| pair(a, b))).collect()))
                }
                _ => self.times(&x, &y),
            },
            '/' => {
                if let (V::Num(a, b), V::Num(c, d)) = (&x, &y) {
                    return ratio(a.checked_mul(*d).ok_or(BIG)?, b.checked_mul(*c).ok_or(BIG)?);
                }
                if !self.acts.is_empty() && matches!(y, V::Set(..)) {
                    if let Ok(act) = self.action(Some(&y), Some(&x)) {
                        self.group_word();
                        let all = act.orbits().iter().map(|o| self.listed(o.iter().map(|k| act.points[*k].clone()).collect())).collect::<R<Vec<_>>>()?;
                        return Ok(V::List(all));
                    }
                }
                self.quotient(&x, &y)
            }
            '^' => self.power(&x, &y),
            '*' => {
                // G·x: 軌道
                if matches!(x, V::Set(..)) && !matches!(y, V::Set(..)) && !self.acts.is_empty() {
                    if let Ok(act) = self.action(Some(&x), None) {
                        if let Some(k) = act.points.iter().position(|p| self.same(p, &y).unwrap_or(false)) {
                            self.group_word();
                            return self.listed(act.orbit(k).iter().map(|k| act.points[*k].clone()).collect());
                        }
                    }
                }
                // g·x
                if !self.rules.is_empty() || !self.acts.is_empty() {
                    if let (V::Perm(_) | V::El(..), V::Num(..) | V::Tuple(_)) = (&x, &y) {
                        if let Ok(act) = self.action(None, None) {
                            if let (Ok(g), Some(k)) = (index(&act.group.0, &x), act.points.iter().position(|p| *p == y)) {
                                if let Ok(j) = act.group.1.binary_search(&g) {
                                    self.group_word();
                                    return Ok(act.points[act.moves[j][k]].clone());
                                }
                            }
                        }
                    }
                }
                if let Some(v) = self.spread('*', &x, &y)? {
                    return Ok(v);
                }
                self.times(&x, &y)
            }
            '+' => match self.spread('+', &x, &y)? {
                Some(v) => Ok(v),
                None => self.plus(&x, &y),
            },
            _ => {
                let y = match &y {
                    V::List(v) => V::List(v.iter().map(|x| self.negative(x)).collect::<R<Vec<_>>>()?),
                    y => self.negative(y)?,
                };
                match self.spread('+', &x, &y)? {
                    Some(v) => Ok(v),
                    None => self.plus(&x, &y),
                }
            }
        }
    }

    fn call(&self, f: &E, args: &[E], env: &Env) -> R {
        let arguments = || args.iter().map(|e| self.eval(e, env)).collect::<R<Vec<_>>>();
        let free = |n: &str| !env.iter().any(|v| v.0 == n) && !self.defs.contains_key(n) && !self.params.contains_key(n) && !self.maps.contains_key(n);
        match f {
            E::Name(n) if self.maps.contains_key(n) && !env.iter().any(|v| v.0 == *n) => {
                let f = self.map(n)?;
                let v = arguments()?;
                return self.apply(&f, if v.len() == 1 { &v[0] } else { return self.apply(&f, &V::Tuple(v)) });
            }
            E::Name(n) => {
                if let (true, Some((Some(vars), body))) = (!env.iter().any(|v| v.0 == *n), self.defs.get(n)) {
                    self.uses(n);
                    let v = arguments()?;
                    if vars.len() != v.len() {
                        return Err(format!("{n} の引数は {} 個です", vars.len()));
                    }
                    // f(x)=f(f(x-1)) のような、自分を呼び続ける定義はスタックがあふれる
                    let _call = crate::depth::Rewriting::enter().ok_or("自分を呼ぶ定義が終わりません")?;
                    return self.eval(body, &vars.iter().cloned().zip(v).collect());
                }
                // Z(G)
                if let ("Z", true, [g]) = (n.as_str(), free("Z"), args) {
                    return self.command("Z", None, std::slice::from_ref(g), env);
                }
            }
            E::Sub(c, g) => {
                if let (E::Name(c), [x]) = (&**c, args) {
                    if matches!(c.as_str(), "C" | "Z" | "N") && free(c) {
                        return self.command(if c == "N" { "N" } else { "C" }, Some(g), std::slice::from_ref(x), env);
                    }
                }
            }
            _ => {}
        }
        let x = self.eval(f, env)?;
        let v = arguments()?;
        if let ([y], true) = (v.as_slice(), matches!(x, V::Perm(_) | V::El(..))) {
            // σ(k)
            match (&x, y) {
                (V::Perm(p), V::Num(k, 1)) if *k >= 1 => return Ok(num(p.get(*k as usize - 1).map_or(*k as i64, |v| *v as i64))),
                (V::El(u, g), V::Num(k, 1)) if matches!(u.kind, Kind::Dihedral(n) if (1..=n as i128).contains(k)) => return self.moved_point(u, *g, &num(*k as i64)),
                _ => {}
            }
        }
        let y = if v.len() == 1 { v[0].clone() } else { V::Tuple(v) };
        match self.spread('*', &x, &y)? {
            Some(v) => Ok(v),
            None => self.times(&x, &y),
        }
    }

    /// $S_n$（n がスライダー）・固定群 $G_x$
    fn subscript(&self, a: &E, b: &E, env: &Env) -> R {
        if let E::Name(n) = a {
            let mut cs = n.chars();
            if let (Some(c @ ('S' | 'A' | 'D')), None) = (cs.next(), cs.next()) {
                // D_q f(x) は微分、A_k は行列の成分や点の番号のことが多いので、文字の番号は n だけ
                let usual = c == 'S' || *b == E::Name("n".into());
                if usual && !self.defs.contains_key(n) && !self.params.contains_key(n) {
                    let k = self.integer(b, env, "番号")?;
                    if let Some(v) = self.builtin(c, k)? {
                        return Ok(v);
                    }
                }
            }
        }
        // ⟨a, b⟩_G
        if let E::Gen(items, _) = a {
            return self.command("gen", Some(b), items, env);
        }
        self.command("Stab", Some(a), std::slice::from_ref(b), env)
    }

    fn command(&self, w: &str, sub: Option<&E>, args: &[E], env: &Env) -> R {
        let one = || match args {
            [a] => self.eval(a, env),
            _ => Err("引数は 1 つです".to_string()),
        };
        // 添字の群。無ければ、元の群の全部か、式の一覧の 1 つだけの群
        let ambient = |like: &V| -> R<(Rc<Group>, Part)> {
            if let Some(g) = sub {
                return match self.eval(g, env)? {
                    V::Set(u, p) => { self.subgroup(&u, &p, "添字")?; Ok((u, p)) }
                    v => Err(format!("添字の {} は、群ではありません", text(&v))),
                };
            }
            let own = match like {
                V::El(u, _) | V::Set(u, _) => Some(u.clone()),
                _ => None,
            };
            for e in &self.groups {
                if let Ok(V::Set(u, p)) = self.eval(e, &Vec::new()) {
                    let fits = match (&own, like) {
                        (Some(o), _) => *o == u || matches!((&o.kind, &u.kind), (Kind::Symmetric(a), Kind::Symmetric(b)) if a <= b),
                        (None, V::Perm(q)) => matches!(u.kind, Kind::Symmetric(n) if n >= q.len()),
                        _ => true,
                    };
                    if fits {
                        return Ok((u, p));
                    }
                }
            }
            match own {
                Some(u) => { let p = u.whole(); Ok((u, p)) }
                None => Err("どの群の中かが決まりません（添字に群を書くか、群の行を足してください）".into()),
            }
        };
        match w {
            "gen" => {
                let items = args.iter().map(|e| self.eval(e, env)).collect::<R<Vec<_>>>()?;
                let Some(g) = sub else { return self.span(&items) };
                let V::Set(u, p) = self.eval(g, env)? else { return Err("⟨a⟩ の添字は、群にしてください".into()) };
                self.group_word();
                let gens = items.iter().map(|x| index(&u, x)).collect::<R<Part>>()?;
                if let Some(x) = gens.iter().find(|x| p.binary_search(x).is_err()) {
                    return Err(format!("{} は、添字の群の元ではありません", u.labels[*x]));
                }
                Ok(V::Set(u.clone(), u.span(&gens)))
            }
            "class" => {
                let v = one()?;
                match (&v, self.only()) {
                    (V::Num(..), Some(u)) if matches!(u.kind, Kind::Residues(_)) => Ok(element(&u, index(&u, &v)?)),
                    _ => Err("[k] の法が決まりません（ℤ/nℤ の行を 1 つ書いてください）".into()),
                }
            }
            "id" => Ok(V::Unit),
            // 自己同型群は個数だけ（元の名前が無いので、群としては並べない）
            "abs" if matches!(args, [E::Word("Aut", None, a)] if a.len() == 1) => {
                let [E::Word(_, _, a)] = args else { return Err(BIG.into()) };
                let g = self.eval(&a[0], env)?;
                let g = self.as_group(&g)?;
                self.group_word();
                Ok(num(g.automorphisms()? as i64))
            }
            "Aut" => {
                self.group_word();
                Err("自己同型群 Aut(G) は、個数 |Aut(G)| だけ計算できます".into())
            }
            "max" | "min" => {
                let v = self.items(&one()?)?;
                let mut out: Option<i64> = None;
                for x in &v {
                    let V::Num(k, 1) = x else { return Err("最大・最小は、整数の値だけで調べます".into()) };
                    let k = i64::try_from(*k).map_err(|_| BIG.to_string())?;
                    out = Some(out.map_or(k, |o| if w == "max" { o.max(k) } else { o.min(k) }));
                }
                out.map(num).ok_or_else(|| "動かす元が無いので、最大も最小もありません".into())
            }
            "abs" => {
                let v = one()?;
                match &v {
                    V::Num(n, d) => Ok(V::Num(n.abs(), *d)),
                    V::El(..) | V::Perm(_) => self.command("ord", sub, args, env),
                    _ => Ok(num(self.size(&v)? as i64)),
                }
            }
            "units" => match one()? {
                V::Set(u, p) if p.len() == u.len() => match u.kind {
                    Kind::Residues(n) => { let g = Group::units(n)?; let p = g.whole(); Ok(V::Set(g, p)) }
                    _ => Err("G^× は、ℤ/nℤ だけで使えます".into()),
                },
                v => Err(format!("{}^× は、まだ読めません", text(&v))),
            },
            "sgn" => match one()? {
                V::Perm(p) => Ok(num(if perm::inversions(&p) % 2 == 0 { 1 } else { -1 })),
                V::Unit => Ok(num(1)),
                v => Err(format!("sgn({}) は決まっていません（置換だけ）", text(&v))),
            },
            "gcd" | "lcm" => {
                let v = args.iter().map(|e| self.integer(e, env, "引数")).collect::<R<Vec<_>>>()?;
                let g = v.iter().fold(0, |a, b| gcd(a, *b));
                Ok(num(if w == "gcd" { g } else { v.iter().fold(1, |a: i64, b| if a == 0 || *b == 0 { 0 } else { (a / gcd(a, *b)).saturating_mul(b.abs()) }) }))
            }
            "ord" => {
                let v = one()?;
                self.group_word();
                match &v {
                    V::Perm(p) => {
                        // 巡回の長さの最小公倍数
                        let mut seen = vec![false; p.len()];
                        let mut l = 1i64;
                        for s in 0..p.len() {
                            let (mut k, mut c) = (s, 0);
                            while !seen[k] {
                                seen[k] = true;
                                k = p[k] - 1;
                                c += 1;
                            }
                            if c > 1 {
                                l = l / gcd(l, c) * c;
                            }
                        }
                        Ok(num(l))
                    }
                    V::Unit => Ok(num(1)),
                    V::El(u, k) => Ok(num(u.order(*k) as i64)),
                    V::Set(..) | V::List(_) => Ok(num(self.size(&v)? as i64)),
                    V::Num(..) | V::Tuple(_) => {
                        let (u, _) = ambient(&v)?;
                        self.note(format!("{} を {} の元と読みました", text(&v), u.name));
                        Ok(num(u.order(index(&u, &v)?) as i64))
                    }
                    v => Err(format!("ord({}) は決まっていません", text(v))),
                }
            }
            "Sub" => {
                if args.len() == 1 {
                    self.group_word();
                }
                let V::Set(u, p) = one()? else { return Err("Sub(G) の G は、有限の群にしてください".into()) };
                self.group_word();
                self.subgroup(&u, &p, "Sub の引数")?;
                self.step(u.len() * 50)?;
                Ok(V::List(u.subgroups(&p)?.into_iter().map(|h| V::Set(u.clone(), h)).collect()))
            }
            "ker" | "im" => {
                let f = match args {
                    [E::Name(n)] if self.maps.contains_key(n) => self.map(n)?,
                    [E::Name(n)] if n == "sgn" => return Err("どの S_n の sgn かが決まりません（sgn: S_4 → {1, −1} の行を足してください）".into()),
                    _ => return Err("核と像は、群の間の写像 f: G → K で書いてください".into()),
                };
                if w == "im" {
                    return Ok(V::Set(f.to.0.clone(), f.image()));
                }
                Ok(V::Set(f.from.0.clone(), f.kernel()))
            }
            "Z" => {
                let V::Set(u, p) = one()? else { return Err("Z(G) の G は、有限の群にしてください".into()) };
                self.group_word();
                self.subgroup(&u, &p, "Z の引数")?;
                self.step(p.len() * p.len() / 8)?;
                Ok(V::Set(u.clone(), u.centralizer(&p, &p)))
            }
            "C" | "N" | "Cl" => {
                let x = one()?;
                let (u, g) = ambient(&x)?;
                self.group_word();
                let set = |x: &V| -> R<(Rc<Group>, Part, Part)> {
                    match x {
                        V::Set(..) | V::List(_) => { let (to, p) = self.as_set(x, &u)?; let g = moved(&u, &g, &to)?; Ok((to, g, p)) }
                        V::Perm(q) => { let to = join(&u, &Group::symmetric(q.len().max(1))?)?; let g = moved(&u, &g, &to)?; let k = index(&to, x)?; Ok((to, g, vec![k])) }
                        x => Ok((u.clone(), g.clone(), vec![index(&u, x)?])),
                    }
                };
                let single = !matches!(x, V::Set(..) | V::List(_));
                let (u, g, p) = set(&x)?;
                self.step(g.len() * p.len())?;
                match w {
                    "C" => Ok(V::Set(u.clone(), u.centralizer(&p, &g))),
                    "N" => Ok(V::Set(u.clone(), u.normalizer(&p, &g))),
                    _ if single => Ok(V::Set(u.clone(), u.class(p[0], &g))),
                    // 共役類の全部
                    _ => Ok(V::List(u.classes(&p).into_iter().map(|c| V::Set(u.clone(), c)).collect())),
                }
            }
            "Orb" | "Stab" => {
                let x = one()?;
                let g = sub.map(|g| self.eval(g, env)).transpose()?;
                let act = self.action(g.as_ref(), None)?;
                self.group_word();
                let k = act.points.iter().position(|p| self.same(p, &x).unwrap_or(false)).ok_or_else(|| format!("{} は、作用する集合 X の点ではありません", text(&x)))?;
                if w == "Stab" {
                    return Ok(V::Set(act.group.0.clone(), act.stabilizer(k)));
                }
                self.listed(act.orbit(k).iter().map(|k| act.points[*k].clone()).collect())
            }
            "Fix" => {
                let x = one()?;
                let g = sub.map(|g| self.eval(g, env)).transpose()?;
                let act = self.action(g.as_ref(), None)?;
                let k = act.group.1.binary_search(&index(&act.group.0, &x)?).map_err(|_| format!("{} は、作用する群の元ではありません", text(&x)))?;
                self.group_word();
                self.listed(act.points.iter().enumerate().filter(|(j, _)| act.moves[k][*j] == *j).map(|(_, p)| p.clone()).collect())
            }
            _ => Err("この命令は、群の行では使えません".into()),
        }
    }

    pub fn size(&self, v: &V) -> R<usize> {
        match v {
            V::Set(_, p) => Ok(p.len()),
            V::List(v) => Ok(v.len()),
            V::Quot(_, _, _, c) => Ok(c.len()),
            _ => Err(format!("{} は集合ではありません", text(v))),
        }
    }

    /// 文の真偽。∀ の反例・∃ の例を `trail` に入れる
    pub fn truth(&self, e: &E, env: &Env, trail: &mut Vec<(String, String)>) -> R<bool> {
        self.step(1)?;
        Ok(match e {
            E::And(v) => {
                for e in v {
                    if !self.truth(e, env, trail)? {
                        return Ok(false);
                    }
                }
                trail.clear();
                true
            }
            E::Or(v) => {
                for e in v {
                    if self.truth(e, env, &mut Vec::new())? {
                        return Ok(true);
                    }
                }
                false
            }
            E::Not(a) => !self.truth(a, env, &mut Vec::new())?,
            E::Imp(a, b) => !self.truth(a, env, &mut Vec::new())? || self.truth(b, env, trail)?,
            E::Iff(a, b) => self.truth(a, env, &mut Vec::new())? == self.truth(b, env, &mut Vec::new())?,
            E::Quant(sign, v, over, body) => {
                let items = self.items(&self.eval(over, env)?)?;
                let mut hits = 0;
                let mut inner = env.clone();
                inner.push((v.clone(), V::Unit));
                for x in items {
                    if let Some(last) = inner.last_mut() {
                        last.1 = x.clone();
                    }
                    let mut found = Vec::new();
                    let t = self.truth(body, &inner, &mut found)?;
                    match (sign, t) {
                        ('∀', false) | ('∃', true) => {
                            trail.push((crate::expand::screen_name(v), text(&x)));
                            trail.extend(found);
                            return Ok(t);
                        }
                        ('!', true) => hits += 1,
                        _ => {}
                    }
                }
                if *sign == '!' { hits == 1 } else { *sign == '∀' }
            }
            E::Rel(c, a, b) => self.relation(*c, a, b, env)?,
            e => match self.eval(e, env)? {
                V::Truth(t) => t,
                v => return Err(format!("{} は、真偽の決まる文ではありません", text(&v))),
            },
        })
    }

    /// 関係の両側の値。どの $S_n$ かの決まっていない ker sgn は、相手の群で決める
    pub fn sides(&self, a: &E, b: &E, env: &Env) -> R<(V, V)> {
        let sign = |e: &E| matches!(e, E::Word("ker", None, v) if matches!(v.as_slice(), [E::Name(n)] if n == "sgn" && !self.maps.contains_key("sgn")));
        let even = |v: &V| match v {
            V::Set(u, _) if matches!(u.kind, Kind::Symmetric(_)) => {
                self.group_word();
                let odd = |k: &usize| matches!(element(u, *k), V::Perm(p) if perm::inversions(&p) % 2 == 1);
                Ok(V::Set(u.clone(), u.whole().into_iter().filter(|k| !odd(k)).collect()))
            }
            _ => Err("どの S_n の sgn かが決まりません（sgn: S_4 → {1, −1} の行を足してください）".to_string()),
        };
        if sign(a) {
            let v = self.eval(b, env)?;
            return Ok((even(&v)?, v));
        }
        if sign(b) {
            let v = self.eval(a, env)?;
            return Ok((v.clone(), even(&v)?));
        }
        Ok((self.eval(a, env)?, self.eval(b, env)?))
    }

    fn relation(&self, c: char, a: &E, b: &E, env: &Env) -> R<bool> {
        let (x, y) = self.sides(a, b, env)?;
        match c {
            '=' => self.same(&x, &y),
            '≠' => Ok(!self.same(&x, &y)?),
            '∈' => self.member(&x, &y),
            '∉' => Ok(!self.member(&x, &y)?),
            '≅' | '≇' => {
                self.group_word();
                let (g, h) = (self.as_group(&x)?, self.as_group(&y)?);
                self.step(g.len())?;
                Ok(g.isomorphism(&h)?.is_some() == (c == '≅'))
            }
            '∣' => match (&x, &y) {
                (V::Num(a, 1), V::Num(b, 1)) if *a != 0 => Ok(b % a == 0),
                (V::Num(0, 1), V::Num(b, 1)) => Ok(*b == 0),
                _ => Err(format!("{} ∣ {} は、整数だけで調べます", text(&x), text(&y))),
            },
            '≤' | '≥' | '<' | '>' if matches!((&x, &y), (V::Num(..), V::Num(..))) => {
                let (V::Num(a, b), V::Num(c2, d)) = (&x, &y) else { return Ok(false) };
                let (l, r) = (a.checked_mul(*d).ok_or(BIG)?, c2.checked_mul(*b).ok_or(BIG)?);
                Ok(match c { '≤' => l <= r, '≥' => l >= r, '<' => l < r, _ => l > r })
            }
            _ => {
                let (x, y, c) = match c { '≥' => (y, x, '≤'), '>' => (y, x, '<'), c => (x, y, c) };
                // 族の包含 {…}⊆Sub(G)
                let Some((u, p, q)) = self.both_sets(&x, &y)? else {
                    if matches!(c, '⊆' | '⊈' | '⊊') {
                        let (p, q) = (self.items(&x)?, self.items(&y)?);
                        let mut all = true;
                        for v in &p {
                            all &= self.member(v, &y)?;
                        }
                        return Ok(match c { '⊆' => all, '⊈' => !all, _ => all && p.len() < q.len() });
                    }
                    return Err(format!("{} と {} は、この関係では比べられません", text(&x), text(&y)));
                };
                let inside = p.iter().all(|k| q.binary_search(k).is_ok());
                Ok(match c {
                    '⊆' => inside,
                    '⊈' => !inside,
                    '⊊' => inside && p.len() < q.len(),
                    _ => {
                        self.group_word();
                        self.subgroup(&u, &q, "右側")?;
                        let sub = inside && u.is_subgroup(&p);
                        match c {
                            '≤' => sub,
                            '<' => sub && p.len() < q.len(),
                            _ => (sub && u.abnormal(&p, &q).is_none()) == (c == '⊴'),
                        }
                    }
                })
            }
        }
    }
}

/// 式に名前 `v` が出てくるか
fn mentions(e: &E, v: &str) -> bool {
    match e {
        E::Name(n) => n == v,
        E::Num(_) | E::Perm(_) | E::Integers => false,
        E::Tuple(l) | E::List(l) | E::And(l) | E::Or(l) | E::Gen(l, _) => l.iter().any(|e| mentions(e, v)),
        E::Bin(_, a, b) | E::Sub(a, b) | E::Index(a, b) | E::Bracket(a, b) | E::Rel(_, a, b) | E::Imp(a, b) | E::Iff(a, b) => mentions(a, v) || mentions(b, v),
        E::Neg(a) | E::Not(a) | E::Residues(a) => mentions(a, v),
        E::Call(a, l) | E::Such(a, l) => mentions(a, v) || l.iter().any(|e| mentions(e, v)),
        E::Word(_, a, l) => a.as_ref().is_some_and(|a| mentions(a, v)) || l.iter().any(|e| mentions(e, v)),
        E::Quant(_, _, a, b) | E::Sum(_, a, b) => mentions(a, v) || mentions(b, v),
    }
}

/// 番号 `v` が、べき $g^{k}$ の指数か、倍 $k\cdot g$ の数だけに出るか
fn steps(e: &E, v: &str) -> bool {
    let plain = |e: &E| *e == E::Name(v.into()) || *e == E::Neg(Box::new(E::Name(v.into())));
    match e {
        E::Bin('^', a, k) => steps(a, v) && (plain(k) || !mentions(k, v)),
        E::Bin('*', a, b) => (plain(a) && !mentions(b, v)) || (plain(b) && !mentions(a, v)) || steps(a, v) && steps(b, v),
        E::Bin('+' | '-', a, b) => steps(a, v) && steps(b, v),
        e => !mentions(e, v),
    }
}

/// 正 n 角形の頂点 i（0 始まり）の行き先: $r^k$ は $i+k$、$r^ks$ は $k-i$
pub(crate) fn vertex(u: &Group, g: usize, i: usize) -> usize {
    let n = u.len() / 2;
    if g < n { (i + g) % n } else { (g - n + n - i) % n }
}

/// どの元も `exponent` 乗で単位元に戻る数。ℤ/nℤ が値なら、法 n と、整数のべきの周期も
fn exponent(u: &Group) -> i64 {
    let lcm = |a: i64, b: i64| a / gcd(a, b).max(1) * b;
    match &u.kind {
        Kind::Residues(n) | Kind::Units(n) => {
            let units: i64 = (1..=*n).filter(|k| gcd(*k, *n) == 1).fold(1, |l, k| {
                let (mut x, mut t) = (k % n, 1);
                while x != 1 % n {
                    x = x * k % n;
                    t += 1;
                }
                lcm(l, t)
            });
            lcm(*n, units)
        }
        Kind::Product(a, b) => lcm(exponent(a), exponent(b)),
        _ => (0..u.len()).fold(1, |l, k| lcm(l, u.order(k) as i64)),
    }
}

/// `S3`・`A4`・`D5`・`Q8`・`V4` の名前なら、字と番号
pub(crate) fn named(e: &E) -> Option<(char, i64)> {
    let n = match e {
        E::Name(n) => n.strip_prefix("frak_").unwrap_or(n),
        E::Sub(a, _) => match &**a {
            E::Name(n) if matches!(n.as_str(), "S" | "A" | "D") => return n.chars().next().map(|c| (c, 0)),
            _ => return None,
        },
        _ => return None,
    };
    let c = n.chars().next()?;
    let d = n[c.len_utf8()..].parse::<i64>().ok()?;
    // A_1・A_2・D_1 は点や集合の番号（どれも、元が 2 個までの群）
    matches!((c, d), ('S', 1..) | ('A', 3..) | ('D', 2..) | ('Q', 8) | ('V', 4)).then_some((c, d))
}

/// 式に出てくる、書き方の決まった群
fn collect(e: &E, out: &mut Vec<E>) {
    let mut push = |e: &E| if !out.contains(e) { out.push(e.clone()) };
    if matches!(e, E::Residues(_)) || named(e).is_some() {
        return push(e);
    }
    match e {
        E::Word("units", ..) => push(e),
        E::Bin('×', a, b) if (matches!(**a, E::Residues(_) | E::Bin('×', ..)) || named(a).is_some()) && (matches!(**b, E::Residues(_)) || named(b).is_some()) => push(e),
        E::Bin(_, a, b) | E::Index(a, b) | E::Bracket(a, b) | E::Rel(_, a, b) | E::Imp(a, b) | E::Iff(a, b) | E::Quant(_, _, a, b) | E::Sum(_, a, b) | E::Sub(a, b) => {
            collect(a, out);
            collect(b, out);
        }
        E::Neg(a) | E::Not(a) => collect(a, out),
        E::Tuple(v) | E::Gen(v, _) | E::List(v) | E::And(v) | E::Or(v) => v.iter().for_each(|e| collect(e, out)),
        E::Call(a, v) => {
            collect(a, out);
            v.iter().for_each(|e| collect(e, out));
        }
        E::Such(a, v) => {
            collect(a, out);
            v.iter().for_each(|e| collect(e, out));
        }
        E::Word(_, s, v) => {
            s.iter().for_each(|e| collect(e, out));
            v.iter().for_each(|e| collect(e, out));
        }
        _ => {}
    }
}
