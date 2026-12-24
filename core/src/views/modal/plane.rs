//! 平面 ℝ² の部分空間（0 を通る直線・{0}・ℝ²）の交わり・和・直交する空間と、それを並べた束（文書 32 の BA10）。
//!
//! | 行 | 答え |
//! |---|---|
//! | `a=@span((1,0))` | 名前を付けた直線 |
//! | `a∩(b+c)`・`a∧_(L)(b∨_(L)c)`・`a^(⟂)`・`¬_(L)a` | 直線・{0}・ℝ² のどれか（`@span(…)` の行として描く） |
//! | `a∩(b+c)=(a∩b)+(a∩c)`・`a⊆b` | 真偽と、左辺・右辺を 2 つの円に並べた図 |
//! | `L=(⦃⦃0⦄,a,b,c,ℝ^(2)⦄,∩,+,()^(⟂),⦃0⦄,ℝ^(2))`・`L=(⦃…⦄,⊆)`・`L={Sub}(a,b,c)` | ハッセ図と法則 |
//! | `L⊨x∧(y∨z)=(x∧y)∨(x∧z)` | 並べた元の全部の組を調べ、反例を 2 つの円に |
//!
//! - 行を読む前に印の行 `@modalrow(番号)` に替え（[`open`]）、定義の表ができてから計算する。計算の芯は `fieldnum::kripke::Subspace`
//! - スライダーで 2 本の直線が重なれば、束の元が 1 つ減るだけで、誤りにしない
//! - 直交する空間が並べた元に無い束では、¬ の入った法則を調べない（値の式 `¬_(L)a` は、無くても答える）

use std::cell::RefCell;

use fieldnum::kripke::Subspace;

use super::notation::{plain_name, Rows};
use crate::algebra::{Algebra, Elem, Verdict};
use crate::scene::{Label, Layer, Role, Scene, P3};
use crate::views::set_of_sets::{bare, braced, matching, split};
use crate::views::{split_args, unwritten, Row, Shaped};

/// 部分空間の式
#[derive(Debug, Clone, PartialEq)]
enum Node {
    Origin,
    Plane,
    /// 名前（あれば）と、張るベクトルの文
    Span(Option<String>, Vec<String>),
    Meet(Box<Node>, Box<Node>),
    Join(Box<Node>, Box<Node>),
    Perp(Box<Node>),
}

/// 束の行
#[derive(Debug, Clone, PartialEq)]
struct Lattice {
    name: String,
    items: Vec<Node>,
}

/// 印の行の中身
#[derive(Debug, Clone)]
enum Query {
    Named(String, String),
    Value(Node),
    Claim(Node, char, Node),
    Lattice(Lattice),
    Models(Lattice, String),
    /// `a∩b+c`: どちらを先に計算するかが決まらない
    Mixed,
}

thread_local! {
    static QUERIES: RefCell<Vec<Query>> = const { RefCell::new(Vec::new()) };
}

const MARK: &str = "@modalrow(";

/// 一覧の中の、部分空間の名前と束
struct World<'a, 'b> {
    rows: &'a Rows<'b>,
    lattices: Vec<Lattice>,
}

fn spaced(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// `@span(v,w)` の中身のベクトル（全体がこの形のとき）
fn span(t: &str) -> Option<Vec<String>> {
    let r = t.trim().strip_prefix("@span")?.trim_start();
    let end = matching(r).filter(|e| r.starts_with('(') && *e == r.len() - 1)?;
    Some(split_args(&r[1..end])?.into_iter().map(|a| a.text).collect())
}

/// 直線の定義の文 `⦃t(1,2)∣t∈ℝ⦄` のベクトル
fn line(t: &str) -> Option<Vec<String>> {
    let (head, cond) = braced(bare(t))?.split_once('∣')?;
    let (v, set) = cond.split_once('∈')?;
    let v = v.trim().trim_start_matches('(');
    if plain_name(v).is_none() || !matches!(set.trim().trim_end_matches(')'), "ℝ") {
        return None;
    }
    let vector = head.trim().strip_prefix(v)?.trim_start_matches(['*', '·', ' ']);
    (vector.starts_with('(') && matching(vector) == Some(vector.len() - 1) && split_args(&vector[1..vector.len() - 1])?.len() == 2).then(|| vec![vector.to_string()])
}

impl World<'_, '_> {
    /// 名前の部分空間
    fn named(&self, n: &str) -> Option<Node> {
        let v = self.rows.value(n)?;
        Some(Node::Span(Some(n.trim().to_string()), span(v).or_else(|| line(v))?))
    }

    fn lattice(&self, k: &str) -> Option<&Lattice> {
        self.lattices.iter().find(|l| l.name == unwritten(k))
    }

    /// 式を読む。部分空間の式でなければ None
    fn node(&self, text: &str) -> Option<Node> {
        let t = bare(text);
        // いちばん外の演算: ∧_(L)・∨_(L)（∨ が弱い）、∩・+（混ぜたら括弧が要る）
        let cuts = |c: char| crate::views::set_of_sets::outside(t, |x| x == c);
        let (joins, meets) = (cuts('∨'), cuts('∧'));
        let (sums, common) = (cuts('+'), cuts('∩'));
        if !sums.is_empty() && !common.is_empty() || (!sums.is_empty() || !common.is_empty()) && (!joins.is_empty() || !meets.is_empty()) {
            return None;
        }
        let two = |k: usize, sign: char| -> Option<(Node, Node)> {
            let mut right = &t[k + sign.len_utf8()..];
            if matches!(sign, '∧' | '∨') {
                right = self.index(right)?;
            }
            Some((self.node(&t[..k])?, self.node(right)?))
        };
        if let Some((k, c)) = joins.last().or(sums.last()) {
            let (a, b) = two(*k, *c)?;
            return Some(Node::Join(Box::new(a), Box::new(b)));
        }
        if let Some((k, c)) = meets.last().or(common.last()) {
            let (a, b) = two(*k, *c)?;
            return Some(Node::Meet(Box::new(a), Box::new(b)));
        }
        if let Some(r) = t.strip_prefix('¬') {
            return Some(Node::Perp(Box::new(self.node(self.index(r)?)?)));
        }
        let squeezed = spaced(t);
        for tail in ["^(⟂)", "^⟂"] {
            if let Some(a) = squeezed.strip_suffix(tail) {
                return Some(Node::Perp(Box::new(self.node(a)?)));
            }
        }
        if let Some((zero, k)) = squeezed.split_once("_(").and_then(|(n, k)| Some((n == "0", k.strip_suffix(')').filter(|_| matches!(n, "0" | "1"))?))) {
            return self.lattice(k).map(|_| if zero { Node::Origin } else { Node::Plane });
        }
        match squeezed.as_str() {
            "⦃0⦄" | "⦃(0,0)⦄" | "@fracpart(0)" | "@fracpart((0,0))" => return Some(Node::Origin),
            "ℝ^(2)" | "ℝ^2" | "ℝ×ℝ" => return Some(Node::Plane),
            _ => {}
        }
        if let Some(v) = span(t) {
            return Some(Node::Span(None, v));
        }
        self.sum_set(t).or_else(|| plain_name(t).and_then(|_| self.named(t)))
    }

    /// ∩ と + を括弧なしで混ぜた部分空間の式 `a∩b+c` か
    fn mixed(&self, text: &str) -> bool {
        let t = bare(text);
        let cuts = |c: char| crate::views::set_of_sets::outside(t, |x| x == c);
        let pieces = split(t, |c| c == '∩' || c == '+');
        !cuts('+').is_empty() && !cuts('∩').is_empty() && pieces.iter().all(|p| self.node(p).is_some())
    }

    /// 演算の後ろの添字 `_(L)`（L は部分空間の束）を外す
    fn index<'t>(&self, text: &'t str) -> Option<&'t str> {
        let r = text.trim_start().strip_prefix("_(")?;
        let (k, rest) = r.split_once(')')?;
        self.lattice(k)?;
        Some(rest)
    }

    /// 和の定義の文 `⦃p+q∣p∈a,q∈b⦄`
    fn sum_set(&self, t: &str) -> Option<Node> {
        let (head, cond) = braced(t)?.split_once('∣')?;
        let (p, q) = head.split_once('+')?;
        let parts = split(cond, |c| c == ',' || c == '∧');
        let [a, b] = parts[..] else { return None };
        let of = |c: &str, v: &str| -> Option<Node> {
            let (n, s) = bare(c).split_once('∈')?;
            (n.trim() == v.trim() && plain_name(v).is_some()).then(|| self.node(s))?
        };
        Some(Node::Join(Box::new(of(a, p)?), Box::new(of(b, q)?)))
    }

    /// 束の行の台
    fn read_lattice(&self, l: &str) -> Option<Lattice> {
        let (name, right) = l.split_once('=')?;
        let name = plain_name(name)?;
        let right = right.trim();
        let items: Vec<Node> = if let Some(r) = right.strip_prefix("{Sub}") {
            let r = r.trim();
            let args = split_args(r.strip_prefix('(')?.strip_suffix(')')?)?;
            let lines = args.iter().map(|a| self.node(&a.text)).collect::<Option<Vec<_>>>()?;
            [Node::Origin].into_iter().chain(lines).chain([Node::Plane]).collect()
        } else {
            let parts: Vec<String> = split_args(right.strip_prefix('(')?.strip_suffix(')')?)?.into_iter().map(|a| spaced(&a.text)).collect();
            let set = parts.first()?;
            // 新しい行の ⦃…⦄ と、保存した行の (…)
            let inner = braced(set).or_else(|| set.strip_prefix('(').and_then(|s| s.strip_suffix(')')))?;
            let items = split_args(inner)?.iter().map(|a| self.node(&a.text)).collect::<Option<Vec<_>>>()?;
            let ends = |k: usize, want: Node| parts.get(k).is_none_or(|p| self.node(p) == Some(want));
            let perp = |p: &String| matches!(p.as_str(), "()^(⟂)" | "^(⟂)" | "⟂") || p.split_once('↦').is_some_and(|(v, b)| b == format!("{v}^(⟂)"));
            let fine = match parts.len() {
                2 => parts[1] == "⊆",
                5 => parts[1] == "∩" && parts[2] == "+" && ends(3, Node::Origin) && ends(4, Node::Plane),
                6 => parts[1] == "∩" && parts[2] == "+" && perp(&parts[3]) && ends(4, Node::Origin) && ends(5, Node::Plane),
                _ => false,
            };
            if !fine {
                return None;
            }
            items
        };
        // 直線が 1 本も無い {{0}, ℝ²} などは、集合の集合の行のまま
        items.iter().any(|n| matches!(n, Node::Span(..))).then_some(Lattice { name, items })
    }

    /// 行を読む
    fn query(&self, l: &str) -> Option<Query> {
        if let Some((k, goal)) = l.split_once('⊨') {
            return self.lattice(k).map(|t| Query::Models(t.clone(), goal.trim().to_string()));
        }
        if let Some((name, right)) = l.split_once('=') {
            if let (Some(n), false) = (plain_name(name), self.named(name).is_some() && span(right).is_none()) {
                if span(right).is_some() {
                    return Some(Query::Named(n, right.trim().to_string()));
                }
                return self.lattices.iter().find(|t| t.name == n && self.read_lattice(l).is_some()).map(|t| Query::Lattice(t.clone()));
            }
        }
        let l = &l.replace("<=", "≤").replace(">=", "≥");
        let signs = crate::views::set_of_sets::outside(l, |c| "=≠⊆⊂⊇⊃≤≥".contains(c));
        let used = |q: Query, a: &[&Node]| {
            // `⦃t(1,0)∣t∈ℝ⦄` の名前だけの和 A+B は、今までの道でも描ける
            let mut asks = false;
            a.iter().for_each(|n| n.walk(&mut |x| asks |= matches!(x, Node::Meet(..) | Node::Perp(_)) || matches!(x, Node::Span(n, _) if n.as_ref().is_none_or(|n| self.rows.value(n).and_then(span).is_some()))));
            (asks || matches!(q, Query::Claim(..))).then_some(q)
        };
        match signs[..] {
            [] if self.mixed(l) => Some(Query::Mixed),
            [] => {
                let n = self.node(l)?;
                // @span(…) だけの行は、今までの道
                if matches!(n, Node::Span(None, _) | Node::Origin | Node::Plane) {
                    return None;
                }
                used(Query::Value(n.clone()), &[&n])
            }
            [(k, c)] => {
                let mut right = &l[k + c.len_utf8()..];
                let mut sign = c;
                if matches!(c, '≤' | '≥') {
                    right = self.index(right)?;
                    sign = if c == '≤' { '⊆' } else { '⊇' };
                } else if right.trim_start().starts_with("_(") {
                    right = self.index(right)?;
                }
                if self.mixed(&l[..k]) || self.mixed(right) {
                    return Some(Query::Mixed);
                }
                let (a, b) = (self.node(&l[..k])?, self.node(right)?);
                let some = |n: &Node| {
                    let mut hit = false;
                    n.walk(&mut |x| hit |= matches!(x, Node::Span(..)));
                    hit
                };
                (some(&a) || some(&b)).then(|| Query::Claim(a, sign, b))
            }
            _ => None,
        }
    }
}

impl Node {
    fn walk(&self, f: &mut dyn FnMut(&Node)) {
        f(self);
        match self {
            Node::Meet(a, b) | Node::Join(a, b) => {
                a.walk(f);
                b.walk(f);
            }
            Node::Perp(a) => a.walk(f),
            _ => {}
        }
    }
}

/// これから読む行のうち、部分空間の行を印の行に替える（替えたら true）
pub(super) fn open(mine: &mut [String], lines: &[String], rows: &Rows) -> bool {
    QUERIES.with(|q| q.borrow_mut().clear());
    let all = || lines.iter().chain(mine.iter());
    if !all().any(|l| l.contains("@span") || l.contains("∈ℝ⦄") || l.contains("∈ ℝ ⦄")) {
        return false;
    }
    let mut world = World { rows, lattices: Vec::new() };
    let found: Vec<Lattice> = all().filter_map(|l| world.read_lattice(l)).collect();
    for l in found {
        if !world.lattices.iter().any(|k| k.name == l.name) {
            world.lattices.push(l);
        }
    }
    let queries: Vec<Option<Query>> = mine.iter().map(|l| world.query(l)).collect();
    let mut changed = false;
    for (r, q) in mine.iter_mut().zip(queries) {
        if let Some(q) = q {
            changed = true;
            QUERIES.with(|v| {
                let mut v = v.borrow_mut();
                *r = format!("{MARK}{})", v.len());
                v.push(q);
            });
        }
    }
    changed
}

/// 計算した部分空間: 値と、張るベクトルの文（直線のとき）と、見せる名前
#[derive(Debug, Clone)]
struct Value {
    space: Subspace,
    text: String,
    name: String,
}

impl Value {
    fn origin() -> Value {
        Value { space: Subspace::Origin, text: "@span((0,0))".into(), name: "{0}".into() }
    }

    fn plane() -> Value {
        Value { space: Subspace::Plane, text: "@span((1,0),(0,1))".into(), name: "ℝ²".into() }
    }
}

fn number(v: f64) -> String {
    crate::views::table::number_text(if v.abs() < 5e-15 { 0.0 } else { (v * 1e4).round() / 1e4 }).replace('-', "−")
}

fn vector(v: &[f64]) -> String {
    format!("({})", v.iter().map(|c| number(*c)).collect::<Vec<_>>().join(", "))
}

/// 式の値。使った名前を数える
fn value(row: &Row, n: &Node) -> Result<Value, String> {
    Ok(match n {
        Node::Origin => Value::origin(),
        Node::Plane => Value::plane(),
        Node::Span(name, vs) => {
            if let Some(n) = name {
                crate::expand::note_used(&unwritten(n));
            }
            let mut list = Vec::new();
            for v in vs {
                let p = row.numbers(v, "張るベクトルの成分")?;
                let [x, y] = p[..] else { return Err(format!("∩・+・⊥ で組み合わせられるのは、平面の部分空間（成分 2 つのベクトルの張る空間）だけです（{} は成分 {} つ）", vector(&p), p.len())) };
                list.push([x, y]);
            }
            let space = Subspace::span(&list);
            let shown = name.as_ref().map(|n| crate::expand::screen_name(&unwritten(n)));
            match space {
                Subspace::Origin => Value { name: shown.unwrap_or("{0}".into()), ..Value::origin() },
                Subspace::Plane => Value { name: shown.unwrap_or("ℝ²".into()), ..Value::plane() },
                Subspace::Line(_) => {
                    // 0 でない初めのベクトル
                    let k = list.iter().position(|v| v[0].hypot(v[1]) > 1e-300).unwrap_or(0);
                    Value { space, text: format!("@span({})", vs[k]), name: shown.unwrap_or(format!("span{{{}}}", vector(&list[k]))) }
                }
            }
        }
        Node::Meet(a, b) => {
            let (a, b) = (value(row, a)?, value(row, b)?);
            let v = a.space.meet(b.space);
            pick(v, a, b)
        }
        Node::Join(a, b) => {
            let (a, b) = (value(row, a)?, value(row, b)?);
            let v = a.space.join(b.space);
            pick(v, a, b)
        }
        Node::Perp(a) => {
            let a = value(row, a)?;
            match a.space.perp() {
                Subspace::Origin => Value::origin(),
                Subspace::Plane => Value::plane(),
                space @ Subspace::Line(_) => {
                    let v = a.text.strip_prefix("@span(").and_then(|t| t.strip_suffix(')')).unwrap_or("(1,0)");
                    let p = split_args(&v[1..v.len() - 1]).unwrap_or_default();
                    let (x, y) = (p.first().map_or("1", |a| &a.text), p.get(1).map_or("0", |a| &a.text));
                    let turned = row.numbers(&format!("(-({y}),{x})"), "直交するベクトルの成分")?;
                    Value { space, text: format!("@span((-({y}),{x}))"), name: format!("span{{{}}}", vector(&turned)) }
                }
            }
        }
    })
}

/// 答えが片方と同じなら、その書き方のまま
fn pick(v: Subspace, a: Value, b: Value) -> Value {
    if v.same(a.space) {
        a
    } else if v.same(b.space) {
        b
    } else if v == Subspace::Origin {
        Value::origin()
    } else {
        Value::plane()
    }
}

/// 印の行の中身
fn asked(text: &str) -> Option<Query> {
    let k: usize = text.strip_prefix(MARK)?.strip_suffix(')')?.parse().ok()?;
    QUERIES.with(|q| q.borrow().get(k).cloned())
}

/// 印の行の答え（印の行でなければ None）
pub(super) fn answer(row: &Row) -> Option<Result<Shaped, String>> {
    let q = asked(row.source)?;
    Some(match q {
        Query::Named(name, text) => {
            crate::expand::mark_def_line(&name, None);
            Ok(Shaped::Rewrite(text))
        }
        Query::Value(n) => value(row, &n).map(|v| {
            let own = matches!(n, Node::Span(..));
            if !own {
                crate::expand::add_note(&format!("答えは {}", v.name));
            }
            Shaped::Rewrite(v.text)
        }),
        Query::Mixed => Err("∩ と + のどちらを先に計算するかで、答えが変わります。(a ∩ b) + c か a ∩ (b + c) のように、括弧を付けてください".into()),
        Query::Claim(a, sign, b) => claim(row, &a, sign, &b).map(Shaped::Scene),
        Query::Lattice(l) => {
            lattice(row, &l).map(|s| {
                crate::expand::mark_def_line(&l.name, Some(s.kind.clone()));
                Shaped::Scene(s)
            })
        }
        Query::Models(l, goal) => models(row, &l, &goal).map(Shaped::Scene),
    })
}

/// 円の半径と、真ん中の横の場所
const RADIUS: f64 = 2.0;
const APART: f64 = 2.8;

/// 名前つきの直線を並べた円の中に、答えを太く描く
fn panel(row: &Row, s: &mut Scene, side: f64, title: &str, lines: &[Value], result: &Value) {
    let at = |x: f64, y: f64| -> P3 { if row.flat { row.place(&[side * APART + x, y, 0.0]) } else { row.place(&[side * APART + x, 0.0, y]) } };
    let ring: Vec<P3> = (0..=96).map(|k| std::f64::consts::TAU * f64::from(k) / 96.0).map(|t| at(RADIUS * t.cos(), RADIUS * t.sin())).collect();
    s.line(Layer::new(Role::Faint, &ring));
    let mut drawn: Vec<(Subspace, Vec<String>)> = Vec::new();
    for l in lines {
        match drawn.iter_mut().find(|d| d.0.same(l.space)) {
            Some(d) => {
                if !d.1.contains(&l.name) {
                    d.1.push(l.name.clone());
                }
            }
            None => drawn.push((l.space, vec![l.name.clone()])),
        }
    }
    for (space, names) in &drawn {
        let Subspace::Line([x, y]) = space else { continue };
        s.line(Layer::new(Role::Aux, &[at(-RADIUS * x, -RADIUS * y), at(RADIUS * x, RADIUS * y)]));
        s.labels.push(Label { at: at(1.13 * RADIUS * x, 1.13 * RADIUS * y), text: names.join(" = "), role: Role::Main });
    }
    match result.space {
        Subspace::Origin => {}
        Subspace::Line([x, y]) => {
            s.line(Layer::new(Role::Result, &[at(-RADIUS * x, -RADIUS * y), at(RADIUS * x, RADIUS * y)]));
        }
        Subspace::Plane => {
            let disc: Vec<P3> = ring.windows(2).flat_map(|w| [at(0.0, 0.0), w[0], w[1]]).collect();
            s.fill(Layer::new(Role::Result, &disc));
        }
    }
    // {0} はどの部分空間にも入る
    s.point(Layer::new(if result.space == Subspace::Origin { Role::Result } else { Role::Closed }, &[at(0.0, 0.0)]));
    s.labels.push(Label { at: at(0.0, -RADIUS - 0.35), text: format!("{title} = {}", result.name), role: Role::Main });
}

/// 式に出てくる直線（名前のあるもの）
fn lines_of(row: &Row, nodes: &[&Node]) -> Result<Vec<Value>, String> {
    let mut out: Vec<Value> = Vec::new();
    for n in nodes {
        let mut found = Vec::new();
        n.walk(&mut |x| {
            if let Node::Span(..) = x {
                found.push(x.clone());
            }
        });
        for f in found {
            let v = value(row, &f)?;
            if !out.iter().any(|o| o.name == v.name) {
                out.push(v);
            }
        }
    }
    Ok(out)
}

fn two_panels(row: &Row, s: &mut Scene, lines: &[Value], titles: [&str; 2], sides: [&Value; 2]) {
    if !row.draw {
        return;
    }
    panel(row, s, -1.0, titles[0], lines, sides[0]);
    panel(row, s, 1.0, titles[1], lines, sides[1]);
    s.note(format!("左の円が{}、右の円が{}。太い直線（{{0}} なら真ん中の点、ℝ² なら円の全体）が答え", titles[0], titles[1]));
}

fn claim(row: &Row, a: &Node, sign: char, b: &Node) -> Result<Scene, String> {
    let (l, r) = (value(row, a)?, value(row, b)?);
    let holds = match sign {
        '=' => l.space.same(r.space),
        '≠' => !l.space.same(r.space),
        '⊆' | '⊂' => l.space.within(r.space),
        _ => r.space.within(l.space),
    };
    let truth = if holds { "成り立つ（真）" } else { "成り立たない（偽）" };
    let mut s = Scene::new(if l.name == r.name { format!("{truth}: 両辺とも {}", l.name) } else if l.space.same(r.space) { format!("{truth}: {} と {} は同じ部分空間", l.name, r.name) } else { format!("{truth}: 左辺は {}、右辺は {}", l.name, r.name) });
    two_panels(row, &mut s, &lines_of(row, &[a, b])?, ["左辺", "右辺"], [&l, &r]);
    Ok(s)
}

/// 並べた元の束（重なった直線は 1 つの元）。元の値も返す
fn algebra(row: &Row, l: &Lattice) -> Result<(Algebra, Vec<Value>), String> {
    crate::expand::note_used(&l.name);
    let mut items: Vec<Value> = Vec::new();
    for n in &l.items {
        let v = value(row, n)?;
        match items.iter_mut().find(|o| o.space.same(v.space)) {
            Some(o) if o.name != v.name => o.name = format!("{} = {}", o.name, v.name),
            Some(_) => {}
            None => items.push(v),
        }
    }
    let name = crate::expand::screen_name(&l.name);
    let elems = items.iter().map(|v| Elem::Tag(v.name.clone())).collect();
    let mut a = crate::algebra::from_order(&l.name, elems, &|i, j| items[i].space.within(items[j].space)).map_err(|(i, j, c)| {
        format!("{name} は束ではありません: {} と {} の{}が、並べた元にありません（{{0}} と ℝ² を台に入れてください）", items[i].name, items[j].name, if c == '∧' { "交わり" } else { "和" })
    })?;
    if let Some(f) = &mut a.finite {
        f.not = items.iter().map(|v| items.iter().position(|o| o.space.same(v.space.perp())).map(|k| k as u32)).collect();
    }
    a.ordered = true;
    Ok((a, items))
}

fn lattice(row: &Row, l: &Lattice) -> Result<Scene, String> {
    let (a, items) = algebra(row, l)?;
    let name = crate::expand::screen_name(&l.name);
    let kind = format!("平面の部分空間の束 {name}（元 {} 個: {}）", items.len(), items.iter().map(|v| v.name.as_str()).collect::<Vec<_>>().join("・"));
    let key = format!("subspace laws {}", crate::timing::digest(&[&a.stamp, &a.finite]));
    let a = std::rc::Rc::new(a);
    let (found, _) = crate::algebra::laws::all(&a, &key, row.params);
    let mut s = Scene::new(kind.clone());
    crate::views::algebra::outcomes(&mut s, &found);
    let missing: Vec<&str> = items.iter().filter(|v| !items.iter().any(|o| o.space.same(v.space.perp()))).map(|v| v.name.as_str()).collect();
    if !missing.is_empty() {
        s.note(format!("直交する空間が台に無い元: {}（¬ の入った法則は調べない）", missing.join("・")));
    }
    if row.draw {
        if let Some(other) = crate::views::order::picture(row, &a)? {
            // 札の名前では波括弧が落ちるので、{0} に戻す
            let zero = |t: &mut String| {
                if t == "0" || t.starts_with("0（") || t.starts_with("0。") {
                    *t = format!("{{0}}{}", &t[1..]);
                }
            };
            let mut other = other;
            other.labels.iter_mut().for_each(|l| zero(&mut l.text));
            other.points.iter_mut().flat_map(|l| l.tags.iter_mut()).for_each(zero);
            let notes = s.notes.into_iter().chain(other.notes.into_iter().filter(|n| !n.starts_with("分配の法則は成り立ちます"))).collect();
            return Ok(Scene { kind, notes, ..other });
        }
    }
    Ok(s)
}

/// `L⊨φ`: 並べた元の全部の組
fn models(row: &Row, l: &Lattice, goal: &str) -> Result<Scene, String> {
    let (a, items) = algebra(row, l)?;
    let name = crate::expand::screen_name(&l.name);
    let verdict = match crate::algebra::models(&a, &[], goal, row.params)? {
        // 札の名前では波括弧が落ちるので、{0} に戻す
        Verdict::Counter(v) => Verdict::Counter(v.into_iter().map(|(n, e)| (n, if e == "0" { "{0}".into() } else { e })).collect()),
        v => v,
    };
    Ok(match verdict {
        Verdict::Checked(n) => Scene::new(format!("成り立つ（真）。{name} の元の {} 組の全部で確かめた", crate::timing::count_text(n as f64))),
        Verdict::Tried(n) => {
            let n = crate::timing::count_text(n as f64);
            crate::timing::note_unfinished(&format!("{n} 組まで"));
            Scene::new(format!("調べた {n} 組では成り立つ（途中まで。全部ではない）"))
        }
        Verdict::Counter(v) => {
            let mut s = Scene::new(format!("成り立たない（偽）。反例: {}", v.iter().map(|(n, t)| format!("{n} = {t}")).collect::<Vec<_>>().join("、")));
            // 等式なら、反例での両辺を並べる
            let text = |side: &str| -> Option<Value> {
                let filled = v.iter().fold(side.to_string(), |t, (n, e)| super::claims::put(&t, n, &format!("⦃{}⦄", items.iter().position(|i| i.name == *e).unwrap_or(0))));
                evaluate(&filled, &items)
            };
            if let [l, r] = split(goal, |c| c == '=')[..] {
                if let (Some(x), Some(y)) = (text(l), text(r)) {
                    let used: Vec<Value> = v.iter().filter_map(|(n, e)| items.iter().find(|i| i.name == *e).map(|i| Value { name: format!("{n} = {e}"), ..i.clone() })).collect();
                    two_panels(row, &mut s, &used, ["左辺", "右辺"], [&x, &y]);
                }
            }
            s
        }
    })
}

/// 番号 `⦃k⦄` を入れた ∧・∨・¬ の式の値
fn evaluate(text: &str, items: &[Value]) -> Option<Value> {
    let t = bare(text);
    for c in ['∨', '∧'] {
        if let Some((k, _)) = crate::views::set_of_sets::outside(t, |x| x == c).last() {
            let (a, b) = (evaluate(&t[..*k], items)?, evaluate(&t[k + c.len_utf8()..], items)?);
            let v = if c == '∨' { a.space.join(b.space) } else { a.space.meet(b.space) };
            return Some(pick(v, a, b));
        }
    }
    if let Some(r) = t.strip_prefix('¬') {
        let v = evaluate(r, items)?.space.perp();
        return items.iter().find(|i| i.space.same(v)).cloned();
    }
    match t {
        "0" => Some(Value::origin()),
        "1" => Some(Value::plane()),
        t => items.get(braced(t)?.parse::<usize>().ok()?).cloned(),
    }
}
