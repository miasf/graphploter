//! 式を書かずに、公理だけで決めた演算（文書 43 の OP6）: $(a\star b)\star c=a\star(b\star c)$・$a\star e=a$・$a\star a^{-1}=e$ の行。
//!
//! - 演算の決まりの行（$x\star y=\dots$）が無く、両側が $\star$・文字・定数 $e$・後ろの $^{-1}$ だけの等式の行を集める
//! - **公理か、聞いている文か**: 初めの行と、新しい定数・$^{-1}$ が初めて出る行は公理。ほかは、公理から出るかを聞いている文。
//!   ⚙ と、聞いている文の下のボタンで替えられる（画面が、行の頭に `@law(axiom)`・`@law(ask)` を付けて送る）
//! - 式の無い宣言 $\star:A\times A\to A$ の行があってもよい
//! - 初めの公理の行に、公理を満たす小さい表の個数と図（[`models`]）
//! - 聞いた文には、公理を満たして成り立たない表があれば、それを付けて「偽」。等式の書きかえ（[`rewriting`]）で示せたときだけ「真」。
//!   どちらでもなければ、何個までの表では成り立つかだけを言う

use std::cell::RefCell;
use std::rc::Rc;

use super::models::{self, Equation, Model, Search, Tree};
use super::{draw, rewriting};
use crate::scene::{Act, Action, Label, Role, Scene};
use crate::views::table::{board, Color, Paint, Place};
use crate::views::Row;

/// 行の頭の印
const MARK: &str = "@law(";
/// 個数を数える、いちばん大きい台
const COUNTED: usize = 4;
/// 反例を探す、いちばん大きい台
const SOUGHT: usize = 6;
/// 大きさ 1 つに使う仕事（等式 1 組の計算の数）
const WORK: u64 = 4_000_000;

/// 等式の行 1 つ
#[derive(Debug, Clone)]
struct Law {
    /// 印を外した行の文
    text: String,
    equations: Vec<Equation>,
    letters: Vec<String>,
    axiom: bool,
    /// 頭の印で決めたか
    forced: Option<bool>,
}

/// 1 つの演算の、公理と聞いた文
#[derive(Debug, Clone)]
pub(crate) struct Theory {
    /// 画面での記号
    sign: String,
    /// 画面が行の名前に使う字
    page: String,
    consts: Vec<String>,
    laws: Vec<Law>,
}

thread_local! {
    /// 印の行 `@operationlaw(番号)` の中身
    static SHOWN: RefCell<Vec<(Rc<Theory>, usize)>> = const { RefCell::new(Vec::new()) };
}

/// 印の行の名前
const ROW: &str = "@operationlaw(";

pub(crate) fn clear() {
    SHOWN.with(|s| s.borrow_mut().clear());
}

/// 頭の印と、残りの文
pub(crate) fn unmarked(line: &str) -> (Option<bool>, &str) {
    let t = line.trim();
    let Some((word, rest)) = t.strip_prefix(MARK).and_then(|r| r.split_once(')')) else { return (None, t) };
    (Some(word == "axiom"), rest.trim())
}

/// 読み手。定数と文字は、行をまたいで同じ名前
struct Reader<'a> {
    cs: Vec<char>,
    at: usize,
    sign: &'a dyn Fn(&[char], usize) -> Option<usize>,
    consts: &'a mut Vec<String>,
    letters: Vec<String>,
    bound: Vec<String>,
    /// 演算の数
    ops: usize,
    inverse: bool,
}

/// 定数と読む名前（∀ で動かしていなければ）
fn constant(n: &str) -> bool {
    n == "1" || n == "0" || n == "e" || n.starts_with("e_") || n == "varepsilon" || n == "epsilon"
}

/// 1 文字と読む、つづりの長い名前
const GREEK: [&str; 12] = ["alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "lambda", "mu", "sigma", "tau", "phi", "psi"];

impl Reader<'_> {
    fn skip(&mut self) {
        while self.cs.get(self.at).is_some_and(|c| *c == ' ') {
            self.at += 1;
        }
    }

    fn eat(&mut self, c: char) -> bool {
        self.skip();
        let hit = self.cs.get(self.at) == Some(&c);
        self.at += usize::from(hit);
        hit
    }

    fn name(&mut self) -> Option<String> {
        self.skip();
        let from = self.at;
        if self.cs.get(from).is_some_and(|c| matches!(c, '0' | '1')) {
            self.at += 1;
            if self.cs.get(self.at).is_some_and(|c| c.is_ascii_digit() || *c == '.') {
                return None;
            }
            return Some(self.cs[from].to_string());
        }
        while self.cs.get(self.at).is_some_and(|c| c.is_ascii_lowercase()) {
            self.at += 1;
        }
        let word: String = self.cs[from..self.at].iter().collect();
        if word.chars().count() != 1 && !GREEK.contains(&word.as_str()) {
            return None;
        }
        // 添字 e_1・e_(G)
        if self.cs.get(self.at) == Some(&'_') {
            self.at += 1;
            let open = self.cs.get(self.at) == Some(&'(');
            self.at += usize::from(open);
            let start = self.at;
            while self.cs.get(self.at).is_some_and(|c| c.is_ascii_alphanumeric()) {
                self.at += 1;
            }
            let index: String = self.cs[start..self.at].iter().collect();
            if index.is_empty() || open && !self.eat(')') {
                return None;
            }
            return Some(format!("{word}_{index}"));
        }
        Some(word)
    }

    fn factor(&mut self) -> Option<Tree> {
        let mut t = if self.eat('(') {
            let t = self.expression()?;
            if !self.eat(')') {
                return None;
            }
            t
        } else {
            let n = self.name()?;
            if constant(&n) && !self.bound.contains(&n) {
                let k = self.consts.iter().position(|c| *c == n).unwrap_or_else(|| {
                    self.consts.push(n);
                    self.consts.len() - 1
                });
                Tree::Const(k)
            } else {
                let k = self.letters.iter().position(|c| *c == n).unwrap_or_else(|| {
                    self.letters.push(n);
                    self.letters.len() - 1
                });
                Tree::Var(k)
            }
        };
        // 後ろの ^(-1)・^(⋆n)
        while self.eat('^') {
            if !self.eat('(') {
                return None;
            }
            self.skip();
            if self.eat('-') || self.eat('−') {
                if !self.eat('1') {
                    return None;
                }
                self.inverse = true;
                t = Tree::Inv(Box::new(t));
            } else {
                self.at = (self.sign)(&self.cs, self.at)?;
                self.skip();
                let from = self.at;
                while self.cs.get(self.at).is_some_and(|c| c.is_ascii_digit()) {
                    self.at += 1;
                }
                let n: usize = self.cs[from..self.at].iter().collect::<String>().parse().ok().filter(|n| (1..=12).contains(n))?;
                self.ops += n - 1;
                t = (1..n).fold(t.clone(), |out, _| Tree::Op(Box::new(out), Box::new(t.clone())));
            }
            if !self.eat(')') {
                return None;
            }
        }
        Some(t)
    }

    /// 左から順に
    fn expression(&mut self) -> Option<Tree> {
        let mut t = self.factor()?;
        loop {
            self.skip();
            let Some(end) = (self.sign)(&self.cs, self.at) else { return Some(t) };
            self.at = end;
            self.ops += 1;
            t = Tree::Op(Box::new(t), Box::new(self.factor()?));
        }
    }
}

/// 読めた行と、それだけで公理の集まりと分かるか
struct Read {
    law: Law,
    strong: bool,
    inverse: bool,
}

/// 等式の行を読む。`free`: まだ何も決めていない文字か
fn read(line: &str, sign: &dyn Fn(&[char], usize) -> Option<usize>, free: &dyn Fn(&str) -> bool, consts: &mut Vec<String>) -> Option<Read> {
    let (forced, text) = unmarked(line);
    let mut rest = text;
    let mut bound = Vec::new();
    while let Some(r) = rest.strip_prefix("@forall(") {
        let (one, more) = r.split_once(')')?;
        // 台を書いた ∀ は、その集合の上の文
        if one.contains('∈') {
            return None;
        }
        bound.push(one.trim().to_string());
        rest = more.trim_start_matches([' ', ',']);
    }
    // ∀a,b,c (…) の最後の文字は、画面から括弧の前に残って届く
    if !bound.is_empty() {
        let mut cs = rest.chars();
        if let (Some(c), Some(' '), Some('(')) = (cs.next(), cs.next(), cs.next()) {
            if c.is_ascii_lowercase() {
                bound.push(c.to_string());
                rest = &rest[2..];
            }
        }
    }
    let before = consts.len();
    let mut r = Reader { cs: rest.chars().collect(), at: 0, sign, consts, letters: Vec::new(), bound, ops: 0, inverse: false };
    let mut equations = Vec::new();
    let mut most = 0;
    let mut whole = || -> Option<()> {
        loop {
            let from = r.ops;
            let left = r.expression()?;
            if !r.eat('=') {
                return None;
            }
            let right = r.expression()?;
            most = most.max(r.ops - from);
            equations.push(Equation { left, right, vars: 0 });
            if !r.eat(',') {
                r.skip();
                return (r.at == r.cs.len()).then_some(());
            }
        }
    };
    let ok = whole().is_some() && r.letters.iter().all(|n| free(n)) && (r.ops > 0 || r.inverse && !r.letters.is_empty());
    let (letters, inverse, ops) = (r.letters, r.inverse, r.ops);
    if !ok {
        consts.truncate(before);
        return None;
    }
    let vars = letters.len();
    equations.iter_mut().for_each(|e| e.vars = vars);
    // x⋆y=y⋆x のような座標だけの短い式は、ほかに公理の行があるときだけ
    let strong = ops > 0 && !letters.is_empty() && (most >= 3 || letters.iter().any(|n| !crate::operations::coordinate(n)));
    Some(Read { law: Law { text: text.to_string(), equations, letters, axiom: true, forced }, strong, inverse })
}

/// 一覧の行から、演算 1 つの公理の集まりを読む
pub(crate) fn collect(lines: &[&str], (sign, page): (String, String), at: &dyn Fn(&[char], usize) -> Option<usize>, free: &dyn Fn(&str) -> bool) -> Option<Theory> {
    let mut out = Theory { sign, page, consts: Vec::new(), laws: Vec::new() };
    let (mut strong, mut inverse) = (false, false);
    for l in lines {
        let before = out.consts.len();
        let Some(r) = read(l, at, free, &mut out.consts) else { continue };
        if out.laws.iter().any(|x| x.text == r.law.text) {
            continue;
        }
        let new = out.laws.is_empty() || out.consts.len() > before || r.inverse && !inverse;
        inverse |= r.inverse;
        strong |= r.strong;
        out.laws.push(Law { axiom: r.law.forced.unwrap_or(new), ..r.law });
    }
    strong.then_some(out)
}

impl Theory {
    /// 画面が行の名前に使う字
    pub(crate) fn page(&self) -> &str {
        &self.page
    }

    /// 行の番号（この集まりの行なら）
    pub(crate) fn index(&self, line: &str) -> Option<usize> {
        let (_, text) = unmarked(line);
        self.laws.iter().position(|l| l.text == text)
    }

    fn axioms(&self) -> Vec<Equation> {
        self.laws.iter().filter(|l| l.axiom).flat_map(|l| l.equations.clone()).collect()
    }

    /// 項の、画面での文
    fn text(&self, t: &Tree, letters: &[String]) -> String {
        let small = |t: &Tree| {
            let s = self.text(t, letters);
            if matches!(t, Tree::Op(..)) { format!("({s})") } else { s }
        };
        match t {
            Tree::Var(v) => letters.get(*v).map_or_else(|| format!("x{v}"), |n| crate::expand::screen_name(n)),
            Tree::Const(c) => crate::expand::screen_name(&self.consts[*c]),
            Tree::Op(l, r) => format!("{} {} {}", small(l), self.sign, small(r)),
            Tree::Inv(t) => format!("{}⁻¹", if matches!(**t, Tree::Inv(_)) { format!("({})", small(t)) } else { small(t) }),
        }
    }

    fn equation(&self, e: &Equation, letters: &[String]) -> String {
        format!("{} = {}", self.text(&e.left, letters), self.text(&e.right, letters))
    }

    /// 公理のよくある名前
    fn called(&self, e: &Equation) -> Option<&'static str> {
        use Tree::{Const, Inv, Op, Var};
        let (l, r) = if e.left.size() >= e.right.size() { (&e.left, &e.right) } else { (&e.right, &e.left) };
        Some(match (l, r) {
            (Op(x, c), Op(a, y)) if matches!((&**x, &**y), (Op(p, q), Op(s, t)) if (p == a || p == t) && q == s && (t == c || a == c)) => "結合",
            (Op(a, b), Op(c, d)) if a == d && b == c && matches!((&**a, &**b), (Var(_), Var(_))) => "交換",
            (Op(a, c), Var(_)) if matches!(**c, Const(_)) && **a == *r => "右からの単位元",
            (Op(c, a), Var(_)) if matches!(**c, Const(_)) && **a == *r => "左からの単位元",
            (Op(a, b), Var(_)) if a == b && **a == *r => "べき等",
            (Op(a, b), Const(_)) if matches!(&**b, Inv(x) if x == a) => "右からの逆元",
            (Op(a, b), Const(_)) if matches!(&**a, Inv(x) if x == b) => "左からの逆元",
            _ => return None,
        })
    }

    /// 表の元の名前: 定数の元は定数の名前、ほかは a, b, …（定数・公理の文字とぶつかってもよいよう、番号でなく字で）
    fn names(&self, m: &Model) -> Vec<String> {
        let mut out: Vec<String> = vec![String::new(); m.n];
        for (c, at) in self.consts.iter().zip(&m.consts) {
            if out[*at as usize].is_empty() {
                out[*at as usize] = crate::expand::screen_name(c);
            }
        }
        let mut rest = ["p", "q", "r", "s", "t", "u", "v", "w"].into_iter();
        for n in out.iter_mut().filter(|n| n.is_empty()) {
            *n = rest.next().unwrap_or("·").into();
        }
        out
    }
}

/// 行を印に替える
pub(crate) fn remember(t: &Rc<Theory>, k: usize) -> String {
    SHOWN.with(|s| {
        let mut s = s.borrow_mut();
        s.push((t.clone(), k));
        format!("{ROW}{})", s.len() - 1)
    })
}

/// 印の行の答え（印の行でなければ None）
pub(crate) fn row(row: &Row) -> Option<Scene> {
    let k: usize = row.source.trim().strip_prefix(ROW)?.strip_suffix(')')?.parse().ok()?;
    let (t, at) = SHOWN.with(|s| s.borrow().get(k).cloned())?;
    crate::expand::note_used(&t.page);
    let mut s = if at == DECLARATION { declaration(&t) } else if t.laws[at].axiom { axiom(row, &t, at) } else { asked(row, &t, at) };
    // 公理から外すのは ⚙ で
    if t.laws.get(at).is_some_and(|l| !l.axiom) {
        s.actions.push(Action { label: "この行も公理にする".into(), what: Act::Set("law".into(), "axiom".into()) });
    }
    crate::expand::set_kind(s.kind.clone());
    Some(s)
}

/// 式の無い宣言 $\star:A\times A\to A$ の行の番号
pub(crate) const DECLARATION: usize = usize::MAX;

fn declaration(t: &Theory) -> Scene {
    let mut s = Scene::new(format!("演算 {} の宣言（公理の行 {} つで決めます）", t.sign, t.laws.iter().filter(|l| l.axiom).count()));
    s.note("値は決まらないので、公理を満たす小さい表（台の代わりに、元 1〜6 個の集合）で調べます");
    s
}

/// 公理の行。初めの公理なら、小さい表の個数と図（公理を足しても、出る行が変わらない）
fn axiom(row: &Row, t: &Theory, at: usize) -> Scene {
    let law = &t.laws[at];
    let names: Vec<&str> = law.equations.iter().filter_map(|e| t.called(e)).collect();
    let number = t.laws[..=at].iter().filter(|l| l.axiom).count();
    let name = if names.len() == law.equations.len() { format!("（{}）", names.join("・")) } else { String::new() };
    let mut s = Scene::new(format!("公理 {number}: 演算 {}{name}", t.sign));
    if number > 1 {
        return s;
    }
    let axioms = t.axioms();
    let one = row.settings.text("size").and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (2..=COUNTED).contains(n));
    let mut found: Vec<(usize, Vec<Model>, Search)> = Vec::new();
    for n in 1..=COUNTED {
        let (m, done) = models::all(n, t.consts.len(), &axioms, WORK);
        let cut = done == Search::Cut;
        found.push((n, m, done));
        if cut {
            break;
        }
    }
    let told: Vec<String> = found.iter().map(|(n, m, done)| if *done == Search::Done { format!("元 {n} 個なら {} 通り", m.len()) } else { format!("元 {n} 個は多すぎて数え切れない（{} 通りより多い）", m.len()) }).collect();
    s.note(format!("公理 {} つを全部満たす表の数（元の名前だけが違う表は、1 つに数える）: {}", t.laws.iter().filter(|l| l.axiom).count(), told.join("、")));
    if row.draw && row.settings.text("draw") != Some("none") {
        let shown: Vec<&(usize, Vec<Model>, Search)> = found.iter().filter(|f| one.map_or(f.0 > 1, |n| n == f.0)).collect();
        gallery(&mut s, t, &shown, if one.is_some() { 24 } else { 6 });
    }
    s
}

/// 表を並べる: 大きさごとに段を分け、1 段に `most` 個まで（大きさを 1 つ選んだときは、6 個ずつ折り返す）
fn gallery(s: &mut Scene, t: &Theory, found: &[&(usize, Vec<Model>, Search)], most: usize) {
    const ACROSS: usize = 6;
    let wide = found.iter().map(|f| (f.0 + 1) * f.1.len().min(ACROSS)).max().unwrap_or(0).saturating_sub(1);
    if wide == 0 {
        return;
    }
    // 上の段から: 段の上の端の行・表
    let mut at = 0;
    let mut tables: Vec<(usize, usize, &Model)> = Vec::new();
    let mut cut = false;
    for (n, list, _) in found.iter().copied().filter(|f| !f.1.is_empty()) {
        s.labels.push(Label { at: [-1.1, -(at as f64) - *n as f64 / 2.0, 0.0], text: format!("元 {n} 個"), role: Role::Aux });
        cut |= list.len() > most;
        for (k, m) in list.iter().take(most).enumerate() {
            tables.push((at + k / ACROSS * (n + 1), k % ACROSS * (n + 1), m));
        }
        at += list.len().min(most).div_ceil(ACROSS) * (n + 1) + 1;
    }
    let high = at.saturating_sub(2).max(1);
    let mut values = vec![f64::NAN; wide * high];
    let mut texts = vec![String::new(); wide * high];
    for (top, left, m) in &tables {
        let names = t.names(m);
        for (k, v) in m.op.iter().enumerate() {
            // 升目は下の行から
            let c = (high - 1 - (top + k / m.n)) * wide + left + k % m.n;
            values[c] = f64::from(*v);
            texts[c] = names[*v as usize].clone();
        }
    }
    let place = Place { corner: [0.5, 0.5 - high as f64], ..Place::matrix([0, 0], high, wide) };
    let paint = Paint::new(values.iter().copied(), Color::Class);
    let mut b = board(&values, &place, &paint, texts, true);
    b.index = None;
    if let Paint::Class(seen) = &paint {
        let biggest = tables.iter().map(|t| t.2).max_by_key(|m| m.n);
        b.raster.labels = seen.iter().map(|v| biggest.and_then(|m| t.names(m).get(*v as usize).cloned()).unwrap_or_default()).collect();
    }
    s.cells = Some(b);
    let first = if t.consts.is_empty() { "p, q, r, s".to_string() } else { format!("{}, p, q, r", crate::expand::screen_name(&t.consts[0])) };
    s.note(format!("絵の四角 1 つが、a {} b の表 1 つ（行と列は {first} の順）{}", t.sign, if cut { format!("。多い所は初めの {most} 個だけ（⚙ で台の大きさを選ぶと、もっと並びます）") } else { String::new() }));
    let (w, h) = (wide as f64, high as f64);
    s.actions.push(Action { label: "図に合わせて表示".into(), what: Act::Zoom([w / 2.0 - 0.8, -h / 2.0, 0.0, (w / 2.0 + 1.6).max(h / 2.0 + 0.8)]) });
}

/// 聞いた文の行
fn asked(row: &Row, t: &Theory, at: usize) -> Scene {
    let law = &t.laws[at];
    let axioms = t.axioms();
    let count = t.laws.iter().filter(|l| l.axiom).count();
    // 小さい反例は、書きかえを試す前に（すぐ見つかる）
    for n in 1..=3 {
        for e in &law.equations {
            if let (Some((m, v)), _) = models::against(n, t.consts.len(), &axioms, e, WORK / 20) {
                return refuted(row, t, law, e, &m, &v);
            }
        }
    }
    // 書きかえで示せるか（どの等式も）
    let proofs: Option<Vec<Vec<Equation>>> = law.equations.iter().map(|e| rewriting::proved(t.consts.len(), &axioms, e)).collect();
    if let Some(p) = proofs {
        let mut s = Scene::new("公理から出る（真）");
        let own = ["a", "b", "c", "d", "f", "g"].map(String::from);
        // 聞いた等式そのものは、途中の等式に数えない
        let alike = |a: &Equation, b: &Equation| {
            let (l, r) = (t.equation(a, &own), format!("{} = {}", t.text(&a.right, &own), t.text(&a.left, &own)));
            [l, r].contains(&t.equation(b, &own))
        };
        let mut steps: Vec<String> = Vec::new();
        for e in p.concat().into_iter().filter(|e| !law.equations.iter().any(|g| alike(e, g))) {
            let text = t.equation(&e, &own);
            if !steps.contains(&text) && e.left.size() + e.right.size() <= 14 {
                steps.push(text);
            }
        }
        steps.truncate(5);
        s.note(if steps.is_empty() { format!("公理 {count} つの等式を組み合わせた書きかえで、左右が同じ式になります") } else { format!("公理 {count} つの等式の書きかえで示しました。途中で使う、公理から出る等式: {}", steps.join("、")) });
        return s;
    }
    // 公理を満たして、成り立たない表
    let mut upto = 0;
    let mut whole = true;
    for n in 1..=SOUGHT {
        for e in &law.equations {
            let (found, done) = models::against(n, t.consts.len(), &axioms, e, WORK);
            if let Some((m, v)) = found {
                return refuted(row, t, law, e, &m, &v);
            }
            whole &= done == Search::Done;
        }
        if !whole {
            break;
        }
        upto = n;
    }
    let mut s = Scene::new(format!("大きさ {upto} までの表では成り立つ（公理から出るとは言えない）"));
    s.note(format!("公理 {count} つを満たす、元が {upto} 個までの表には、反例がありません。等式の書きかえでも示せなかったので、公理から出るかどうかは決まりません"));
    s
}

/// 反例の表
fn refuted(row: &Row, t: &Theory, law: &Law, e: &Equation, m: &Model, v: &[u8]) -> Scene {
    let names = t.names(m);
    let mut s = Scene::new("公理からは出ません（偽）");
    // 式に出る文字だけ
    fn uses(t: &Tree, v: usize) -> bool {
        match t {
            Tree::Var(w) => *w == v,
            Tree::Const(_) => false,
            Tree::Op(l, r) => uses(l, v) || uses(r, v),
            Tree::Inv(t) => uses(t, v),
        }
    }
    let put: Vec<String> = (0..e.vars).filter(|k| uses(&e.left, *k) || uses(&e.right, *k)).map(|k| format!("{} = {}", crate::expand::screen_name(&law.letters[k]), names[v[k] as usize])).collect();
    let value = |x: &Tree| names[m.value(x, v) as usize].clone();
    s.note(format!("公理を全部満たすのに、この文が成り立たない表（元 {} 個）。{}: 左 {} = {}、右 {} = {}", m.n, put.join(", "), t.text(&e.left, &law.letters), value(&e.left), t.text(&e.right, &law.letters), value(&e.right)));
    if !m.inv.is_empty() {
        s.note(format!("この表の逆元: {}", (0..m.n).map(|a| format!("{}⁻¹ = {}", names[a], names[m.inv[a] as usize])).collect::<Vec<_>>().join("、")));
    }
    if row.draw && row.settings.text("draw") != Some("none") {
        // 左辺・右辺の、いちばん外の升
        let cell = |x: &Tree| if let Tree::Op(l, r) = x { Some([u32::from(m.value(l, v)), u32::from(m.value(r, v))]) } else { None };
        let marks: Vec<[u32; 2]> = [&e.left, &e.right].into_iter().filter_map(cell).collect();
        draw::small_table(&mut s, &names, &t.sign, &m.op, &marks);
        s.note(format!("絵は a {} b の表（a は左の見出し、b は上の見出し）。囲んだ升が、左と右の値", t.sign));
    }
    s
}
