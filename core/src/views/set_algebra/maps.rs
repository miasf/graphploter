//! 代数から代数への写像の行 $h\colon K\to L$ と、表現 $K\cong\mathcal P(\operatorname{atoms}(K))$（$x\mapsto\{a\mid a\ \text{は原子},\ a\le x\}$）。
//!
//! - 写像の式は、ほかの行の `h(x)=…`・1 つの元の表 `h=@optable(…)`・同じ行に続けた `x↦…`（`@arrow h=⦃(x,y)∣…⦄`）
//! - ∧・∨・¬・0・1 を保つかを 1 つずつ全部の組で調べ、保たなければ最初の反例と両側の値を言う
//! - 絵は、2 つの代数の図と、元から行き先への線。選んだ 2 つの元 a・b について、演算してから写したものと、写してから演算したものを
//!   両側で見せる（⚙ の `op`・`a`・`b`。`next` は、たたいた元を a・b のどちらにするか）
//! - 商 $K/I$ の行も、写像 $x\mapsto[x]$ として、同じ部品で描く（[`travel`]）

use std::rc::Rc;

use fieldnum::congruence::{self, Kept};
use fieldnum::finite_algebra::Finite;

use super::family::{finite, indices};
use super::figure::{halves, tall, Panel, HIDDEN};
use super::set_of_sets::{self, Place, Set};
use super::{shown_name, Row};
use crate::algebra::eval::{from_tables, subsets, Algebra, Elem};
use crate::algebra::OpTable;
use crate::eval::Params;
use crate::scene::{Arrow, Frames, Layer, Part, Role, Scene, Target, Track, BREAK};

/// 写像の書き方
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Body {
    /// ほかの行の `h(x)=…`
    Named,
    /// 引数の文字（組の成分ごとなら 2 つ以上）と、式
    Rule(Vec<String>, String),
    Table(OpTable),
}

/// 写像の行・表現の行
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Asked {
    Map { name: String, from: String, to: String, body: Body },
    /// $K\cong\mathcal P(\operatorname{atoms}(K))$
    Atoms(String),
    /// $K\cong L$
    Same(String, String),
}

/// 行の文が、代数の写像か同型の行か（`known` は代数の名前か、`table` は 1 つの元の表の名前か）
pub(crate) fn read(line: &str, known: &dyn Fn(&str) -> bool, table: &dyn Fn(&str) -> Option<OpTable>) -> Option<Asked> {
    let name = |t: &str| set_of_sets::name_of(set_of_sets::bare(t));
    let algebra = |t: &str| name(t).filter(|n| known(n));
    if let Some((l, r)) = line.split_once('≅') {
        let k = algebra(l)?;
        if let Some(of) = r.trim().strip_prefix("{cal_P}").map(set_of_sets::bare).and_then(|t| t.strip_prefix("{atoms}")) {
            return (name(of)? == k).then_some(Asked::Atoms(k));
        }
        return Some(Asked::Same(k, algebra(r)?));
    }
    if let Some((h, rest)) = line.split_once(':').filter(|(h, r)| !h.contains(['⇔', '=']) && r.contains('→')) {
        let (from, to) = rest.split_once('→')?;
        let h = name(h)?;
        let body = table(&h).map_or(Body::Named, Body::Table);
        return Some(Asked::Map { name: h, from: algebra(from)?, to: algebra(to)?, body });
    }
    // @arrow h=⦃(x,y)∣((x,y)∈K×L)∧(y=式)⦄
    let (h, right) = line.strip_prefix("@arrow")?.split_once('=')?;
    let inner = set_of_sets::braced(right.trim())?;
    let (point, cond) = inner.split_once('∣')?;
    let vars = set_of_sets::split(point.trim().strip_prefix('(')?.strip_suffix(')')?, |c| c == ',');
    let [x, y] = vars[..] else { return None };
    let parts = set_of_sets::conjuncts(cond);
    let [sets, rule] = parts[..] else { return None };
    let (_, sets) = sets.split_once('∈')?;
    let (from, to) = sets.split_once('×')?;
    let body = set_of_sets::bare(rule).strip_prefix(y)?.trim_start().strip_prefix('=')?.trim().to_string();
    Some(Asked::Map { name: name(h)?, from: algebra(from)?, to: algebra(to)?, body: Body::Rule(vec![name(x)?], body) })
}

impl Asked {
    /// 代数の名前
    pub fn algebras(&self) -> Vec<&String> {
        match self {
            Asked::Map { from, to, .. } | Asked::Same(from, to) => vec![from, to],
            Asked::Atoms(k) => vec![k],
        }
    }

    /// ほかの行で使えるように残す、写像の定義の行
    pub fn definition(&self) -> Option<String> {
        match self {
            Asked::Map { name, body: Body::Rule(x, t), .. } => Some(format!("{}({})={t}", crate::views::written(name), x.iter().map(|x| crate::views::written(x)).collect::<Vec<_>>().join(","))),
            _ => None,
        }
    }
}

/// 元ごとの行き先
struct Map {
    name: String,
    from: Rc<Algebra>,
    to: Rc<Algebra>,
    image: Vec<u32>,
}

/// 元 `k` の、計算エンジンの文
fn source(a: &Algebra, k: u32) -> String {
    let number = |v: &crate::exact::num::Rat| {
        let t = v.to_string();
        t.split_once('/').map_or(t.clone(), |(p, q)| format!("(({p})/({q}))"))
    };
    match &a.elems[k as usize] {
        Elem::Num(v) => number(v),
        Elem::Tuple(v) => format!("({})", v.iter().map(number).collect::<Vec<_>>().join(",")),
        Elem::Tag(t) => t.clone(),
        Elem::Set(v) if v.is_empty() => "∅".into(),
        Elem::Set(v) => format!("⦃{}⦄", v.iter().map(|i| a.atoms[*i as usize].clone()).collect::<Vec<_>>().join(",")),
    }
}

/// 名前 `h` の定義の行 `h(x)=右辺`
fn rule(name: &str) -> Option<(Vec<String>, String)> {
    crate::expand::current_defs().views.lines().iter().find_map(|l| {
        let (head, body) = l.split_once('=')?;
        let head = head.trim();
        let k = head.find('(')?;
        (set_of_sets::name_of(&head[..k])? == name && set_of_sets::matching(&head[k..]) == Some(head.len() - 1 - k)).then_some(())?;
        let vars = set_of_sets::split(&head[k + 1..head.len() - 1], |c| c == ',').into_iter().map(set_of_sets::name_of).collect::<Option<_>>()?;
        Some((vars, body.trim().to_string()))
    })
}

fn build(name: &str, from: &str, to: &str, body: &Body, params: &Params) -> Result<Map, String> {
    let (a, b) = (finite(from, params)?, finite(to, params)?);
    if a.single != b.single {
        return Err(format!("{} と {} は、演算の数が違うので、準同型は考えられません", shown_name(from), shown_name(to)));
    }
    let shown = crate::expand::pretty_name(name);
    let outside = |k: u32, v: &str| format!("{shown}({}) = {v} が、代数 {} の元ではないので、{shown}: {} → {} は写像になりません", a.text(k), shown_name(&b.name), shown_name(&a.name), shown_name(&b.name));
    let mut image = Vec::with_capacity(a.elems.len());
    match body {
        Body::Table(t) => {
            crate::expand::note_used(name);
            let cells = t.cells.first().cloned().unwrap_or_default();
            for k in 0..a.elems.len() as u32 {
                let at = t.cols.iter().position(|c| a.element(c, params) == Some(k)).ok_or_else(|| format!("表 {shown} に、元 {} の列がありません", a.text(k)))?;
                let v = cells.get(at).map_or("", |v| v.trim());
                image.push(b.element(v, params).ok_or_else(|| outside(k, v))?);
            }
        }
        body => {
            let (x, right) = match body {
                Body::Rule(x, t) => (x.clone(), t.clone()),
                _ => {
                    crate::expand::note_used(name);
                    rule(name).ok_or_else(|| format!("写像 {shown} の式がありません（{shown}(x) = … の行を書いてください）"))?
                }
            };
            crate::views::note_sliders(&right, params);
            for k in 0..a.elems.len() as u32 {
                let whole = source(&a, k);
                let parts: Vec<String> = match set_of_sets::split(set_of_sets::bare(&whole).trim_start_matches('(').trim_end_matches(')'), |c| c == ',') {
                    p if x.len() > 1 && p.len() == x.len() && whole.starts_with('(') => p.into_iter().map(String::from).collect(),
                    _ if x.len() == 1 => vec![whole],
                    _ => return Err(format!("{shown} の引数は {} 個ですが、代数 {} の元 {} は、その数の組ではありません", x.len(), shown_name(&a.name), a.text(k))),
                };
                let text = crate::algebra::put(&right, &x.iter().collect::<Vec<_>>(), &parts).ok_or_else(|| format!("{shown} の式 {right} を読めません"))?;
                let to = match b.element(&text, params) {
                    Some(v) => v,
                    None => {
                        let v = set_of_sets::item_of(&text).map_err(|e| format!("{shown}({}) の値が決まりません: {e}", a.text(k)))?;
                        *indices(&b, &Set::of(vec![v.clone()])).map_err(|_| outside(k, &v.text()))?.first().ok_or("値がありません")?
                    }
                };
                image.push(to);
            }
        }
    }
    Ok(Map { name: shown, from: a, to: b, image })
}

/// 原子の部分集合の代数と、$x\mapsto\{a\mid a\le x\}$
fn representation(k: &str, params: &Params) -> Result<Map, String> {
    let a = finite(k, params)?;
    super::family::lattice(&a)?;
    let Some(f) = &a.finite else { return Err(String::new()) };
    let atoms = congruence::atoms(f);
    if atoms.len() > 11 {
        return Err(format!("原子が {} 個あるので、その部分集合の全部は並べられません", atoms.len()));
    }
    let below = congruence::beneath(f, &atoms).unwrap_or_default();
    let codes = subsets(atoms.len());
    let at = |c: u64| codes.iter().position(|x| u64::from(*x) == c).unwrap_or(0) as u32;
    let table = |op: &dyn Fn(u32, u32) -> u32| -> Vec<u32> { codes.iter().flat_map(|x| codes.iter().map(|y| at(u64::from(op(*x, *y)))).collect::<Vec<_>>()).collect() };
    let whole = codes.iter().copied().max().unwrap_or(0);
    let last = codes.len() as u32 - 1;
    let g = Finite {
        n: codes.len(),
        meet: table(&|x, y| x & y),
        join: table(&|x, y| x | y),
        not: Some(codes.iter().map(|x| at(u64::from(whole & !x))).collect()),
        imp: None,
        zero: Some(0),
        one: Some(last),
        designated: (0..codes.len() as u32).map(|x| x == last).collect(),
    };
    let elems = codes.iter().map(|c| Elem::Set((0..atoms.len() as u32).filter(|j| c >> j & 1 == 1).collect())).collect();
    let name = format!("𝒫({{{}}})", atoms.iter().map(|x| a.text(*x)).collect::<Vec<_>>().join(", "));
    let to = Algebra { atoms: atoms.iter().map(|x| a.text(*x)).collect(), ..from_tables(&name, elems, g) };
    Ok(Map { name: "r".into(), from: a, to: Rc::new(to), image: below.iter().map(|m| at(*m)).collect() })
}

impl Map {
    fn arrow(&self, k: u32) -> String {
        format!("{}({}) = {}", self.name, self.from.text(k), self.to.text(self.image[k as usize]))
    }

    /// 同じ先へ行く 2 つの元
    fn clash(&self) -> Option<(u32, u32)> {
        (0..self.image.len()).find_map(|j| (0..j).find(|i| self.image[*i] == self.image[j]).map(|i| (i as u32, j as u32)))
    }

    fn onto(&self) -> bool {
        (0..self.to.elems.len() as u32).all(|v| self.image.contains(&v))
    }

    /// ∧・∨・¬・0・1 を保つかの欄。全部保てば真
    fn laws(&self, s: &mut Scene) -> bool {
        let (Some(f), Some(g)) = (&self.from.finite, &self.to.finite) else { return false };
        let mut kept = congruence::preserved(f, g, &self.image).to_vec();
        if self.from.single {
            // 演算 1 つの構造: 演算と単位元だけ
            kept = kept.into_iter().filter(|k| "∧0".contains(k.0)).collect();
            return self.single_laws(s, &kept);
        }
        let n = &self.name;
        let (a, b) = (&self.from, &self.to);
        let good: Vec<String> = kept.iter().filter_map(|(c, k)| if let Kept::Yes(count) = k { Some(if "01".contains(*c) { c.to_string() } else { format!("{c}（{count} 組）") }) } else { None }).collect();
        if !good.is_empty() {
            s.note(format!("○ 保つ: {}", good.join("・")));
        }
        for (c, k) in &kept {
            match k {
                Kept::No(at) if at.len() == 2 => {
                    let (x, y) = (at[0], at[1]);
                    let (s1, t1) = if *c == '∧' { (f.meet(x, y), g.meet(self.image[x as usize], self.image[y as usize])) } else { (f.join(x, y), g.join(self.image[x as usize], self.image[y as usize])) };
                    s.note(format!("× {c}: {n}({} {c} {}) = {} だが、{n}({}) {c} {n}({}) = {}", a.text(x), a.text(y), b.text(self.image[s1 as usize]), a.text(x), a.text(y), b.text(t1)));
                }
                Kept::No(at) if *c == '¬' => {
                    let x = at[0];
                    let (p, q) = (f.not.as_ref().map_or(0, |t| t[x as usize]), g.not.as_ref().map_or(0, |t| t[self.image[x as usize] as usize]));
                    s.note(format!("× ¬: {n}(¬{}) = {} だが、¬{n}({}) = {}", a.text(x), b.text(self.image[p as usize]), a.text(x), b.text(q)));
                }
                Kept::No(at) => s.note(format!("× {c}: {} だが、{} の {c} は {}", self.arrow(at[0]), shown_name(&b.name), b.text(if *c == '0' { g.zero } else { g.one }.unwrap_or(0)))),
                Kept::Missing => s.note(format!("{c} は、どちらかの代数で決まっていないので、調べていません")),
                Kept::Yes(_) => {}
            }
        }
        !kept.iter().any(|k| matches!(k.1, Kept::No(_)))
    }

    /// 演算 1 つの構造どうしの写像が、演算と単位元を保つか
    fn single_laws(&self, s: &mut Scene, kept: &[(char, Kept)]) -> bool {
        let (Some(f), Some(g)) = (&self.from.finite, &self.to.finite) else { return false };
        let (n, a, b) = (&self.name, &self.from, &self.to);
        for (c, k) in kept {
            match k {
                Kept::Yes(count) if *c == '∧' => s.note(format!("○ 演算を保つ（{count} 組の全部で確かめた）")),
                Kept::Yes(_) => s.note("○ 単位元を保つ"),
                Kept::No(at) if *c == '∧' => {
                    let (x, y) = (at[0], at[1]);
                    let (hx, hy) = (self.image[x as usize], self.image[y as usize]);
                    s.note(format!("× 演算: {n}({} {} {}) = {} だが、{n}({}) {} {n}({}) = {}", a.text(x), a.sign, a.text(y), b.text(self.image[f.meet(x, y) as usize]), a.text(x), b.sign, a.text(y), b.text(g.meet(hx, hy))));
                }
                Kept::No(at) => s.note(format!("× 単位元: {}", self.arrow(at[0]))),
                Kept::Missing => {}
            }
        }
        !kept.iter().any(|k| matches!(k.1, Kept::No(_)))
    }

    /// 保たない演算と、その反例の元（はじめに見せるもの）
    fn broken(&self) -> Option<(char, Vec<u32>)> {
        let (f, g) = (self.from.finite.as_ref()?, self.to.finite.as_ref()?);
        congruence::preserved(f, g, &self.image).into_iter().find_map(|(c, k)| if let Kept::No(at) = k { "∧∨¬".contains(c).then_some((c, at)) } else { None })
    }

    /// 逆像の欄
    fn fibres(&self, s: &mut Scene, homomorphism: bool) {
        let n = &self.name;
        match self.clash() {
            Some((x, y)) => {
                let used: Vec<u32> = (0..self.to.elems.len() as u32).filter(|v| self.image.contains(v)).collect();
                let size = |v: u32| self.image.iter().filter(|x| **x == v).count();
                let sizes: Vec<usize> = used.iter().map(|v| size(*v)).collect();
                let each = if sizes.iter().all(|c| *c == sizes[0]) { format!("どれも {} 元", sizes[0]) } else { format!("{}〜{} 元", sizes.iter().min().unwrap_or(&0), sizes.iter().max().unwrap_or(&0)) };
                s.note(format!("1 対 1 でない: {n}({}) = {n}({}) = {}。同じ先へ行く元の集まりは {} 個で、{each}", self.from.text(x), self.from.text(y), self.to.text(self.image[x as usize]), used.len()));
            }
            None => s.note(if self.onto() { "1 対 1 で、行き先は全部" } else { "1 対 1（行き先にならない元がある）" }),
        }
        if let (true, Some(zero)) = (homomorphism, self.to.finite.as_ref().and_then(|g| g.zero)) {
            let kernel: Vec<String> = (0..self.image.len()).filter(|k| self.image[*k] == zero).map(|k| self.from.text(k as u32)).collect();
            if kernel.len() > 1 {
                s.note(format!("0 へ行く元の全部 {{{}}} は、イデアル", kernel.join(", ")));
            }
        }
    }

    fn picture(&self, row: &Row, s: &mut Scene) -> Result<(), String> {
        let (Some(f), Some(g)) = (&self.from.finite, &self.to.finite) else { return Ok(()) };
        // はじめは、保たない演算とその反例
        let broken = self.broken();
        let op = match row.settings.text("op") {
            Some("and") => '∧',
            Some("or") => '∨',
            Some("not") if f.not.is_some() && g.not.is_some() => '¬',
            _ => broken.as_ref().map_or('∧', |b| b.0),
        };
        let first = broken.filter(|b| b.0 == op).map(|b| b.1);
        // 全部保つなら、原子（0 のすぐ上）の 2 つ
        let atoms = first.unwrap_or_else(|| congruence::atoms(f));
        let given = |key: &str, k: usize| row.settings.text(key).and_then(|t| t.trim().parse::<u32>().ok()).filter(|v| (*v as usize) < f.n).unwrap_or_else(|| atoms.get(k).copied().unwrap_or((k % f.n.max(1)) as u32));
        let (a, b) = (given("a", 0), given("b", 1));
        let (x, y) = (self.image[a as usize], self.image[b as usize]);
        let (inner, outer) = match op {
            '∨' => (f.join(a, b), g.join(x, y)),
            '¬' => (f.not.as_ref().map_or(a, |t| t[a as usize]), g.not.as_ref().map_or(x, |t| t[x as usize])),
            _ => (f.meet(a, b), g.meet(x, y)),
        };
        let direct = self.image[inner as usize];
        let (p, q, n) = (&self.from, &self.to, &self.name);
        let same = if direct == outer { "同じ" } else { "違う" };
        let sign = |x: &Algebra| if x.single { x.sign } else { op };
        s.notes.insert(0, if op == '¬' {
            format!("選んだ {0}: {n}(¬{0}) = {n}({1}) = {2}、¬{n}({0}) = ¬{3} = {4}（{same}）", p.text(a), p.text(inner), q.text(direct), q.text(x), q.text(outer))
        } else {
            let (c, d) = (sign(p), sign(q));
            format!("選んだ {0} と {1}: {n}({0} {c} {1}) = {n}({2}) = {3}、{n}({0}) {d} {n}({1}) = {4} {d} {5} = {6}（{same}）", p.text(a), p.text(b), p.text(inner), q.text(direct), q.text(x), q.text(y), q.text(outer))
        });
        let left: Vec<u32> = if op == '¬' { vec![a, inner] } else { vec![a, b, inner] };
        let right: Vec<u32> = left.iter().map(|k| self.image[*k as usize]).chain([outer]).collect();
        let look = Look { left, right, pick: if row.settings.text("next") == Some("b") { "b" } else { "a" }, titles: [shown_name(&self.from.name), shown_name(&self.to.name)] };
        travel(row, s, &self.from, &self.to, &self.image, &look)?;
        s.note(format!("● は、選んだ元と{}、右がその行き先。左の元をたたくと、{} つ目に選ぶ（⚙ で演算も選べる）", if op == '¬' { "その ¬" } else { "それを演算した元" }, if look.pick == "b" { 2 } else { 1 }));
        Ok(())
    }
}

/// 2 つの図の見せ方
pub(super) struct Look {
    /// ● にする元（左・右）
    pub left: Vec<u32>,
    pub right: Vec<u32>,
    /// 左の元をたたいたときに書き込む ⚙ の鍵
    pub pick: &'static str,
    pub titles: [String; 2],
}

/// 2 つの代数の図と、左の元から行き先への線・矢印。▶ で、元が行き先へ動く。色は行き先ごと
pub(super) fn travel(row: &Row, s: &mut Scene, a: &Algebra, b: &Algebra, image: &[u32], look: &Look) -> Result<(), String> {
    let (Some(f), Some(g)) = (&a.finite, &b.finite) else { return Ok(()) };
    let mut place = Place::new(row, s);
    // 1 画素の幅は、図の幅が 900 画素のときの値。縦長の画面（390 画素など）では、札が図に比べて大きい
    if tall(place.frame) {
        place.px *= 2.0;
    }
    let [left, right] = halves(place.frame);
    let names = |a: &Algebra| (0..a.elems.len() as u32).map(|k| a.text(k)).collect::<Vec<_>>();
    let panel = |x: &Algebra, f: &Finite, frame| if x.single { Ok(Panel::round(&place, names(x), frame)) } else { Panel::new(&place, f, names(x), frame) };
    let (from, to) = (panel(a, f, left)?, panel(b, g, right)?);
    from.lines(s);
    to.lines(s);
    let tone = |v: u32| (v % 8) as u8;
    let mut tones: Vec<u8> = image.iter().map(|v| tone(*v)).collect();
    tones.sort_unstable();
    tones.dedup();
    // 道（うすい線）。選んだ元の道は、矢印
    for t in &tones {
        let ways: Vec<[f64; 3]> = (0..f.n).filter(|k| tone(image[*k]) == *t && !look.left.contains(&(*k as u32))).flat_map(|k| [from.at[k], to.at[image[k] as usize], BREAK]).collect();
        if !ways.is_empty() {
            s.line(Layer::new(Role::Faint, &ways).tone(*t));
        }
    }
    let mut chosen = look.left.clone();
    chosen.sort_unstable();
    chosen.dedup();
    for k in &chosen {
        let v = image[*k as usize];
        s.arrows.push(Arrow { role: Role::Main, tone: tone(v), from: from.at[*k as usize], to: to.at[v as usize], tag: String::new() });
    }
    let tags: Vec<String> = (0..f.n).map(|k| format!("{} → {}", a.text(k as u32), b.text(image[k]))).collect();
    from.marks(s, &|k| (look.left.contains(&(k as u32)), tone(image[k])), &tags, look.pick);
    let tags: Vec<String> = (0..g.n as u32)
        .map(|v| {
            let all: Vec<String> = (0..f.n).filter(|k| image[*k] == v).map(|k| a.text(k as u32)).collect();
            if all.is_empty() { format!("{}（ここへ行く元は無い）", b.text(v)) } else { format!("{} ← {}", b.text(v), all.join(", ")) }
        })
        .collect();
    to.marks(s, &|v| (look.right.contains(&(v as u32)), tone(v as u32)), &tags, "");
    let hidden = [from.labels(&place, s, &|k| look.left.contains(&(k as u32))), to.labels(&place, s, &|v| look.right.contains(&(v as u32)))];
    from.title(&place, s, &look.titles[0]);
    to.title(&place, s, &look.titles[1]);
    if hidden.contains(&true) {
        s.note(HIDDEN);
    }
    const STEPS: usize = 24;
    let mut tracks = Vec::new();
    for t in tones {
        let own: Vec<usize> = (0..f.n).filter(|k| tone(image[*k]) == t).collect();
        let at = |j: usize| -> Vec<[f64; 3]> {
            let r = j as f64 / STEPS as f64;
            let r = r * r * (3.0 - 2.0 * r);
            own.iter().map(|&k| place.at([0, 1].map(|x| from.plane[k][x] + r * (to.plane[image[k] as usize][x] - from.plane[k][x])))).collect()
        };
        let layer = s.point(Layer::new(Role::Main, &at(0)).tone(t));
        tracks.push(Track { target: Target::Points(layer), part: Part::All, data: (0..=STEPS).flat_map(at).flatten().collect() });
    }
    s.frames = Some(Frames { name: "写す".into(), times: (0..=STEPS).map(|j| j as f64 / STEPS as f64).collect(), at: 0, tracks, texts: Vec::new() });
    Ok(())
}

/// 写像の行・表現の行
pub(super) fn row(row: &Row, asked: &Asked) -> Result<Scene, String> {
    asked.algebras().into_iter().for_each(|k| crate::algebra::note_algebra(k));
    let mut s = Scene::default();
    let map = match asked {
        Asked::Map { name, from, to, body } => {
            let m = build(name, from, to, body, row.params)?;
            let kept = m.laws(&mut s);
            m.fibres(&mut s, kept);
            let what = match (kept, m.clash().is_none() && m.onto()) {
                (true, true) => "同型",
                (true, false) => "準同型",
                _ => "準同型でない写像",
            };
            s.kind = format!("{what} {}: {} → {}", m.name, shown_name(from), shown_name(to));
            // h(x)=… が別の行にあるときは、この行は定義ではない
            if *body != Body::Named {
                crate::expand::mark_def_line(name, None);
            }
            m
        }
        Asked::Atoms(k) => {
            let m = representation(k, row.params)?;
            let kept = m.laws(&mut s);
            m.fibres(&mut s, false);
            let yes = kept && m.clash().is_none() && m.onto();
            s.kind = format!("{}。r(x) = {{a ∣ a は原子、a ≤ x}} は、{} から {} への{}", if yes { "成り立つ（真）" } else { "成り立たない（偽）" }, shown_name(k), m.to.name, if yes { "同型" } else { "同型ではない" });
            if !yes {
                s.note(format!("有限の代数が、部分集合の代数と同型なら、この r が同型になるので、{} はどの集合の部分集合の代数とも同型でない", shown_name(k)));
            }
            m
        }
        Asked::Same(k, l) => {
            let (a, b) = (representation(k, row.params), representation(l, row.params));
            let (a, b) = (a?, b?);
            let boolean = |m: &Map| m.laws(&mut Scene::default()) && m.clash().is_none() && m.onto();
            let (n, m) = (a.from.elems.len(), b.from.elems.len());
            let (p, q) = (shown_name(k), shown_name(l));
            if n != m {
                return Ok(Scene::new(format!("成り立たない（偽）。元の数が違う（{p} は {n} 個、{q} は {m} 個）")));
            }
            match (boolean(&a), boolean(&b)) {
                (true, true) => {
                    // 原子を並べた順に対応させる
                    let back: Vec<u32> = (0..n as u32).map(|v| b.image.iter().position(|x| *x == v).unwrap_or(0) as u32).collect();
                    let image = a.image.iter().map(|v| back[*v as usize]).collect();
                    s.kind = format!("成り立つ（真）。元が同じ {n} 個の、有限のブール代数どうし");
                    s.note("図は、原子を並べた順に対応させた同型の 1 つ");
                    Map { name: "h".into(), from: a.from, to: b.from, image }
                }
                (x, y) if x != y => return Ok(Scene::new(format!("成り立たない（偽）。{} だけがブール代数", if x { p } else { q }))),
                _ => return Err(format!("{p} も {q} もブール代数ではないので、同型かどうかは調べていません（写像 h: {p} → {q} を書けば、同型かを調べます）")),
            }
        }
    };
    if !row.draw {
        return Ok(s);
    }
    let big = map.from.elems.len().max(map.to.elems.len()) > super::figure::MOST;
    if big {
        s.note(format!("元が多いので、図は描きません（{} 個まで）", super::figure::MOST));
        return Ok(s);
    }
    map.picture(row, &mut s)?;
    Ok(s)
}
