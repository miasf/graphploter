//! ∀・∃ の中のブロック行列 $\forall A\in M_2(\mathbb R)\ \operatorname{tr}\begin{pmatrix}A&O\\O&I\end{pmatrix}=\operatorname{tr}A+1$ と、
//! 大きさを動かす文 $\forall n\in\mathbb N\ \det\begin{pmatrix}O&I_n\\I_n&O\end{pmatrix}=(-1)^n$。
//!
//! 量化した行列の大きさは範囲から分かるので、$I$・$O$ の大きさは [`super::block_rows`] と同じ連立で決める。
//!
//! 1. 1 つに決まれば、その大きさの行列を入れた文を、今までの判定（[`crate::judge::matrices`]）に渡す
//! 2. 決まらなければ、あり得る大きさごとに判定する。大きさによらない文（[`Growth::Fixed`]）は 1 つの大きさで、結論の等式だけが大きさで変わる
//!    ∀ の文は、項の数だけ続けて真なら、いつでも真（行列を 1 組止めるごとに、大きさについての漸化式になる）。偽は、反例の行列を入れた等式が、
//!    どの大きさでも成り立たないとき
//! 3. 大きさで答えが変わるときは、変わる例を 2 つ言って、真・偽を言わない
//!
//! 量化した $n$（$I_n$ の n）は、どの n でも・1 つでも、をそのまま答える

use std::cell::RefCell;

use super::block_rows::{compare, grid, relevant, ways, Say, GRID, HOW, KRON_NOTE};
use crate::equation::Plot;
use crate::eval::Params;
use crate::expand::block_sizes::System;
use crate::expand::units::{self, Growth, Sizes};
use crate::expand::kron_sizes;
use crate::judge::matrices;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 大きさを変えて判定する回数（時間の守り）
const TRIES: usize = 60;

/// 量化した名前と、その行と列の数
type Scope = Vec<(String, (usize, usize))>;

/// 大きさの文字 n の範囲
enum Range {
    /// この数から先の全部の整数
    From(usize),
    Listed(Vec<usize>),
}

fn whole(e: &Expr) -> Option<usize> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && (1.0..1e6).contains(v) => Some(*v as usize),
        _ => None,
    }
}

/// 1 以上の整数の範囲（ℕ・ℤ∩[k,∞)・{1,2,3}）
fn range(s: &SetE) -> Option<Range> {
    match s {
        SetE::Numbers('ℕ') => Some(Range::From(1)),
        SetE::Finite(v) => Some(Range::Listed(v.iter().map(whole).collect::<Option<_>>()?)),
        SetE::Inter(a, b) => {
            let (z, SetE::Interval { lo, hi, lo_open, hi_open }) = (match (&**a, &**b) {
                (z @ SetE::Numbers(_), i) | (i, z @ SetE::Numbers(_)) => (z, i),
                _ => return None,
            }) else {
                return None;
            };
            if !matches!(z, SetE::Numbers('ℤ' | 'ℕ')) {
                return None;
            }
            let first = match lo {
                e if e.infinity_sign().is_some() && matches!(z, SetE::Numbers('ℕ')) => 1,
                Expr::Num(v) if *v == 0.0 && *lo_open => 1,
                e => whole(e)? + usize::from(*lo_open),
            };
            if hi.infinity_sign().is_some() {
                return Some(Range::From(first));
            }
            let last = whole(hi)? + 1 - usize::from(*hi_open);
            Some(Range::Listed((first..last).collect()))
        }
        _ => None,
    }
}

/// 範囲が、k から先の全部の整数なら k
pub(super) fn from(s: &SetE) -> Option<usize> {
    match range(s)? {
        Range::From(k) => Some(k),
        Range::Listed(_) => None,
    }
}

/// 文の中の式の全部
fn exprs(f: &Formula) -> Vec<Expr> {
    let out = RefCell::new(Vec::new());
    f.rewrite_exprs(&|e| {
        out.borrow_mut().push(e.clone());
        Some(e.clone())
    });
    out.into_inner()
}

fn letters(f: &Formula) -> Vec<String> {
    let mut v: Vec<String> = exprs(f).iter().flat_map(units::size_letters).collect();
    v.sort();
    v.dedup();
    v
}

/// 頭の量化から、大きさの文字を動かすものを外した文と、その文字の範囲
fn sized(f: &Formula, all: &[String]) -> (Vec<(String, Range)>, Formula) {
    fn go(f: &Formula, kind: bool, all: &[String], out: &mut Vec<(String, Range)>) -> Formula {
        match f {
            Formula::Quant { exists, var, range: r, body } if *exists == kind => {
                if let Some(found) = all.contains(var).then(|| r.as_deref().and_then(range)).flatten() {
                    out.push((var.clone(), found));
                    return go(body, kind, all, out);
                }
                Formula::Quant { exists: *exists, var: var.clone(), range: r.clone(), body: Box::new(go(body, kind, all, out)) }
            }
            f => f.clone(),
        }
    }
    let mut out = Vec::new();
    let kind = matches!(f, Formula::Quant { exists: true, .. });
    let body = go(f, kind, all, &mut out);
    (out, body)
}

/// 文の中の両辺の組を、並んだ順に `put` で替えた文。読めない形に大きさの決まらないものがあれば None
fn map(f: &Formula, params: &Params, scope: &RefCell<Scope>, put: &mut dyn FnMut(&Expr, &Expr) -> Option<(Expr, Expr)>) -> Option<Formula> {
    let pair = |a: &Expr, r: Rel, b: &Expr, put: &mut dyn FnMut(&Expr, &Expr) -> Option<(Expr, Expr)>| {
        let (a, b) = put(a, b)?;
        Some(Formula::Chain(Chain { exprs: vec![a, b], rels: vec![r], pos: vec![0; 2] }))
    };
    let mut go = |f: &Formula| map(f, params, scope, put).map(Box::new);
    Some(match f {
        Formula::Not(a) => Formula::Not(go(a)?),
        Formula::Implies(a, b) => Formula::Implies(go(a)?, go(b)?),
        Formula::Iff(a, b) => Formula::Iff(go(a)?, go(b)?),
        Formula::Xor(a, b) => Formula::Xor(go(a)?, go(b)?),
        Formula::And(v) => Formula::And(v.iter().map(|g| map(g, params, scope, put)).collect::<Option<_>>()?),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| map(g, params, scope, put)).collect::<Option<_>>()?),
        Formula::Chain(c) if c.rels.len() == 1 => pair(&c.exprs[0], c.rels[0], &c.exprs[1], put)?,
        Formula::Chain(c) if c.rels.len() > 1 => {
            let v = c.rels.iter().enumerate().map(|(k, r)| pair(&c.exprs[k], *r, &c.exprs[k + 1], put)).collect::<Option<_>>()?;
            Formula::And(v)
        }
        Formula::Ne(a, b) => {
            let (a, b) = put(a, b)?;
            Formula::Ne(a, b)
        }
        Formula::Quant { exists, var, range, body } => {
            if crate::expand::is_defined(var) {
                return None;
            }
            let shape = match range.as_deref() {
                // 範囲の無い大文字は、行列か数か分からない。小文字は数（ℝ は書かずに届く）
                None if var.chars().any(char::is_uppercase) => return None,
                None => (1, 1),
                Some(set) => match matrices::space(set, params) {
                    Some(s) => s.ok()?,
                    None => (crate::logic::arity(set, &crate::expand::set_def).unwrap_or(1), 1),
                },
            };
            scope.borrow_mut().push((var.clone(), shape));
            let body = map(body, params, scope, put);
            scope.borrow_mut().pop();
            Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body?) }
        }
        f if exprs(f).iter().any(relevant) => return None,
        f => f.clone(),
    })
}

/// 大きさごとの答え
#[derive(Default)]
struct Survey {
    yes: Option<(System, Vec<(String, String)>)>,
    no: Option<(System, Vec<(String, String)>)>,
    failed: bool,
    /// 調べた大きさで、全部の大きさについて言える
    unproven: bool,
    endless: bool,
}

impl Survey {
    fn always(&self) -> Option<bool> {
        match (&self.yes, &self.no) {
            _ if self.failed || self.unproven => None,
            (Some(_), None) => Some(true),
            (None, Some(_)) => Some(false),
            _ => None,
        }
    }
}

/// 読んだ文
struct Reading<'a, 'b> {
    s: &'a Sizes<'b>,
    body: &'a Formula,
    /// 大きさの未知数を入れた両辺の、並んだ順
    made: &'a [(Expr, Expr)],
    params: &'a Params,
}

/// 量化の無い 1 つの等式・≠ なら、≠ か
fn single(f: &Formula) -> Option<bool> {
    match f {
        Formula::Chain(c) if c.rels == [Rel::Eq] => Some(false),
        Formula::Ne(..) => Some(true),
        _ => None,
    }
}

/// ∀ と仮定の後の、結論が等式 1 つか
fn concludes(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists: false, body, .. } => concludes(body),
        Formula::Implies(_, b) => concludes(b),
        f => single(f) == Some(false),
    }
}

impl Reading<'_, '_> {
    /// 大きさを決めた文
    fn at(&self, sys: &System) -> Option<Formula> {
        let mut next = self.made.iter();
        map(self.body, self.params, &RefCell::default(), &mut |_, _| {
            let (a, b) = next.next()?;
            Some((self.s.filled_in(sys, a, false).ok()?, self.s.filled_in(sys, b, false).ok()?))
        })
    }

    fn growth(&self) -> Vec<Option<(Growth, Growth)>> {
        self.made.iter().map(|(a, b)| self.s.growth(a).zip(self.s.growth(b)).filter(|_| !self.s.tangled)).collect()
    }

    fn survey(&self, bases: &[System]) -> Survey {
        let mut out = Survey::default();
        if let Some(different) = single(self.body) {
            let (l, r) = &self.made[0];
            for sys in bases {
                let Some(found) = compare(self.s, sys, l, r, self.params) else { return Survey { failed: true, ..out } };
                let (yes, no) = if different { (found.tried.no, found.tried.yes) } else { (found.tried.yes, found.tried.no) };
                out.unproven |= !found.proven;
                out.failed |= found.tried.failed;
                out.endless |= found.endless;
                out.yes = out.yes.or(yes.map(|s| (s, Vec::new())));
                out.no = out.no.or(no.map(|s| (s, Vec::new())));
            }
            return out;
        }
        let growth = self.growth();
        let fixed = |g: &Option<(Growth, Growth)>| *g == Some((Growth::Fixed, Growth::Fixed));
        let (last, before) = growth.split_last().expect("両辺の組");
        // 続けて何個の大きさで真なら、いつでも真か
        let terms = if growth.iter().all(fixed) {
            Some(1)
        } else if before.iter().all(fixed) && concludes(self.body) {
            last.map(|(a, b)| a.terms() + b.terms())
        } else {
            None
        };
        let mut tries = 0;
        for base in bases {
            let Some(all) = base.solutions(ways(base).min(TRIES)) else { return Survey { failed: true, ..out } };
            for sys in all {
                let free = sys.free().len() as u32;
                let count = if sys.open().is_empty() {
                    1
                } else {
                    out.endless = true;
                    let full = terms.filter(|n| sys.regular() && n.checked_pow(free).is_some_and(|k| k <= GRID && grid(&sys, *n).len() == k));
                    out.unproven |= full.is_none();
                    full.unwrap_or(2)
                };
                for q in grid(&sys, count) {
                    if out.yes.is_some() && out.no.is_some() {
                        return out;
                    }
                    tries += 1;
                    let answer = (tries <= TRIES).then(|| self.at(&q)).flatten().and_then(|f| matrices::truth(&f, self.params));
                    match answer {
                        Some((true, at)) => out.yes = out.yes.or(Some((q, at))),
                        Some((false, at)) => {
                            // 大きさで変わる式の「偽」は、反例の行列がどの大きさでも反例のときだけ
                            out.unproven |= !sys.open().is_empty() && terms != Some(1) && !self.fails_everywhere(&sys, &at);
                            out.no = out.no.or(Some((q, at)));
                        }
                        None => out.failed = true,
                    }
                }
            }
        }
        out
    }

    /// 反例の行列 `at` を入れた等式が、どの大きさでも成り立たないか
    fn fails_everywhere(&self, sys: &System, at: &[(String, String)]) -> bool {
        let mut body = self.body;
        let mut names = Vec::new();
        while let Formula::Quant { exists: false, var, range: Some(set), body: next } = body {
            let Some(Ok(shape)) = matrices::space(set, self.params) else { return false };
            names.push((var, shape));
            body = next;
        }
        if single(body) != Some(false) {
            return false;
        }
        let Some((l, r)) = self.made.last() else { return false };
        let (mut l, mut r) = (l.clone(), r.clone());
        for (name, shape) in names {
            let Some(value) = at.iter().find(|(n, _)| n == name).and_then(|(_, v)| written(v)) else { return false };
            l = matrices::placed(&l, name, shape, &value);
            r = matrices::placed(&r, name, shape, &value);
        }
        compare(self.s, sys, &l, &r, self.params).is_some_and(|f| f.always() == Some(false))
    }
}

/// 反例の文 `= [[1, 0], [0, 1/2]]` の値
fn written(text: &str) -> Option<Expr> {
    let t = text.trim_start_matches(['=', ' ']);
    let t = match t.strip_prefix("[[").and_then(|t| t.strip_suffix("]]")) {
        Some(rows) => format!("⟦{}⟧", rows.replace("], [", ";")),
        None => t.to_string(),
    };
    crate::parser::parse(&t).ok()
}

/// ∀・∃ の行。大きさを決めるものが無ければ None（今までの道）
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains("@forall(") && !source.contains("@exists(") {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    let f = crate::judge::matrix_entries::unrolled(&crate::judge::literal::restored(source, &f));
    let all = letters(&f);
    if !exprs(&f).iter().any(relevant) {
        return None;
    }
    let (numbers, body) = sized(&f, &all);
    // 決めていない名前のある文は、真偽を言わない
    if let Some(done) = matrices::asked(&f, true, params) {
        return done;
    }
    if all.iter().any(|n| !numbers.iter().any(|(m, _)| m == n)) {
        return None;
    }
    let some = matches!(f, Formula::Quant { exists: true, .. });
    let scope: RefCell<Scope> = RefCell::default();
    let shape = |e: &Expr| {
        let e = scope.borrow().iter().rev().fold(e.clone(), |e, (n, (r, c))| {
            let items = (0..r * c).map(|k| Expr::Var(format!("{n}″{k}"))).collect();
            matrices::placed(&e, n, (*r, *c), &matrices::built(*r, *c, items))
        });
        // 階数・ノルムは、文字のままでは展開できないが、数
        let e = e.rewrite(&|x| matches!(x, Expr::Op { op, .. } if matches!(op.as_str(), "rank" | "norm" | "lpnorm")).then_some(Expr::Num(1.0)));
        units::shape_of(&e, params)
    };
    let kron = std::cell::Cell::new(false);
    // 同じ書き方の行列は、同じ大きさ。それでは合わなければ、別々の大きさ
    let read = |alike: bool, s: &mut Sizes| -> Option<Vec<(Expr, Expr)>> {
        s.alike = alike.then(Default::default);
        let mut made = Vec::new();
        map(&body, params, &scope, &mut |a, b| {
            let placed = kron_sizes::filled(&[a, b], &mut |e| shape(e));
            kron.set(kron.get() || placed.is_some());
            let (a, b) = match placed.map(<[Expr; 2]>::try_from) {
                Some(Ok([a, b])) => (a, b),
                _ => (a.clone(), b.clone()),
            };
            made.push(super::block_rows::read_both(s, &a, &b)?);
            Some((a, b))
        })?;
        s.sys.strong()?;
        Some(made)
    };
    let (mut one, mut two) = (|e: &Expr| shape(e), |e: &Expr| shape(e));
    let mut s = Sizes::reading(&mut one, &all);
    let mut made = read(true, &mut s);
    if made.is_none() {
        s = Sizes::reading(&mut two, &all);
        made = read(false, &mut s);
    }
    let Some(made) = made else {
        if let Some(why) = s.sys.clash.take() {
            return Some(Err(format!("ブロック行列の大きさが合いません（{why}）")));
        }
        // 大きさを読めない式では、I を一番小さくした今までの判定の真偽を言わない
        if all.is_empty() && !exprs(&f).iter().any(units::open_blocks) {
            return None;
        }
        crate::expand::set_kind(format!("真か偽か決められません（ブロックの I・O の大きさを、この文からは読めません）。{HOW}"));
        return Some(Ok(Plot::Multi(Vec::new())));
    };
    if made.is_empty() {
        return None;
    }
    if kron.get() {
        crate::expand::add_note(KRON_NOTE);
    }
    let reading = Reading { s: &s, body: &body, made: &made, params };
    if s.sys.open().is_empty() && numbers.is_empty() {
        return matrices::formula_row(&reading.at(&s.sys)?, params);
    }
    // 「どの n でも」の文なのに、大きさの合う n が限られる
    if !some {
        let twin = numbers.iter().enumerate().find_map(|(k, (n, _))| numbers[..k].iter().find(|(m, _)| s.sys.root(s.letters[m]) == s.sys.root(s.letters[n])).map(|(m, _)| format!("{m} = {n}")));
        let fixed = numbers.iter().filter(|(_, r)| !matches!(r, Range::Listed(v) if v.len() == 1)).find_map(|(n, _)| Some(format!("{n} = {}", s.sys.size(s.letters[n])?)));
        if let Some(only) = fixed.or(twin) {
            return Some(Err(format!("ブロック行列の大きさが合いません（両辺の大きさが合うのは、{only} のときだけです）")));
        }
    }
    // 大きさの文字の範囲
    let mut bases = vec![s.sys.clone()];
    for (n, r) in &numbers {
        let k = s.letters[n];
        match r {
            Range::From(least) => bases.iter_mut().for_each(|b| b.raise(k, *least)),
            Range::Listed(v) => {
                let fits = |m: usize| bases.iter().any(|b| { let mut t = b.clone(); t.set(k, m).and_then(|()| t.strong()).is_some() });
                if let Some(m) = v.iter().find(|m| !some && !fits(**m)) {
                    return Some(Err(format!("ブロック行列の大きさが合いません（{n} = {m} のとき、両辺の行と列の数が合いません）")));
                }
                bases = bases
                    .iter()
                    .flat_map(|b| {
                        v.iter().filter_map(move |n| {
                            let mut t = b.clone();
                            t.set(k, *n).and_then(|()| t.strong())?;
                            Some(t)
                        })
                    })
                    .collect();
            }
        }
    }
    if bases.is_empty() {
        return Some(Err("ブロック行列の大きさが合いません（範囲のどの値でも、両辺の行と列の数が合いません）".into()));
    }
    let mut used = crate::expand::reached_by(&f, params);
    used.sort();
    used.dedup();
    super::note_sliders(source, params);
    crate::expand::note_params(&used);
    let when = crate::claim::when_text(&used, params);
    let found = reading.survey(&bases);
    let say = Say { s: &s, letters: &all };
    // 決まらないのが、量化した n だけか
    let every = !numbers.is_empty() && bases.iter().all(|b| b.free().iter().all(|k| say.letter(*k).is_some()));
    let shown = |(sys, at): &(System, Vec<(String, String)>)| {
        let own = numbers.iter().filter_map(|(n, _)| Some((n.clone(), format!("= {}", sys.size(s.letters[n])?))));
        let v: Vec<String> = own.filter(|_| every).chain(at.iter().cloned()).map(|(n, v)| format!("{} {v}", crate::expand::screen_name(&n))).collect();
        v.join("、")
    };
    let truth = |v: bool, why: &str, at: Option<&(System, Vec<(String, String)>)>| {
        let at = at.map(shown).filter(|t| !t.is_empty()).map_or(String::new(), |t| format!("。{}: {t}", if v { "例" } else { "反例" }));
        let why = if why.is_empty() { String::new() } else { format!("（{why}）") };
        format!("{}{when}{why}{at}", if v { "成り立つ（真）" } else { "成り立たない（偽）" })
    };
    let names = || numbers.iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>().join("・");
    let size = if found.endless { "ブロックの I・O がどの大きさでも" } else { "ブロックの大きさは 1 つに決まらないが、どの分け方でも" };
    let kind = if every {
        match (some, found.always(), &found.yes, &found.no) {
            (false, _, _, Some(no)) => truth(false, "", Some(no)),
            (false, Some(true), ..) => truth(true, &format!("範囲のどの {} でも", names()), None),
            (true, _, Some(yes), _) => truth(true, "", Some(yes)),
            (true, Some(false), ..) => truth(false, &format!("範囲のどの {} でも成り立たない", names()), None),
            _ => format!("真か偽か決められません（調べた {} では{}が、範囲の全部では確かめていません）{when}", names(), if found.yes.is_some() { "成り立つ" } else { "成り立たない" }),
        }
    } else {
        match (found.always(), &found.yes, &found.no) {
            (Some(true), ..) => truth(true, size, None),
            (Some(false), _, no) => truth(false, size, no.as_ref()),
            (None, yes, no) => {
                // 同じ番号の区切りは同じ大きさ、と補えば決まるか
                let same: Vec<System> = bases.iter().filter_map(|b| { let mut b = b.clone(); (b.aligned() == Some(true)).then_some(b) }).collect();
                let aligned = if same.is_empty() { None } else { Some(reading.survey(&same)) };
                let part = |v: bool| if v { "成り立つ" } else { "成り立たない" };
                match (aligned.as_ref().and_then(Survey::always), yes, no) {
                    (Some(v), ..) => {
                        let other = if v { no } else { yes }.as_ref().map_or(String::new(), |q| format!("。{}{}", say.sizes(&q.0), part(!v)));
                        let at = aligned.as_ref().and_then(|a| a.no.as_ref()).filter(|_| !v);
                        truth(v, &format!("同じ番号の区切りが同じ大きさのとき{other}"), at)
                    }
                    (None, Some(yes), Some(no)) => format!("真か偽かは、ブロックの大きさで変わります（{}{}、{}{}）{when}。{HOW}", say.sizes(&yes.0), part(true), say.sizes(&no.0), part(false)),
                    (None, None, None) => format!("真か偽か決められません（{}）{when}。{HOW}", say.facts()),
                    _ => format!("真か偽か決められません（{}。調べた大きさでは{}が、全部の大きさでは確かめていません）{when}。{HOW}", say.facts(), part(yes.is_some())),
                }
            }
        }
    };
    crate::expand::set_kind(kind);
    Some(Ok(Plot::Multi(Vec::new())))
}

/// 今までの道が「変数が使えない」と断った、行列の値の等式の文字 $\det(\lambda I-M)=(\det(\lambda I-A))^2$: 両辺にある数の文字が、どの実数でもか
pub(crate) fn lettered(source: &str, params: &Params) -> Option<String> {
    if !source.contains('=') || source.contains(['∀', '∃', '⇒', '⇔', '∧', '∨', '∈', '≠', '<', '>', ';']) && !source.contains('⟦') || source.contains("@forall") || source.contains("@exists") {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(source, &crate::expand::names()).ok()? else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let valued = |e: &Expr| {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            found.set(found.get() || matches!(x, Expr::Op { op, .. } if matches!(op.as_str(), "det" | "tr")) || matches!(x, Expr::Matrix { .. }));
            None
        });
        found.get()
    };
    if !valued(l) && !valued(r) || matches!(l, Expr::Var(_)) {
        return None;
    }
    let mut free = Vec::new();
    c.exprs.iter().for_each(|e| e.collect_vars(&mut free));
    free.sort();
    free.dedup();
    free.retain(|n| !params.contains_key(n) && !crate::expand::is_defined(n) && !matches!(n.as_str(), "T" | "†" | "∗") && !units::mentions(&Expr::Var(n.clone())) && units::unsized_unit(&Expr::Var(n.clone())).is_none());
    let number = |n: &String| (n.chars().count() == 1 && n.chars().all(|c| c.is_ascii_lowercase()) || crate::parser::is_greek_letter(n)) && crate::equation::coord_index(n).is_none() && !matches!(n.as_str(), "k" | "m" | "n" | "t" | "u" | "v");
    if free.is_empty() || !free.iter().all(|n| number(n) && l.uses_var(n) && r.uses_var(n)) {
        return None;
    }
    let heads: String = free.iter().map(|n| format!("@forall({}∈ℝ) ", crate::views::written(n))).collect();
    let kind = crate::expand::isolated(|| {
        crate::judge::statement_row(&format!("{heads}{source}"), params)?.ok()?;
        crate::expand::kind_label()
    })?;
    let names: Vec<String> = free.iter().map(|n| crate::expand::screen_name(n).to_string()).collect();
    match kind.strip_prefix("成り立つ（真）") {
        Some(rest) => Some(format!("成り立つ（真）。どの実数 {} でも{rest}", names.join("、"))),
        None => kind.starts_with("成り立たない（偽）").then_some(kind),
    }
}
