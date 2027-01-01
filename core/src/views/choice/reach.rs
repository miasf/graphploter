//! 任意の選び方（文書 28 の 2.3a）: 任意の元を使う式 E の値が動く範囲 $m \le E \le M$ と、端を取るか。$\sup_\zeta$・$\inf_\zeta$・$\max_\zeta$・$\min_\zeta$。
//!
//! 1. 任意の元を記号（`?c`・`?zeta.3`。利用者の書けない名前）に替えて式を展開する。同じ名前・同じ番号は同じ記号なので $c-c=0$、違う名前は別々に動く
//! 2. $\mathbf1_{\mathbb Q}(c)$ のように有理数かどうかを尋ねる所は、記号が「有理数のとき」「無理数のとき」に場合を分ける（どちらも区間に詰まっている。
//!    [`assumed`]。標本の小数では片方しか見えない）
//! 3. 元ごとの和に分かれれば、像（[`LineSet::map`]。端の開閉も分かる）を足す。1 か所にまとまる式 $|f(c)-f(d)|$ は、中の像をさらに写す
//! 4. 分けられない式・平面の点を使う式は、標本を取って山登りで広げる（「標本で確かめた範囲」と書く）

use std::cell::RefCell;
use std::rc::Rc;

use super::super::{Row, Shaped};
use super::place::{dist, Class, Piece, Place, Region};
use super::{clean, is_choice, num, plain, short, shown_name, tex_name, Choices, Role, Scene};
use crate::eval::{Params, Program};
use crate::expand::{add_note, Expander, Val};
use crate::line_set::{LineSet, Span};
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::scene::{Layer, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};
use fieldnum::rng::unit;

/// 「有理数のとき・無理数のとき」に分ける場合の数。これより多ければ、式を和の項に分けてから数える
const LEAVES: usize = 64;

// ---------------------------------------------------------------------------
// 記号
// ---------------------------------------------------------------------------

/// 任意の元 1 つ（平面の点は、成分ごとの記号）
#[derive(Debug, Clone)]
struct Group {
    key: String,
    place: Rc<Place>,
    syms: Vec<String>,
}

/// 任意の計算の間の状態
#[derive(Debug, Clone, Default)]
struct Mode {
    /// 行の選び方が何でも、動かす名前（$\sup_\zeta$ の ζ）
    forced: Vec<String>,
    /// 選び方が任意の行の名前を、全部動かすか
    any: bool,
    /// 下付きに集合を書いた $\sup_{\zeta_k\in\dots}$ の、行の代わりの選び方
    instead: Vec<Rc<Choices>>,
    groups: Vec<Group>,
    /// 有理数（真）か無理数かの仮定
    class: Vec<(String, bool)>,
    /// 仮定の無いまま尋ねられた記号
    asked: Vec<String>,
    /// 途中で区切らずに最後まで計算するか（式の中の sup_ζ。途中の値を答えにしないため）
    whole: bool,
}

/// 時間で区切った計算の途中の印（行は「計算の途中」と出し、画面が続きを頼む）
const PAUSED: &str = "計算の途中です";

thread_local! {
    static MODE: RefCell<Option<Mode>> = const { RefCell::new(None) };
    /// 値を 1 つに決めて使った、任意の元の名前
    static HELD: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn forget() {
    HELD.with(|h| h.borrow_mut().clear());
}

/// 任意の計算の外に出て計算する（動く記号を使わない。使った任意の元の名前も数えない）
pub(super) fn still<T>(f: impl FnOnce() -> T) -> T {
    let mode = MODE.with(|m| m.borrow_mut().take());
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    let out = f();
    HELD.with(|h| *h.borrow_mut() = held);
    MODE.with(|m| *m.borrow_mut() = mode);
    out
}

fn with_mode<T>(m: Mode, f: impl FnOnce() -> T) -> (T, Mode) {
    let before = MODE.with(|c| c.borrow_mut().replace(m));
    let out = f();
    let m = MODE.with(|c| std::mem::replace(&mut *c.borrow_mut(), before));
    (out, m.unwrap_or_default())
}

/// 選んだ元の、任意の計算の間の記号（計算の外・動かさない名前なら `None`）
pub(super) fn symbol(x: &mut Expander, c: &Rc<Choices>, k: Option<i64>) -> Result<Option<Expr>, String> {
    let key = format!("?{}{}", c.name, k.map_or(String::new(), |k| format!(".{k}")));
    let expr = |g: &Group| if let [one] = g.syms.as_slice() { Expr::Var(one.clone()) } else { Expr::Tuple(g.syms.iter().cloned().map(Expr::Var).collect()) };
    enum Found {
        Fixed,
        Ready(Expr),
        New(Rc<Choices>, Vec<String>),
    }
    let found = MODE.with(|m| match &*m.borrow() {
        None => Found::Fixed,
        Some(m) if !(m.forced.contains(&c.name) || (m.any && c.arbitrary())) => Found::Fixed,
        Some(m) => match m.groups.iter().find(|g| g.key == key) {
            Some(g) => Found::Ready(expr(g)),
            None => Found::New(m.instead.iter().find(|i| i.name == c.name).unwrap_or(c).clone(), m.forced.clone()),
        },
    });
    let (c, forced) = match found {
        Found::Fixed => {
            if c.arbitrary() {
                HELD.with(|h| h.borrow_mut().push(c.name.clone()));
            }
            return Ok(None);
        }
        Found::Ready(e) => return Ok(Some(e)),
        Found::New(c, forced) => (c, forced),
    };
    // 選ぶ集合そのものは、記号にせずに計算する。ほかの任意の元で変わる集合は、別々に動かないので扱えない
    let saved = MODE.with(|m| m.borrow_mut().take());
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    let place = c.place(x, k);
    let inside = HELD.with(|h| std::mem::replace(&mut *h.borrow_mut(), held));
    MODE.with(|m| *m.borrow_mut() = saved);
    let place = place?;
    if let Some(d) = inside.first() {
        return Err(format!("{} の選ぶ集合が、任意の {} で変わるので、範囲はまだ計算できません", shown_name(&c.name), shown_name(d)));
    }
    if forced.len() > 1 && c.uses_any(&forced) {
        return Err(format!("{} の選ぶ集合が、一緒に動かす名前で変わるので、範囲はまだ計算できません", shown_name(&c.name)));
    }
    Ok(Some(register(key, place)))
}

fn register(key: String, place: Place) -> Expr {
    let d = place.dims();
    let syms: Vec<String> = if d == 1 { vec![key.clone()] } else { (0..d).map(|i| format!("{key}:{i}")).collect() };
    let g = Group { key, place: Rc::new(place), syms };
    let e = if d == 1 { Expr::Var(g.syms[0].clone()) } else { Expr::Tuple(g.syms.iter().cloned().map(Expr::Var).collect()) };
    MODE.with(|m| {
        if let Some(m) = m.borrow_mut().as_mut() {
            m.groups.push(g);
        }
    });
    e
}

impl Choices {
    fn uses_any(&self, names: &[String]) -> bool {
        let mut vars = Vec::new();
        Formula::Set(self.set.clone()).collect_vars(&mut vars);
        names.iter().any(|n| *n != self.name && vars.contains(n))
    }
}

fn symbols(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.retain(|n| n.starts_with('?'));
    v
}

/// 記号を含む（展開した）式 `e` が有理数か、仮定から答える（[`crate::belongs::rational`] から）。記号が無ければ `None`
pub(crate) fn assumed(e: &Expr) -> Option<Result<bool, String>> {
    let active = MODE.with(|m| m.borrow().is_some());
    let syms = if active { symbols(e) } else { Vec::new() };
    if syms.is_empty() {
        return None;
    }
    let class = |s: &str| -> bool {
        MODE.with(|m| {
            let mut m = m.borrow_mut();
            let Some(m) = m.as_mut() else { return true };
            if let Some(Place::Line { class, .. }) = m.groups.iter().find(|g| g.syms.iter().any(|n| n == s)).map(|g| &*g.place) {
                match class {
                    Class::Rational | Class::Whole => return true,
                    Class::Irrational => return false,
                    Class::All => {}
                }
            }
            if let Some(c) = m.class.iter().find(|c| c.0 == s) {
                return c.1;
            }
            if !m.asked.iter().any(|a| a == s) {
                m.asked.push(s.into());
            }
            true
        })
    };
    if let Expr::Var(s) = e {
        return Some(Ok(class(s)));
    }
    let known: Vec<bool> = syms.iter().map(|s| class(s)).collect();
    // 有理数どうしの四則・整数乗は有理数
    fn field(e: &Expr) -> bool {
        match e {
            Expr::Var(v) => v.starts_with('?'),
            Expr::Num(_) => super::rational(e) == Ok(true),
            Expr::Neg(a) => field(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, a, b) => field(a) && field(b),
            Expr::Bin(BinOp::Pow, a, b) => field(a) && matches!(**b, Expr::Num(v) if v.fract() == 0.0),
            _ => false,
        }
    }
    if known.iter().all(|c| *c) && field(e) {
        return Some(Ok(true));
    }
    // 有理数を掛けて足しただけなら、無理数のまま（a s + b、a ≠ 0）
    if let [s] = syms.as_slice() {
        let slope = crate::diff::diff(e, s).ok().filter(|d| symbols(d).is_empty());
        let rest = e.substitute(&|v| (v == s).then_some(num(0.0)));
        if let Some(a) = slope {
            let zero = crate::expand::numbers(std::slice::from_ref(&a), &crate::expand::sliders()).is_none_or(|v| v[0] == 0.0);
            if !zero && super::rational(&a) == Ok(true) && super::rational(&rest) == Ok(true) {
                return Some(Ok(known[0]));
            }
        }
    }
    Some(Err("任意の元を使ったこの式が有理数かどうかは、式の形からは決められません".into()))
}

// ---------------------------------------------------------------------------
// 範囲
// ---------------------------------------------------------------------------

/// 任意の選び方で、式の値が動く範囲
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Reach {
    pub lo: f64,
    pub hi: f64,
    /// 端の値を取る選び方があるか（決められなければ `None`）
    pub lo_in: Option<bool>,
    pub hi_in: Option<bool>,
    /// 式の形から求めた範囲か。偽なら、標本で確かめた範囲
    pub proven: bool,
    /// 取る値の全部（すき間があるときも分かる）。分からなければ空
    pub spans: Vec<Span>,
}

impl Reach {
    /// どの選び方でも同じ値か
    pub fn single(&self) -> bool {
        self.lo == self.hi
    }

    /// $m\le E\le M$・$E=v$ の LaTeX
    pub fn tex(&self, e: &str) -> String {
        if self.single() {
            return format!("{e}={}\\ \\text{{（どの選び方でも）}}", tex_number(self.lo));
        }
        let sign = |inside: Option<bool>| if inside == Some(false) { "<" } else { "\\le " };
        let left = if self.lo.is_infinite() { "-\\infty<".to_string() } else { format!("{}{}", tex_number(self.lo), sign(self.lo_in)) };
        let right = if self.hi.is_infinite() { "<\\infty".to_string() } else { format!("{}{}", sign(self.hi_in), tex_number(self.hi)) };
        format!("{left}{e}{right}")
    }

    /// 根拠と、端・すき間の 1 行ずつ
    pub fn notes(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.proven {
            out.push("標本で確かめた範囲です（証明ではありません）".into());
        }
        if !self.single() && ((self.lo_in.is_none() && self.lo.is_finite()) || (self.hi_in.is_none() && self.hi.is_finite())) {
            let side = match (self.lo_in.is_none(), self.hi_in.is_none()) {
                (true, true) => "両端",
                (true, false) => "下の端",
                _ => "上の端",
            };
            out.push(format!("{side}の値をちょうど取る選び方があるかは、確かめられていません"));
        }
        if self.spans.len() > 1 {
            let text = |s: &Span| if s.is_point() { format!("{{{}}}", short(s.lo)) } else { format!("{}{}, {}{}", if s.lo_open { '(' } else { '[' }, short(s.lo), short(s.hi), if s.hi_open { ')' } else { ']' }) };
            let shown: Vec<String> = self.spans.iter().take(6).map(text).collect();
            out.push(format!("取る値は {}{}", shown.join(" ∪ "), if self.spans.len() > 6 { " ∪ …" } else { "" }));
        }
        out
    }
}

fn tex_number(v: f64) -> String {
    let near = plain(v);
    let s = if near.len() <= 9 { near } else { short(v) };
    match s.split_once('e') {
        Some((m, e)) => format!("{m}\\cdot10^{{{e}}}"),
        None => s,
    }
}

/// 値の集合（計算の途中の形）
#[derive(Debug, Clone)]
struct Img {
    set: LineSet,
    /// 端を取るかが、端の開閉のとおりか（偽なら分からない）
    sure: (bool, bool),
}

impl Img {
    fn point(v: f64) -> Img {
        Img { set: LineSet { spans: vec![Span::point(v)], complete: true }, sure: (true, true) }
    }

    fn ends(&self) -> Option<(f64, f64, bool, bool)> {
        let (a, b) = (self.set.spans.first()?, self.set.spans.last()?);
        Some((a.lo, b.hi, a.lo_open, b.hi_open))
    }

    fn reach(&self) -> Option<Reach> {
        let (lo, hi, a, b) = self.ends()?;
        let inside = |open: bool, sure: bool| sure.then_some(!open);
        // 丸めの差だけの幅は、1 つの値
        let (lo, hi) = (tidy(lo), tidy(hi));
        Some(Reach { lo, hi, lo_in: inside(a, self.sure.0), hi_in: inside(b, self.sure.1), proven: self.set.complete, spans: self.set.spans.clone() })
    }

    fn join(self, o: Img) -> Img {
        let (Some(p), Some(q)) = (self.ends(), o.ends()) else { return if self.set.spans.is_empty() { o } else { self } };
        // 端の値が同じなら、取ると分かっているほう
        let pick = |v: f64, w: f64, less: bool, (va, sa): (bool, bool), (vb, sb): (bool, bool)| {
            if v == w { if (!va && sa) || (!vb && sb) { true } else { sa && sb } } else if (v < w) == less { sa } else { sb }
        };
        let sure = (pick(p.0, q.0, true, (p.2, self.sure.0), (q.2, o.sure.0)), pick(p.1, q.1, false, (p.3, self.sure.1), (q.3, o.sure.1)));
        Img { set: self.set.union(&o.set), sure }
    }

    /// 別々に動く 2 つの値の計算
    fn with(&self, o: &Img, f: &dyn Fn(&Span, &Span) -> Option<Span>) -> Option<Img> {
        let mut spans = Vec::new();
        let hull = |i: &Img| i.ends().map(|(a, b, p, q)| vec![Span { lo: a, hi: b, lo_open: p, hi_open: q }]);
        let many = self.set.spans.len() * o.set.spans.len() > 400;
        let (a, b) = if many { (hull(self)?, hull(o)?) } else { (self.set.spans.clone(), o.set.spans.clone()) };
        for p in &a {
            for q in &b {
                spans.push(f(p, q)?);
            }
        }
        let set = LineSet::of(spans, &|v| 1e-13 * v.abs());
        let sure = (self.sure.0 && self.sure.1 && o.sure.0 && o.sure.1, self.sure.0 && self.sure.1 && o.sure.0 && o.sure.1);
        Some(Img { set: LineSet { complete: self.set.complete && o.set.complete, ..set }, sure })
    }

    fn plus(&self, o: &Img) -> Option<Img> {
        let out = self.with(o, &|p, q| Some(Span { lo: p.lo + q.lo, hi: p.hi + q.hi, lo_open: p.lo_open || q.lo_open, hi_open: p.hi_open || q.hi_open }))?;
        Some(Img { sure: (self.sure.0 && o.sure.0, self.sure.1 && o.sure.1), ..out })
    }

    fn times(&self, o: &Img) -> Option<Img> {
        self.with(o, &|p, q| {
            // 0 を取る側があれば、積は 0 を取る
            let zero = p.contains(0.0) || q.contains(0.0);
            let corner = |(a, ao): (f64, bool), (b, bo): (f64, bool)| {
                let v = if a == 0.0 || b == 0.0 { 0.0 } else { a * b };
                (v, if v == 0.0 { !zero } else { ao || bo })
            };
            let (pl, ph, ql, qh) = ((p.lo, p.lo_open), (p.hi, p.hi_open), (q.lo, q.lo_open), (q.hi, q.hi_open));
            // 0 × ∞ の角は、決められない
            if [pl, ph].iter().any(|a| [ql, qh].iter().any(|b| (a.0 == 0.0 && b.0.is_infinite()) || (a.0.is_infinite() && b.0 == 0.0))) {
                return None;
            }
            let c = [corner(pl, ql), corner(pl, qh), corner(ph, ql), corner(ph, qh)];
            let lo = c.iter().map(|c| c.0).fold(f64::INFINITY, f64::min);
            let hi = c.iter().map(|c| c.0).fold(f64::NEG_INFINITY, f64::max);
            let open = |v: f64| c.iter().filter(|c| c.0 == v).all(|c| c.1);
            Some(Span { lo, hi, lo_open: open(lo), hi_open: open(hi) })
        })
    }
}

/// 和の丸め（12 桁より下）を取る
fn tidy(v: f64) -> f64 {
    if !v.is_finite() || v == 0.0 {
        return v;
    }
    let c = clean(v);
    if (c - v).abs() <= 1e-13 * v.abs() { c } else { v }
}

struct Solver<'a> {
    mode: &'a Mode,
    params: &'a Params,
}

impl Solver<'_> {
    fn groups(&self, e: &Expr) -> Vec<usize> {
        let syms = symbols(e);
        (0..self.mode.groups.len()).filter(|&g| self.mode.groups[g].syms.iter().any(|s| syms.contains(s))).collect()
    }

    fn assumption(&self, s: &str) -> Option<bool> {
        self.mode.class.iter().find(|c| c.0 == s).map(|c| c.1)
    }

    /// 式の像。分けられなければ `None`（標本へ）
    fn image(&self, e: &Expr) -> Option<Img> {
        let groups = self.groups(e);
        match groups.as_slice() {
            [] => {
                let v = value(e, self.params)?;
                return Some(Img::point(v));
            }
            [g] => {
                let g = &self.mode.groups[*g];
                match &*g.place {
                    Place::Line { pieces, class, complete } => {
                        let mut out = self.on_line(e, &g.syms[0], pieces, *class)?;
                        out.set.complete &= *complete;
                        return Some(out);
                    }
                    Place::Points(items) => {
                        let mut out: Option<Img> = None;
                        for p in items {
                            let v = value(&e.substitute(&|n| g.syms.iter().position(|s| s == n).map(|k| p[k].1.clone())), self.params)?;
                            out = Some(match out {
                                Some(o) => o.join(Img::point(v)),
                                None => Img::point(v),
                            });
                        }
                        return out;
                    }
                    Place::Space(_) => return None,
                }
            }
            _ => {}
        }
        // 和の項を、同じ元を使うものどうしにまとめる
        let mut terms = Vec::new();
        flatten(e, false, &mut terms);
        let mut parts: Vec<(Vec<usize>, Expr)> = Vec::new();
        for t in terms {
            let mut g = self.groups(&t);
            let mut sum = t;
            // 重なるかたまりは 1 つに
            let mut k = 0;
            while k < parts.len() {
                if parts[k].0.iter().any(|a| g.contains(a)) || (g.is_empty() && parts[k].0.is_empty()) {
                    let (h, s) = parts.swap_remove(k);
                    g.extend(h);
                    sum = Expr::Bin(BinOp::Add, Box::new(s), Box::new(sum));
                } else {
                    k += 1;
                }
            }
            parts.push((g, sum));
        }
        if parts.len() > 1 {
            return parts.iter().try_fold(Img::point(0.0), |a, p| a.plus(&self.image(&p.1)?));
        }
        // 1 か所にまとまる式: 中の像を写す
        match e {
            Expr::Bin(BinOp::Mul, a, b) if self.apart(a, b) => return self.image(a)?.times(&self.image(b)?),
            Expr::Bin(BinOp::Div, a, b) if self.apart(a, b) => {
                let one = self.mapped(b, &|u| Expr::Bin(BinOp::Div, Box::new(num(1.0)), Box::new(u)))?;
                return self.image(a)?.times(&one);
            }
            _ => {}
        }
        match e {
            Expr::Neg(a) => self.mapped(a, &|u| Expr::Neg(Box::new(u))),
            Expr::Bin(op, a, b) => match (self.groups(a).is_empty(), self.groups(b).is_empty()) {
                (true, false) => self.mapped(b, &|u| Expr::Bin(*op, a.clone(), Box::new(u))),
                (false, true) => self.mapped(a, &|u| Expr::Bin(*op, Box::new(u), b.clone())),
                _ => None,
            },
            Expr::Call(f, args) => {
                let moving: Vec<usize> = (0..args.len()).filter(|&k| !self.groups(&args[k]).is_empty()).collect();
                let [k] = moving.as_slice() else { return None };
                self.mapped(&args[*k], &|u| {
                    let mut args = args.clone();
                    args[*k] = u;
                    Expr::Call(*f, args)
                })
            }
            _ => None,
        }
    }

    fn apart(&self, a: &Expr, b: &Expr) -> bool {
        let (p, q) = (self.groups(a), self.groups(b));
        !p.is_empty() && !q.is_empty() && !p.iter().any(|g| q.contains(g))
    }

    fn mapped(&self, inner: &Expr, f: &dyn Fn(Expr) -> Expr) -> Option<Img> {
        let i = self.image(inner)?;
        let set = i.set.map(&f(Expr::Var("?u".into())), "?u", self.params);
        let sure = i.sure.0 && i.sure.1;
        (!set.spans.is_empty()).then_some(Img { set, sure: (sure, sure) })
    }

    /// 範囲の点での値が、数の大きさの限りを超えるか
    fn bursts(&self, e: &Expr, var: &str, on: &LineSet) -> bool {
        const N: usize = 256;
        let Ok(prog) = Program::compile_with(e, &[var], self.params) else { return false };
        on.spans.iter().filter(|s| s.lo.is_finite() && s.hi.is_finite()).any(|s| {
            let ts: Vec<f64> = (0..=N).map(|k| s.lo + (s.hi - s.lo) * k as f64 / N as f64).filter(|t| s.contains(*t)).collect();
            let mut out = vec![0.0; ts.len()];
            prog.eval_batch_real(&[&ts], &mut out);
            out.iter().any(|v| v.is_infinite())
        })
    }

    /// 数直線の元 1 つの式
    fn on_line(&self, e: &Expr, var: &str, pieces: &[Piece], class: Class) -> Option<Img> {
        Program::compile_with(e, &[var], self.params).ok()?;
        let want = match (class, self.assumption(var)) {
            (Class::Rational, _) => Some(true),
            (Class::Irrational, _) => Some(false),
            (_, a) => a,
        };
        let points = |v: Vec<f64>| -> Option<Img> {
            let f = |t: f64| value(&e.substitute(&|n| (n == var).then_some(num(t))), self.params);
            v.into_iter().filter_map(f).map(Img::point).reduce(Img::join)
        };
        if class == Class::Whole {
            let (a, b) = (pieces.first()?.span.lo, pieces.last()?.span.hi);
            if !(b - a <= 1e5) {
                return None;
            }
            return points((a.ceil() as i64..=b.floor() as i64).map(|k| k as f64).filter(|k| pieces.iter().any(|p| p.span.contains(*k))).collect());
        }
        let whole = LineSet { spans: pieces.iter().map(|p| p.span).collect(), complete: true };
        let Some(want) = want else {
            let set = whole.map(e, var, self.params);
            // 調べ切れない所の値があふれていれば、見えている分だけの範囲にしない（標本の道が ±∞ と答える）
            if !set.complete && self.bursts(e, var, &whole) {
                return None;
            }
            return (!set.spans.is_empty()).then_some(Img { set, sure: (true, true) });
        };
        // 有理数だけ・無理数だけ: 入らない端を開く
        let fits = |e: &Expr| super::rational(e).ok().map(|r| r == want);
        let mut spans = Vec::new();
        let mut doubt = false;
        let mut held = Vec::new();
        for p in pieces {
            let mut s = p.span;
            for (e, v, open) in [(&p.lo, s.lo, s.lo_open), (&p.hi, s.hi, s.hi_open)] {
                if !open && fits(e) == Some(true) {
                    held.push(v);
                }
                doubt |= !open && fits(e).is_none();
            }
            if s.is_point() {
                if fits(&p.lo) == Some(true) {
                    spans.push(s);
                }
                continue;
            }
            s.lo_open |= fits(&p.lo) == Some(false);
            s.hi_open |= fits(&p.hi) == Some(false);
            spans.push(s);
        }
        if spans.is_empty() {
            return Some(Img { set: LineSet::empty(), sure: (true, true) });
        }
        if !e.uses_var(var) {
            return Some(Img::point(value(e, self.params)?));
        }
        let set = LineSet { spans, complete: true }.map(e, var, self.params);
        let (a, b) = (set.spans.first()?, set.spans.last()?);
        // 閉じた端の値を、入ると分かっている点で取るか（中の点で取るときは、その点が有理数かどうかまでは言わない）
        let f = Program::compile_with(e, &[var], self.params).ok()?;
        let at = |v: f64| {
            let mut out = [f64::NAN];
            f.eval_batch_real(&[&[v]], &mut out);
            out[0]
        };
        let taken = |v: f64| held.iter().any(|h| (at(*h) - v).abs() <= 1e-12 * v.abs().max(1.0));
        let constant = set.spans.len() == 1 && a.is_point();
        let sure = ((a.lo_open && !doubt) || constant || taken(a.lo), (b.hi_open && !doubt) || constant || taken(b.hi));
        Some(Img { sure, set })
    }

    /// 標本を取って、山登りで広げた範囲（証明ではない）
    fn sampled(&self, e: &Expr) -> Option<Reach> {
        let groups = self.groups(e);
        let names: Vec<&str> = groups.iter().flat_map(|&g| self.mode.groups[g].syms.iter().map(String::as_str)).collect();
        let prog = Program::compile_with(e, &names, self.params).ok()?;
        let at = |p: &[Vec<f64>]| {
            let cols: Vec<[f64; 1]> = p.iter().flatten().map(|v| [*v]).collect();
            let cols: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
            let mut out = [f64::NAN];
            prog.eval_batch_real(&cols, &mut out);
            out[0]
        };
        let places: Vec<&Place> = groups.iter().map(|&g| &*self.mode.groups[g].place).collect();
        let start = |i: u64| -> Vec<Vec<f64>> { places.iter().enumerate().map(|(d, p)| draw(p, i, d as i64)).collect() };
        let mut seen: Vec<(f64, Vec<Vec<f64>>)> = (0..3000).map(start).map(|p| (at(&p), p)).filter(|v| !v.0.is_nan()).collect();
        seen.sort_by(fieldnum::sorts::by_first);
        if seen.is_empty() {
            return None;
        }
        let widen = |sign: f64, starts: &[(f64, Vec<Vec<f64>>)]| -> f64 {
            starts.iter().map(|s| sign * self.hill(&places, &s.1, &|p| sign * at(p))).fold(f64::NEG_INFINITY, |m: f64, v| m.max(sign * v)) * sign
        };
        let n = seen.len();
        let (lo, hi) = (widen(-1.0, &seen[..n.min(5)]), widen(1.0, &seen[n.saturating_sub(5)..]));
        let far = |v: f64| if v.abs() > 1e14 { f64::INFINITY * v.signum() } else { tidy(v) };
        // 山登りの止まる所の、見分けられない幅
        let close = |v: f64| {
            let c = (v * 1e9).round() / 1e9;
            if (c - v).abs() < 1e-11 * v.abs().max(1.0) { c } else { v }
        };
        Some(Reach { lo: close(far(lo)), hi: close(far(hi)), lo_in: None, hi_in: None, proven: false, spans: Vec::new() })
    }

    /// 良くなる向きへ、歩幅を縮めながら動かす。戻り値は一番良い値
    fn hill(&self, places: &[&Place], from: &[Vec<f64>], score: &dyn Fn(&[Vec<f64>]) -> f64) -> f64 {
        let mut p = from.to_vec();
        let mut best = score(&p);
        let mut step = 0.25;
        let mut again = 0;
        while step > 1e-10 {
            let mut moved = false;
            for g in 0..p.len() {
                let size = match places[g].hull() {
                    Some((a, b)) if (b - a).is_finite() => b - a,
                    _ => p[g].iter().fold(1.0f64, |m, v| m.max(v.abs())),
                };
                let mut ways = directions(p[g].len());
                if let Place::Space(r) = places[g] {
                    if !r.thin() {
                        ways.extend(slides(&p[g], |q| {
                            let mut at = p.clone();
                            at[g] = q.to_vec();
                            score(&at)
                        }));
                    }
                }
                for d in ways {
                    let q: Vec<f64> = p[g].iter().zip(&d).map(|(v, d)| v + step * size * d).collect();
                    let q = match places[g] {
                        Place::Space(r) => r.settle(&q),
                        s => s.nearest(&q),
                    };
                    let Some(q) = q else { continue };
                    let before = std::mem::replace(&mut p[g], q);
                    let v = score(&p);
                    if v > best {
                        best = v;
                        moved = true;
                    } else {
                        p[g] = before;
                    }
                }
            }
            again += 1;
            // 縁に沿ってわずかずつ良くなり続けるときも、歩幅を縮める
            if !moved || again >= 24 {
                step *= 0.5;
                again = 0;
            } else if best > 1e15 {
                return best;
            }
        }
        best
    }
}

/// 曲がった縁に沿って登る向き: 良くなる向きに垂直な向きから、少しずつ（半分ずつ細かく）良くなる側へ傾けたもの。
/// 決まった 16 方向だけだと、縁の接線と良くなる向きの間に 1 つも入らない所で止まり、楕円の上の最大が 0.3 % 小さく出ていた
fn slides(p: &[f64], score: impl Fn(&[f64]) -> f64) -> Vec<Vec<f64>> {
    let n = p.len();
    if n < 2 {
        return Vec::new();
    }
    let slope: Vec<f64> = (0..n)
        .map(|k| {
            let h = 1e-6 * p[k].abs().max(1.0);
            let side = |s: f64| {
                let mut q = p.to_vec();
                q[k] += s * h;
                score(&q)
            };
            (side(1.0) - side(-1.0)) / (2.0 * h)
        })
        .collect();
    let long = |v: &[f64]| v.iter().map(|c| c * c).sum::<f64>().sqrt();
    let size = long(&slope);
    if !size.is_finite() || size == 0.0 {
        return Vec::new();
    }
    let up: Vec<f64> = slope.iter().map(|c| c / size).collect();
    let mut out = vec![up.clone()];
    let sides = if n == 2 { vec![vec![-up[1], up[0]], vec![up[1], -up[0]]] } else { directions(n) };
    for d in sides {
        // up に垂直な部分
        let along: f64 = d.iter().zip(&up).map(|(a, b)| a * b).sum();
        let side: Vec<f64> = d.iter().zip(&up).map(|(a, b)| a - along * b).collect();
        let len = long(&side);
        if len < 0.7 {
            continue;
        }
        let mut lift = 0.5;
        while lift > 1e-6 {
            let v: Vec<f64> = side.iter().zip(&up).map(|(s, u)| s / len + lift * u).collect();
            let l = long(&v);
            out.push(v.iter().map(|c| c / l).collect());
            lift *= 0.5;
        }
    }
    out
}

fn directions(d: usize) -> Vec<Vec<f64>> {
    match d {
        1 => vec![vec![1.0], vec![-1.0]],
        2 => (0..16).map(|k| (k as f64 * std::f64::consts::PI / 8.0).sin_cos()).map(|(s, c)| vec![c, s]).collect(),
        _ => {
            let mut out = Vec::new();
            for k in 0..27 {
                let v = [k % 3, k / 3 % 3, k / 9].map(|c| c as f64 - 1.0);
                if v != [0.0; 3] {
                    out.push(v.to_vec());
                }
            }
            out
        }
    }
}

/// 集合の中の、i 番目の標本
fn draw(p: &Place, i: u64, d: i64) -> Vec<f64> {
    let u = unit(0x5EED, d as u64 + 1, d, i, 0);
    match p {
        Place::Line { pieces, .. } => {
            let q = &pieces[(unit(0x5EED, d as u64 + 1, d, i, 1) * pieces.len() as f64) as usize % pieces.len()].span;
            // 初めの標本は端
            let u = match i { 0 => 0.0, 1 => 1.0, _ => u };
            let v = match (q.lo.is_finite(), q.hi.is_finite()) {
                (true, true) => q.lo + (q.hi - q.lo) * u,
                (true, false) => q.lo + u / (1.0 - u).max(1e-9),
                (false, true) => q.hi - u / (1.0 - u).max(1e-9),
                _ => ((u - 0.5) * 3.1).tan(),
            };
            p.nearest(&[v]).unwrap_or(vec![v])
        }
        Place::Points(items) => items[(u * items.len() as f64) as usize % items.len()].iter().map(|c| c.0).collect(),
        Place::Space(r) => r.samples[(u * r.samples.len() as f64) as usize % r.samples.len()].clone(),
    }
}

impl Region {
    /// 近くの点（曲線・曲面の上に戻すだけ。最も近い点とは限らない）
    pub(super) fn settle(&self, p: &[f64]) -> Option<Vec<f64>> {
        if !self.thin() {
            return self.contains(p).then(|| p.to_vec());
        }
        self.restore(p)
    }
}

/// 図形の中で、`score` がいちばん大きい点（標本から山登り）
pub(super) fn climb(r: &Region, score: &dyn Fn(&[f64]) -> f64) -> Vec<f64> {
    let mut starts: Vec<(f64, &Vec<f64>)> = r.samples.iter().map(|s| (score(s), s)).filter(|s| s.0.is_finite()).collect();
    starts.sort_by(fieldnum::sorts::by_first_down);
    let Some(first) = starts.first() else { return r.samples[0].clone() };
    let mut best = (first.0, first.1.clone());
    for (v, s) in starts.iter().take(5) {
        let (mut p, mut now, mut step) = ((*s).clone(), *v, 0.25 * dist(s, &r.samples[0]).max(1.0));
        while step > 1e-11 {
            let next = directions(r.dims).iter().filter_map(|d| r.settle(&p.iter().zip(d).map(|(v, d)| v + step * d).collect::<Vec<_>>())).map(|q| (score(&q), q)).filter(|q| q.0 > now).max_by(|a, b| a.0.total_cmp(&b.0));
            match next {
                Some((v, q)) if dist(&q, &p) < 1e6 => (now, p) = (v, q),
                _ => step *= 0.5,
            }
        }
        if now > best.0 {
            best = (now, p);
        }
    }
    best.1.iter().map(|v| (v * 1e10).round() / 1e10).collect::<Vec<_>>().as_slice().iter().zip(&best.1).map(|(c, v)| if (c - v).abs() < 1e-11 { *c } else { *v }).collect()
}

/// 数だけの式の値
fn value(e: &Expr, params: &Params) -> Option<f64> {
    let p = Program::compile_with(e, &[], params).ok()?;
    crate::expand::note_params(p.used_params());
    let mut out = [f64::NAN];
    p.eval_batch_real(&[], &mut out);
    (!out[0].is_nan()).then_some(out[0])
}

/// 和・差の項（符号つき）に分ける。数を掛けた和は配る
fn flatten(e: &Expr, minus: bool, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            flatten(a, minus, out);
            flatten(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            flatten(a, minus, out);
            flatten(b, !minus, out);
        }
        Expr::Neg(a) => flatten(a, !minus, out),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if symbols(b).is_empty() && matches!(**a, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) => {
            let mut inner = Vec::new();
            flatten(a, minus, &mut inner);
            out.extend(inner.into_iter().map(|t| Expr::Bin(*op, Box::new(t), b.clone())));
        }
        Expr::Bin(BinOp::Mul, a, b) if symbols(a).is_empty() && matches!(**b, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) => {
            let mut inner = Vec::new();
            flatten(b, minus, &mut inner);
            out.extend(inner.into_iter().map(|t| Expr::Bin(BinOp::Mul, a.clone(), Box::new(t))));
        }
        e => out.push(if minus { Expr::Neg(Box::new(e.clone())) } else { e.clone() }),
    }
}

/// 場合を分けて展開した式と、その場合の仮定
struct Leaf {
    e: Expr,
    mode: Mode,
}

/// 「有理数のとき・無理数のとき」を分けて展開する。場合が多すぎれば `None`
fn leaves(x: &Expander, e: &Expr, mode: Mode) -> Result<Option<Vec<Leaf>>, String> {
    let mut todo = vec![mode];
    let mut out: Vec<Leaf> = Vec::new();
    while let Some(m) = todo.pop() {
        let (found, mut m) = with_mode(Mode { asked: Vec::new(), ..m }, || x.beside().scalar(e));
        if let Some(s) = m.asked.first().cloned() {
            if out.len() + todo.len() + 2 > LEAVES {
                return Ok(None);
            }
            // 尋ねられた記号を、両方の場合に分ける（片方だけで誤りになっても、仮定してから確かめる）
            for b in [false, true] {
                let mut n = m.clone();
                n.class.push((s.clone(), b));
                todo.push(n);
            }
            continue;
        }
        m.asked.clear();
        out.push(Leaf { e: found?, mode: m });
    }
    Ok(Some(out))
}

fn free_names(e: &Expr, params: &Params) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().any(|n| !n.starts_with('?') && !params.contains_key(n))
}

/// 文字の残る式の最大で、式の形では決まらない誤りの頭（関数の定義なら、引数に数を入れてから計算し直す: $m(1)$）
pub(crate) const NEEDS_NUMBERS: &str = "座標を使う式の";
/// 決まっていない文字（座標など）が残る
const FREE: &str = "座標を使う式";

/// 式 `e` の、`mode` での範囲。動く元を使わなければ `None`
fn solve(x: &mut Expander, e: &Expr, mode: Mode) -> Result<Option<(Reach, Vec<Group>)>, String> {
    let Some(leaves) = leaves(x, e, mode.clone())? else { return split(x, e, mode) };
    if leaves.iter().all(|l| l.mode.groups.is_empty()) {
        return Ok(None);
    }
    let groups = leaves.iter().max_by_key(|l| l.mode.groups.len()).map(|l| l.mode.groups.clone()).unwrap_or_default();
    let mut exact: Option<Img> = None;
    let mut rough: Option<Reach> = None;
    for l in &leaves {
        if matches!(l.e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
            return Err("範囲を求められるのは、値が数 1 つの式だけです".into());
        }
        if free_names(&l.e, x.params) {
            return Err(FREE.into());
        }
        let s = Solver { mode: &l.mode, params: x.params };
        match terms(&s, &l.e)? {
            Some(i) if i.set.spans.is_empty() => {}
            Some(i) => {
                exact = Some(match exact {
                    Some(e) => e.join(i),
                    None => i,
                })
            }
            None => {
                let r = s.sampled(&l.e).ok_or("値が実数になる選び方がありません")?;
                rough = Some(match rough {
                    Some(o) => wider(o, r),
                    None => r,
                });
            }
        }
    }
    let exact = exact.and_then(|i| i.reach());
    let out = match (exact, rough) {
        (Some(e), Some(r)) => wider(e, r),
        (Some(e), None) => e,
        (None, Some(r)) => r,
        (None, None) => return Err("値が実数になる選び方がありません".into()),
    };
    Ok(Some((out, groups)))
}

fn wider(a: Reach, b: Reach) -> Reach {
    let lo_in = if a.lo < b.lo { a.lo_in } else if b.lo < a.lo { b.lo_in } else { a.lo_in.or(b.lo_in) };
    let hi_in = if a.hi > b.hi { a.hi_in } else if b.hi > a.hi { b.hi_in } else { a.hi_in.or(b.hi_in) };
    Reach { lo: a.lo.min(b.lo), hi: a.hi.max(b.hi), lo_in, hi_in, proven: a.proven && b.proven, spans: Vec::new() }
}

/// 項の多い和（リーマン和の形）は、項を 1 つずつ足す（時間で区切って続きから）。ほかは [`Solver::image`]
fn terms(s: &Solver, e: &Expr) -> Result<Option<Img>, String> {
    let mut list = Vec::new();
    flatten(e, false, &mut list);
    let mut seen: Vec<usize> = Vec::new();
    let apart = list.len() > 32
        && list.iter().all(|t| {
            let g = s.groups(t);
            let fresh = !g.iter().any(|k| seen.contains(k));
            seen.extend(g);
            fresh
        });
    if !apart {
        return Ok(s.image(e));
    }
    let key = crate::timing::digest(&[&"choice.reach", e, &s.mode.groups, &s.mode.class, s.params]);
    let (mut k, mut sum) = match resume::<(usize, Img)>(&key) {
        Resumed::Done(v) | Resumed::Paused(v) | Resumed::Continue(Some(v)) => v,
        Resumed::Continue(None) => (0, Img::point(0.0)),
    };
    let job = crate::timing::job();
    while k < list.len() {
        let Some(next) = s.image(&list[k]).and_then(|i| sum.plus(&i)) else { return Ok(None) };
        sum = next;
        k += 1;
        if !s.mode.whole && k % 16 == 0 && k < list.len() && job.out_of_time() {
            note_unfinished(&format!("和の {k} 項目まで"));
            save(&key, (k, sum), false);
            return Err(format!("{PAUSED}（和の {} 項のうち {k} 項）", list.len()));
        }
    }
    save(&key, (k, sum.clone()), true);
    Ok(Some(sum))
}

/// 場合の数が多すぎる式を、和の項に分けてから数える（$\sum_k\mathbf1_{\mathbb Q}(\zeta_k)\Delta x_k$）
fn split(x: &mut Expander, e: &Expr, mode: Mode) -> Result<Option<(Reach, Vec<Group>)>, String> {
    let stuck = || "有理数・無理数の場合分けが多すぎて、範囲をまだ計算できません".to_string();
    let mut parts: Vec<Expr> = Vec::new();
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) => flatten(e, false, &mut parts),
        Expr::Binder { op, var, args, body } if op == "sum" => {
            let args = super::super::partition::bounds(x, var, args, body)?.unwrap_or(args.clone());
            let [lo, hi] = args.as_slice() else { return Err(stuck()) };
            let (a, b) = (x.integer(lo, "Σ の範囲")?, x.integer(hi, "Σ の範囲")?);
            parts.extend((a..=b).map(|k| body.substitute(&|v| (v == var).then_some(num(k as f64)))));
        }
        // R(f, Δ, ζ) は、書いた形の項に（文書 28 の RL4）
        Expr::Op { op, args } if op == "rsum" => {
            parts = super::super::riemann::Sum::of(x, op, args)?.named_terms(x).ok_or_else(stuck)?;
        }
        _ => return Err(stuck()),
    }
    if parts.len() < 2 {
        return Err(stuck());
    }
    let key = crate::timing::digest(&[&"choice.split", e, &mode.forced, x.params, &crate::expand::current_defs(), &super::super::settings()]);
    // 足した項の数・和・使った元（同じ元が 2 つの項に出れば、別々に動かせない）
    let (from, mut sum, mut groups) = match resume::<(usize, Img, Vec<Group>)>(&key) {
        Resumed::Done(v) | Resumed::Paused(v) | Resumed::Continue(Some(v)) => v,
        Resumed::Continue(None) => (0, Img::point(0.0), Vec::new()),
    };
    let job = crate::timing::job();
    for (j, p) in parts.iter().enumerate().skip(from) {
        let (r, g) = match solve(x, p, mode.clone())? {
            Some(v) => v,
            None => {
                let e = x.scalar(p)?;
                let v = value(&e, x.params).ok_or(FREE)?;
                (Img::point(v).reach().ok_or_else(stuck)?, Vec::new())
            }
        };
        if g.iter().any(|a| groups.iter().any(|b| a.key == b.key)) {
            return Err(stuck());
        }
        groups.extend(g);
        let spans = if r.spans.is_empty() { vec![Span::new(r.lo, r.hi, r.lo_in == Some(false), r.hi_in == Some(false))] } else { r.spans };
        let img = Img { set: LineSet { spans, complete: r.proven }, sure: (r.lo_in.is_some(), r.hi_in.is_some()) };
        sum = sum.plus(&img).ok_or_else(stuck)?;
        let k = j + 1;
        if !mode.whole && k < parts.len() && job.out_of_time() {
            note_unfinished(&format!("和の {k} 項目まで"));
            save(&key, (k, sum, groups), false);
            return Err(format!("{PAUSED}（和の {} 項のうち {k} 項）", parts.len()));
        }
    }
    save(&key, (parts.len(), sum.clone(), groups.clone()), true);
    Ok(Some((sum.reach().ok_or_else(stuck)?, groups)))
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

/// 任意の選んだ元を使う式 `e` の値が動く範囲。`forced` は、行の選び方が何でも動かす名前。動く元を使わなければ `None`
#[allow(dead_code)]
pub(crate) fn reach(x: &mut Expander, e: &Expr, forced: &[String]) -> Result<Option<Reach>, String> {
    solve(x, e, Mode { forced: forced.to_vec(), any: forced.is_empty(), ..Default::default() }).map(|r| r.map(|r| r.0))
}

/// 文字 `var` を区間 `[lo, hi]` の全部で動かしたときの、式 `e` の範囲（リーマン和の項ごとの上限・下限。$\mathbf1_{\mathbb Q}$ も式の形で決める）
#[allow(dead_code)]
pub(crate) fn reach_on(x: &mut Expander, e: &Expr, var: &str, lo: &Expr, hi: &Expr) -> Result<Reach, String> {
    let set = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
    let place = super::place::place(x, &set)?;
    moved(x, e, var, place)?.map(|r| r.0).ok_or_else(|| "範囲を計算できません".into())
}

/// 文字の組 `axes`（名前・下の端・上の端）を箱の全部で別々に動かしたときの、式 `e` の範囲（$n$ 重・面のリーマン和の小片ごとの上限・下限）
pub(crate) fn reach_box(x: &mut Expander, e: &Expr, axes: &[(String, Expr, Expr)]) -> Result<Reach, String> {
    let mut groups = Vec::new();
    for (var, lo, hi) in axes {
        let set = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
        let sym = format!("?{var}");
        groups.push(Group { key: sym.clone(), place: Rc::new(super::place::place(x, &set)?), syms: vec![sym] });
    }
    let body = e.substitute(&|v| axes.iter().any(|a| a.0 == v).then(|| Expr::Var(format!("?{v}"))));
    solve(x, &body, Mode { groups, whole: true, ..Default::default() })?.map(|r| r.0).ok_or_else(|| "範囲を計算できません".into())
}

/// 集合 `set` の全部で `var` を動かしたときの範囲（振れ幅 $\omega_f([a, b])$。`darboux.rs`）
pub(crate) fn reach_over(x: &mut Expander, e: &Expr, var: &str, set: &SetE) -> Result<Reach, String> {
    let place = super::place::place(x, set)?;
    moved(x, e, var, place)?.map(|r| r.0).ok_or_else(|| "範囲を計算できません".into())
}

/// 文字 `var` が有理数のとき・無理数のときの、展開した式
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Branch {
    pub e: Expr,
    /// `var` が有理数のときの式か（$\mathbf1_{\mathbb Q}$ を使わない式は `None`）
    pub rational: Option<bool>,
}

/// 式 `e` を、`var` が有理数か無理数かで場合に分ける（分けなくてよければ 1 つ。上積分・全変動が使う。`darboux.rs`）
pub(crate) fn branches(x: &mut Expander, e: &Expr, var: &str) -> Result<Vec<Branch>, String> {
    let sym = format!("?{var}");
    let place = Place::Line { pieces: Vec::new(), class: Class::All, complete: true };
    let g = Group { key: sym.clone(), place: Rc::new(place), syms: vec![sym.clone()] };
    let body = e.substitute(&|v| (v == var).then(|| Expr::Var(sym.clone())));
    let list = leaves(x, &body, Mode { groups: vec![g], ..Default::default() })?.ok_or("有理数・無理数の場合分けが多すぎます")?;
    let mut out: Vec<Branch> = Vec::new();
    for l in list {
        if matches!(l.e, Expr::Tuple(_) | Expr::List(..) | Expr::Matrix { .. }) {
            return Err("値が数 1 つの関数だけに使えます".into());
        }
        let e = l.e.substitute(&|v| (v == sym).then(|| Expr::Var(var.into())));
        if !out.iter().any(|b| b.e == e) {
            out.push(Branch { e, rational: l.mode.class.iter().find(|c| c.0 == sym).map(|c| c.1) });
        }
    }
    Ok(out)
}

/// 文字 `vars` がどれも有理数（`rational`）・どれも無理数のときの、展開した式（測度 0 の点を除く積分・点の重みでの値。`views/lebesgue.rs`）
pub(crate) fn classed(x: &Expander, e: &Expr, vars: &[&str], rational: bool) -> Result<Expr, String> {
    let class = if rational { Class::Rational } else { Class::Irrational };
    let group = |v: &&str| {
        let sym = format!("?{v}");
        Group { key: sym.clone(), place: Rc::new(Place::Line { pieces: Vec::new(), class, complete: true }), syms: vec![sym] }
    };
    let body = e.substitute(&|n| vars.contains(&n).then(|| Expr::Var(format!("?{n}"))));
    let list = leaves(x, &body, Mode { groups: vars.iter().map(group).collect(), ..Default::default() })?.ok_or("有理数・無理数の場合分けが多すぎます")?;
    let one = list.into_iter().next().ok_or("内部エラー: 場合分け")?;
    Ok(one.e.substitute(&|n| n.strip_prefix('?').filter(|v| vars.contains(v)).map(|v| Expr::Var(v.into()))))
}

/// 座標 `names` の式を、平面・空間の集合の全部で動かした範囲
pub(crate) fn reach_in(x: &mut Expander, e: &Expr, names: &[&str], set: &SetE) -> Result<Reach, String> {
    let place = super::place::place(x, set)?;
    if place.dims() != names.len() {
        return Err("集合の次元が、式の座標の数と違います".into());
    }
    let syms: Vec<String> = names.iter().map(|n| format!("?{n}")).collect();
    let g = Group { key: syms[0].clone(), place: Rc::new(place), syms };
    let body = e.substitute(&|v| names.contains(&v).then(|| Expr::Var(format!("?{v}"))));
    solve(x, &body, Mode { groups: vec![g], whole: true, ..Default::default() })?.map(|r| r.0).ok_or_else(|| "範囲を計算できません".into())
}

/// 文字 `var` を `place` の全部で動かした範囲。`var` を使わない式は、その値
fn moved(x: &mut Expander, e: &Expr, var: &str, place: Place) -> Result<Option<(Reach, Vec<Group>)>, String> {
    let k = place.dims();
    if k != 1 {
        // 平面・空間の点の文字は、成分の組に（文書 30 の NX2）
        let syms: Vec<String> = (1..=k).map(|j| format!("?{var}.{j}")).collect();
        let body = crate::views::point_letters::put_point(e, var, syms.iter().map(|s| Expr::Var(s.clone())).collect());
        let g = Group { key: syms[0].clone(), place: Rc::new(place), syms };
        return solve(x, &body, Mode { groups: vec![g], whole: true, ..Default::default() });
    }
    let sym = format!("?{var}");
    let g = Group { key: sym.clone(), place: Rc::new(place), syms: vec![sym.clone()] };
    let body = e.substitute(&|v| (v == var).then(|| Expr::Var(sym.clone())));
    solve(x, &body, Mode { groups: vec![g], whole: true, ..Default::default() })
}

/// $\sup$・$\inf$・$\max$・$\min$: 引数は [名前か番号つきの名前, 集合（無ければ空の文）, 中身]
/// 像・式の要素の集合 $\max_{y\in g(X)}$ で、要素が有限個に決まるなら、並べた集合に
fn listed_image(set: &Expr, params: &crate::eval::Params) -> Option<Expr> {
    let Expr::Cond(f) = set else { return None };
    let Formula::Set(s) = &**f else { return None };
    let mut open = s.clone();
    for _ in 0..16 {
        let SetE::Named(n) = &open else { break };
        open = crate::expand::set_def(n)?;
    }
    let made = match &open {
        SetE::Image(..) | SetE::Preimage(..) => true,
        SetE::Builder { point, .. } => crate::bound::distinct_names(point).is_none(),
        _ => false,
    };
    if !made {
        return None;
    }
    let found = crate::expand::trial(|| crate::views::set_size::elements(&open, params))?;
    let items = found.iter().map(|p| if let [v] = p.as_slice() { v.expr() } else { Expr::Tuple(p.iter().map(|v| v.expr()).collect()) }).collect::<Vec<_>>();
    (!items.is_empty()).then(|| Expr::Cond(Box::new(Formula::Set(SetE::Finite(items)))))
}

fn extreme(x: &mut Expander, args: &[Expr], max: bool, taken: bool) -> Result<Val, String> {
    // 中身の ∞ までの和は、番号で変わるので打ち切らずに
    if let [Expr::Var(n), _, body] = args {
        if x.varies_endlessly(body, n) {
            if let Ok(v) = x.with_whole_tails(|x| extreme(x, args, max, taken)) {
                return Ok(v);
            }
        }
    }
    let [of, set, body] = args else { return Err("内部エラー: 選んだ元の上限の形".into()) };
    let image = listed_image(set, x.params);
    let set = image.as_ref().unwrap_or(set);
    // sup_ζ lim_{|Δ|→0} R: 選び方の全部での極限の上限（文書 28 の RL6）
    if let Some(v) = crate::netlimit::partitions::outer(x, of, set, body, max)? {
        return Ok(Val::S(v));
    }
    if let Some(v) = over_naturals(x, args, max, taken) {
        return v;
    }
    let (name, index) = match of {
        Expr::Var(n) => (n.clone(), None),
        Expr::Index { name, index } => (name.clone(), Some((**index).clone())),
        _ => return Err("内部エラー: 選んだ元の上限の形".into()),
    };
    let written = match set {
        Expr::Cond(f) => match &**f {
            Formula::Set(s) => Some(s.clone()),
            _ => None,
        },
        _ => None,
    };
    let single = if index.is_none() { written.clone() } else { None };
    // 多面体の上の 1 次式の最大・最小（線形計画）
    if let (Some(s), None) = (&written, &index) {
        if let Some(v) = super::linear::extreme(x, s, std::slice::from_ref(&name), body, max, taken)? {
            return Ok(Val::S(v));
        }
    }
    let defs = x.defs;
    let claim = defs.views.used(&name, x.params).filter(is_choice);
    // 外でも任意の計算をしている間は、中のほかの任意の元を黙って 1 つに決めない
    let nested = MODE.with(|m| m.borrow().is_some());
    let held = HELD.with(|h| std::mem::take(&mut *h.borrow_mut()));
    let found = match (&claim, written, &index) {
        (_, Some(s), None) => {
            let place = super::place::place(x, &s)?;
            moved(x, body, &name, place)
        }
        (Some(_), s, i) => {
            let mut mode = Mode { forced: vec![name.clone()], whole: true, ..Default::default() };
            if let (Some(s), Some(Expr::Var(k))) = (s, i) {
                // 下に書いた集合 ζ_k ∈ [x_{k-1}, x_k]
                let base = super::choices_of(x, &Expr::Var(name.clone()))?.ok_or("内部エラー: 選んだ元の行")?;
                let Formula::Set(set) = crate::logic::substitute(&Formula::Set(s), &|v| (v == k).then(|| Expr::Var(super::INDEX.into()))) else { return Err("内部エラー: 集合の形".into()) };
                mode.instead.push(Rc::new(Choices { cells: super::cells(x, &set)?, set, ..(*base).clone() }));
            }
            solve(x, body, mode)
        }
        (None, ..) => {
            let n = shown_name(&name);
            return Err(format!("{n} を選ぶ集合が分かりません（{n} ∈ [0, 1] や {n}_k ∈ [x_{{k-1}}, x_k] の行を足してください）"));
        }
    };
    let inside = HELD.with(|h| std::mem::replace(&mut *h.borrow_mut(), held));
    if let (true, Some(d)) = (nested, inside.first()) {
        return Err(format!("上限・下限の中の任意の {} は、まだ一緒に計算できません", shown_name(d)));
    }
    let (word, side) = if max { ("最大値", "上限") } else { ("最小値", "下限") };
    // 番号の付いた族の値など、動く文字のままでは計算できない中身も、有限個の集合なら 1 つずつ
    if let (Err(e), Some(s)) = (&found, &single) {
        if e != FREE {
            if let Some(v) = over_list(x, s, &name, body, max) {
                return Ok(Val::S(v));
            }
        }
    }
    let r = match found {
        Err(e) if e == FREE => {
            // 中身がほかの文字も使う m(a) = max_{k ∈ {1, 2, 3}} (ak − k²): 有限個の元なら、並べた値の最大・最小の式
            if let Some(v) = single.as_ref().and_then(|s| among(x, s, &name, body, max)) {
                return Ok(Val::S(v));
            }
            return with_coordinates(x, body, &name, max, taken);
        }
        Err(e) => return Err(e),
        // 動く元を使わない式
        Ok(None) => return x.val(body),
        Ok(Some((r, _))) => r,
    };
    let (v, inside) = if max { (r.hi, r.hi_in) } else { (r.lo, r.lo_in) };
    if taken && inside == Some(false) {
        return Err(if v.is_infinite() { format!("{word}は無い（{side}は {}∞。限りがありません）", if max { "" } else { "−" }) } else { format!("{word}は無い（{side}は {}。取られない）", short(v)) });
    }
    if !r.proven {
        add_note("標本で確かめた範囲");
    }
    if v.is_infinite() {
        add_note(&format!("{side}は {}∞（限りがありません）", if max { "" } else { "−" }));
    } else {
        match inside {
            Some(true) => {}
            Some(false) => add_note(&format!("{side}に限りなく近づくが、ちょうど取る選び方は無い")),
            None => add_note(&format!("{side}をちょうど取る選び方があるかは、確かめられていません")),
        }
    }
    Ok(Val::S(num(v)))
}

/// 中身が座標も使う（$\sup_c\,(cx)$）: 動く元が区間 1 つなら、範囲つきの最大・最小の計算へ
fn with_coordinates(x: &mut Expander, body: &Expr, name: &str, max: bool, taken: bool) -> Result<Val, String> {
    let sorry = || format!("{NEEDS_NUMBERS}{0}は、{1} が 1 つの区間から選んだ元のときだけ計算できます（{1} が平面・空間の点なら、1 次の不等式だけで書いた、縁の入る集合の上の、{1} の 1 次式だけ）", if max { "上限" } else { "下限" }, shown_name(name));
    let mode = Mode { forced: vec![name.into()], ..Default::default() };
    let l = leaves(x, body, mode)?.filter(|l| l.len() == 1).and_then(|mut l| l.pop()).ok_or_else(sorry)?;
    let [g] = l.mode.groups.as_slice() else { return Err(sorry()) };
    let Place::Line { pieces, class: Class::All, .. } = &*g.place else { return Err(sorry()) };
    let [p] = pieces.as_slice() else { return Err(sorry()) };
    let var = "choicevar".to_string();
    let inner = l.e.substitute(&|v| (v == g.syms[0]).then(|| Expr::Var(var.clone())));
    let open = p.span.lo_open || p.span.hi_open;
    let op = match (max, taken || !open) {
        (true, true) => "max",
        (false, true) => "min",
        (true, false) => "sup",
        _ => "inf",
    };
    let set = SetE::Interval { lo: p.lo.clone(), hi: p.hi.clone(), lo_open: p.span.lo_open, hi_open: p.span.hi_open };
    let args = if open { crate::expand::extremum::range_args(set).ok_or_else(sorry)? } else { vec![p.lo.clone(), p.hi.clone()] };
    x.val(&Expr::Binder { op: op.into(), var, args, body: Box::new(inner) })
}

/// 有限個の数の集合の上の最大・最小 $\max_{j\in I}s_j$: 1 つずつ値を求めて比べ、いちばん大きい（小さい）値の式を返す。
/// 集合が有限個の数でない・値が数にならない所があれば None
fn over_list(x: &mut Expander, set: &SetE, name: &str, body: &Expr, max: bool) -> Option<Expr> {
    let mut best: Option<(f64, Expr)> = None;
    for k in elements(x, set)? {
        let e = x.scalar(&body.substitute(&|v: &str| (v == name).then(|| k.clone()))).ok()?;
        let v = crate::views::measure::number(&e, x.params).filter(|v| v.is_finite())?;
        if best.as_ref().is_none_or(|b| if max { v > b.0 } else { v < b.0 }) {
            best = Some((v, e));
        }
    }
    best.map(|b| b.1)
}

/// 有限個の数の集合の元ごとの値を並べた $\max(f(k_1),f(k_2),\dots)$（中身にほかの文字が残るとき）
fn among(x: &mut Expander, set: &SetE, name: &str, body: &Expr, max: bool) -> Option<Expr> {
    /// 並べる元の数（式が大きくなりすぎないように）
    const SPREAD: usize = 64;
    let at = elements(x, set).filter(|v| v.len() <= SPREAD)?;
    let values = at.iter().map(|k| x.scalar(&body.substitute(&|v: &str| (v == name).then(|| k.clone()))).ok()).collect::<Option<Vec<Expr>>>()?;
    let f = if max { crate::functions::Func::Max } else { crate::functions::Func::Min };
    values.into_iter().reduce(|a, b| Expr::Call(f, vec![a, b]))
}

/// 有限個の数の集合の元の全部（そうでなければ None）
fn elements(x: &mut Expander, set: &SetE) -> Option<Vec<Expr>> {
    const MOST: usize = 4096;
    let Place::Line { pieces, class, complete: true } = super::place::place(x, set).ok()? else { return None };
    let mut at: Vec<Expr> = Vec::new();
    for p in &pieces {
        let (lo, hi) = (p.span.lo, p.span.hi);
        if lo == hi {
            // 1 点は「有理数だけ」などの条件を外したものなので、条件に合うと分かるときだけ（√2 などは書いた形のまま）
            match class {
                Class::All => at.push(p.lo.clone()),
                Class::Whole if lo.fract() != 0.0 => {}
                Class::Whole | Class::Rational if lo.fract() == 0.0 => at.push(p.lo.clone()),
                _ => return None,
            }
            continue;
        }
        if class != Class::Whole || !(lo.is_finite() && hi.is_finite()) || hi - lo > MOST as f64 {
            return None;
        }
        let first = if p.span.lo_open { lo.floor() + 1.0 } else { lo.ceil() };
        let last = if p.span.hi_open { hi.ceil() - 1.0 } else { hi.floor() };
        let mut k = first;
        while k <= last {
            at.push(Expr::Num(k));
            k += 1.0;
        }
        if at.len() > MOST {
            return None;
        }
    }
    Some(at)
}

/// 自然数の番号を動かす $\sup_{n\in\mathbb N}a_n$（文書 33 の TI10）: 初めの項と、間を空けた項の値と、$n\to\infty$ の極限から。
/// 項が数にならない・極限が無いなら None（標本で調べる道）
fn over_naturals(x: &mut Expander, args: &[Expr], max: bool, taken: bool) -> Option<Result<Val, String>> {
    const FIRST: i64 = 64;
    const LAST: i64 = 1024;
    let [Expr::Var(n), set, body] = args else { return None };
    if !matches!(crate::views::measure::set_of(set), Some(SetE::Numbers('ℕ'))) {
        return None;
    }
    let sign = if max { 1.0 } else { -1.0 };
    let mut at: Vec<i64> = (1..=FIRST).collect();
    let mut k = FIRST;
    while k < LAST {
        at.extend([k + k / 2, 2 * k]);
        k *= 2;
    }
    let mut values = Vec::with_capacity(at.len());
    for k in &at {
        let e = x.scalar(&body.substitute(&|v: &str| (v == n).then_some(Expr::Num(*k as f64)))).ok();
        match e.and_then(|e| crate::views::measure::number(&e, x.params)) {
            Some(v) => values.push(sign * v),
            // 項の数の多い和は、番号が大きいと式が大きくなりすぎる
            None if values.len() >= FIRST as usize / 4 => break,
            None => return None,
        }
    }
    let last = at[values.len() - 1];
    let limit = Expr::Binder { op: "lim".into(), var: n.clone(), args: vec![Expr::Num(f64::INFINITY)], body: Box::new(body.clone()) };
    let limit = x.scalar(&limit).ok()?;
    let limit = sign * if let Some(s) = limit.infinity_sign() { f64::from(s) * f64::INFINITY } else { crate::views::measure::number(&limit, x.params)? };
    if limit.is_nan() || values.iter().any(|v| v.is_nan()) {
        return None;
    }
    let (word, side) = if max { ("最大", "上限") } else { ("最小", "下限") };
    if limit == f64::INFINITY {
        if taken {
            return Some(Err(format!("{word}は無い（{side}は {}∞。限りがありません）", if max { "" } else { "−" })));
        }
        add_note(&format!("{side}は {}∞（限りがありません）", if max { "" } else { "−" }));
        return Some(Ok(Val::S(num(sign * limit))));
    }
    let tol = 1e-11 * (1.0 + limit.abs());
    let near = crate::relation::order::snap(limit);
    let limit = if (near - limit).abs() <= tol { near } else { limit };
    let best = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let first = values.iter().position(|v| *v >= best - 1e-14 * (1.0 + best.abs())).unwrap_or(0);
    if best > limit + tol || best >= limit - tol && first < 8 {
        add_note(&format!("{n} = {} で取る（{n} ≤ {last} の値と {n} → ∞ の極限から）", at[first]));
        return Some(Ok(Val::S(num(sign * best))));
    }
    if taken {
        return Some(Err(format!("{word}は無い（{side}は {}。{n} → ∞ で近づくが、取られない）", short(sign * limit))));
    }
    add_note(&format!("{n} → ∞ の極限（{n} ≤ {last} の値は、どれもこれより{}ない）", if max { "大きく" } else { "小さく" }));
    Some(Ok(Val::S(num(sign * limit))))
}

pub(crate) fn choicesup(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, true, false)
}

pub(crate) fn choiceinf(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, false, false)
}

pub(crate) fn choicemax(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, true, true)
}

pub(crate) fn choicemin(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    extreme(x, args, false, true)
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

const KIND: &str = "任意の選び方で動く値";

/// 任意の選んだ元を使う式だけの行: 値の範囲と、その帯
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if super::outside(text, "=<>≤≥≠∈∉∧∨¬⇒⇔∼;") || text.contains('⦃') {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    scene(row, x, &[(None, e)])
}

/// 余った番号のある行 `f(ζ_k)`: 番号ごとの範囲
pub(super) fn numbered_row(row: &Row, x: &mut Expander, e: &Expr, letter: &str, (from, to): (i64, i64)) -> Result<Option<Shaped>, String> {
    // 多いときは、図で 1 本に見える細かさまで間を飛ばす
    let step = (to - from) / super::FINE + 1;
    let items: Vec<(Option<String>, Expr)> = (from..=to).step_by(step as usize).map(|k| (Some(format!("{letter}={k}")), super::index::at(e, letter, k))).collect();
    match scene(row, x, &items)? {
        Shaped::No => Ok(None),
        Shaped::Scene(mut s) if step > 1 => {
            s.note(format!("番号 {letter} は {step} つおきに調べました"));
            Ok(Some(Shaped::Scene(s)))
        }
        s => Ok(Some(s)),
    }
}

fn scene(row: &Row, x: &mut Expander, items: &[(Option<String>, Expr)]) -> Result<Shaped, String> {
    let mode = || Mode { any: true, ..Default::default() };
    let mut s = Scene::new(KIND);
    let (mut bands, mut closed, mut opened, mut dots, mut cloud): (Vec<P3>, Vec<P3>, Vec<P3>, Vec<P3>, Vec<P3>) = Default::default();
    let mut used = false;
    // 並び ζ を使う式（f(ζ)）は、要素ごとに
    let mut list: Vec<(Option<String>, Expr, Option<Mode>)> = Vec::new();
    for (tag, e) in items {
        let (found, m) = with_mode(mode(), || Expander::new(x.defs, x.params).scalar(e));
        match found {
            Ok(Expr::List(v, ..)) if !m.groups.is_empty() => list.extend(v.into_iter().enumerate().map(|(k, e)| (Some(format!("{}", k + 1)), e, Some(m.clone())))),
            _ => list.push((tag.clone(), e.clone(), None)),
        }
    }
    let total = list.len();
    for (n, (tag, e, m)) in list.into_iter().enumerate() {
        let m = m.unwrap_or_else(mode);
        let Some(all) = leaves(x, &e, m.clone())? else {
            if tag.is_none() {
                return long(row, x, &e, m, s);
            }
            return Err("有理数・無理数の場合分けが多すぎて、範囲をまだ計算できません".into());
        };
        if all.iter().all(|l| l.mode.groups.is_empty()) {
            if tag.is_some() && used { continue }
            return Ok(Shaped::No);
        }
        used = true;
        if let Expr::Tuple(c) = &all[0].e {
            if c.iter().any(|c| free_names(c, x.params)) {
                return Ok(Shaped::No);
            }
            for l in &all {
                // 番号の多い行は、1 つあたりの細かさを減らす（全部で 8,000 点ほど。小さな区間の像は、ほぼまっすぐ）
                trace(row, x.params, l, (8000 / total).clamp(4, 400), &mut bands, &mut cloud);
            }
        } else {
            let r = match solve(x, &e, m) {
                Err(e) if e == FREE => return Ok(Shaped::No),
                Err(e) if e.starts_with(PAUSED) => {
                    s.note(e);
                    return Ok(Shaped::Scene(s));
                }
                r => r?.ok_or("内部エラー: 任意の元の無い式")?.0,
            };
            told(&mut s, &r, tag.as_deref(), &e, n);
            band(row, &r, &mut bands, &mut closed, &mut opened);
        }
        // つかんで試している 1 つの選び方
        if let Ok(v) = quiet(|| Expander::new(x.defs, x.params).scalar(&plain_symbols(&e, x)?)) {
            let c = if let Expr::Tuple(c) = v { c } else { vec![num(0.0), v] };
            let p: Option<Vec<f64>> = c.iter().map(|c| value(c, x.params)).collect();
            if let Some(p) = p {
                dots.push(row.place(&p));
            }
        }
    }
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(KIND)));
    }
    if total > super::SHOWN as usize {
        s.note(format!("全部で {total} 個（説明は {} 個目まで）", super::SHOWN));
    }
    if s.notes.is_empty() {
        s.note("取る値のすべてと、今つかんでいる 1 つの選び方（●）");
    }
    if !bands.is_empty() {
        s.line(Layer::new(Role::Result, &bands).named("取る値"));
    }
    for (role, l) in [(Role::Aux, &cloud), (Role::Closed, &closed), (Role::Open, &opened), (Role::Main, &dots)] {
        if !l.is_empty() {
            s.point(Layer::new(role, l));
        }
    }
    Ok(Shaped::Scene(s))
}

/// 場合分けの多い 1 つの式（長い和）の行
fn long(row: &Row, x: &mut Expander, e: &Expr, m: Mode, mut s: Scene) -> Result<Shaped, String> {
    let r = match split(x, e, m) {
        Err(e) if e.starts_with(PAUSED) => {
            s.note(e);
            return Ok(Shaped::Scene(s));
        }
        r => r?,
    };
    let Some((r, _)) = r else { return Ok(Shaped::No) };
    told(&mut s, &r, None, e, 0);
    let (mut bands, mut closed, mut opened) = Default::default();
    band(row, &r, &mut bands, &mut closed, &mut opened);
    s.line(Layer::new(Role::Result, &bands).named("取る値"));
    s.point(Layer::new(Role::Closed, &closed));
    s.point(Layer::new(Role::Open, &opened));
    Ok(Shaped::Scene(s))
}

/// 知らせを増やさずに計算する
fn quiet<T>(f: impl FnOnce() -> T) -> T {
    crate::expand::isolated(f)
}

/// 並びの要素の式に残った記号 `?zeta.3` を、今の 1 つの選び方の値に戻す
fn plain_symbols(e: &Expr, x: &mut Expander) -> Result<Expr, String> {
    let syms = symbols(e);
    if syms.is_empty() {
        return Ok(e.clone());
    }
    let mut values = Vec::new();
    for s in syms {
        let body = &s[1..];
        let (body, part) = body.split_once(':').map_or((body, None), |(b, p)| (b, p.parse::<usize>().ok()));
        let (name, k) = body.split_once('.').map_or((body, None), |(n, k)| (n, k.parse::<i64>().ok()));
        let c = super::choices_of(x, &Expr::Var(name.into()))?.ok_or("内部エラー: 任意の元の名前")?;
        let p = c.at(x, k)?;
        values.push((s, match (part, &p.value) {
            (Some(i), Expr::Tuple(c)) => c[i].clone(),
            _ => p.value.clone(),
        }));
    }
    Ok(e.substitute(&|v| values.iter().find(|w| w.0 == v).map(|w| w.1.clone())))
}

/// 記号を、利用者の名前の LaTeX に戻す（書けない形・長い式は「値」。番号があれば、その番号の値）
fn tex(e: &Expr, tag: Option<&str>) -> String {
    let e = e.substitute(&|v| {
        let body = v.strip_prefix('?')?;
        Some(match body.split_once('.') {
            Some((n, k)) => Expr::Index { name: n.into(), index: Box::new(num(k.parse().ok()?)) },
            None => Expr::Var(body.into()),
        })
    });
    let t = crate::ellipsis::tex_of(&e);
    if t.chars().count() > 80 || t.contains("\\ldots") {
        return tag.map_or("\\text{（値）}".into(), |t| format!("\\text{{（{t} の値）}}"));
    }
    t
}

fn told(s: &mut Scene, r: &Reach, tag: Option<&str>, e: &Expr, n: usize) {
    if n >= super::SHOWN as usize {
        return;
    }
    s.note(format!("${}$", r.tex(&tex(e, tag))));
    if tag.is_none() || n == 0 {
        for t in r.notes() {
            s.note(t);
        }
    }
}

/// 縦の軸の上の、取る値の帯
fn band(row: &Row, r: &Reach, bands: &mut Vec<P3>, closed: &mut Vec<P3>, opened: &mut Vec<P3>) {
    let (low, high) = (row.view[2], row.view[3]);
    let far = high - low;
    let spans = if r.spans.is_empty() { vec![Span::new(r.lo, r.hi, r.lo_in == Some(false), r.hi_in == Some(false))] } else { r.spans.clone() };
    for p in spans {
        bands.extend([row.place(&[0.0, p.lo.max(low - far), 0.0]), row.place(&[0.0, p.hi.min(high + far), 0.0]), BREAK]);
        for (v, open) in [(p.lo, p.lo_open), (p.hi, p.hi_open)] {
            if v.is_finite() {
                if open { &mut *opened } else { &mut *closed }.push(row.place(&[0.0, v, 0.0]));
            }
        }
    }
}

/// 組 $(c, f(c))$ の、取る点の全部: 元 1 つなら線、2 つ以上・平面の点なら標本の点
fn trace(row: &Row, params: &Params, l: &Leaf, fine: usize, lines: &mut Vec<P3>, cloud: &mut Vec<P3>) {
    let Expr::Tuple(c) = &l.e else { return };
    let names: Vec<&str> = l.mode.groups.iter().flat_map(|g| g.syms.iter().map(String::as_str)).collect();
    let Ok(progs) = c.iter().map(|c| Program::compile_with(c, &names, params)).collect::<Result<Vec<_>, _>>() else { return };
    let at = |p: &[f64]| -> P3 {
        let cols: Vec<&[f64]> = p.iter().map(std::slice::from_ref).collect();
        let v: Vec<f64> = progs
            .iter()
            .map(|g| {
                let mut out = [f64::NAN];
                g.eval_batch_real(&cols, &mut out);
                out[0]
            })
            .collect();
        if v.iter().all(|v| v.is_finite()) { row.place(&v) } else { BREAK }
    };
    if let [Group { place, .. }] = l.mode.groups.as_slice() {
        if let Place::Line { pieces, class: Class::All, .. } = &**place {
            let (left, right) = (row.view[0], row.view[1]);
            for p in pieces {
                if p.span.is_point() {
                    cloud.push(at(&[p.span.lo]));
                    continue;
                }
                let (a, b) = (p.span.lo.max(left - (right - left)), p.span.hi.min(right + (right - left)));
                lines.extend((0..=fine).map(|k| at(&[a + (b - a) * k as f64 / fine as f64])));
                lines.push(BREAK);
            }
            return;
        }
        if let Place::Points(items) = &**place {
            cloud.extend(items.iter().map(|i| at(&i.iter().map(|c| c.0).collect::<Vec<_>>())));
            return;
        }
    }
    cloud.extend((0..1500).map(|i| at(&l.mode.groups.iter().enumerate().flat_map(|(d, g)| draw(&g.place, i, d as i64)).collect::<Vec<_>>())).filter(|p| !p[0].is_nan()));
}

/// 名前の LaTeX（ほかの機能の説明の文に使う）
#[allow(dead_code)]
pub(crate) fn name_tex(name: &str) -> String {
    tex_name(name)
}
