//! 式を書かずに、公理だけで決めた演算（文書 43 の OP6）: $(a\star b)\star c=a\star(b\star c)$・$a\star e=a$・$a\star a^{-1}=e$ の行。
//! 文の形（∀a∈G・∃e∈G・⇒ と、2 つ以上の演算）を読むのは [`super::axiom_rows`]。
//!
//! - 演算の決まりの行（$x\star y=\dots$）が無い記号の行を集める。1 つの行に一緒に出る記号（環の和と積・束の 2 つ）は、1 つの集まりにする
//! - **公理か、聞いている文か**: 初めの行・新しい記号や定数や $^{-1}$ が初めて出る行・2 つの演算が初めて一緒に出る行と、∃ で単位元か逆元を決める行は公理。
//!   演算が 2 つ以上の集まりでは、結合・分配・吸収の行と、2 つをつなぐ行より前の交換の行も公理。ほかは、公理から出るかを聞いている文。⚙ と、聞いている文の下のボタンで替えられる（画面が、行の頭に `@law(axiom)`・`@law(ask)` を付けて送る）
//! - 式の無い宣言 $\star:A\times A\to A$ の行があってもよい
//! - 初めの公理の行に、公理を満たす小さい表の個数と図（[`models`]）
//! - 聞いた文には、公理を満たして成り立たない表があれば、それを付けて「偽」。等式の書きかえ（[`rewriting`]）で示せたときだけ「真」。
//!   どちらでもなければ、何個までの表では成り立つかだけを言う

use std::cell::RefCell;
use std::rc::Rc;

use super::axiom_rows::{self, Asked, Face, Sign, Words};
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

/// 公理か聞いた文の行 1 つ
#[derive(Debug, Clone)]
struct Law {
    /// 印を外した行の文
    text: String,
    /// 公理としての等式（公理にできない形なら None）
    equations: Option<Vec<Equation>>,
    /// 聞いた文として
    asked: Vec<Asked>,
    axiom: bool,
}

/// 一緒に使う演算の、公理と聞いた文
#[derive(Debug, Clone)]
pub(crate) struct Theory {
    words: Words,
    laws: Vec<Law>,
}

thread_local! {
    /// 印の行 `@operationlaw(番号)` の中身
    static SHOWN: RefCell<Vec<(Rc<Theory>, usize, String)>> = const { RefCell::new(Vec::new()) };
    /// 一覧の、公理だけの演算の全部（画面が行の名前に使う字）
    static PAGES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 印の行の名前
const ROW: &str = "@operationlaw(";

pub(crate) fn clear() {
    SHOWN.with(|s| s.borrow_mut().clear());
}

/// 一覧の公理の集まりの全部を覚える
pub(crate) fn listed(all: &[Rc<Theory>]) {
    PAGES.with(|p| *p.borrow_mut() = all.iter().flat_map(|t| t.words.signs.iter().map(|s| s.page.clone())).collect());
}

/// 頭の印と、残りの文
pub(crate) fn unmarked(line: &str) -> (Option<bool>, &str) {
    let t = line.trim();
    let Some((word, rest)) = t.strip_prefix(MARK).and_then(|r| r.split_once(')')) else { return (None, t) };
    (Some(word == "axiom"), rest.trim())
}

/// 一覧の行から、演算 `signs` の公理の集まりを読む。`free`: まだ何も決めていない文字か、`carrier`: ∀a∈G の G を台と読んでよいか
pub(crate) fn collect(lines: &[&str], signs: Vec<Sign>, at: axiom_rows::At, free: &dyn Fn(&str) -> bool, carrier: &dyn Fn(&str) -> bool) -> Option<Theory> {
    let mut out = Theory { words: Words { signs, ..Words::default() }, laws: Vec::new() };
    let mut strong = false;
    // もう出てきた演算・一緒に出た 2 つの演算・単位元と逆元の決まった演算
    let (mut seen, mut pairs, mut units, mut inverses) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for l in lines {
        let (forced, text) = unmarked(l);
        if out.laws.iter().any(|x| x.text == text) {
            continue;
        }
        let before = out.words.clone();
        let Some(said) = axiom_rows::read(text, at, carrier, &mut out.words) else { continue };
        let mut signs: Vec<usize> = Vec::new();
        let mut inverse = false;
        said.form.each(&mut |l, r| {
            for t in [l, r] {
                visit(t, &mut |t| match t {
                    Tree::Op(k, ..) if !signs.contains(k) => signs.push(*k),
                    Tree::Inv(..) => inverse = true,
                    _ => {}
                });
            }
        });
        let known = said.free.iter().all(|v| free(&said.names[*v])) && (said.ops > 0 || inverse && !said.names.is_empty());
        let asked = axiom_rows::goals(&said).filter(|g| known && !g.is_empty());
        let mut words = out.words.clone();
        let equations = axiom_rows::laws(&said, &mut words);
        if asked.is_none() && (equations.is_none() || !known) {
            out.words = before;
            continue;
        }
        let list = equations.as_deref().unwrap_or(&[]);
        let news = |old: &[usize], of: &dyn Fn(&Equation) -> Option<usize>| list.iter().any(|e| of(e).is_some_and(|k| !old.contains(&k)));
        let (some, given) = (axiom_rows::exists(&said.form), axiom_rows::conditional(&said.form));
        let new = out.laws.is_empty()
            || if some {
                news(&units, &axiom_rows::unit_like) || news(&inverses, &axiom_rows::inverse_like)
            } else {
                !given && (out.words.consts.len() > before.consts.len() || out.words.unary.len() > before.unary.len() || signs.iter().any(|k| !seen.contains(k) || signs.iter().any(|j| !pairs.contains(&(*k, *j)))))
            };
        // x⋆y=y⋆x のような座標だけの短い式は、ほかに公理の行があるときだけ
        strong |= said.ops > 0 && !said.names.is_empty() && (said.most >= 3 || said.names.iter().any(|n| !crate::operations::coordinate(n)));
        // 演算が 2 つ以上の集まり（環・束）では、結合・分配・吸収の行は、いつも決まりのほう。交換は、2 つの演算をつなぐ行より前なら
        // （束の ⊔・⊓ と、環の和。分配の後の a⊙b=b⊙a は、公理から出るかを聞くほう）
        let linked = pairs.iter().any(|(j, k)| j != k);
        let named = || !list.is_empty() && list.iter().all(|e| out.called(e).is_some_and(|n| ["結合", "分配", "吸収"].iter().any(|w| n.ends_with(w)) || !linked && n.ends_with("交換")));
        let new = new || out.words.signs.len() > 1 && !given && named();
        let axiom = forced.unwrap_or(new) && equations.is_some();
        if axiom {
            out.words = words;
            units.extend(list.iter().filter_map(axiom_rows::unit_like));
            inverses.extend(list.iter().filter_map(axiom_rows::inverse_like));
        }
        pairs.extend(signs.iter().flat_map(|k| signs.iter().map(move |j| (*k, *j))));
        seen.extend(signs);
        out.laws.push(Law { text: text.to_string(), equations, asked: asked.unwrap_or_default(), axiom });
    }
    strong.then_some(out)
}

/// 項の、どの部分項にも
fn visit(t: &Tree, f: &mut dyn FnMut(&Tree)) {
    f(t);
    match t {
        Tree::Var(_) | Tree::Const(_) => {}
        Tree::Op(_, l, r) => {
            visit(l, f);
            visit(r, f);
        }
        Tree::Inv(_, t) => visit(t, f),
    }
}

/// 定数でない項を並べた文字（図・途中の等式の変数）
const OWN: [&str; 6] = ["a", "b", "c", "d", "f", "g"];

impl Theory {
    /// 演算 `page` の集まりか
    pub(crate) fn owns(&self, page: &str) -> bool {
        self.words.signs.iter().any(|s| s.page == page)
    }

    /// 行の番号（この集まりの行なら）
    pub(crate) fn index(&self, line: &str) -> Option<usize> {
        let (_, text) = unmarked(line);
        self.laws.iter().position(|l| l.text == text)
    }

    fn axioms(&self) -> Vec<Equation> {
        self.laws.iter().filter(|l| l.axiom).flat_map(|l| l.equations.clone().unwrap_or_default()).collect()
    }

    /// 使う記号の全部
    fn signs(&self) -> String {
        self.words.signs.iter().map(|s| s.shown.as_str()).collect::<Vec<_>>().join("・")
    }

    fn shape(&self) -> models::Shape {
        self.words.shape()
    }

    /// 項の、画面での文。`more`: 公理の定数の後ろに足した定数（聞いた文の頭の ∀ の文字）
    fn text(&self, t: &Tree, letters: &[String], more: &[String]) -> String {
        let small = |t: &Tree| {
            let s = self.text(t, letters, more);
            if matches!(t, Tree::Op(k, ..) if *k < self.words.signs.len()) { format!("({s})") } else { s }
        };
        let plain = |t: &Tree| self.text(t, letters, more);
        match t {
            Tree::Var(v) => letters.get(*v).map_or_else(|| format!("x{v}"), |n| crate::expand::screen_name(n)),
            Tree::Const(c) => crate::expand::screen_name(self.words.consts.get(*c).or_else(|| more.get(c - self.words.consts.len())).map_or("·", |n| n)),
            Tree::Op(k, l, r) => match self.words.signs.get(*k) {
                Some(s) => format!("{} {} {}", small(l), s.shown, small(r)),
                None => format!("{}({}, {})", crate::expand::screen_name(&self.words.made[k - self.words.signs.len()]), plain(l), plain(r)),
            },
            Tree::Inv(k, t) => match &self.words.unary[*k] {
                Face::Inverse => format!("{}⁻¹", if matches!(&**t, Tree::Inv(j, _) if self.words.unary[*j] != Face::Minus) { format!("({})", small(t)) } else { small(t) }),
                Face::Minus => if matches!(**t, Tree::Inv(..)) { format!("−({})", plain(t)) } else { format!("−{}", small(t)) },
                Face::Named(n) => format!("{}({})", crate::expand::screen_name(n), plain(t)),
            },
        }
    }

    fn equation(&self, (l, r): (&Tree, &Tree), letters: &[String], more: &[String]) -> String {
        format!("{} = {}", self.text(l, letters, more), self.text(r, letters, more))
    }

    /// 公理のよくある名前（演算が 2 つ以上なら、どの演算のことかも）
    fn called(&self, e: &Equation) -> Option<String> {
        use Tree::{Const, Inv, Op, Var};
        let of = |k: &usize, what: &str| if self.words.signs.len() > 1 { format!("{} の{what}", self.words.signs.get(*k).map_or("", |s| &s.shown)) } else { what.to_string() };
        if let [(l, r)] = &e.given[..] {
            // a⋆b = a⋆c ⇒ b = c
            let (Op(j, a, b), Op(k, c, d)) = (l, r) else { return None };
            let same = |p: &Tree, q: &Tree| (*p == e.left && *q == e.right) || (*p == e.right && *q == e.left);
            return match () {
                _ if j != k || !matches!((&e.left, &e.right), (Var(x), Var(y)) if x != y) => None,
                _ if a == c && matches!(**a, Var(_)) && same(b, d) => Some(of(j, "左からの簡約")),
                _ if b == d && matches!(**b, Var(_)) && same(a, c) => Some(of(j, "右からの簡約")),
                _ => None,
            };
        }
        if !e.given.is_empty() {
            return None;
        }
        let (l, r) = if e.left.size() >= e.right.size() { (&e.left, &e.right) } else { (&e.right, &e.left) };
        let vars = |t: &[&Tree]| t.iter().all(|t| matches!(t, Var(_)));
        // 分配は、和の側が大きい
        if let (Op(p, x, y), Op(m, a, s)) = (l, r) {
            if let (Op(j, a1, b), Op(k, a2, c), Op(q, b2, c2)) = (&**x, &**y, &**s) {
                if p != m && j == m && k == m && q == p && a == a1 && a == a2 && b == b2 && c == c2 && vars(&[a, b, c]) {
                    return Some(format!("{} の、{} への左からの分配", self.words.signs.get(*m)?.shown, self.words.signs.get(*p)?.shown));
                }
            }
            if let (Op(j, b, a1), Op(k, c, a2), Op(q, b2, c2)) = (&**x, &**y, &**a) {
                if p != m && j == m && k == m && q == p && s == a1 && s == a2 && b == b2 && c == c2 && vars(&[s, b, c]) {
                    return Some(format!("{} の、{} への右からの分配", self.words.signs.get(*m)?.shown, self.words.signs.get(*p)?.shown));
                }
            }
        }
        Some(match (l, r) {
            (Op(j, x, c), Op(k, a, y)) if j == k && vars(&[c, a]) && matches!((&**x, &**y), (Op(m, p, q), Op(n, s, t)) if m == j && n == j && vars(&[p, q, t]) && p == a && q == s && t == c) => of(j, "結合"),
            (Op(j, a, y), Op(k, x, c)) if j == k && vars(&[c, a]) && matches!((&**x, &**y), (Op(m, p, q), Op(n, s, t)) if m == j && n == j && vars(&[p, q, t]) && p == a && q == s && t == c) => of(j, "結合"),
            (Op(j, a, b), Op(k, c, d)) if j == k && a == d && b == c && a != b && vars(&[a, b]) => of(j, "交換"),
            (Op(k, a, c), Var(_)) if matches!(**c, Const(_)) && **a == *r => of(k, "右からの単位元"),
            (Op(k, c, a), Var(_)) if matches!(**c, Const(_)) && **a == *r => of(k, "左からの単位元"),
            (Op(k, a, b), Var(_)) if a == b && **a == *r => of(k, "べき等"),
            (Op(k, a, b), Const(_)) if matches!(&**b, Inv(_, x) if x == a) && vars(&[a]) => of(k, "右からの逆元"),
            (Op(k, a, b), Const(_)) if matches!(&**a, Inv(_, x) if x == b) && vars(&[b]) => of(k, "左からの逆元"),
            (Op(k, a, x), Var(_)) if **a == *r && matches!(&**x, Op(j, p, q) if j != k && (**p == *r) != (**q == *r) && vars(&[p, q])) => of(k, "吸収"),
            _ => return None,
        })
    }

    /// 表の元の名前: 定数の元は定数の名前、ほかは a, b, …（定数・公理の文字とぶつかってもよいよう、番号でなく字で）
    fn names(&self, m: &Model) -> Vec<String> {
        let mut out: Vec<String> = vec![String::new(); m.n];
        for (c, at) in self.words.consts.iter().zip(&m.consts) {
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

/// 行を印に替える。`page`: 式の無い宣言の行なら、その演算（画面が行の名前に使う字）
pub(crate) fn remember(t: &Rc<Theory>, k: usize, page: Option<String>) -> String {
    let page = page.or_else(|| t.words.signs.first().map(|s| s.page.clone())).unwrap_or_default();
    SHOWN.with(|s| {
        let mut s = s.borrow_mut();
        s.push((t.clone(), k, page));
        format!("{ROW}{})", s.len() - 1)
    })
}

/// 印の行の答え（印の行でなければ None）
pub(crate) fn row(row: &Row) -> Option<Scene> {
    let k: usize = row.source.trim().strip_prefix(ROW)?.strip_suffix(')')?.parse().ok()?;
    let (t, at, page) = SHOWN.with(|s| s.borrow().get(k).cloned())?;
    // 公理の行は、一覧のどの公理の集まりにも関わり得る（2 つの演算をつなぐ行が後から入る）ので、全部を使ったことにする。
    // 定義の行としても覚えると、画面が、行を足した・直したときに、ほかの公理の行と聞いた文を計算し直す
    PAGES.with(|p| p.borrow().iter().for_each(|n| crate::expand::note_used(n)));
    crate::expand::mark_def_line(&page, None);
    let mut s = if at == DECLARATION { declaration(&t) } else if t.laws[at].axiom { axiom(row, &t, at) } else { asked(row, &t, at) };
    // 公理から外すのは ⚙ で
    if t.laws.get(at).is_some_and(|l| !l.axiom && l.equations.is_some()) {
        s.actions.push(Action { label: "この行も公理にする".into(), what: Act::Set("law".into(), "axiom".into()) });
    }
    crate::expand::set_kind(s.kind.clone());
    Some(s)
}

/// 式の無い宣言 $\star:A\times A\to A$ の行の番号
pub(crate) const DECLARATION: usize = usize::MAX;

fn declaration(t: &Theory) -> Scene {
    let mut s = Scene::new(format!("演算 {} の宣言（公理の行 {} つで決めます）", t.signs(), t.laws.iter().filter(|l| l.axiom).count()));
    s.note("値は決まらないので、公理を満たす小さい表（台の代わりに、元 1〜6 個の集合）で調べます");
    s
}

/// 公理の行。初めの公理なら、小さい表の個数と図（公理を足しても、出る行が変わらない）
fn axiom(row: &Row, t: &Theory, at: usize) -> Scene {
    let law = &t.laws[at];
    let equations = law.equations.as_deref().unwrap_or(&[]);
    let mut names: Vec<String> = equations.iter().filter_map(|e| t.called(e)).collect();
    let named = names.len() == equations.len();
    // 両側の単位元・逆元は、1 つの名前に
    for what in ["単位元", "逆元"] {
        let at = |side: &str| names.iter().position(|n| n.ends_with(&format!("{side}からの{what}")));
        if let (Some(l), Some(_)) = (at("左"), at("右")) {
            names[l] = names[l].replace("左からの", "");
            names.retain(|n| !n.ends_with(&format!("右からの{what}")));
        }
    }
    let number = t.laws[..=at].iter().filter(|l| l.axiom).count();
    let name = if named { format!("（{}）", names.join("・")) } else { String::new() };
    let mut s = Scene::new(format!("公理 {number}: 演算 {}{name}", t.signs()));
    if number > 1 {
        return s;
    }
    let axioms = t.axioms();
    let one = row.settings.text("size").and_then(|v| v.trim().parse::<usize>().ok()).filter(|n| (2..=COUNTED).contains(n));
    let mut found: Vec<(usize, Vec<Model>, Search)> = Vec::new();
    for n in 1..=COUNTED {
        let (m, done) = models::all(n, t.shape(), &axioms, WORK);
        let cut = done == Search::Cut;
        found.push((n, m, done));
        if cut {
            break;
        }
    }
    let told: Vec<String> = found.iter().map(|(n, m, done)| if *done == Search::Done { format!("元 {n} 個なら {} 通り", m.len()) } else { format!("元 {n} 個は多すぎて数え切れない（{} 通りより多い）", m.len()) }).collect();
    s.note(format!("公理 {} つをすべて満たす表の数（元の名前だけが違う表は、1 つに数える）: {}", t.laws.iter().filter(|l| l.axiom).count(), told.join("、")));
    if row.draw && row.settings.text("draw") != Some("none") {
        let shown_op = drawn(row, t);
        let shown: Vec<&(usize, Vec<Model>, Search)> = found.iter().filter(|f| one.map_or(f.0 > 1, |n| n == f.0)).collect();
        gallery(&mut s, t, shown_op, &shown, if one.is_some() { 24 } else { 6 });
    }
    s
}

/// 絵にする演算の番号（⚙ の「図」の `times`・`or` なら 2 つ目）
fn drawn(row: &Row, t: &Theory) -> usize {
    usize::from(t.words.signs.len() > 1 && matches!(row.settings.text("draw"), Some("times" | "or")))
}

/// 表を並べる: 大きさごとに段を分け、1 段に `most` 個まで（大きさを 1 つ選んだときは、6 個ずつ折り返す）
fn gallery(s: &mut Scene, t: &Theory, op: usize, found: &[&(usize, Vec<Model>, Search)], most: usize) {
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
        for (k, v) in m.table(op).iter().enumerate() {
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
    let first = if t.words.consts.is_empty() { "p, q, r, s".to_string() } else { format!("{}, p, q, r", crate::expand::screen_name(&t.words.consts[0])) };
    s.note(format!("図の四角 1 つが、a {} b の表 1 つ（行と列は {first} の順）{}", t.words.signs[op].shown, if cut { format!("。多い所は初めの {most} 個だけ（⚙ で台の大きさを選ぶと、もっと並びます）") } else { String::new() }));
    let (w, h) = (wide as f64, high as f64);
    s.actions.push(Action { label: "図に合わせて表示".into(), what: Act::Zoom([w / 2.0 - 0.8, -h / 2.0, 0.0, (w / 2.0 + 1.6).max(h / 2.0 + 0.8)]) });
}

/// 聞いた文の行
fn asked(row: &Row, t: &Theory, at: usize) -> Scene {
    let law = &t.laws[at];
    let axioms = t.axioms();
    let count = t.laws.iter().filter(|l| l.axiom).count();
    let shape = t.shape();
    // 小さい反例は、書きかえを試す前に（すぐ見つかる）
    for n in 1..=3 {
        for g in &law.asked {
            if let (Some((m, v)), _) = models::against(n, shape, &axioms, &g.goal, WORK / 20) {
                return refuted(row, t, g, &m, &v);
            }
        }
    }
    // 書きかえで示せるか（どの文も）
    if let Some(p) = law.asked.iter().map(|g| rewriting::proved(shape, &axioms, &g.goal)).collect::<Option<Vec<_>>>() {
        let mut s = Scene::new("公理から出る（真）");
        let own = OWN.map(String::from);
        // 聞いた等式そのものは、途中の等式に数えない
        let alike = |a: &Equation, g: &Asked| {
            let told = |a: (&Tree, &Tree)| t.equation(a, &own, &g.names);
            g.goal.all.iter().any(|(l, r)| [told((&a.left, &a.right)), told((&a.right, &a.left))].contains(&told((l, r))))
        };
        let mut steps: Vec<String> = Vec::new();
        for ((list, _), g) in p.iter().zip(&law.asked) {
            for e in list.iter().filter(|e| !law.asked.iter().any(|g| alike(e, g))) {
                let text = t.equation((&e.left, &e.right), &own, &g.names);
                if !steps.contains(&text) && e.left.size() + e.right.size() <= 14 {
                    steps.push(text);
                }
            }
        }
        steps.truncate(5);
        s.note(if steps.is_empty() { format!("公理 {count} つの等式を組み合わせた書きかえで、左右が同じ式になります") } else { format!("公理 {count} つの等式の書きかえで示しました。途中で使う、公理から出る等式: {}", steps.join("、")) });
        // ∃ に入れた項
        let put: Vec<String> = p.iter().zip(&law.asked).flat_map(|((_, put), g)| put.iter().enumerate().map(|(k, x)| format!("{} = {}", crate::expand::screen_name(&g.names[g.goal.vars + k]), t.text(x, &own, &g.names))).collect::<Vec<_>>()).collect();
        if !put.is_empty() {
            s.note(format!("{} とおけば成り立ちます", put.join("、")));
        }
        return s;
    }
    // 公理を満たして、成り立たない表
    let mut upto = 0;
    let mut whole = true;
    for n in 1..=SOUGHT {
        for g in &law.asked {
            let (found, done) = models::against(n, shape, &axioms, &g.goal, WORK);
            if let Some((m, v)) = found {
                return refuted(row, t, g, &m, &v);
            }
            whole &= done == Search::Done;
        }
        if !whole {
            break;
        }
        upto = n;
    }
    if upto == 0 {
        let mut s = Scene::new("公理から出るかどうか、決められません");
        s.note(format!("公理 {count} つを満たす表が多すぎて、元 1 個の表も調べ切れませんでした"));
        return s;
    }
    let mut s = Scene::new(format!("大きさ {upto} までの表では成り立つ（公理から出るとは言えない）"));
    let given = axioms.iter().any(|e| !e.given.is_empty());
    s.note(format!("公理 {count} つを満たす、元が {upto} 個までの表には、反例がありません。等式の書きかえでも示せなかったので、公理から出るかどうかは決まりません{}", if given { "（「…ならば」の付いた公理は、書きかえには使っていません）" } else { "" }));
    s
}

/// 反例の表
fn refuted(row: &Row, t: &Theory, g: &Asked, m: &Model, v: &[u8]) -> Scene {
    let names = t.names(m);
    let mut s = Scene::new("公理からは出ません（偽）");
    let goal = &g.goal;
    let used = |k: usize| goal.all.iter().any(|(l, r)| l.uses(k) || r.uses(k)) || goal.given.iter().any(|e| e.left.uses(k) || e.right.uses(k));
    // 式に出る文字だけ
    let put: Vec<String> = (0..goal.vars).filter(|k| used(*k)).map(|k| format!("{} = {}", crate::expand::screen_name(&g.names[k]), names[v[k] as usize])).collect();
    let head = format!("公理をすべて満たすのに、この文が成り立たない表（元 {} 個）。", m.n);
    // 前提の等式が、その表で成り立つこと
    let given: Vec<String> = goal.given.iter().filter(|e| e.vars <= goal.vars && e.given.is_empty()).map(|e| format!("{} はどちらも {}", t.equation((&e.left, &e.right), &g.names, &[]), names[m.value(&e.left, v) as usize])).collect();
    let given = if given.is_empty() { String::new() } else { format!("{}。", given.join("、")) };
    let failing = goal.all.iter().find(|(l, r)| goal.rest.is_empty() && m.value(l, v) != m.value(r, v));
    if let Some((l, r)) = failing {
        let value = |x: &Tree| names[m.value(x, v) as usize].clone();
        s.note(format!("{head}{}: {given}左 {} = {}、右 {} = {}", put.join(", "), t.text(l, &g.names, &[]), value(l), t.text(r, &g.names, &[]), value(r)));
    } else {
        let mut quantified = String::new();
        for (k, every) in goal.rest.iter().enumerate() {
            quantified.push_str(&format!("{}{} ", if *every { "∀" } else { "∃" }, crate::expand::screen_name(&g.names[goal.vars + k])));
        }
        let body: Vec<String> = goal.all.iter().map(|(l, r)| t.equation((l, r), &g.names, &[])).collect();
        s.note(format!("{head}{}{given}「{quantified}{}」が成り立ちません", if put.is_empty() { String::new() } else { format!("{} のとき、", put.join(", ")) }, body.join(" かつ ")));
    }
    for (k, face) in t.words.unary.iter().enumerate() {
        let what = match face {
            Face::Inverse => "逆元".to_string(),
            Face::Minus => "−a".to_string(),
            Face::Named(n) => format!("{}(a)", crate::expand::screen_name(n)),
        };
        let one = |a: usize| {
            let v = &names[m.inv[k * m.n + a] as usize];
            match face {
                Face::Inverse => format!("{}⁻¹ = {v}", names[a]),
                Face::Minus => format!("−{} = {v}", names[a]),
                Face::Named(n) => format!("{}({}) = {v}", crate::expand::screen_name(n), names[a]),
            }
        };
        s.note(format!("この表の{what}: {}", (0..m.n).map(one).collect::<Vec<_>>().join("、")));
    }
    if row.draw && row.settings.text("draw") != Some("none") {
        // 左辺・右辺の、いちばん外の升。その演算の表を描く
        let top = |x: &Tree| if let Tree::Op(k, ..) = x { Some(*k).filter(|k| *k < t.words.signs.len()) } else { None };
        let op = match failing.and_then(|(l, r)| top(l).or(top(r))) {
            Some(k) if !matches!(row.settings.text("draw"), Some("times" | "or" | "plus" | "and")) => k,
            _ => drawn(row, t),
        };
        let cell = |x: &Tree| if let Tree::Op(k, l, r) = x { (*k == op).then(|| [u32::from(m.value(l, v)), u32::from(m.value(r, v))]) } else { None };
        let marks: Vec<[u32; 2]> = failing.iter().flat_map(|(l, r)| [cell(l), cell(r)]).flatten().collect();
        let sign = &t.words.signs[op].shown;
        draw::small_table(&mut s, &names, sign, m.table(op), &marks);
        s.note(format!("図は a {sign} b の表（a は左の見出し、b は上の見出し）{}", if marks.is_empty() { "" } else { "。囲んだ升が、左と右の値" }));
        // もう 1 つの演算の表は、文で
        for (k, x) in t.words.signs.iter().enumerate().filter(|(k, _)| *k != op) {
            let rows: Vec<String> = m.table(k).chunks(m.n).zip(&names).map(|(r, a)| format!("{a} の行 {}", r.iter().map(|v| names[*v as usize].as_str()).collect::<Vec<_>>().join(" "))).collect();
            s.note(format!("{} の表: {}", x.shown, rows.join("、")));
        }
    }
    s
}
