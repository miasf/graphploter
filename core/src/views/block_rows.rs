//! 大きさの決まらない $I$・$O$ を並べたブロック行列の行。
//!
//! $\begin{pmatrix}I&O\\O&I\end{pmatrix}=\begin{pmatrix}1&0\\0&1\end{pmatrix}$ のような等式（[`statement`]）は、
//!
//! 1. 必ず成り立つ条件（[`crate::expand::block_sizes`]）で大きさが 1 つに決まれば、その大きさで比べる
//! 2. 全体の大きさから有限個に限られれば、その全部で比べる
//! 3. いくらでも大きくできれば、大きさへの依り方（[`crate::expand::units::Sizes::growth`]）から、有限個の大きさで比べれば全部で言えるときだけ「どの大きさでも」と言う
//!
//! 大きさで答えが変わるときは、変わる例を 2 つ言って、真・偽を言わない。「同じ番号の区切りは同じ大きさ」という補い方を使ったときは、そう書く。
//! $=$ の無い行（[`alone`]）と定義の行（[`defined`]）は、図には昔の補い方（決まらない大きさは一番小さく）を使い、決まっていることと一緒に、そう書く

use crate::eval::Params;
use crate::expand::block_sizes::System;
use crate::expand::units::{self, Growth, Shape, Sizes};
use crate::expand::{isolated, kron_sizes};
use crate::parser::{BinOp, Expr};
use crate::views::matrix_rows::short;

/// 等式の行をどう続けるか
pub(crate) enum Step {
    /// この読み方の行ではない（今までの道）
    Pass,
    /// 大きさの決まった両辺
    With(Expr, Expr),
    Done(Result<(), String>),
}

/// 有限個に限られる分け方の全部で計算する成分の数の目安（時間の守り。120 万で 1 秒ほど）
const ENTRIES: usize = 1_200_000;
/// いくらでも大きくできる大きさを組み合わせて調べる数
pub(super) const GRID: usize = 256;
/// ⊗ の中の $I$ を補ったときの文
pub(super) const KRON_NOTE: &str = "⊗ の中の I は、同じ位置に並ぶ行列と同じ大きさ";
pub(super) const HOW: &str = "I_2 のように大きさを書くと決まります";

/// 式の中に、大きさを周りから決めるものがあるか（$I_n$ の文字 n も）
pub(super) fn relevant(e: &Expr) -> bool {
    units::open_blocks(e) || !units::size_letters(e).is_empty()
}

/// 1 通りの大きさでの真偽。計算できなければ None
fn holds(s: &Sizes, sys: &System, l: &Expr, r: &Expr, params: &Params) -> Option<bool> {
    use crate::exact::term::Term;
    let (l, r) = (s.filled_in(sys, l, false).ok()?, s.filled_in(sys, r, false).ok()?);
    let d = Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r));
    let items = match crate::exact::term_of(&d, params)? {
        Term::Matrix(_, _, v) | Term::Tuple(v) => v,
        t => vec![t],
    };
    let mut rules = Vec::new();
    let mut sure = true;
    for t in items.iter().filter(|t| !t.is_zero()) {
        match if t.is_number() { crate::exact::ball::is_zero(t, &mut rules) } else { None } {
            Some(true) => {}
            Some(false) => return Some(false),
            None => sure = false,
        }
    }
    sure.then_some(true)
}

/// 調べた大きさの、成り立った例・成り立たなかった例と、計算できなかった所があったか
#[derive(Default)]
pub(super) struct Tried {
    pub(super) yes: Option<System>,
    pub(super) no: Option<System>,
    pub(super) failed: bool,
}

impl Tried {
    fn add(&mut self, sys: &System, v: Option<bool>) {
        match v {
            Some(true) => self.yes.get_or_insert_with(|| sys.clone()),
            Some(false) => self.no.get_or_insert_with(|| sys.clone()),
            None => return self.failed = true,
        };
    }

    fn join(&mut self, other: Tried) {
        self.yes = self.yes.take().or(other.yes);
        self.no = self.no.take().or(other.no);
        self.failed |= other.failed;
    }
}

/// `free` のそれぞれを、一番小さい大きさから `count` 通りにした連立（条件に合うものだけ）
pub(super) fn grid(sys: &System, count: usize) -> Vec<System> {
    let mut out = vec![sys.clone()];
    for k in sys.free() {
        let from = sys.least(k);
        out = out
            .iter()
            .flat_map(|s| {
                (from..from + count).filter_map(|n| {
                    let mut t = s.clone();
                    // ほかの条件からもう決まった大きさは、そのまま（同じ組は 1 回だけ）
                    match t.size(k) {
                        Some(_) if n > from => return None,
                        Some(_) => {}
                        None => t.set(k, n).and_then(|()| t.strong())?,
                    }
                    Some(t)
                })
            })
            .take(GRID)
            .collect();
    }
    out.retain(|s| s.open().is_empty());
    out
}

/// 決まらない大きさの全部について言えること
pub(super) struct Found {
    pub(super) tried: Tried,
    /// 調べた大きさで、全部の大きさについて言える
    pub(super) proven: bool,
    /// いくらでも大きくできる大きさがあったか
    pub(super) endless: bool,
}

impl Found {
    /// 全部の大きさで、成り立つか・成り立たないか
    pub(super) fn always(&self) -> Option<bool> {
        match (&self.tried.yes, &self.tried.no) {
            (Some(_), None) if self.proven => Some(true),
            (None, Some(_)) if self.proven => Some(false),
            _ => None,
        }
    }
}

/// 全部を調べる分け方の数: 小さい行列ほど多く
pub(super) fn ways(sys: &System) -> usize {
    let n = sys.sums.iter().filter_map(|(t, _)| sys.size(*t)).max().unwrap_or(1);
    (ENTRIES / (n * n)).max(100)
}

/// あり得る大きさの全部で比べる。選び方が多すぎれば None
pub(super) fn compare(s: &Sizes, sys: &System, l: &Expr, r: &Expr, params: &Params) -> Option<Found> {
    let look = |systems: Vec<System>| {
        let mut t = Tried::default();
        for q in systems {
            t.add(&q, holds(s, &q, l, r, params));
        }
        t
    };
    let growth = s.growth(l).zip(s.growth(r)).filter(|_| !s.tangled);
    let count = growth.map(|(a, b)| if (a, b) == (Growth::Fixed, Growth::Fixed) { 1 } else { a.terms() + b.terms() });
    let mut found = Found { tried: Tried::default(), proven: true, endless: false };
    for sys in sys.solutions(ways(sys))? {
        // 成り立つ例と成り立たない例があれば、残りを調べても答えは同じ
        if found.tried.yes.is_some() && found.tried.no.is_some() {
            found.proven = false;
            break;
        }
        if sys.open().is_empty() {
            found.tried.join(look(vec![sys]));
            continue;
        }
        found.endless = true;
        let full = count.filter(|n| sys.regular() && n.checked_pow(sys.free().len() as u32).is_some_and(|n| n <= GRID));
        // 組の一部が条件に合わなければ、全部は確かめられていない
        let full = full.filter(|n| grid(&sys, *n).len() == n.pow(sys.free().len() as u32));
        let Some(n) = full else {
            found.proven = false;
            found.tried.join(look(grid(&sys, 3)));
            continue;
        };
        let t = look(grid(&sys, n));
        // 大きさによらない式の「偽」は、1 つの大きさで言える。ほかの式の「偽」は、ほかの大きさで成り立つかもしれない
        if t.no.is_some() && n > 1 && !(t.yes.is_none() && never(s, &sys, growth, l, r, params)) {
            found.proven = false;
            if t.yes.is_none() {
                found.tried.join(look(grid(&sys, 6)));
            }
        }
        found.tried.join(t);
    }
    found.proven &= !found.tried.failed;
    Some(found)
}

/// 数の両辺の差が、どの大きさでも 0 にならないと言えるか（差が大きさによらず一定か、大きさ 1 つの 1 次式で、0 になる大きさが無い）
fn never(s: &Sizes, sys: &System, growth: Option<(Growth, Growth)>, l: &Expr, r: &Expr, params: &Params) -> bool {
    let Some((a, b)) = growth else { return false };
    let points = grid(sys, a.terms() + b.terms() + 1);
    let gap = |q: &System| {
        let (l, r) = (s.filled_in(q, l, false).ok()?, s.filled_in(q, r, false).ok()?);
        let d = crate::exact::term_of(&Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r)), params)?;
        d.as_rat().map(|d| d.to_f64().value())
    };
    let Some(gaps) = points.iter().map(gap).collect::<Option<Vec<f64>>>() else { return false };
    let [first, next, ..] = gaps.as_slice() else { return false };
    if gaps.iter().any(|d| d.abs() >= 1e9) || *first == 0.0 {
        return false;
    }
    if gaps.iter().all(|d| d == first) {
        return true;
    }
    let line = |g: Growth| matches!(g, Growth::Fixed | Growth::Linear);
    if sys.free().len() != 1 || !line(a) || !line(b) {
        return false;
    }
    // 初めの大きさから k だけ大きいとき first + k(next − first)
    let k = -first / (next - first);
    k < -1e-9 || (k - k.round()).abs() > 1e-9
}

/// ブロック行列の入った等式（`different` なら ≠）。大きさが決まれば、両辺をその大きさにして返す
pub(crate) fn statement(source: &str, l: &Expr, r: &Expr, different: bool, params: &Params) -> Step {
    if !relevant(l) && !relevant(r) {
        return Step::Pass;
    }
    let restored = |e: &Expr| crate::judge::literal::restored_expr(source, e);
    let Some((l0, r0)) = restored(l).zip(restored(r)) else { return Step::Pass };
    let mut of = |e: &Expr| units::shape_of(e, params);
    let placed = kron_sizes::filled(&[&l0, &r0], &mut of);
    let kron = placed.is_some();
    let (l0, r0) = match placed.map(|v| <[Expr; 2]>::try_from(v)) {
        Some(Ok([l, r])) => (l, r),
        _ => (l0, r0),
    };
    if kron {
        crate::expand::add_note(KRON_NOTE);
        if !relevant(&l0) && !relevant(&r0) {
            return Step::With(l0, r0);
        }
    }
    let mut letters = units::size_letters(&l0);
    letters.extend(units::size_letters(&r0));
    letters.sort();
    letters.dedup();
    let mut of = |e: &Expr| units::shape_of(e, params);
    let mut again = |e: &Expr| units::shape_of(e, params);
    let mut s = Sizes::reading(&mut of, &letters);
    // 同じ書き方の行列は、同じ大きさ。それでは合わなければ、別々の大きさ
    s.alike = Some(Default::default());
    let mut both = read_both(&mut s, &l0, &r0);
    if both.is_none() {
        s = Sizes::reading(&mut again, &letters);
        both = read_both(&mut s, &l0, &r0);
    }
    let Some((l1, r1)) = both else {
        // 今までの道が両辺の値を出せて、大きさも同じなら、そちら
        let old = |e: &Expr| units::shape_of(e, params);
        return match s.sys.clash.take() {
            Some(why) if old(l).is_none() || old(r).is_none() || old(l) != old(r) => Step::Done(Err(format!("ブロック行列の大きさが合いません（{why}）"))),
            _ => Step::Pass,
        };
    };
    // 文字 n の大きさが、相手から決まるか、ほかの文字と同じでなければならないとき
    let fixed: Vec<String> = letters.iter().filter_map(|n| Some(format!("{n} = {}", s.sys.size(s.letters[n])?))).collect();
    let tied = letters.iter().enumerate().filter_map(|(k, n)| letters[..k].iter().find(|m| s.sys.size(s.letters[n]).is_none() && s.sys.root(s.letters[*m]) == s.sys.root(s.letters[n])).map(|m| format!("{m} = {n}")));
    let only: Vec<String> = fixed.into_iter().chain(tied).collect();
    if !only.is_empty() {
        crate::expand::add_note(&format!("大きさが合うのは {} のときだけ", only.join("、")));
    }
    if s.sys.open().is_empty() {
        // 今までの道が読める行は、今までの道
        let old = |e: &Expr, made: &Expr| !units::open_blocks(e) || s.filled_in(&s.sys, made, false).is_ok_and(|m| units::shape_of(&m, params) == units::shape_of(e, params) && !mentions_unit(e, params));
        if !kron && letters.is_empty() && old(l, &l1) && old(r, &r1) {
            return Step::Pass;
        }
        return match (s.filled_in(&s.sys, &l1, false), s.filled_in(&s.sys, &r1, false)) {
            (Ok(l), Ok(r)) => Step::With(l, r),
            (Err(e), _) | (_, Err(e)) => Step::Done(Err(e)),
        };
    }
    super::note_sliders(source, params);
    let mut used = [l, r].map(|e| crate::expand::reached_in(e, params)).concat();
    used.sort();
    used.dedup();
    crate::expand::note_params(&used);
    let when = crate::claim::when_text(&used, params);
    let too_many = || {
        crate::expand::set_kind(format!("真か偽か決められません（ブロックの大きさの選び方が多すぎて、全部は調べられません。{HOW}）"));
        Step::Done(Ok(()))
    };
    let Some(found) = compare(&s, &s.sys, &l1, &r1, params) else { return too_many() };
    let (yes, no) = (found.tried.yes.as_ref(), found.tried.no.as_ref());
    if yes.is_none() && no.is_none() {
        if !found.tried.failed {
            return Step::Done(Err("ブロック行列の大きさが合いません（両辺の行と列の数を合わせられる分け方がありません）".into()));
        }
        // どの大きさでも計算できない（逆行列が無いなど）。理由は今までの道が言う
        return Step::Pass;
    }
    let say = Say { s: &s, letters: &letters };
    // 決まらないのが文字 n だけなら、「どの n でも」の文
    let every = s.sys.free().iter().all(|k| say.letter(*k).is_some());
    let truth = |v: bool, why: String| format!("{}{when}（{why}）", if v != different { "成り立つ（真）" } else { "成り立たない（偽）" });
    let kind = match (found.always(), yes, no) {
        (_, _, Some(no)) if every => truth(false, format!("{} のとき", say.values(no).join("、"))),
        (Some(v), ..) if every => truth(v, format!("どの {} でも", letters.join("・"))),
        (Some(v), ..) if found.endless => truth(v, "ブロックの I・O がどの大きさでも".into()),
        (Some(v), ..) => truth(v, "ブロックの大きさは 1 つに決まらないが、どの分け方でも".into()),
        (None, ..) => {
            // 同じ番号の区切りは同じ大きさ、と補えば決まるか
            let mut same = s.sys.clone();
            let aligned = if same.aligned() == Some(true) { compare(&s, &same, &l1, &r1, params).and_then(|f| f.always()) } else { None };
            let part = |v: bool| if v != different { "成り立つ" } else { "成り立たない" };
            match (aligned, yes, no) {
                (Some(v), ..) => {
                    let other = if v { no } else { yes }.map_or(String::new(), |q| format!("。{}{}", say.sizes(q), part(!v)));
                    truth(v, format!("同じ番号の区切りが同じ大きさのとき{other}"))
                }
                (None, Some(yes), Some(no)) => format!("真か偽かは、ブロックの大きさで変わります（{}{}、{}{}）{when}。{HOW}", say.sizes(yes), part(true), say.sizes(no), part(false)),
                _ => format!("真か偽か決められません（{}。調べた大きさでは{}が、全部の大きさでは確かめていません）{when}。{HOW}", say.facts(), part(yes.is_some())),
            }
        }
    };
    crate::expand::set_kind(kind);
    Step::Done(Ok(()))
}

/// 両辺を読み、同じ大きさとする。必ず成り立つ条件で決まるものは決める
pub(super) fn read_both(s: &mut Sizes, l: &Expr, r: &Expr) -> Option<(Expr, Expr)> {
    let is_zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    let o = Expr::Var("O".into());
    let ((a, l1), (b, r1)) = if is_zero(l) {
        let r = s.read(r)?;
        (if matches!(r.0, Shape::Mat(..)) { s.read(&o)? } else { s.read(l)? }, r)
    } else {
        let l = s.read(l)?;
        let r = if is_zero(r) && matches!(l.0, Shape::Mat(..)) { &o } else { r };
        let r = s.read(r)?;
        (l, r)
    };
    s.equal(a, b)?;
    s.sys.strong()?;
    Some((l1, r1))
}

/// ブロックの区切りの違う積 $(P\ Q)\binom RS$ があれば、両側の区切りを合わせて細かくすることを言う文
/// （値は、並べてから掛けるので同じ。$PR+QS$ とは書けない）
pub(crate) fn cuts(exprs: &[&Expr], params: &Params) -> Option<String> {
    let blocks = std::cell::Cell::new(0);
    for e in exprs {
        e.rewrite(&|x| {
            if let Expr::Matrix { items, .. } = x {
                blocks.set(blocks.get() + usize::from(items.len() > 1 && items.iter().any(|c| matches!(c, Expr::Var(_)))));
            }
            None
        });
    }
    if blocks.get() < 2 {
        return None;
    }
    let mut of = |e: &Expr| units::shape_of(e, params);
    for e in exprs {
        let mut s = Sizes::reading(&mut of, &[]);
        // 大きさの分かっている式も、升まで読む
        s.deep = true;
        if s.read(e).is_none() || s.sys.strong().is_none() {
            continue;
        }
        let total = |slots: &Vec<usize>| s.sys.sums.iter().find(|(_, p)| p == slots).map(|(t, _)| s.sys.root(*t));
        let sizes = |slots: &Vec<usize>| slots.iter().map(|k| s.sys.size(*k)).collect::<Option<Vec<usize>>>();
        for (a, b) in s.blocks.iter().flat_map(|a| s.blocks.iter().map(move |b| (a, b))) {
            if a.wide.len() < 2 || b.high.len() < 2 || total(&a.wide).is_none() || total(&a.wide) != total(&b.high) {
                continue;
            }
            let Some((x, y)) = sizes(&a.wide).zip(sizes(&b.high)).filter(|(x, y)| x != y) else { continue };
            let ends = |v: &[usize]| v.iter().scan(0, |t, n| { *t += n; Some(*t) }).collect::<Vec<_>>();
            let mut all = [ends(&x), ends(&y)].concat();
            all.sort_unstable();
            all.dedup();
            let fine: Vec<usize> = all.iter().scan(0, |t, n| Some(n - std::mem::replace(t, *n))).collect();
            let text = |v: &[usize]| v.iter().map(|n| n.to_string()).collect::<Vec<_>>().join("＋");
            return Some(format!("左の列の区切り {} と右の行の区切り {} は違うので、{} に細かく分けて計算", text(&x), text(&y), text(&fine)));
        }
    }
    None
}

/// 展開しても、大きさを書かない $I$・$O$ が文字のまま残るか（今までの道では読めない）。読めない式も
fn mentions_unit(e: &Expr, params: &Params) -> bool {
    let Ok(v) = isolated(|| crate::expand::expand(e, params)) else { return true };
    let mut names = Vec::new();
    v.collect_vars(&mut names);
    names.into_iter().any(|n| units::unsized_unit(&Expr::Var(n)).is_some())
}

// ---------------------------------------------------------------------------
// 値の行と定義の行
// ---------------------------------------------------------------------------

/// $=$ などの無い行。大きさの決まらないブロック行列の値なら、決まっていることを言う（図を描ける行は、None を返して注を足す）
pub(crate) fn alone(source: &str, params: &Params) -> Option<Result<(), String>> {
    let e = crate::parser::parse_with(source, &crate::expand::names()).ok()?;
    if !relevant(&e) {
        if let Some(t) = cuts(&[&e], params) {
            crate::expand::add_note(&t);
        }
        return None;
    }
    let mut of = |e: &Expr| units::shape_of(e, params);
    if kron_sizes::filled(&[&e], &mut of).is_some() {
        crate::expand::add_note(KRON_NOTE);
        return None;
    }
    let letters = units::size_letters(&e);
    let mut s = Sizes::reading(&mut of, &letters);
    let (shape, made) = s.read(&e)?;
    s.sys.strong()?;
    if s.sys.open().is_empty() {
        return None;
    }
    let drawn = letters.is_empty() && !kron_sizes::unsettled(&e) && !mentions_unit(&e, params);
    super::note_sliders(source, params);
    // 大きさのほかの理由で計算できない式（逆行列が無いなど）は、その理由を
    if !drawn {
        if let Some(q) = grid(&s.sys, 1).first() {
            if let Err(why) = s.filled_in(q, &made, false).and_then(|e| isolated(|| crate::expand::expand(&e, params))) {
                return Some(Err(why));
            }
        }
    }
    let say = Say { s: &s, letters: &letters };
    let every = "ブロックの I・O がどの大きさでも同じ";
    if let Shape::Scalar = shape {
        let value = |sys: &System| {
            let e = s.filled_in(sys, &made, false).ok()?;
            let v = isolated(|| crate::expand::expand(&e, params)).ok()?;
            Some(crate::expand::numbers(&[v], params)?[0])
        };
        let name = match &e {
            Expr::Op { op, .. } if matches!(op.as_str(), "det" | "tr" | "rank") => op.as_str(),
            _ => "値",
        };
        if let Some(g) = s.growth(&made).filter(|_| s.sys.regular() && !s.tangled && s.sys.free().len() <= 3) {
            // 値 − c の項の数だけ続けて 0 なら、いつでも c
            let points = grid(&s.sys, if g == Growth::Fixed { 1 } else { g.terms() + 1 });
            let values: Vec<f64> = points.iter().filter_map(value).collect();
            let near = |v: f64, w: f64| (w - v).abs() <= 1e-9 * v.abs().max(1.0);
            if let (Some(v), true) = (values.first(), values.len() == points.len()) {
                if values.iter().all(|w| near(*v, *w)) {
                    if drawn {
                        crate::expand::add_note(every);
                        return None;
                    }
                    crate::expand::set_kind(format!("{name} = {}（{}）", short(*v), if letters.is_empty() { every.to_string() } else { format!("どの {} でも", letters.join("・")) }));
                    return Some(Ok(()));
                }
            }
            // 文字 1 つの c^n の倍・1 次式は、n の式で
            if let ([n], [k], [v, w, ..]) = (letters.as_slice(), s.sys.free().as_slice(), values.as_slice()) {
                if s.sys.root(s.letters[n]) == *k && s.sys.least(*k) == 1 {
                    if let Some(t) = closed(g, n, *v, *w) {
                        crate::expand::set_kind(format!("{name} = {t}（どの {n} でも）"));
                        return Some(Ok(()));
                    }
                }
            }
        }
        if !drawn {
            // 違う値の出る大きさを、小さいものから
            let mut shown: Vec<(f64, String)> = Vec::new();
            for q in s.sys.solutions(ways(&s.sys)).unwrap_or_default().iter().flat_map(|q| grid(q, 3)).take(24) {
                if let Some(v) = value(&q).filter(|v| shown.len() < 4 && shown.iter().all(|(w, _)| w != v)) {
                    shown.push((v, format!("{} {}", say.sizes(&q), short(v))));
                }
            }
            if !shown.is_empty() {
                let texts: Vec<String> = shown.into_iter().map(|t| t.1).collect();
                crate::expand::set_kind(format!("{name} の値は、ブロックの大きさによります（{}）。{HOW}", texts.join("、")));
                return Some(Ok(()));
            }
        }
    }
    if drawn {
        // 掛ける相手と区切りをそろえて決めたか
        let mut same = s.sys.clone();
        if same.aligned() == Some(true) && same.open().is_empty() {
            crate::expand::add_note(&format!("区切りの大きさは 1 つに決まらないので、同じ番号の区切りを同じ大きさとした。{HOW}"));
            return None;
        }
        crate::expand::add_note(&format!("決まらない I・O は一番小さい大きさで補った。決まっているのは、{}。{HOW}", say.facts()));
        return None;
    }
    crate::expand::set_kind(format!("大きさの決まらない{}（{}）。{HOW}", if s.blocks.is_empty() { "行列" } else { "ブロック行列" }, say.facts()));
    Some(Ok(()))
}

/// $n=1,2$ での値が v・w の、$Kc^n$ か $a+bn$ の式
fn closed(g: Growth, n: &str, v: f64, w: f64) -> Option<String> {
    let whole = |v: f64| (v - v.round()).abs() < 1e-9 && v.abs() < 1e15;
    match g {
        Growth::Powers(1) if v != 0.0 && w != 0.0 => {
            let c = w / v;
            let k = v / c;
            let base = if c < 0.0 || !whole(c) { format!("({})^{n}", short(c)) } else { format!("{}^{n}", short(c)) };
            (whole(c) && whole(k)).then(|| if k == 1.0 { base } else if k == -1.0 { format!("−{base}") } else { format!("{}·{base}", short(k)) })
        }
        Growth::Linear => {
            let (a, b) = (2.0 * v - w, w - v);
            let slope = if b == 1.0 { n.to_string() } else if b == -1.0 { format!("−{n}") } else { format!("{}{n}", short(b)) };
            let rest = if a == 0.0 { String::new() } else { format!(" {} {}", if a > 0.0 { "+" } else { "−" }, short(a.abs())) };
            (whole(a) && whole(b)).then(|| slope + &rest)
        }
        _ => None,
    }
}

/// 定義の行 $M=\begin{pmatrix}A&O\\O&I\end{pmatrix}$ の右辺の大きさが決まらなければ、補い方を注に書く
pub(crate) fn defined(name: &str, right: &Expr, params: &Params) -> Option<Result<(), String>> {
    if !relevant(right) {
        return None;
    }
    let mut of = |e: &Expr| units::shape_of(e, params);
    if kron_sizes::filled(&[right], &mut of).is_some() {
        crate::expand::add_note(KRON_NOTE);
        return None;
    }
    let letters = units::size_letters(right);
    let mut s = Sizes::reading(&mut of, &letters);
    s.read(right)?;
    s.sys.strong()?;
    if s.sys.open().is_empty() {
        return None;
    }
    let facts = Say { s: &s, letters: &letters }.facts();
    if mentions_unit(right, params) {
        crate::expand::mark_def_line(name, None);
        crate::expand::set_kind(format!("{} の定義（大きさの決まらないブロック行列。{facts}。使う行の、相手の行列か等式から決めます）", crate::expand::screen_name(name)));
        return Some(Ok(()));
    }
    crate::expand::add_note(&format!("決まらない I・O は、使う行の相手の行列から決め、決まらなければ一番小さい大きさで補う。決まっているのは、{facts}"));
    None
}

// ---------------------------------------------------------------------------
// 言い方
// ---------------------------------------------------------------------------

pub(super) struct Say<'a, 'b> {
    pub(super) s: &'a Sizes<'b>,
    pub(super) letters: &'a [String],
}

impl Say<'_, '_> {
    /// 未知数 k が、文字 n の大きさか
    pub(super) fn letter(&self, k: usize) -> Option<&String> {
        self.letters.iter().find(|n| self.s.letters.get(*n).is_some_and(|v| self.s.sys.root(*v) == self.s.sys.root(k)))
    }

    /// 文字の値（「n = 3」）
    fn values(&self, sys: &System) -> Vec<String> {
        self.letters.iter().filter(|n| self.s.sys.size(self.s.letters[*n]).is_none()).filter_map(|n| Some(format!("{n} = {}", sys.size(self.s.letters[n])?))).collect()
    }

    /// 決まらない大きさを `sys` のとおりにしたときの言い方（「I が 2×2 なら」「n = 3 なら」「行を 1＋2、列を 2＋1 に分けると」）
    pub(super) fn sizes(&self, sys: &System) -> String {
        let open = |k: usize| self.s.sys.size(k).is_none();
        let lettered = self.values(sys);
        let free = self.s.sys.free();
        if free.iter().all(|k| self.letter(*k).is_some()) {
            return format!("{} なら", lettered.join("、"));
        }
        let ones: Vec<usize> = self.s.blocks.iter().flat_map(|m| m.spots.iter().filter(|p| p.2 != "O").map(|p| m.high[p.0])).filter(|k| open(*k)).collect();
        if let ([k], [one]) = (free.as_slice(), ones.as_slice()) {
            if let (true, Some(n)) = (self.s.sys.root(*one) == *k, sys.size(*k)) {
                return format!("I が {n}×{n} なら");
            }
        }
        let part = |slots: &Vec<usize>| slots.iter().map(|k| sys.size(*k).map_or("?".into(), |n| n.to_string())).collect::<Vec<_>>().join("＋");
        let blocks: Vec<_> = self.s.blocks.iter().enumerate().filter(|(_, m)| m.high.iter().chain(&m.wide).any(|k| open(*k))).collect();
        let texts = blocks.iter().map(|(b, m)| format!("{}行を {}、列を {}", if blocks.len() > 1 { format!("{} 番目の行列の", b + 1) } else { String::new() }, part(&m.high), part(&m.wide)));
        let texts: Vec<String> = lettered.into_iter().chain(texts).collect();
        if texts.is_empty() { "I がほかの大きさなら".into() } else { format!("{} に分けると", texts.join("、")) }
    }

    /// 決まっていること（「行の高さ 2＋?、列の幅 2＋?」）
    pub(super) fn facts(&self) -> String {
        let sys = &self.s.sys;
        let part = |slots: &Vec<usize>| {
            let v: Vec<String> = slots.iter().map(|k| sys.size(*k).map(|n| n.to_string()).or_else(|| self.letter(*k).cloned()).unwrap_or("?".into())).collect();
            let whole = sys.sums.iter().find(|(_, p)| p == slots).and_then(|(t, _)| sys.size(*t)).filter(|_| v.iter().any(|t| t == "?"));
            format!("{}{}", v.join("＋"), whole.map_or(String::new(), |n| format!("（合計 {n}）")))
        };
        let open: Vec<_> = self.s.blocks.iter().enumerate().filter(|(_, m)| m.high.iter().chain(&m.wide).any(|k| sys.size(*k).is_none())).collect();
        let texts: Vec<String> = open.iter().map(|(b, m)| format!("{}行の高さ {}、列の幅 {}", if open.len() > 1 { format!("{} 番目の行列は ", b + 1) } else { String::new() }, part(&m.high), part(&m.wide))).collect();
        if texts.is_empty() { "I の大きさが、式からは決まらない".into() } else { texts.join("。") }
    }
}
