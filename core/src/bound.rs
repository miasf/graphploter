//! 束縛の名前（文書 26 の 2.1）: 集合 {要素 ∣ 条件} の要素の名前のうち、どれが束縛（その集合の中だけの名前）で、どれが外の名前
//! （スライダー・外の ⋃ の番号・定義）かを、1 か所で決める。
//!
//! 要素の名前は、次の順に決める（SN3・D9）:
//! 1. 条件が宣言している名前（[`declared`]）は、同じ名前のスライダーがあっても束縛
//! 2. 要素が別々の名前だけの組で、座標の名前が無ければ、条件に出てくる名前は束縛
//!    （成分が名前だけの {(s, t²) ∣ 0 ≤ t ≤ s} の s と、{s ∣ ∃t ∀u |t − u| ≤ s} の s も。スライダーか外の番号があれば、そちら）
//!    要素が式の $\{\sqrt{4-a^2-b^2}\mid a^2+b^2\le4\}$ の a・b も、決めていない名前が全部 1 つの辺にそろっていれば束縛（[`tied`]）
//! 3. 座標と、スライダーでない媒介変数（t・u・v）は束縛
//! 4. ほかは外の名前
//!
//! 外の名前とぶつかる束縛は、描く前に [`freshen`] が、利用者の書けない名前（[`fresh`]）に付け替える

pub(crate) mod family;
mod operator;

use crate::equation::{coord_index, is_param_var};
use crate::functions::Func;
use crate::parser::{Constant, Expr, Formula, Rel, SetE, Tok, Token};

/// 集合 {`point` ∣ `cond`} で束縛する名前（出てくる順。要素の名前が先）。`outer` は、名前が外で決まっているか（スライダー・定義）。
///
/// 要素に出てこない条件だけの名前は、外で決まっていない座標・媒介変数・宣言した名前だけ（{(x, y) ∣ x² + y² < a, a > 0} の a はスライダーのまま）
pub fn names(point: &Expr, cond: &Formula, outer: &dyn Fn(&str) -> bool) -> Vec<String> {
    names_under(point, cond, outer, &|_| false)
}

/// [`names`] に、外側で束縛している名前（⋃ の番号・∃ の変数。`index`）も渡す。番号は、宣言した名前がほかにあれば外の名前
/// （⋃_n {(n, k) ∣ 0 ≤ k ≤ n} の n）、宣言が 1 つも無い組 {(p, q) ∣ p² + q² < 1} では束縛
pub(crate) fn names_under(point: &Expr, cond: &Formula, slider: &dyn Fn(&str) -> bool, index: &dyn Fn(&str) -> bool) -> Vec<String> {
    let elements = vars_of(point);
    let mut in_cond = Vec::new();
    cond.collect_vars(&mut in_cond);
    let outer = |n: &str| slider(n) || index(n);
    let given = declared_elements(&elements, cond, slider, index);
    let coordinate = |n: &str| coord_index(shown(n)).is_some();
    let any_coordinate = elements.iter().any(|n| coordinate(n));
    let whole_tuple = !any_coordinate && distinct_names(point).is_some_and(|v| v.len() >= 2);
    // 点の座標の全部をいちどに入れ替えるとき（$(\frac x2,\frac y2)\in\{(x,y)\mid x=1\}$ の x と y）は、条件に出てこない y も、集合の中の名前
    let own = distinct_names(point).is_some_and(|v| v.len() >= 2 && v.iter().all(|n| coordinate(n) && index(n)));
    let items = match point {
        Expr::Tuple(items) => items.as_slice(),
        e => std::slice::from_ref(e),
    };
    let lone = |n: &str| !any_coordinate && !outer(n) && items.iter().any(|e| matches!(e, Expr::Var(v) if v == n));
    let tied = if any_coordinate || !given.is_empty() || elements.iter().any(|n| is_param_var(n)) { Vec::new() } else { tied(&elements, cond, &outer) };
    let mut found: Vec<String> = elements
        .iter()
        .filter(|n| {
            let used = in_cond.contains(n);
            given.contains(n)
                // 外の文字と分かっている座標は、条件で宣言した名前がほかにあり、条件に出てこなければ外の名前（{y+n ∣ n ∈ ℤ} の y）
                || (coordinate(n) && !slider(n) && !(index(n) && !given.is_empty() && !used && !own))
                || (is_param_var(n) && !slider(n) && !(index(n) && (any_coordinate || !given.is_empty() || !used)))
                || (whole_tuple && used && !(index(n) && !given.is_empty()))
                || (used && lone(n))
                || tied.contains(n)
        })
        .cloned()
        .collect();
    let mut given = Vec::new();
    declared(cond, &|e| vars_of(e).iter().all(|v| outer(v)), &mut given);
    for n in in_cond {
        if !elements.contains(&n) && !found.contains(&n) && !outer(&n) && (coordinate(&n) || is_param_var(&n) || given.contains(&n)) {
            found.push(n);
        }
    }
    found
}

/// 要素の式 $\{\sqrt{4-a^2-b^2}\mid a^2+b^2\le4\}$ の a・b: 決めていない要素の名前の全部が、1 つの関係の 1 つの辺にそろい、ほかの辺が
/// 数と外の名前だけなら、その集合の中だけの名前（$\{ca\mid a^2\le c\}$ のように、どれが外の文字か分からない条件では、空）
fn tied(elements: &[String], cond: &Formula, outer: &dyn Fn(&str) -> bool) -> Vec<String> {
    let free: Vec<String> = elements.iter().filter(|n| !outer(n)).cloned().collect();
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let whole = |c: &crate::parser::Chain| {
        let used: Vec<usize> = c.exprs.iter().map(|e| { let v = vars_of(e); free.iter().filter(|n| v.contains(n)).count() }).collect();
        let others = c.exprs.iter().all(|e| vars_of(e).iter().all(|v| outer(v) || free.contains(v)));
        others && used.iter().filter(|n| **n > 0).count() == 1 && used.contains(&free.len())
    };
    if !free.is_empty() && parts.iter().any(|f| matches!(f, Formula::Chain(c) if whole(c))) { free } else { Vec::new() }
}

/// 要素の名前のうち、条件が宣言しているもの。相手の式は数と外の名前だけ。同じ名前のスライダーがあっても答えが変わらないように、
/// 要素の名前を使う相手（s ≤ a の a から見た s）は、宣言されていないと分かってから外の名前とみなす
fn declared_elements(elements: &[String], cond: &Formula, slider: &dyn Fn(&str) -> bool, index: &dyn Fn(&str) -> bool) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let mut add = |known: &dyn Fn(&str) -> bool, may: &dyn Fn(&str) -> bool| {
        let mut out = Vec::new();
        declared(cond, &|e| vars_of(e).iter().all(|v| known(v)), &mut out);
        out.retain(|n| elements.contains(n) && may(n));
        for n in out {
            if !found.contains(&n) {
                found.push(n);
            }
        }
        found.clone()
    };
    let own = |v: &str| elements.iter().any(|n| n == v);
    let first = add(&|v| (slider(v) || index(v)) && !own(v), &|_| true);
    let second = add(&|v| (slider(v) || index(v)) && !first.iter().any(|n| n == v), &|n| !slider(n) && !index(n));
    add(&|v| index(v) && !second.iter().any(|n| n == v), &|n| !index(n))
}

fn vars_of(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 点が別々の名前だけの組（名前 1 つも）なら、その名前
pub(crate) fn distinct_names(point: &Expr) -> Option<Vec<&str>> {
    let items = match point {
        Expr::Tuple(items) => items.as_slice(),
        e => std::slice::from_ref(e),
    };
    let mut out: Vec<&str> = Vec::new();
    for e in items {
        match e {
            Expr::Var(v) if !out.contains(&v.as_str()) => out.push(v),
            _ => return None,
        }
    }
    Some(out)
}

/// 条件が宣言している名前を `out` に足す（2.1 の決まり 1。要素の無い式の族 {方程式 ∣ 条件} でも使える）:
/// 所属 v ∈ S・(v, w) ∈ S と、v だけの辺と数・外の名前だけの辺（`known`）が隣り合う等式・不等式（0 ≤ v・v < a・|v| ≤ 1・v = 2）
pub(crate) fn declared(cond: &Formula, known: &dyn Fn(&Expr) -> bool, out: &mut Vec<String>) {
    declares(cond, known, true, out);
}

/// 所属と、連鎖 a ≤ v ≤ b の真ん中だけを宣言とみなす [`declared`]
pub(crate) fn ranged(cond: &Formula, known: &dyn Fn(&Expr) -> bool, out: &mut Vec<String>) {
    declares(cond, known, false, out);
}

fn declares(cond: &Formula, known: &dyn Fn(&Expr) -> bool, one_sided: bool, out: &mut Vec<String>) {
    let mut go = |f: &Formula| declares(f, known, one_sided, out);
    match cond {
        Formula::In(point @ Expr::Var(_), _) => point.collect_vars(out),
        Formula::In(Expr::Tuple(items), _) if items.iter().all(|e| matches!(e, Expr::Var(_))) => {
            items.iter().for_each(|e| e.collect_vars(out));
        }
        Formula::Chain(chain) => {
            for (terms, rels) in chain.exprs.windows(3).zip(chain.rels.windows(2)) {
                let ascending = |&r| matches!(r, Rel::Lt | Rel::Le);
                let descending = |&r| matches!(r, Rel::Gt | Rel::Ge);
                if (rels.iter().all(ascending) || rels.iter().all(descending))
                    && matches!(terms[1], Expr::Var(_))
                    && [&terms[0], &terms[2]].iter().any(|e| known(e))
                {
                    terms[1].collect_vars(out);
                }
            }
            if one_sided {
                for pair in chain.exprs.windows(2) {
                    for (side, other) in [(&pair[0], &pair[1]), (&pair[1], &pair[0])] {
                        match side {
                            Expr::Var(_) if known(other) => side.collect_vars(out),
                            Expr::Call(Func::Abs, args) if matches!(args.as_slice(), [Expr::Var(_)]) && known(other) => args[0].collect_vars(out),
                            _ => {}
                        }
                    }
                }
            }
        }
        Formula::And(parts) | Formula::Or(parts) => parts.iter().for_each(go),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => {
            go(a);
            go(b);
        }
        Formula::Not(inner) => go(inner),
        // ∃・∀ の中身の宣言。量化した名前は外へ出さず、相手の式にも使わない
        Formula::Quant { var, body, .. } => {
            let mut inner = Vec::new();
            declares(body, &|e| known(e) && !e.uses_var(var), one_sided, &mut inner);
            out.extend(inner.into_iter().filter(|n| n != var));
        }
        _ => {}
    }
}

/// 束縛した名前の付け替え先 ` 3:t`（空白で始まるので、利用者の書く名前・座標・スライダー・定義とぶつからない）。後ろに元の名前を残す
pub fn fresh(k: usize, name: &str) -> String {
    format!(" {k}:{}", shown(name))
}

/// 説明の文・誤りの文に出す名前: 付け替えた名前（[`fresh`]）なら元の名前、ほかはそのまま
pub fn shown(name: &str) -> &str {
    match name.strip_prefix(' ').and_then(|r| r.split_once(':')) {
        Some((k, original)) if !k.is_empty() && k.bytes().all(|b| b.is_ascii_digit()) => original,
        _ => name,
    }
}

// ---------------------------------------------------------------------------
// 付け替え
// ---------------------------------------------------------------------------

thread_local! {
    /// この行で付け替えた名前の数（[`with_written_names`] が文から番号を外すとき、書いた文の中の `1:x` と見分ける）
    static ISSUED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// 集合の上の Σ・Π（`args` は [番号, 条件, 中身]）に `f` で入れる式が、番号と同じ名前を使うなら、番号を先に付け替える:
/// $n(y)=\sum_{x\in A,\,x\le y}1$ の $n(x)$ は $\sum_{x'\in A,\,x'\le x}1$（そのまま入れると、条件が $x\le x$ になる）
pub(crate) fn apart_from<'a>(args: &'a [Expr], f: &dyn Fn(&str) -> Option<Expr>) -> std::borrow::Cow<'a, [Expr]> {
    let mut names = Vec::new();
    if let Some(vars) = args.first() {
        vars.collect_vars(&mut names);
    }
    let mut used = Vec::new();
    args.iter().for_each(|a| a.collect_vars(&mut used));
    let mut put = Vec::new();
    used.iter().filter(|v| !names.contains(v)).filter_map(|v| f(v)).for_each(|e| e.collect_vars(&mut put));
    if !names.iter().any(|n| put.contains(n)) {
        return args.into();
    }
    let fresh = |n: &str| {
        let mut new = format!("{n}'");
        while used.contains(&new) || put.contains(&new) || names.contains(&new) {
            new.push('\'');
        }
        Expr::Var(new)
    };
    let turned = |n: &str| (names.iter().any(|m| m == n) && put.iter().any(|p| p == n)).then(|| fresh(n));
    args.iter().map(|a| a.substitute(&turned)).collect::<Vec<_>>().into()
}

/// 外の名前とぶつかる束縛の名前を付け替えた論理式。ぶつからない名前はそのまま（今の図・文を変えない）。
/// - 集合 {要素 ∣ 条件} の要素の名前: 束縛（[`names`]）なのに、スライダー・定義か、外の ⋃・∃ の変数と同じ名前
/// - ∃・∀ の変数: 座標（`coords` は座標系の名前）か定義と同じ名前（同じ名前のスライダーは、消す計算が前から見分けている）
/// - 名前の集合 A は、定義の中に付け替える名前があるときだけ、付け替えた定義に開く
pub fn freshen(f: &Formula, params: &crate::eval::Params, coords: &[String]) -> Formula {
    let defined = crate::expand::names();
    let outside = |n: &str| params.contains_key(n) || defined.iter().any(|d| d == n);
    let quantified = |n: &str| coord_index(n).is_some() || coords.iter().any(|c| c == n) || (!params.contains_key(n) && outside(n));
    let mut x = Renamer { outside: &outside, quantified: &quantified, scope: Vec::new(), next: 0, opening: Vec::new(), opened: Default::default() };
    let out = x.formula(f);
    ISSUED.with(|c| c.set(c.get().max(x.next)));
    out
}

struct Renamer<'a> {
    /// スライダーか定義の名前
    outside: &'a dyn Fn(&str) -> bool,
    /// ∃・∀ の変数として付け替える名前
    quantified: &'a dyn Fn(&str) -> bool,
    /// 外側で束縛している名前
    scope: Vec<String>,
    next: usize,
    /// 開いている途中の定義（自分自身を使う定義で止まらないように）
    opening: Vec<String>,
    /// 調べた定義（付け替える名前が無ければ None）
    opened: std::collections::HashMap<String, Option<SetE>>,
}

impl Renamer<'_> {
    fn fresh(&mut self, name: &str) -> String {
        self.next += 1;
        fresh(self.next - 1, name)
    }

    fn within<T>(&mut self, names: Vec<String>, f: impl FnOnce(&mut Self) -> T) -> T {
        let depth = self.scope.len();
        self.scope.extend(names);
        let out = f(self);
        self.scope.truncate(depth);
        out
    }

    fn formula(&mut self, f: &Formula) -> Formula {
        let mut b = |g: &Formula| Box::new(self.formula(g));
        match f {
            Formula::True | Formula::False | Formula::Chain(_) | Formula::Ne(..) => f.clone(),
            Formula::Not(a) => Formula::Not(b(a)),
            Formula::And(v) => Formula::And(v.iter().map(|g| self.formula(g)).collect()),
            Formula::Or(v) => Formula::Or(v.iter().map(|g| self.formula(g)).collect()),
            Formula::Xor(p, q) => Formula::Xor(b(p), b(q)),
            Formula::Iff(p, q) => Formula::Iff(b(p), b(q)),
            Formula::Implies(p, q) => Formula::Implies(b(p), b(q)),
            Formula::Nand(p, q) => Formula::Nand(b(p), b(q)),
            Formula::Nor(p, q) => Formula::Nor(b(p), b(q)),
            Formula::In(p, s) => Formula::In(p.clone(), self.set(s)),
            Formula::Set(s) => Formula::Set(self.set(s)),
            Formula::Big { or, vars, cond, body } => self.within(vars_of(vars), |me| Formula::Big {
                or: *or,
                vars: vars.clone(),
                cond: Box::new(me.formula(cond)),
                body: Box::new(me.formula(body)),
            }),
            Formula::Quant { exists, var, range, body } => {
                let range = range.as_ref().map(|s| Box::new(self.set(s)));
                let (var, body) = if (self.quantified)(var) {
                    let new = self.fresh(var);
                    (new.clone(), crate::logic::substitute(body, &|v: &str| (v == var).then(|| Expr::Var(new.clone()))))
                } else {
                    (var.clone(), (**body).clone())
                };
                let body = Box::new(self.within(vec![var.clone()], |me| me.formula(&body)));
                Formula::Quant { exists: *exists, var, range, body }
            }
        }
    }

    /// `rename` が偽なら、この集合の要素の名前は付け替えない（条件の中は見る）
    fn builder(&mut self, point: &Expr, cond: &Formula, rename: bool) -> SetE {
        let letters = imaginary_element(point, cond);
        let (point, cond) = letters.as_ref().map_or((point, cond), |(p, c)| (p, c));
        let elements = vars_of(point);
        let scope = |n: &str| self.scope.iter().any(|s| s == n);
        let bound: Vec<String> = names_under(point, cond, &|n| (self.outside)(n) && !scope(n), &scope).into_iter().filter(|n| elements.contains(n)).collect();
        let clash: Vec<String> = bound.iter().filter(|n| rename && ((self.outside)(n) || (scope(n) && coord_index(n).is_none()))).cloned().collect();
        let new: Vec<(String, String)> = clash.into_iter().map(|n| (n.clone(), self.fresh(&n))).collect();
        let put = |v: &str| new.iter().find(|(n, _)| n == v).map(|(_, to)| Expr::Var(to.clone()));
        let (point, cond) = if new.is_empty() { (point.clone(), cond.clone()) } else { (point.substitute(&put), crate::logic::substitute(cond, &put)) };
        let inner = bound.iter().map(|n| new.iter().find(|(old, _)| old == n).map_or_else(|| n.clone(), |(_, to)| to.clone())).collect();
        let cond = Box::new(self.within(inner, |me| me.formula(&cond)));
        SetE::Builder { point, cond }
    }

    fn set(&mut self, s: &SetE) -> SetE {
        let mut b = |t: &SetE| Box::new(self.set(t));
        match s {
            SetE::Builder { point, cond } => self.builder(point, cond, true),
            SetE::Named(n) => self.named(n).unwrap_or_else(|| s.clone()),
            SetE::Product(parts) => SetE::Product(parts.iter().map(|p| self.set(p)).collect()),
            SetE::Union(p, q) => SetE::Union(b(p), b(q)),
            SetE::Inter(p, q) => SetE::Inter(b(p), b(q)),
            SetE::Diff(p, q) => SetE::Diff(b(p), b(q)),
            SetE::SymDiff(p, q) => SetE::SymDiff(b(p), b(q)),
            SetE::Compose(p, q) => SetE::Compose(b(p), b(q)),
            SetE::Complement(p) => SetE::Complement(b(p)),
            SetE::Boundary(p) => SetE::Boundary(b(p)),
            SetE::Closure(p) => SetE::Closure(b(p)),
            SetE::Interior(p) => SetE::Interior(b(p)),
            SetE::Exterior(p) => SetE::Exterior(b(p)),
            SetE::Inverse(p) => SetE::Inverse(b(p)),
            SetE::Image(f, p) => SetE::Image(f.clone(), b(p)),
            SetE::Preimage(f, p) => SetE::Preimage(f.clone(), b(p)),
            SetE::Order(op, p, r) => SetE::Order(*op, b(p), r.clone()),
            SetE::Class(..) | SetE::Finite(_) | SetE::Interval { .. } | SetE::Numbers(_) | SetE::Empty => s.clone(),
        }
    }

    /// 名前の集合の定義に付け替える名前があれば、付け替えた定義。定義は、この行の外側の束縛を見ない。
    /// 点が別々の名前だけの集合は、所属の計算が要素の名前を全部入れ替えるので、名前のままでよい（関係の名前を見る道を変えない）
    fn named(&mut self, name: &str) -> Option<SetE> {
        if let Some(found) = self.opened.get(name) {
            return found.clone();
        }
        if self.opening.iter().any(|n| n == name) {
            return None;
        }
        let def = crate::expand::set_def(name)?;
        self.opening.push(name.to_string());
        let scope = std::mem::take(&mut self.scope);
        let new = match &def {
            SetE::Builder { point, cond } => {
                let bound = names(point, cond, self.outside);
                let plain = distinct_names(point).is_some_and(|v| v.iter().all(|n| bound.iter().any(|b| b == n)));
                self.builder(point, cond, !plain)
            }
            d => self.set(d),
        };
        self.scope = scope;
        self.opening.pop();
        let out = (new != def).then_some(new);
        self.opened.insert(name.to_string(), out.clone());
        out
    }
}

/// 要素の名前が i（{(i, i²) ∣ 0 ≤ i ≤ 2}）なら、虚数単位の i を名前にした要素と条件。条件が i を宣言していなければ虚数単位のまま（None）
pub(crate) fn imaginary_element(point: &Expr, cond: &Formula) -> Option<(Expr, Formula)> {
    if !crate::parser::uses_i(point) {
        return None;
    }
    let letter = |e: &Expr| matches!(e, Expr::Const(Constant::I)).then(|| Expr::Var("i".into()));
    let (point, cond) = (point.rewrite(&letter), cond.rewrite_exprs(&letter));
    let elements = vars_of(&point);
    // 相手の式の名前が外で決まっているかは、ここでは問わない（i ≤ 1 の左の i は、虚数単位としては読めない）
    let mut given = Vec::new();
    declared(&cond, &|e| !vars_of(e).iter().any(|v| elements.contains(v)), &mut given);
    given.iter().any(|n| n == "i").then_some((point, cond))
}

/// 1 行を描く `draw` の、説明・注記・誤りの文に残った付け替えた名前を、書いた名前に戻す
pub(crate) fn with_written_names<T>(draw: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    ISSUED.with(|c| c.set(0));
    let out = draw();
    let issued = ISSUED.with(std::cell::Cell::get);
    if issued == 0 {
        return out;
    }
    let notes = crate::expand::notes();
    if notes.iter().any(|n| written(n, issued) != *n) {
        crate::expand::clear_notes();
        notes.iter().for_each(|n| crate::expand::add_note(&written(n, issued)));
    }
    if let Some(kind) = crate::expand::kind_label() {
        crate::expand::set_kind(written(&kind, issued));
    }
    out.map_err(|e| written(&e, issued))
}

/// 文の中の ` 3:t`（番号は `issued` より小さい）を t に
fn written(text: &str, issued: usize) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find(' ') {
        let after = &rest[k + 1..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        let name = after[digits..].strip_prefix(':').filter(|n| n.chars().next().is_some_and(char::is_alphabetic));
        out.push_str(&rest[..k]);
        match name.filter(|_| after[..digits].parse::<usize>().is_ok_and(|k| k < issued)) {
            Some(name) => rest = name,
            None => {
                out.push(' ');
                rest = after;
            }
        }
    }
    out + rest
}

// ---------------------------------------------------------------------------
// 字句の上の束縛（括弧の無い引数 cos kπ をどこまで読むかを、構文木ができる前に決める）
// ---------------------------------------------------------------------------

/// 字句の並びの [from, to) で束縛している名前
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Scope {
    pub name: String,
    pub from: usize,
    pub to: usize,
}

/// 定数の字と同じ、束縛した名前: 集合の要素・∃ と ∀ の変数が i・e なら、その作用域の字句を、虚数単位・ネイピア数でなく名前にする
/// （{i ∈ {1, 2, 3} ∣ i ≠ 3}・λ({e ∈ [0, 5] ∣ e ≥ 2})）。条件が宣言していない i・e（{z ∈ ℂ ∣ z = 2i}・eˣ）は定数のまま。
/// 字句の終わりに 1 回呼ぶので、式・条件・集合・定義のどの読み方でも同じになる
/// （⋃ の番号の i は [`crate::parser`] の添字の読みが直す。番号の族の見方は、字句が虚数単位のままの i を自分で番号に読む）
pub(crate) fn letters(toks: &mut [Token]) {
    if toks.iter().any(|t| matches!(t.tok, Tok::Const(Constant::I | Constant::E))) {
        NAMING.with(|n| {
            for k in 0..toks.len() {
                if let Some(name) = name_at(toks, k).filter(|v| n.borrow().iter().any(|l| l == v)).map(String::from) {
                    toks[k].tok = Tok::Var(name);
                }
            }
        });
        scopes(toks);
    }
}

thread_local! {
    /// 今読んでいる文の全体で束縛している名前（番号ごとの集合 A_i = {i, i+2} の右辺の i）
    static NAMING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// `f` の間に読む文では、`names` の i・e を定数でなく名前に
pub(crate) fn naming<T>(names: &[String], f: impl FnOnce() -> T) -> T {
    let before = NAMING.with(|n| n.replace(names.to_vec()));
    let out = f();
    NAMING.with(|n| *n.borrow_mut() = before);
    out
}

/// 行の字句を 1 回見て、条件が宣言した集合の要素の名前・∃ と ∀ の変数・⋃ と ⋂ の番号の作用域を集める。
/// 作用域の中の定数の字は、名前にする（[`letters`]）
pub(crate) fn scopes(toks: &mut [Token]) -> Vec<Scope> {
    let binder = |t: &Tok| matches!(t, Tok::Sym('⦃')) || matches!(t, Tok::Op(n) if matches!(n.as_str(), "exists" | "forall" | "unique" | "bigcup" | "bigcap" | "bigvee" | "bigwedge"));
    if !toks.iter().any(|t| binder(&t.tok) || operator::binds(&t.tok)) {
        return Vec::new();
    }
    let Some(close) = closes(toks) else { return Vec::new() };
    operator::letters(toks, &close);
    let mut out = Vec::new();
    let mut letters = Vec::new();
    for k in 0..toks.len() {
        let found = match &toks[k].tok {
            Tok::Sym('⦃') => set_scope(toks, &close, k).map(|(names, from, to)| (names, from, to, true)),
            Tok::Op(n) if matches!(n.as_str(), "exists" | "forall" | "unique") => quant_scope(toks, &close, k).map(|(names, from, to)| (names, from, to, true)),
            t if binder(t) => big_scope(toks, &close, k).map(|(names, from, to)| (names, from, to, false)),
            _ => None,
        };
        let Some((names, from, to, convert)) = found else { continue };
        for name in names {
            if convert && name == "i" || name == "e" {
                letters.push((from..to, name.clone()));
                // ∃ の頭の変数（作用域は中身だけ）
                letters.extend((k + 1..from).find(|&j| name_at(toks, j) == Some(&name)).map(|j| (j..j + 1, name.clone())));
            }
            out.push(Scope { name, from, to });
        }
    }
    for (range, name) in letters {
        for t in range {
            if matches!(toks[t].tok, Tok::Const(Constant::I | Constant::E)) && name_at(toks, t) == Some(&name) {
                toks[t].tok = Tok::Var(name.clone());
            }
        }
    }
    out
}

/// 行の i の字句が、どれも束縛の名前か（行は複素数の式でない）
pub(crate) fn only_bound_i(toks: &[Token], bound: &[Scope]) -> bool {
    bound.iter().any(|s| s.name == "i")
        && toks.iter().enumerate().filter(|(_, t)| t.tok == Tok::Const(Constant::I)).all(|(k, _)| bound.iter().any(|s| s.name == "i" && (s.from..s.to).contains(&k)))
}

/// 字句が名前（i・e も）ならその名前
fn name_at(toks: &[Token], k: usize) -> Option<&str> {
    match &toks.get(k)?.tok {
        Tok::Var(v) => Some(v),
        Tok::Const(Constant::I) => Some("i"),
        Tok::Const(Constant::E) => Some("e"),
        _ => None,
    }
}

/// 開く括弧ごとの、閉じる括弧の位置（区間 [0, 1) のために、丸括弧と角括弧は区別しない）。合わなければ None
fn closes(toks: &[Token]) -> Option<Vec<usize>> {
    let mut close = vec![0; toks.len()];
    let mut stack: Vec<(usize, u8)> = Vec::new();
    for (k, t) in toks.iter().enumerate() {
        match &t.tok {
            Tok::LParen | Tok::LBracket => stack.push((k, 0)),
            Tok::Sym('⦃') => stack.push((k, 1)),
            Tok::LMat => stack.push((k, 2)),
            end @ (Tok::RParen | Tok::RBracket | Tok::Sym('⦄') | Tok::RMat) => {
                let kind = match end {
                    Tok::Sym(_) => 1,
                    Tok::RMat => 2,
                    _ => 0,
                };
                let (open, _) = stack.pop().filter(|o| o.1 == kind)?;
                close[open] = k;
            }
            _ => {}
        }
    }
    stack.is_empty().then_some(close)
}

/// k から始めて、同じ深さで `stop` になる字句の位置（囲む括弧の終わり・行の終わりでも止まる）
fn until(toks: &[Token], close: &[usize], mut k: usize, stop: &dyn Fn(&Tok) -> bool) -> usize {
    while k < toks.len() {
        match &toks[k].tok {
            Tok::RParen | Tok::RBracket | Tok::Sym('⦄') | Tok::RMat | Tok::Eof => return k,
            t if stop(t) => return k,
            _ if close[k] > 0 => k = close[k] + 1,
            _ => k += 1,
        }
    }
    toks.len()
}

fn logic_sign(t: &Tok) -> bool {
    matches!(t, Tok::Sym('∧' | '∨' | '¬' | '⇒' | '⇐' | '⇔' | '⊕' | '⊙' | '⊼' | '⊽'))
}

/// 集合 ⦃要素∣条件⦄ の、条件が宣言した要素の名前と、作用域（括弧の中の全部）
fn set_scope(toks: &[Token], close: &[usize], k: usize) -> Option<(Vec<String>, usize, usize)> {
    let end = close[k];
    let bar = until(toks, close, k + 1, &|t| *t == Tok::Sym('∣'));
    if bar >= end {
        return None;
    }
    let elements: Vec<&str> = (k + 1..bar).filter_map(|j| name_at(toks, j)).collect();
    let mut names: Vec<String> = Vec::new();
    // 辺（関係・区切りの間の字句）が要素の名前を使うか
    let own = |a: usize, b: usize| (a..b).any(|j| name_at(toks, j).is_some_and(|n| elements.contains(&n)));
    // ∃・∀ の変数（宣言の相手の式には使わない）
    let mut quantified: Vec<String> = Vec::new();
    let mut j = bar + 1;
    // 並びの中の名前だけの項（s, t ≥ 0・s, t ∈ [0, 1] の s）
    let mut bare: Vec<&str> = Vec::new();
    while j < end {
        let separator = |t: &Tok| *t == Tok::Comma || logic_sign(t);
        // 関係の連鎖の辺 [a, b)
        let mut sides: Vec<(usize, usize)> = Vec::new();
        let mut member = false;
        let mut a = j;
        loop {
            let b = until(toks, close, a, &|t| separator(t) || matches!(t, Tok::Rel(_) | Tok::Sym('∈' | '∉' | '≠' | '∣')));
            sides.push((a, b));
            match &toks[b].tok {
                Tok::Rel(_) => a = b + 1,
                Tok::Sym('∈' | '∉') => {
                    member = true;
                    a = b + 1;
                    break;
                }
                _ => {
                    a = b;
                    break;
                }
            }
        }
        let alone = |&(a, b): &(usize, usize)| -> Option<&str> {
            // |v| ≤ 1 の v
            let (a, b) = if b == a + 4 && toks[a].tok == Tok::Func(Func::Abs) { (a + 2, b - 1) } else { (a, b) };
            (b == a + 1).then(|| name_at(toks, a)).flatten()
        };
        let mut found: Vec<&str> = Vec::new();
        if member {
            let (a, b) = sides[sides.len() - 1];
            match alone(&(a, b)) {
                Some(n) => found.push(n),
                // (v, w) ∈ S
                None if toks[a].tok == Tok::LParen && close[a] + 1 == b && (a + 1..b - 1).all(|j| name_at(toks, j).is_some() || toks[j].tok == Tok::Comma) => {
                    found.extend((a + 1..b - 1).filter_map(|j| name_at(toks, j)));
                }
                None => {}
            }
        } else if sides.len() == 1 && toks[sides[0].1].tok == Tok::Comma {
            if let Some(n) = alone(&sides[0]) {
                bare.push(n);
            }
        }
        for (p, side) in sides.iter().enumerate().filter(|_| sides.len() > 1) {
            let inner = |a: usize, b: usize| (a..b).any(|j| name_at(toks, j).is_some_and(|n| quantified.iter().any(|q| q == n)));
            let known = |q: Option<&(usize, usize)>| q.is_some_and(|&(a, b)| a < b && !own(a, b) && !inner(a, b));
            if let Some(n) = alone(side).filter(|_| known(sides.get(p + 1)) || known(p.checked_sub(1).and_then(|q| sides.get(q)))) {
                found.push(n);
            }
        }
        if !found.is_empty() {
            found.append(&mut bare);
        } else if toks[a].tok != Tok::Comma || sides.len() > 1 {
            bare.clear();
        }
        for n in found {
            if elements.contains(&n) && !names.iter().any(|m| m == n) && !quantified.iter().any(|q| q == n) {
                names.push(n.to_string());
            }
        }
        // 括弧でくくった条件・∃ の頭の後は、1 つ中へ進む
        let first = sides[0];
        let inside = sides.len() == 1 && !member && toks[first.0].tok == Tok::LParen && close[first.0] + 1 == first.1;
        j = if inside {
            first.0 + 1
        } else if matches!(&toks[first.0].tok, Tok::Op(n) if matches!(n.as_str(), "exists" | "forall" | "unique")) && close[first.0 + 1] > 0 {
            quantified.extend(quant_scope(toks, close, first.0).into_iter().flat_map(|q| q.0));
            close[first.0 + 1] + 1
        } else {
            // ∈ の右の集合は飛ばす
            until(toks, close, a, &separator) + 1
        };
    }
    (!names.is_empty()).then_some((names, k + 1, end))
}

/// ∃・∀ の変数と、作用域（頭の括弧の後から、囲む括弧の終わりまで）
fn quant_scope(toks: &[Token], close: &[usize], k: usize) -> Option<(Vec<String>, usize, usize)> {
    let head = k + 1;
    let end = *close.get(head).filter(|&&c| c > 0)?;
    let names: Vec<String> = if toks[head + 1].tok == Tok::LParen {
        (head + 2..close[head + 1]).filter_map(|j| name_at(toks, j)).map(String::from).collect()
    } else {
        name_at(toks, head + 1).map(String::from).into_iter().collect()
    };
    Some((names, end + 1, until(toks, close, end + 1, &|_| false)))
}

/// ⋃・⋂ の番号（連鎖 1 ≤ i < j ≤ n の内側も）と、作用域（頭の括弧と、続く集合 1 つ）
fn big_scope(toks: &[Token], close: &[usize], k: usize) -> Option<(Vec<String>, usize, usize)> {
    let head = k + 1;
    let end = *close.get(head).filter(|&&c| c > 0)?;
    let semi = until(toks, close, head + 1, &|t| *t == Tok::Semi);
    let relation = |j: usize| matches!(toks[j].tok, Tok::Rel(_));
    let mut names: Vec<String> = Vec::new();
    for j in head + 1..end {
        if j < semi || (relation(j - 1) && relation(j + 1)) {
            names.extend(name_at(toks, j).filter(|n| !names.iter().any(|m| m == n)).map(String::from));
        }
    }
    let stop = |t: &Tok| logic_sign(t) || matches!(t, Tok::Comma | Tok::Semi | Tok::Sym('∪' | '∩' | '∖' | '△'));
    // 番号の付いた ⋃ が続くとき（⋃_n ⋃_k …）も、その先の集合まで
    Some((names, head + 1, until(toks, close, end + 1, &stop)))
}

/// 文字 `v` に式 `to` を入れる。中の ∫・Σ などの束縛された文字が `to` の文字と同じなら、先に別の名前に替える
/// （$g(x)=\int_0^x(x-t)f(t)\,dt$ の $g(-t)$ は $\int_0^{-t}(-t-s)f(s)\,ds$）
pub(crate) fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    let mut names = Vec::new();
    to.collect_vars(&mut names);
    renamed(e, &names).substitute(&|n| (n == v).then(|| to.clone()))
}

/// 束縛された文字のうち `names` にあるものを、式に無い名前（後ろに ′）に替えた式
pub(crate) fn renamed(e: &Expr, names: &[String]) -> Expr {
    e.rewrite(&|x| {
        let Expr::Binder { op, var, args, body } = x else { return None };
        if !crate::parser::binds(op) || !names.contains(var) {
            return None;
        }
        let body = renamed(body, names);
        let mut fresh = format!("{var}′");
        while names.contains(&fresh) || body.uses_var(&fresh) {
            fresh.push('′');
        }
        let body = body.substitute(&|n| (n == var).then(|| Expr::Var(fresh.clone())));
        Some(Expr::Binder { op: op.clone(), var: fresh, args: args.iter().map(|a| renamed(a, names)).collect(), body: Box::new(body) })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::{parse_formula, SetE};

    /// {…} の束縛の名前。`outer` は外の名前
    fn bound(src: &str, outer: &[&str]) -> Vec<String> {
        let Ok(Formula::Set(SetE::Builder { point, cond })) = parse_formula(src, &[]) else { panic!("{src} が集合にならない") };
        names(&point, &cond, &|n| outer.contains(&n))
    }

    #[test]
    fn rules() {
        assert_eq!(bound("⦃(x,y)∣x^2+y^2<1⦄", &[]), ["x", "y"]);
        assert_eq!(bound("⦃(k,k^2)∣k∈⦃1,2⦄⦄", &[]), ["k"]);
        assert_eq!(bound("⦃(s,a s)∣0≤s≤1⦄", &["a"]), ["s"]);
        // 外の番号 n は、条件が宣言していないので束縛でない
        assert_eq!(bound("⦃(n,k)∣k∈⦃0,1⦄⦄", &["n"]), ["k"]);
        assert_eq!(bound("⦃(n,k)∣k∈⦃0,1⦄⦄", &[]), ["k"]);
        // 条件だけに出てくる名前も
        assert_eq!(bound("⦃t^2∣t=s,0≤s≤1⦄", &[]), ["t", "s"]);
        // 量化した名前は外へ出ない
        assert_eq!(bound("⦃x∣@exists(s∈(0,1)) x=s^2⦄", &[]), ["x"]);
        // 宣言した名前は、同じ名前のスライダーがあっても束縛（D9）
        assert_eq!(bound("⦃(s,s^2)∣0≤s≤1⦄", &["s"]), ["s"]);
        assert_eq!(bound("⦃(s,s^2)∣s≥0⦄", &["s"]), ["s"]);
        assert_eq!(bound("⦃(s,s^2)∣abs(s)<1⦄", &["s"]), ["s"]);
        assert_eq!(bound("⦃(s,s^2)∣s=2⦄", &["s"]), ["s"]);
        // 要素の名前どうしの不等式: a は外の名前、s は宣言した名前（s のスライダーの有無によらない）
        assert_eq!(bound("⦃(s,a s)∣0≤s≤1, s≤a⦄", &["a", "s"]), ["s"]);
        assert_eq!(bound("⦃(s,a s)∣0≤s≤1, s≤a⦄", &["a"]), ["s"]);
        // 別々の名前だけの組は、条件に出てくる名前が束縛
        assert_eq!(bound("⦃(p,q)∣p^2+q^2<1⦄", &["p"]), ["p", "q"]);
        assert_eq!(bound("⦃(a,y)∣0≤y≤1⦄", &["a"]), ["y"]);
        // 条件だけの名前は、スライダーのまま
        assert_eq!(bound("⦃(x,y)∣x^2+y^2<a, a>0⦄", &["a"]), ["x", "y"]);
    }

    #[test]
    fn fresh_names_keep_the_original() {
        assert_eq!(fresh(3, "t"), " 3:t");
        assert_eq!(shown(" 3:t"), "t");
        assert_eq!(fresh(12, " 3:t"), " 12:t");
        assert_eq!(shown("t"), "t");
        assert_eq!(shown(" set planar first"), " set planar first");
        assert_eq!(crate::equation::coord_index(&fresh(0, "y")), None);
        assert!(!crate::equation::is_param_var(&fresh(0, "t")));
    }

    /// ⋃ の番号は、宣言した名前がほかにあれば外の名前
    #[test]
    fn an_index_stays_outside() {
        let under = |src: &str, n: &str| {
            let Ok(Formula::Set(SetE::Builder { point, cond })) = parse_formula(src, &[]) else { panic!("{src}") };
            names_under(&point, &cond, &|_| false, &|v| v == n)
        };
        assert_eq!(under("⦃(n,k)∣0≤k≤n⦄", "n"), ["k"]);
        assert_eq!(under("⦃(x,t x)∣0≤x≤t⦄", "t"), ["x"]);
        assert_eq!(under("⦃(p,q)∣p^2+q^2<1⦄", "p"), ["p", "q"]);
        assert_eq!(under("⦃(n,n^2)∣n∈⦃1,2⦄⦄", "n"), ["n"]);
    }

    #[test]
    fn texts_get_the_written_names() {
        assert_eq!(written("∃ 0:y は中間値の定理（ 0:y ∈ [0, 2]）", 1), "∃y は中間値の定理（y ∈ [0, 2]）");
        assert_eq!(written("変数 ' 2:s' は", 3), "変数 's' は");
        assert_eq!(written("比 1:x と 3:4", 1), "比 1:x と 3:4");
    }

    /// 宣言した i・e だけが名前になり、ほかは定数のまま
    #[test]
    fn declared_letters_are_names() {
        let constants = |src: &str| crate::parser::tokenize(src).unwrap().iter().filter(|t| matches!(t.tok, Tok::Const(_))).count();
        for src in ["⦃i∣(i∈⦃1,2,3⦄)∧(i≠3)⦄", "abs(⦃(i,j)∣((i,j)∈A)∧(i<j)⦄)", "⦃i^(2)∣i∈⦃1,2⦄⦄", "{lambda}(⦃e∣(e∈[0,5])∧(e>=2)⦄)", "@forall(e∈A) e>0"] {
            assert_eq!(constants(src), 0, "{src}");
        }
        for (src, n) in [("⦃z∣(z∈ℂ)∧(z=2i)⦄", 1), ("⦃e^(t)∣t∈[0,1]⦄", 1), ("⦃x∣x<=e⦄", 1), ("⦃e^(i t)∣0<=t<=1⦄", 2), ("⦃i∣i∈A⦄∪⦃1+i⦄", 1), ("⦃1,i⦄", 1)] {
            assert_eq!(constants(src), n, "{src}");
        }
    }

    #[test]
    fn token_scopes() {
        let found = |src: &str| -> Vec<String> {
            let mut toks = crate::parser::tokenize(src).unwrap();
            scopes(&mut toks).into_iter().map(|s| s.name).collect()
        };
        assert_eq!(found("⦃(cos k,s)∣k∈⦃0,1⦄, 0<=s<1⦄"), ["k", "s"]);
        assert_eq!(found("⦃s t∣s, t>=0⦄"), ["t", "s"]);
        assert_eq!(found("⦃s t∣(s,t)∈A⦄"), ["s", "t"]);
        assert_eq!(found("⦃a s∣s<=a⦄"), Vec::<String>::new());
        assert_eq!(found("⦃a∣(abs(a)<1)∨(a>2)⦄"), ["a"]);
        assert_eq!(found("@bigcup(i; 1<=i<j<=3) ⦃(i,j)⦄"), ["i", "j"]);
        assert_eq!(found("⦃x∣@exists(k∈[0,1)) x=k⦄"), ["k"]);
        assert_eq!(found("y= sin ax"), Vec::<String>::new());
        assert_eq!(found("⦃e∣(e∈[0,5])∧(e>=2)⦄"), ["e"]);
        assert_eq!(found("⦃x∣x<=e⦄"), ["x"]);
    }
}
