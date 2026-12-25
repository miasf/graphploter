//! 平面の範囲を、条件の曲線と縦の線で切り分けて片にする（文書 39 の「残したもの」の続き）: $D\cup E$・$D\cap E$・$D\setminus E$ と、
//! 極座標に直せない条件の範囲（円板と半平面の重なり・$|x|+|y|\le1$・レムニスケート）。
//!
//! 1. 範囲を、条件「式 ≥ 0」の「かつ・または・でない」の木にする（[`Tree`]）。重なりは木の中の 1 つの点なので、2 度数えない
//! 2. 条件の曲線を $y$ について解き（[`Branch`]）、曲線どうしが会う $x$・曲線が縦に向く $x$ を、終結式と判別式の根の全部として求める
//!    （有理数の係数の多項式の実根を、残らず分ける [`roots`]。見落としが無い）
//! 3. となり合う $x$ の間では曲線の上下が入れ替わらないので、間ごとに 1 点ずつ調べれば、どの帯が範囲に入るかが決まる
//! 4. 中の片は帯 $\varphi(x)\le y\le\psi(x)$、縁は範囲を左に見る向きの曲線の弧。縁は中の片の境界からでなく、曲線の媒介変数
//!    （円・楕円なら角 $\theta$）で別に作るので、ストークスの両辺は別々の計算になる
//!
//! 曲線 1 本で囲んだ $P_j\ge P_k$（次数の違う同次式 2 つ。レムニスケート・四つ葉）は、花びらごとに $r\le(P_j/P_k)^{1/(k-j)}$ と直す（[`petals`]）。
//!
//! 直せない範囲（$y$ について解けない曲線・どこまでも続く範囲・有理数でない係数）は None

use std::collections::BTreeMap;

use super::chains::{number, put, tidy, Arg, Cell, Chain};
use super::integral::{bare, conjuncts, split_member};
use super::read::{Book, Text, DEEP};
use super::shapes::{homogeneous, quadric};
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::exact::roots;
use crate::exact::solve::{poly_in, real_poly_roots};
use crate::exact::term::{self, Atom, Term};
use crate::exact::Budget;
use crate::functions::Func;
use crate::parser::{Rel, Tok};

/// 範囲の条件の木。葉は条件の番号
#[derive(Debug, Clone)]
enum Tree {
    All(Vec<Tree>),
    Any(Vec<Tree>),
    Not(Box<Tree>),
    Leaf(usize),
}

impl Tree {
    fn holds(&self, at: &dyn Fn(usize) -> bool) -> bool {
        match self {
            Tree::All(v) => v.iter().all(|t| t.holds(at)),
            Tree::Any(v) => v.iter().any(|t| t.holds(at)),
            Tree::Not(t) => !t.holds(at),
            Tree::Leaf(k) => at(*k),
        }
    }
}

/// 条件の曲線の数の上限（終結式の数が、これの 2 乗で増える）
const MOST: usize = 12;

/// 条件「g ≥ 0」
struct Curve {
    g: Term,
    /// $g=\sum_kc_k(x)y^k$ の $c_k$
    rows: Vec<Poly>,
}

/// 木を読む途中
#[derive(Default)]
struct Reader {
    curves: Vec<Curve>,
    /// 縁の点を含まない条件がある
    open: bool,
    /// 引く側の集合を読んでいる（$D\setminus E$ の E が縁を含まなければ、差は縁を含む）
    taken: bool,
}

/// 曲線を $y$ について解いた枝 1 本: $Y=y^e$ の根の符号と、$e$ 乗根の符号
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct Branch {
    curve: usize,
    root: i8,
    side: i8,
}

/// x の値 1 つ
#[derive(Clone)]
struct End {
    at: Term,
    near: f64,
    /// 正確な式でなく、近い分数
    rough: bool,
}

/// となり合う x の間と、範囲に入る帯（下の枝・上の枝）
struct Slab {
    from: usize,
    bands: Vec<(Branch, Branch)>,
}

fn sym(v: &str) -> Term {
    Term::Sym(v.into())
}

fn value(p: &Poly, x: f64) -> f64 {
    p.0.iter().rev().fold(0.0, |s, c| s * x + c.to_f64().value())
}

impl Curve {
    fn new(g: Term, vars: &[String]) -> Option<Curve> {
        let rows = poly_in(&g, &vars[1])?.iter().map(|c| poly::to_poly(&tidy(c), &vars[0])).collect::<Option<Vec<_>>>()?;
        let deep = rows.iter().rposition(|p| !p.is_zero())?;
        Some(Curve { g, rows: rows[..=deep].to_vec() })
    }

    /// $Y=y^e$ と置いたときの $e$ と、$Y$ についての次数（1 か 2）。$y$ が無ければ次数 0
    fn shape(&self) -> Option<(usize, usize)> {
        let powers: Vec<usize> = (1..self.rows.len()).filter(|k| !self.rows[*k].is_zero()).collect();
        let Some(top) = powers.last() else { return Some((1, 0)) };
        let e = powers.iter().fold(0, |a, b| if a == 0 { *b } else { (1..=a.min(*b)).rev().find(|d| a % d == 0 && b % d == 0).unwrap_or(1) });
        // 3 次以上の Y の式は、枝を式で書けない。y² + y⁴ のような、根をもう一度開く枝は、桁落ちするので使わない
        (top / e == 1 && (e == 1 || e % 2 == 0) || e == 1 && *top == 2).then_some((e, top / e))
    }

    fn row(&self, k: usize) -> Poly {
        self.rows.get(k).cloned().unwrap_or_else(Poly::zero)
    }

    fn discriminant(&self, e: usize) -> Poly {
        let (a, b, c) = (self.row(2 * e), self.row(e), self.row(0));
        b.mul(&b).sub(&a.mul(&c).scale(&Rat::from(crate::exact::num::Int::from(4))))
    }

    /// 枝の上下が変わりうる x の式
    fn turns(&self) -> Option<Vec<Poly>> {
        let (e, m) = self.shape()?;
        Some(match m {
            0 => vec![self.row(0)],
            _ => {
                let mut out = vec![self.row(m * e)];
                if m == 2 {
                    out.push(self.discriminant(e));
                }
                if e > 1 {
                    out.push(self.row(0));
                }
                out
            }
        })
    }

    fn branches(&self, curve: usize) -> Option<Vec<Branch>> {
        let (e, m) = self.shape()?;
        let roots: &[i8] = match m {
            0 => &[],
            1 => &[0],
            _ => &[-1, 1],
        };
        let sides: &[i8] = if e > 1 { &[-1, 1] } else { &[1] };
        Some(roots.iter().flat_map(|root| sides.iter().map(move |side| Branch { curve, root: *root, side: *side })).collect())
    }

    /// 枝の、x での高さ
    fn height(&self, b: Branch, x: f64) -> Option<f64> {
        let (e, m) = self.shape()?;
        let at = |k: usize| value(&self.row(k), x);
        let y = if m == 1 {
            -at(0) / at(e)
        } else {
            // 縦に向く x の上では、丸めで少し負になる
            let d = value(&self.discriminant(e), x);
            let size = at(e).powi(2) + (4.0 * at(2 * e) * at(0)).abs();
            let d = if d < 0.0 && d > -1e-9 * (1.0 + size) { 0.0 } else { d };
            (-at(e) + f64::from(b.root) * d.sqrt()) / (2.0 * at(2 * e))
        };
        let y = if e == 1 {
            y
        } else {
            let y = if y < 0.0 && y > -1e-9 { 0.0 } else { y };
            f64::from(b.side) * y.powf(1.0 / e as f64)
        };
        y.is_finite().then_some(y)
    }

    /// 枝の式 $y=\varphi(x)$
    fn path(&self, b: Branch, x: &str) -> Option<Term> {
        let (e, m) = self.shape()?;
        let at = |k: usize| poly::from_poly(&self.row(k), x);
        let y = if m == 1 {
            term::neg(term::div(at(0), at(e)))
        } else {
            let root = term::pow(poly::from_poly(&self.discriminant(e), x), Term::rat(1, 2));
            let root = if b.root < 0 { term::neg(root) } else { root };
            term::div(term::add(vec![term::neg(at(e)), root]), term::mul(vec![Term::int(2), at(2 * e)]))
        };
        let y = if e == 1 { y } else { term::pow(y, Term::rat(1, e as u64)) };
        Some(tidy(&if b.side < 0 { term::neg(y) } else { y }))
    }

    /// 根号の入る枝か
    fn bent(&self) -> bool {
        self.shape().is_some_and(|(e, m)| e > 1 || m == 2)
    }

    /// 曲線の名前「x² + y² = 1」
    fn label(&self, vars: &[String]) -> Option<String> {
        let zero: Vec<(String, Term)> = vars.iter().map(|v| (v.clone(), Term::zero())).collect();
        let k = put(&self.g, &zero);
        let rest = tidy(&term::sub(self.g.clone(), k.clone()));
        // いちばん次数の高い y の係数（無ければ x の係数）を正に
        let first = self.rows.iter().rev().find(|p| p.deg() > 0 || !p.is_zero() && self.rows.len() > 1).map(|p| p.lc().to_f64().value())?;
        let (l, r) = if first < 0.0 { (tidy(&term::neg(rest)), k) } else { (rest, tidy(&term::neg(k))) };
        if let Some(words) = quadric(&self.g, vars).and_then(|q| q.circle_words(vars)) {
            return Some(words);
        }
        let words = format!("{} = {}", crate::views::forms::term_words(&l), crate::views::forms::value_words(&r));
        (words.chars().count() <= 32).then_some(words)
    }
}

impl Reader {
    fn leaf(&mut self, g: Term, vars: &[String]) -> Option<Tree> {
        if self.curves.len() >= MOST {
            return None;
        }
        // |u| は、u の符号で場合を分ける
        if let Some(u) = absolute(&g) {
            let bars = term::call(Func::Abs, vec![u.clone()]);
            let mut half = |s: Term| -> Option<Tree> {
                let inside = tidy(&replaced(&g, &bars, &s));
                Some(Tree::All(vec![self.leaf(tidy(&s), vars)?, self.leaf(inside, vars)?]))
            };
            return Some(Tree::Any(vec![half(u.clone())?, half(term::neg(u))?]));
        }
        if let Some(k) = self.curves.iter().position(|c| c.g == g) {
            return Some(Tree::Leaf(k));
        }
        let curve = Curve::new(g, vars)?;
        self.curves.push(curve);
        Some(Tree::Leaf(self.curves.len() - 1))
    }
}

/// 式の中の |u| の u
fn absolute(t: &Term) -> Option<Term> {
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 => absolute(&v[0]).or_else(|| Some(v[0].clone())),
        Term::Fn(_, v) | Term::Add(v) | Term::Mul(v) => v.iter().find_map(absolute),
        Term::Pow(b, e) => absolute(b).or_else(|| absolute(e)),
        _ => None,
    }
}

/// 式の中の `from` を `to` に替えた式
fn replaced(t: &Term, from: &Term, to: &Term) -> Term {
    if t == from {
        return to.clone();
    }
    let all = |v: &[Term]| v.iter().map(|t| replaced(t, from, to)).collect::<Vec<_>>();
    match t {
        Term::Add(v) => term::add(all(v)),
        Term::Mul(v) => term::mul(all(v)),
        Term::Pow(b, e) => term::pow(replaced(b, from, to), replaced(e, from, to)),
        Term::Fn(f, v) => term::call(*f, all(v)),
        _ => t.clone(),
    }
}

impl Book<'_> {
    /// 集合の和・共通部分・差の、並び（記号 1 種類だけ。混ざったときは、括弧の付け方で意味が変わるので読まない）
    pub(super) fn joined_sets(&self, set: &str) -> Option<(char, Vec<String>)> {
        let set = bare(set);
        let found: Vec<(char, Vec<String>)> = ['∪', '∩', '∖']
            .into_iter()
            .filter_map(|c| {
                let parts = crate::views::split_outside(set, c)?;
                (parts.len() > 1).then(|| (c, parts.into_iter().map(|p| p.text.trim().to_string()).collect()))
            })
            .collect();
        match &found[..] {
            [one] => Some(one.clone()),
            _ => None,
        }
    }

    /// 平面の集合の条件の木（直せなければ None）
    fn tree(&self, set: &str, vars: &[String], out: &mut Reader, depth: usize) -> Option<Tree> {
        let set = bare(set);
        if depth >= DEEP || set.is_empty() {
            return None;
        }
        if let Some((sign, parts)) = self.joined_sets(set) {
            let mut list = Vec::new();
            for (k, p) in parts.iter().enumerate() {
                let turned = sign == '∖' && k > 0;
                out.taken ^= turned;
                let one = self.tree(p, vars, out, depth + 1);
                out.taken ^= turned;
                list.push(one?);
            }
            return Some(match sign {
                '∪' => Tree::Any(list),
                '∩' => Tree::All(list),
                _ => {
                    let rest = list.split_off(1).into_iter().map(|t| Tree::Not(Box::new(t)));
                    Tree::All(list.into_iter().chain(rest).collect())
                }
            });
        }
        if let Some(sides) = self.boxes(set, 1).filter(|s| s.len() == 2) {
            out.open |= out.taken;
            let mut all = Vec::new();
            for (v, (a, b)) in vars.iter().zip(sides) {
                for (end, sign) in [(a, 1), (b, -1)] {
                    if matches!(end.replace(' ', "").as_str(), "∞" | "-∞" | "+∞") {
                        continue;
                    }
                    let g = term::mul(vec![Term::int(sign), term::sub(sym(v), self.constant(&end)?)]);
                    all.push(out.leaf(tidy(&g), vars)?);
                }
            }
            return Some(Tree::All(all));
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let [point, conds] = &crate::views::split_outside(inner, '∣')?[..] else { return None };
            let names = point_letters(&point.text)?;
            let mut all = Vec::new();
            for c in crate::views::split_args(&conds.text)? {
                all.push(self.formula(&c.text, &names, vars, out, depth + 1)?);
            }
            return Some(Tree::All(all));
        }
        let name = crate::views::unwritten(set);
        let (args, right) = self.sides(&name).filter(|_| crate::views::written(&name) == set)?;
        if !args.is_empty() || self.params.contains_key(&name) {
            return None;
        }
        self.tree(right, vars, out, depth + 1)
    }

    /// 条件の文 `x^2+y^2<=1`・`(x,y)∈D`・`…∨…` の木
    fn formula(&self, text: &str, names: &[String], vars: &[String], out: &mut Reader, depth: usize) -> Option<Tree> {
        if depth >= DEEP + 4 {
            return None;
        }
        let list = conjuncts(text);
        if list.len() > 1 {
            return Some(Tree::All(list.iter().map(|c| self.formula(c, names, vars, out, depth + 1)).collect::<Option<_>>()?));
        }
        let text = bare(text);
        if let Some(parts) = crate::views::split_outside(text, '∨').filter(|v| v.len() > 1) {
            return Some(Tree::Any(parts.iter().map(|c| self.formula(&c.text, names, vars, out, depth + 1)).collect::<Option<_>>()?));
        }
        if let Some((left, set)) = split_member(text) {
            // 点の文字の組そのものの所属だけ
            let same = point_letters(&left).is_some_and(|p| p == names);
            return if same { self.tree(&set, vars, out, depth + 1) } else { None };
        }
        let t = Text::read(text)?;
        let n = t.toks.len();
        let cuts = t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Rel(_)));
        if cuts.is_empty() || !t.outside(0, n, |k| matches!(t.toks[k].tok, Tok::Sym(_))).is_empty() {
            return None;
        }
        let with: Vec<(String, Term)> = names.iter().cloned().zip(vars.iter().map(|v| sym(v))).collect();
        let mut sides = Vec::new();
        let mut from = 0;
        for c in cuts.iter().copied().chain([n]) {
            sides.push(put(&self.value(&t.slice(from, c), names)?, &with));
            from = c + 1;
        }
        let mut all = Vec::new();
        for (k, c) in cuts.iter().enumerate() {
            let Tok::Rel(rel) = &t.toks[*c].tok else { return None };
            let (l, r) = (sides[k].clone(), sides[k + 1].clone());
            let g = match rel {
                Rel::Le | Rel::Lt => term::sub(r, l),
                Rel::Ge | Rel::Gt => term::sub(l, r),
                _ => return None,
            };
            out.open |= matches!(rel, Rel::Lt | Rel::Gt) != out.taken;
            let g = tidy(&g);
            if let Some(v) = number(&g) {
                // 文字の無い条件: いつも成り立つか、いつも成り立たない
                all.push(if v >= 0.0 { Tree::All(Vec::new()) } else { Tree::Any(Vec::new()) });
                continue;
            }
            all.push(out.leaf(g, vars)?);
        }
        Some(Tree::All(all))
    }

    /// 平面の集合の文を、切り分けた鎖に。平面でない・直せない範囲は None
    pub(super) fn swept(&self, set: &str, names: Option<&[String]>) -> Result<Option<Chain>, String> {
        let Some(vars) = self.planar_letters(set, 0).or_else(|| names.filter(|n| n.len() == 2).map(<[String]>::to_vec)) else { return Ok(None) };
        // y について解けなければ、x と y を入れ替えて（向きは逆）
        for turned in [false, true] {
            let order = if turned { vec![vars[1].clone(), vars[0].clone()] } else { vars.clone() };
            let mut reader = Reader::default();
            let Some(tree) = self.tree(set, &order, &mut reader, 0) else { continue };
            if !turned {
                if let Some(c) = petals(&tree, &reader, &vars) {
                    return Ok(Some(c));
                }
            }
            if let Some(c) = cut_up(&tree, &reader, &order, turned)? {
                return Ok(Some(c));
            }
        }
        Ok(None)
    }

    /// 集合の点の文字の組（始めに見つかったもの。区間の直積だけなら x, y）
    fn planar_letters(&self, set: &str, depth: usize) -> Option<Vec<String>> {
        let set = bare(set);
        if depth >= DEEP {
            return None;
        }
        if let Some((_, parts)) = self.joined_sets(set) {
            let own: Vec<Vec<String>> = parts.iter().map(|p| self.planar_letters(p, depth + 1)).collect::<Option<_>>()?;
            return own.iter().find(|v| **v != ["x", "y"]).or(own.first()).cloned();
        }
        if let Some(sides) = self.boxes(set, 1) {
            return (sides.len() == 2).then(|| vec!["x".into(), "y".into()]);
        }
        if let Some(inner) = set.strip_prefix('⦃').and_then(|s| s.strip_suffix('⦄')) {
            let parts = crate::views::split_outside(inner, '∣')?;
            return point_letters(&parts.first()?.text).filter(|v| v.len() == 2 && v.iter().all(|v| !self.params.contains_key(v) && self.sides(v).is_none()));
        }
        let name = crate::views::unwritten(set);
        let (args, right) = self.sides(&name).filter(|_| crate::views::written(&name) == set)?;
        if args.is_empty() { self.planar_letters(right, depth + 1) } else { None }
    }
}

/// 点 `(x,y)` の文字の組（文字だけで、重なりの無いもの）
fn point_letters(point: &str) -> Option<Vec<String>> {
    let t = Text::read(point)?;
    let n = t.toks.len();
    (t.tok(0) == Some(&Tok::LParen) && t.close(0) == Some(n - 1)).then_some(())?;
    let v: Vec<String> = t.split(1, n - 1, &Tok::Comma).into_iter().map(|(a, b)| if b == a + 1 { t.var(a).map(String::from) } else { None }).collect::<Option<_>>()?;
    (1..v.len()).all(|k| !v[..k].contains(&v[k])).then_some(v)
}

/// 2 本の曲線が会う x の式: $y$ を消した終結式（値から補間する）
fn crossing(a: &Curve, b: &Curve) -> Option<Poly> {
    let (m, n) = (a.rows.len() - 1, b.rows.len() - 1);
    if m == 0 || n == 0 {
        return Some(Poly::constant(Rat::ONE));
    }
    let deep = |c: &Curve| c.rows.iter().map(|p| p.deg().max(0) as usize).max().unwrap_or(0);
    let size = n * deep(a) + m * deep(b);
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    let mut k = 0i64;
    while xs.len() <= size {
        // 0, 1, −1, 2, −2, …。どちらかの y の次数が下がる点は、値が終結式とずれるので使わない
        let x = Rat::from(crate::exact::num::Int::from(if k % 2 == 1 { (k + 1) / 2 } else { -k / 2 }));
        k += 1;
        if k > 400 {
            return None;
        }
        let at = |c: &Curve| Poly::new(c.rows.iter().map(|p| p.eval(&x)).collect());
        let (p, q) = (at(a), at(b));
        if p.deg() as usize == m && q.deg() as usize == n {
            ys.push(crate::exact::rational_int::resultant(&p, &q));
            xs.push(x);
        }
    }
    Some(poly::interpolate(&xs, &ys))
}

/// 多項式の実根の全部。2 次までの因数は正確な式、ほかは近い分数
fn all_roots(p: &Poly, out: &mut Vec<End>) -> Option<()> {
    if p.deg() < 1 {
        return Some(());
    }
    let budget = Budget::new(200_000);
    let factored = poly::factor(p, &budget);
    let parts: Vec<Poly> = if factored.complete { factored.factors.into_iter().map(|f| f.0).collect() } else { vec![p.clone()] };
    for f in parts.iter().filter(|f| f.deg() > 0) {
        let near = roots::real_roots_f64(f, &budget).ok()?;
        let even = f.deg() == 4 && f.0[1].is_zero() && f.0[3].is_zero();
        let exact = if f.deg() <= 2 || even { real_poly_roots(f, &budget).ok().filter(|v| v.len() == near.len()) } else { None };
        for (k, x) in near.iter().enumerate() {
            let own = exact.as_ref().map(|v| v[k].clone()).filter(|t| number(t).is_some_and(|v| (v - x).abs() < 1e-9 * (1.0 + x.abs())));
            let rough = own.is_none();
            let at = match own {
                Some(t) => tidy(&t),
                None => Term::Num(crate::exact::num::rat_of_literal(*x)?),
            };
            if let Some(old) = out.iter_mut().find(|e| (e.near - x).abs() < 1e-11 * (1.0 + x.abs())) {
                if old.rough && !rough {
                    *old = End { at, near: *x, rough };
                }
                continue;
            }
            out.push(End { at, near: *x, rough });
        }
    }
    Some(())
}

/// 曲線 1 本で囲んだ範囲 $P_j(x,y)\ge P_k(x,y)$（$P_j$・$P_k$ は次数 $j<k$ の同次式で、$P_k$ はどの向きでも正）を、花びらに分ける
fn petals(tree: &Tree, reader: &Reader, vars: &[String]) -> Option<Chain> {
    fn single(t: &Tree) -> bool {
        match t {
            Tree::Leaf(k) => *k == 0,
            Tree::All(v) | Tree::Any(v) => v.len() == 1 && single(&v[0]),
            Tree::Not(_) => false,
        }
    }
    let [curve] = &reader.curves[..] else { return None };
    if !single(tree) {
        return None;
    }
    // 次数ごとに、y^k x^i の係数（k の順）
    let mut parts: BTreeMap<usize, Vec<Rat>> = BTreeMap::new();
    for (k, row) in curve.rows.iter().enumerate() {
        for (i, c) in row.0.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
            let list = parts.entry(i + k).or_default();
            list.resize(list.len().max(k + 1), Rat::ZERO);
            list[k] = c.clone();
        }
    }
    let [(low, p), (high, q)] = &parts.into_iter().collect::<Vec<_>>()[..] else { return None };
    if *low == 0 {
        return None;
    }
    let name = ["theta", "alpha", "t", "tau"].into_iter().find(|v| !vars.iter().any(|w| w == v))?;
    let r = ["r", "rho", "s", "q"].into_iter().find(|v| !vars.iter().any(|w| w == v))?;
    let theta = sym(name);
    let (cos, sin) = (term::call(Func::Cos, vec![theta.clone()]), term::call(Func::Sin, vec![theta.clone()]));
    let along = |c: &[Rat], d: usize| {
        let sum = c.iter().enumerate().map(|(k, c)| term::mul(vec![Term::Num(c.clone()), term::pow(cos.clone(), Term::int((d - k) as i64)), term::pow(sin.clone(), Term::int(k as i64))])).collect();
        let t = term::add(sum);
        super::normal::polynomial(&t).unwrap_or_else(|| tidy(&t))
    };
    let (up, down) = (along(p, *low), tidy(&term::neg(along(q, *high))));
    let pi = |n: i64, d: u64| term::mul(vec![Term::rat(n, d), Term::Atom(Atom::Pi)]);
    if !super::shapes::positive_on(&down, &[Arg { name: name.into(), lo: Term::zero(), hi: pi(2, 1) }]) {
        return None;
    }
    // P_j が 0 になる向き: tan θ の根と、θ = π/2
    let mut slopes = Vec::new();
    all_roots(&Poly::new(p.clone()), &mut slopes)?;
    let mut turns: Vec<End> = slopes.iter().map(|e| Some(tidy(&term::call(Func::Atan, vec![e.at.clone()]))).map(|at| End { near: e.near.atan(), at, rough: e.rough })).collect::<Option<_>>()?;
    if p.len() <= *low {
        turns.push(End { at: pi(1, 2), near: std::f64::consts::FRAC_PI_2, rough: false });
    }
    turns.sort_by(|a, b| a.near.total_cmp(&b.near));
    let later = |e: &End, k: i64| End { at: tidy(&term::add(vec![e.at.clone(), pi(k, 1)])), near: e.near + k as f64 * std::f64::consts::PI, rough: e.rough };
    let spans: Vec<(End, End)> = if turns.is_empty() {
        vec![(End { at: Term::zero(), near: 0.0, rough: false }, End { at: pi(2, 1), near: 2.0 * std::f64::consts::PI, rough: false })]
    } else {
        let all: Vec<End> = turns.iter().cloned().chain(turns.iter().map(|e| later(e, 1))).chain(turns.first().map(|e| later(e, 2))).collect();
        all.windows(2).map(|w| (w[0].clone(), w[1].clone())).collect()
    };
    let sign = |x: f64| p.iter().enumerate().map(|(k, c)| c.to_f64().value() * x.cos().powi((low - k) as i32) * x.sin().powi(k as i32)).sum::<f64>();
    let reach = tidy(&term::pow(term::div(up, down), Term::rat(1, (high - low) as u64)));
    let point = |r: Term| vec![tidy(&term::mul(vec![r.clone(), cos.clone()])), tidy(&term::mul(vec![r, sin.clone()]))];
    let label = curve.label(vars).unwrap_or_else(|| "囲む曲線".into());
    let (mut cells, mut edge) = (Vec::new(), Vec::new());
    for (a, b) in spans.iter().filter(|(a, b)| sign((a.near + b.near) / 2.0) > 0.0) {
        let turn = Arg { name: name.into(), lo: a.at.clone(), hi: b.at.clone() };
        let base = Cell { args: vec![turn.clone()], comps: point(reach.clone()), weight: Term::one(), label: String::new(), face_of: None, rough: a.rough || b.rough, bent: !turns.is_empty(), marks: Vec::new() };
        // (θ, r) の順は、(x, y) と逆の向き
        cells.push(Cell { args: vec![turn, Arg { name: r.into(), lo: Term::zero(), hi: reach.clone() }], comps: point(sym(r)), weight: Term::int(-1), ..base.clone() });
        edge.push(base);
    }
    if cells.is_empty() {
        return None;
    }
    let many = edge.len() > 1;
    edge.iter_mut().enumerate().for_each(|(k, c)| c.label = if many { format!("{label}（{}）", k + 1) } else { label.clone() });
    let sense = vec![format!("座標の順 ({}) が正", vars.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", "))];
    Some(Chain { dims: 2, n: 2, coords: Some(vars.to_vec()), cells, sense, open: reader.open, edge: Some(edge), fine: true, ..Default::default() })
}

fn cut_up(tree: &Tree, reader: &Reader, vars: &[String], turned: bool) -> Result<Option<Chain>, String> {
    let curves = &reader.curves;
    let mut ends: Vec<End> = Vec::new();
    let mut found = || -> Option<()> {
        for (i, a) in curves.iter().enumerate() {
            for p in a.turns()? {
                all_roots(&p, &mut ends)?;
            }
            for b in &curves[i + 1..] {
                let p = crossing(a, b)?;
                // 終結式が 0: 同じ曲線か、曲線の一部が同じ。同じ曲線（定数倍）だけを許す
                if p.is_zero() && !proportional(a, b) {
                    return None;
                }
                all_roots(&p, &mut ends)?;
            }
        }
        Some(())
    };
    if found().is_none() {
        return Ok(None);
    }
    ends.sort_by(|a, b| a.near.total_cmp(&b.near));
    let Some(branches) = curves.iter().enumerate().map(|(k, c)| c.branches(k)).collect::<Option<Vec<_>>>().map(|v| v.concat()) else { return Ok(None) };
    // 間ごとに、範囲に入る帯。外の 2 つの間に範囲があれば、どこまでも続く範囲
    let bands = |x: f64| -> Option<Vec<(Branch, Branch)>> {
        let mut heights: Vec<(f64, Branch)> = branches.iter().filter_map(|b| Some((curves[b.curve].height(*b, x)?, *b))).collect();
        heights.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        // 同じ曲線を 2 度書いた条件の枝は、1 本に
        heights.dedup_by(|b, a| (a.0 - b.0).abs() <= 1e-10 * (1.0 + a.0.abs()));
        let inside = |y: f64| tree.holds(&|k| curves[k].rows.iter().rev().fold(0.0, |s, c| s * y + value(c, x)) >= 0.0);
        let (Some(first), Some(last)) = (heights.first(), heights.last()) else {
            return if inside(0.0) { None } else { Some(Vec::new()) };
        };
        if inside(first.0 - 1.0 - first.0.abs()) || inside(last.0 + 1.0 + last.0.abs()) {
            return None;
        }
        let mut out: Vec<(Branch, Branch)> = Vec::new();
        let mut joined = false;
        for w in heights.windows(2) {
            let yes = inside((w[0].0 + w[1].0) / 2.0);
            if yes {
                match out.last_mut().filter(|_| joined) {
                    Some(l) => l.1 = w[1].1,
                    None => out.push((w[0].1, w[1].1)),
                }
            }
            joined = yes;
        }
        Some(out)
    };
    let outside = |x: f64| bands(x).is_some_and(|v| v.is_empty());
    let (Some(first), Some(last)) = (ends.first(), ends.last()) else { return Ok(None) };
    if !outside(first.near - 1.0 - first.near.abs()) || !outside(last.near + 1.0 + last.near.abs()) {
        return Ok(None);
    }
    let mut slabs = Vec::new();
    for (k, w) in ends.windows(2).enumerate() {
        let Some(b) = bands((w[0].near + w[1].near) / 2.0) else { return Ok(None) };
        slabs.push(Slab { from: k, bands: b });
    }
    if slabs.iter().all(|s| s.bands.is_empty()) {
        return Err("範囲が空です（条件を満たす点がありません）".into());
    }
    let plan = Plan { curves, vars, ends: &ends, slabs: &slabs, turned };
    let (Some(cells), Some(edge)) = (plan.inside(), plan.edge()) else { return Ok(None) };
    let own = if turned { vec![vars[1].clone(), vars[0].clone()] } else { vars.to_vec() };
    let sense = vec![format!("座標の順 ({}) が正", own.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join(", "))];
    Ok(Some(Chain { dims: 2, n: 2, coords: Some(own), cells, sense, open: reader.open, edge: Some(edge), fine: true, ..Default::default() }))
}

/// 定数倍の曲線か
fn proportional(a: &Curve, b: &Curve) -> bool {
    let (Some(p), Some(q)) = (a.rows.last(), b.rows.last()) else { return false };
    a.rows.len() == b.rows.len() && a.rows.iter().zip(&b.rows).all(|(c, d)| c.scale(&q.lc()).sub(&d.scale(&p.lc())).is_zero())
}

/// 切り分けた結果
struct Plan<'a> {
    curves: &'a [Curve],
    vars: &'a [String],
    ends: &'a [End],
    slabs: &'a [Slab],
    /// 文字の並び `vars` が、もとの (x, y) と逆
    turned: bool,
}

/// 縁の弧 1 本: 媒介変数の範囲と、進む向き
#[derive(Clone)]
struct Arc {
    lo: End,
    hi: End,
    forward: bool,
}

impl Plan<'_> {
    fn path(&self, b: Branch) -> Option<Term> {
        self.curves[b.curve].path(b, &self.vars[0])
    }

    /// 点の成分を、もとの並びで
    fn point(&self, x: Term, y: Term) -> Vec<Term> {
        if self.turned { vec![y, x] } else { vec![x, y] }
    }

    fn weight(&self, plus: bool) -> Term {
        Term::int(if plus != self.turned { 1 } else { -1 })
    }

    /// 帯の片。となりと同じ枝の帯は、つないで 1 つに
    fn inside(&self) -> Option<Vec<Cell>> {
        let mut runs: Vec<((Branch, Branch), usize, usize)> = Vec::new();
        for s in self.slabs {
            for b in &s.bands {
                match runs.iter_mut().find(|r| r.0 == *b && r.2 == s.from) {
                    Some(r) => r.2 = s.from + 1,
                    None => runs.push((*b, s.from, s.from + 1)),
                }
            }
        }
        runs.iter()
            .map(|((lo, hi), a, b)| {
                let (x, y) = (&self.vars[0], &self.vars[1]);
                let (from, to) = (&self.ends[*a], &self.ends[*b]);
                Some(Cell {
                    args: vec![Arg { name: x.clone(), lo: from.at.clone(), hi: to.at.clone() }, Arg { name: y.clone(), lo: self.path(*lo)?, hi: self.path(*hi)? }],
                    comps: self.point(sym(x), sym(y)),
                    weight: self.weight(true),
                    label: String::new(),
                    face_of: None,
                    rough: from.rough || to.rough,
                    bent: self.curves[lo.curve].bent() || self.curves[hi.curve].bent(),
                    marks: Vec::new(),
                })
            })
            .collect()
    }

    /// 範囲を左に見て進む縁
    fn edge(&self) -> Option<Vec<Cell>> {
        // 曲線の弧: 下の枝は x が増える向き、上の枝は減る向き
        let mut arcs: BTreeMap<Branch, Vec<(usize, usize, bool)>> = BTreeMap::new();
        for s in self.slabs {
            for (lo, hi) in &s.bands {
                for (b, forward) in [(lo, true), (hi, false)] {
                    let list = arcs.entry(*b).or_default();
                    match list.last_mut().filter(|l| l.1 == s.from && l.2 == forward) {
                        Some(l) => l.1 = s.from + 1,
                        None => list.push((s.from, s.from + 1, forward)),
                    }
                }
            }
        }
        let mut out = Vec::new();
        for (k, c) in self.curves.iter().enumerate() {
            let own: Vec<(Branch, usize, usize, bool)> = arcs.iter().filter(|(b, _)| b.curve == k).flat_map(|(b, v)| v.iter().map(|l| (*b, l.0, l.1, l.2))).collect();
            if own.is_empty() {
                continue;
            }
            let label = c.label(self.vars).unwrap_or_else(|| format!("曲線 {}", k + 1));
            let mut cells = self.round(c, &own).or_else(|| self.sideways(c, &own)).or_else(|| self.along(c, &own))?;
            let many = cells.len() > 1;
            for (j, cell) in cells.iter_mut().enumerate() {
                cell.label = if many { format!("{label}（{}）", j + 1) } else { label.clone() };
            }
            out.extend(cells);
        }
        for (k, e) in self.ends.iter().enumerate() {
            out.extend(self.upright(k, e)?);
        }
        Some(out)
    }

    fn cell(&self, name: &str, arc: &Arc, comps: Vec<Term>, bent: bool) -> Cell {
        Cell {
            args: vec![Arg { name: name.into(), lo: arc.lo.at.clone(), hi: arc.hi.at.clone() }],
            comps,
            weight: self.weight(arc.forward),
            label: String::new(),
            face_of: None,
            rough: arc.lo.rough || arc.hi.rough,
            bent,
            marks: Vec::new(),
        }
    }

    /// 円・楕円・$x^4+y^4=1$ の弧を、角 θ で
    fn round(&self, c: &Curve, own: &[(Branch, usize, usize, bool)]) -> Option<Vec<Cell>> {
        let q = quadric(&c.g, self.vars).or_else(|| homogeneous(&c.g, self.vars))?;
        let name = ["theta", "alpha", "t", "tau"].into_iter().find(|v| !self.vars.iter().any(|w| w == v))?;
        let theta = sym(name);
        let comps = q.loop_at(&theta, self.vars)?;
        let pi = |k: i64| term::mul(vec![Term::int(k), Term::Atom(Atom::Pi)]);
        // 端の点の角: 上の半分なら acos、下の半分なら 2π − acos
        let angle = |b: Branch, end: &End, upper: bool| -> Option<End> {
            let y = put(&self.path(b)?, &[(self.vars[0].clone(), end.at.clone())]);
            let cos = q.cosine(&end.at, &y)?;
            let v = number(&cos)?;
            let turn = if v >= 1.0 - 1e-12 { Term::zero() } else if v <= -1.0 + 1e-12 { pi(1) } else { tidy(&term::call(Func::Acos, vec![cos])) };
            let at = if upper { turn } else { tidy(&term::sub(pi(2), turn)) };
            Some(End { near: number(&at)?, at, rough: end.rough })
        };
        let mut arcs: Vec<Arc> = Vec::new();
        for (b, i, j, forward) in own {
            let (from, to) = (&self.ends[*i], &self.ends[*j]);
            let mid = (from.near + to.near) / 2.0;
            let upper = q.above(mid, c.height(*b, mid)?)?;
            let (p, r) = (angle(*b, from, upper)?, angle(*b, to, upper)?);
            // 上の半分は x が増えると θ が減る
            let (lo, hi) = if upper { (r, p) } else { (p, r) };
            arcs.push(Arc { lo, hi, forward: *forward != upper });
        }
        let mut arcs = merged(arcs);
        // 2π で終わる弧と 0 から始まる弧をつなぐ
        let full = 2.0 * std::f64::consts::PI;
        if let (Some(a), Some(b)) = (arcs.iter().position(|a| a.lo.near.abs() < 1e-11), arcs.iter().position(|a| (a.hi.near - full).abs() < 1e-11)) {
            if a != b && arcs[a].forward == arcs[b].forward {
                let last = arcs[b].clone();
                arcs[a].lo = End { at: tidy(&term::sub(last.lo.at.clone(), pi(2))), near: last.lo.near - full, rough: last.lo.rough };
                arcs.remove(b);
            }
        }
        Some(arcs.iter().map(|a| self.cell(name, a, self.point(comps[0].clone(), comps[1].clone()), false)).collect())
    }

    /// 横向きの放物線 $x=\psi(y)$ の弧を、y で
    fn sideways(&self, c: &Curve, own: &[(Branch, usize, usize, bool)]) -> Option<Vec<Cell>> {
        let (x, y) = (&self.vars[0], &self.vars[1]);
        let rows = poly_in(&c.g, x)?;
        let [rest, by] = &rows[..] else { return None };
        if c.rows.len() < 3 || number(&tidy(by)).is_none_or(|v| v == 0.0) {
            return None;
        }
        let path = tidy(&term::neg(term::div(rest.clone(), by.clone())));
        let mut arcs = Vec::new();
        for (b, i, j, forward) in own {
            let at = |e: &End| -> Option<End> {
                let at = put(&self.path(*b)?, &[(x.clone(), e.at.clone())]);
                Some(End { near: number(&at)?, at, rough: e.rough })
            };
            let (p, q) = (at(&self.ends[*i])?, at(&self.ends[*j])?);
            let rises = q.near > p.near;
            let (lo, hi) = if rises { (p, q) } else { (q, p) };
            arcs.push(Arc { lo, hi, forward: *forward == rises });
        }
        Some(merged(arcs).iter().map(|a| self.cell(y, a, self.point(path.clone(), sym(y)), false)).collect())
    }

    /// ほかの弧を、x で
    fn along(&self, c: &Curve, own: &[(Branch, usize, usize, bool)]) -> Option<Vec<Cell>> {
        let x = &self.vars[0];
        own.iter()
            .map(|(b, i, j, forward)| {
                let arc = Arc { lo: self.ends[*i].clone(), hi: self.ends[*j].clone(), forward: *forward };
                Some(self.cell(x, &arc, self.point(sym(x), self.path(*b)?), c.bent()))
            })
            .collect()
    }

    /// 縦の線 x = (k 番目の端) の上の縁。左だけが範囲なら上向き、右だけなら下向き
    fn upright(&self, k: usize, e: &End) -> Option<Vec<Cell>> {
        let y = &self.vars[1];
        let spans = |s: Option<&Slab>| -> Option<Vec<(End, End)>> {
            let at = |b: Branch| -> Option<End> {
                let at = tidy(&put(&self.path(b)?, &[(self.vars[0].clone(), e.at.clone())]));
                // 曲線が縦に向く端では √(ほぼ 0) になり、小数のままでは上の枝と下の枝がそろわない（円の端 x = 2.3 に長さ 0 の縁が残る）。式の値から
                let near = if e.rough { None } else { number(&at) }.or_else(|| self.curves[b.curve].height(b, e.near))?;
                Some(End { at, near, rough: e.rough })
            };
            s.map_or(Some(Vec::new()), |s| s.bands.iter().map(|(lo, hi)| Some((at(*lo)?, at(*hi)?))).collect())
        };
        let left = spans(if k == 0 { None } else { self.slabs.get(k - 1) })?;
        let right = spans(self.slabs.get(k))?;
        let mut marks: Vec<End> = left.iter().chain(&right).flat_map(|s| [s.0.clone(), s.1.clone()]).collect();
        marks.sort_by(|a, b| a.near.total_cmp(&b.near));
        let same = if e.rough { 1e-7 } else { 1e-8 };
        marks.dedup_by(|a, b| (a.near - b.near).abs() < same * (1.0 + b.near.abs()));
        let mut arcs = Vec::new();
        for w in marks.windows(2) {
            let mid = (w[0].near + w[1].near) / 2.0;
            let inside = |v: &[(End, End)]| v.iter().any(|s| s.0.near < mid && mid < s.1.near);
            let (l, r) = (inside(&left), inside(&right));
            if l != r {
                arcs.push(Arc { lo: w[0].clone(), hi: w[1].clone(), forward: l });
            }
        }
        let arcs = merged(arcs);
        let many = arcs.len() > 1;
        let name = format!("{} = {}", crate::expand::screen_name(&self.vars[0]), super::chains::plainly(&e.at).unwrap_or_else(|| crate::critical::num_text(e.near)));
        Some(
            arcs.iter()
                .enumerate()
                .map(|(j, a)| Cell { label: if many { format!("{name}（{}）", j + 1) } else { name.clone() }, ..self.cell(y, a, self.point(e.at.clone(), sym(y)), false) })
                .collect(),
        )
    }
}

/// 端のつながった、同じ向きの弧をまとめる
fn merged(mut arcs: Vec<Arc>) -> Vec<Arc> {
    arcs.sort_by(|a, b| a.lo.near.total_cmp(&b.lo.near));
    let mut out: Vec<Arc> = Vec::new();
    for a in arcs {
        match out.last_mut().filter(|l| l.forward == a.forward && (l.hi.near - a.lo.near).abs() < 1e-8 * (1.0 + a.lo.near.abs())) {
            Some(l) => l.hi = a.hi,
            None => out.push(a),
        }
    }
    out
}
