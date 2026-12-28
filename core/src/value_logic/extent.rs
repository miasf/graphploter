//! 条件に座標の入った $\max\{t\in[0,1]\mid T(x,t)\le y\}$・$\sup$・$\min$・$\inf$ を、点ごとの値の式にする（文書 32 の BA1）。
//! 前は、座標 y があると誤り、座標 x だと集合の点の変数と取り違えて、黙って違う値になった。
//!
//! - 動く範囲が有限集合なら、大きい順に条件を見る場合分け（正確）
//! - 閉区間なら、等分した点で条件に合ういちばん大きい所を見つけ、隣の点との間を二分法で詰める命令（`crate::sweep` の [`crate::sweep::LAST`]）
//! - 条件は、不等式（有限集合なら等式・割り切るも）を「かつ」でつないだものだけ

use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::judge::bounds::{Bound, Nowhere};
use crate::parser::{Expr, Formula, Rel, SetE};

/// 1 つずつ並べて選ぶ番号の数の上限（式が大きくなりすぎないように）
const MOST_LISTED: usize = 512;

/// 有限個の番号だけを動く $\max_{1\le i\le n}x_i$ を、番号を入れた項を並べて選ぶ式 $\max(x_1,\max(x_2,\ldots))$ に。
/// 番号の範囲が並べられない・番号のほかに条件があるときは None。有限個なので、上限・下限と最大・最小は同じ
pub(crate) fn listed(op: &str, args: &[Expr], params: &crate::eval::Params) -> Option<Expr> {
    let [Expr::Cond(f)] = args else { return None };
    let Formula::Set(SetE::Builder { point, cond }) = &**f else { return None };
    let pick = if matches!(op, "supof" | "maxof") { Func::Max } else { Func::Min };
    if let Some(terms) = super::index_extremes::terms(point, cond, params, MOST_LISTED) {
        return chosen(pick, terms);
    }
    let Formula::In(Expr::Var(k), base) = &**cond else { return None };
    // 外の番号の付いた項だけ（$\max\{x\mid x\in S\}$ は、集合の最大の道）
    if !k.ends_with('′') || *point == Expr::Var(k.clone()) {
        return None;
    }
    let items = crate::relation::enumerate(&base, params).or_else(|| super::finite::listed(base, params))?;
    if items.is_empty() || items.len() > MOST_LISTED || items.iter().any(|p| p.len() != 1) {
        return None;
    }
    chosen(pick, items.iter().map(|p| point.substitute(&|n: &str| (n == k).then(|| Expr::Num(p[0])))).collect())
}

/// 並べた項の最大・最小の式
fn chosen(pick: Func, mut terms: Vec<Expr>) -> Option<Expr> {
    // 2 つずつ組にして、入れ子を浅く
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut left = terms.into_iter();
        while let Some(a) = left.next() {
            next.push(match left.next() {
                Some(b) => Expr::Call(pick, vec![a, b]),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop()
}

/// 閉区間を等分する数
const STEPS: f64 = 64.0;

impl Expander<'_> {
    /// 番号が数列の項の番号になっている条件の最小・最大 $\min\{n\in\{1,\dots\}\mid\lvert z_n\rvert>2\}$ を、番号ごとの場合分けに（文書 33 の TI10）。
    /// 座標は $z_n$ の中に隠れているので、開いてから見る。座標の無い数列・その形でない条件は None
    fn first_index(&mut self, op: &str, point: &Expr, cond: &Formula) -> Result<Option<Expr>, String> {
        let Expr::Var(t) = point else { return Ok(None) };
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let Some(at) = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(v), _) if v == t)) else { return Ok(None) };
        let Formula::In(_, base) = parts.remove(at) else { return Ok(None) };
        let up = matches!(op, "supof" | "maxof");
        if up && !matches!(base, SetE::Finite(_)) || !parts.iter().all(|p| matches!(p, Formula::Chain(c) if !c.rels.contains(&Rel::Eq))) {
            return Ok(None);
        }
        if !up {
            let all = Formula::And(parts.clone());
            if let Some(e) = crate::expand::trial(|| crate::recurrence_rule::first_index(t, &base, &all)) {
                if base == SetE::Numbers('ℕ') {
                    crate::expand::add_note(&format!("{t} = {} まで調べた。それまでに条件に合う番号の無い所は描かない", crate::orbit::steps()));
                }
                return Ok(Some(e));
            }
        }
        let Some((numbers, more)) = crate::logic::indexed_terms(t, &base, &Formula::And(parts.clone())) else { return Ok(None) };
        let mut numbers = numbers;
        numbers.sort_by(f64::total_cmp);
        if up {
            numbers.reverse();
        }
        let mut cases = Vec::new();
        let mut names = Vec::new();
        for k in &numbers {
            let mut margins: Vec<(Expr, bool)> = Vec::new();
            for p in &parts {
                let Formula::Chain(c) = crate::logic::substitute(p, &|n: &str| (n == t).then(|| Expr::Num(*k))) else { return Ok(None) };
                for (j, r) in c.rels.iter().enumerate() {
                    let (a, b) = (self.scalar(&c.exprs[j])?, self.scalar(&c.exprs[j + 1])?);
                    a.collect_vars(&mut names);
                    b.collect_vars(&mut names);
                    margins.push(match r {
                        Rel::Le | Rel::Lt | Rel::Eq => (crate::diff::sub(b, a), *r == Rel::Lt),
                        Rel::Ge | Rel::Gt => (crate::diff::sub(a, b), *r == Rel::Gt),
                    });
                }
            }
            if margins.len() > 50 {
                return Ok(None);
            }
            cases.push(Expr::Num(margins.len() as f64));
            cases.push(Expr::Num(margins.iter().enumerate().map(|(k, m)| u64::from(m.1) << k).sum::<u64>() as f64));
            cases.extend(margins.into_iter().map(|m| m.0));
            cases.push(Expr::Num(*k));
        }
        if names.iter().all(|v| self.params.contains_key(v)) {
            return Ok(None);
        }
        if more {
            crate::expand::add_note(&format!("{t} = {} まで調べた。それまでに条件に合う番号の無い所は描かない", numbers.len()));
        }
        Ok(Some(Expr::Call(Func::Piece, cases)))
    }

    /// 整数の範囲を動く $\max_{1\le k\le x}f(k)$・$\min_{k=1}^{5}kx$（bg1）: 端か中身に座標があれば、点ごとに並べて選ぶ。範囲に整数が無い所は値が無い。
    /// 有限個なので、上限・下限と最大・最小は同じ。端が無限のものなどは None
    fn counted_extent(&mut self, op: &str, body: &Expr, cond: &Formula) -> Result<Option<Expr>, String> {
        use crate::logic::{Lit, Op};
        let Formula::In(Expr::Var(k), SetE::Inter(a, b)) = cond else { return Ok(None) };
        let ((SetE::Numbers('ℤ'), SetE::Interval { lo, hi, lo_open, hi_open }) | (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Numbers('ℤ'))) = (&**a, &**b) else { return Ok(None) };
        if !k.ends_with('′') || lo.uses_var(k) || hi.uses_var(k) {
            return Ok(None);
        }
        let mut free = Vec::new();
        [body, lo, hi].iter().for_each(|e| e.collect_vars(&mut free));
        // 数だけのもの・行列やベクトルを決めた名前は、今までの正確な道で
        if !free.iter().any(|v| v != k && (v.starts_with('#') || crate::equation::coord_index(v).is_some())) {
            return Ok(None);
        }
        if let Some(v) = free.iter().find(|v| crate::expand::is_argument(v)) {
            return Err(format!("最大・最小の中の '{v}' は、引数に数を入れてから決まります"));
        }
        let (lo, hi) = (self.scalar(lo)?, self.scalar(hi)?);
        if lo.infinity_sign().or(hi.infinity_sign()).is_some() {
            return Err(format!("終わりの無い整数 {} の中から選ぶ最大・最小・上限・下限は、中身や端に座標があると計算できません（両方の端を決めれば計算できます）", k.trim_end_matches('′')));
        }
        let index = || Expr::Var(k.clone());
        let rel = |open: &bool| if *open { Op::Lt } else { Op::Le };
        let lits = vec![Lit { l: lo, op: rel(lo_open), r: index() }, Lit { l: index(), op: rel(hi_open), r: hi }];
        let Some(mut shape) = crate::pointwise::ranged::read(true, lits, k, &|_| false) else { return Ok(None) };
        shape.pick = Some(matches!(op, "supof" | "maxof"));
        let term = self.scalar(body)?;
        if matches!(term, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)) {
            return Ok(None);
        }
        Ok(Some(crate::pointwise::ranged::node(&shape, k, &term, None)))
    }

    /// 上限・下限・最大・最小の値 `@maxof(S)` など。点ごとの値の式か、集合から決まる数・点
    pub(crate) fn extent(&mut self, op: &str, args: &[Expr]) -> Result<Val, String> {
        // 番号ごとの項を並べたもの。項は数の式だけ
        let spread = |x: &mut Self| {
            let e = listed(op, args, x.params)?;
            crate::expand::trial(|| x.scalar(&e).ok()).filter(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)))
        };
        // 項に媒介変数 t・u・v が残る: 集合の最大では、t も集合の中で動く文字と読んでしまう
        let mut free = Vec::new();
        args.iter().for_each(|a| a.collect_vars(&mut free));
        let given = |v: &String| ["t", "u", "v"].contains(&v.trim_end_matches(|c: char| c.is_ascii_digit())) && !self.params.contains_key(v);
        if free.iter().any(given) || super::index_extremes::listing(args) {
            if let Some(e) = spread(self) {
                return Ok(Val::S(e));
            }
        }
        // 条件に座標が入っていれば、点ごとの値（文書 32 の BA1）
        let found = match self.pointwise_extent(op, args) {
            Ok(Some(v)) => return Ok(Val::S(v)),
            // m(b) = max_{(x,y)∈D}(2x+by): 引数の残る 1 次式の、多面体の上の最大
            Ok(None) => match crate::views::choice::linear::with_argument(self, op, args) {
                Ok(Some(v)) => return Ok(Val::S(v)),
                Ok(None) => crate::relation::order::value(op, args, self.params),
                Err(e) => Err(e),
            },
            Err(e) => Err(e),
        };
        // 集合としては読めない項（ベクトルの成分 $v_i$ など）も、番号ごとなら決まる
        match found {
            Ok(v) => self.val(&v),
            Err(e) => spread(self).map(Val::S).ok_or(e),
        }
    }

    /// `@maxof(S)` などの S の条件に、スライダーでない文字（座標・関数の引数）があれば、点ごとの値の式。無ければ None
    pub(crate) fn pointwise_extent(&mut self, op: &str, args: &[Expr]) -> Result<Option<Expr>, String> {
        let [Expr::Cond(f)] = args else { return Ok(None) };
        let Formula::Set(SetE::Builder { point, cond }) = &**f else { return Ok(None) };
        if let Some(v) = self.first_index(op, point, cond)? {
            return Ok(Some(v));
        }
        if let Some(e) = self.counted_extent(op, point, cond)? {
            return Ok(Some(e));
        }
        let mut free = Vec::new();
        f.collect_vars(&mut free);
        if free.iter().all(|v| self.params.contains_key(v)) {
            return Ok(None);
        }
        // min_{‖v‖ = r} ‖Av‖ の v を数とみなさない（文書 33 の TS3）
        if free.iter().any(|v| !v.ends_with('′') && !self.params.contains_key(v)) && crate::relation::optimum::ball::multiplied(point, cond, self.params) {
            return Err("条件に座標や引数の残る、ベクトルを動かす上限・下限は、まだ計算できません（数を入れれば計算できます）".into());
        }
        // {x ∣ (x, y) ∈ D} の y は、行のほかの所に座標が無ければ「ある y で」（文書 33 の TI3）。点ごとの値ではない
        if let Formula::Set(set) = &**f {
            let mut left = Vec::new();
            Formula::Set(crate::relation::order::shadowed(set, self.params)).collect_vars(&mut left);
            if left.iter().all(|v| self.params.contains_key(v)) {
                return Ok(None);
            }
        }
        // 条件の上の上限（sup_{t² ≤ x} xt）で動く文字は、′ の付いた名前。ほかの集合は、外に残らない文字が動く
        let mut names = Vec::new();
        point.collect_vars(&mut names);
        cond.collect_vars(&mut names);
        let marked = names.iter().any(|v| v.ends_with('′'));
        names.retain(|v| if marked { v.ends_with('′') } else { !free.contains(v) });
        // 残ったのが、条件の上の上限で一緒に動く文字だけ（min_{x² + y² = 1} x の y。文書 33 の TI4）なら、点ごとの値ではない
        if free.iter().all(|v| self.params.contains_key(v) || v.ends_with('′')) {
            return Ok(None);
        }
        let up = matches!(op, "supof" | "maxof");
        let attained = matches!(op, "maxof" | "minof");
        // 式の計算だけで求まれば、範囲が無くても正確に（文書 33 の TI9）
        if let Some(b) = crate::judge::bounds::exact(point, cond, names, up, attained, self.params) {
            return self.exact_extent(b, op).map(Some);
        }
        let usage = || Err("この条件からは、上限・下限の式を作れませんでした。{t ∈ [0, 1] ∣ 不等式} か {t ∈ 有限集合 ∣ 条件} のように、動く範囲を書いてください".to_string());
        let Expr::Var(t) = point else { return usage() };
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        // t ∈ ℝ は、範囲を書かないのと同じ
        parts.retain(|p| !matches!(p, Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if v == t));
        let Some(at) = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(v), _) if v == t)) else {
            return match self.rootwise(t, &parts, up, attained)? {
                Some(e) => {
                    crate::expand::note_params(&free.iter().filter(|v| self.params.contains_key(*v)).cloned().collect::<Vec<_>>());
                    Ok(Some(e))
                }
                None => usage(),
            };
        };
        let Formula::In(_, base) = parts.remove(at) else { return usage() };
        // 条件ごとの「0 以上なら成り立つ」余裕と、端を含まないか
        let mut margins: Vec<(Expr, bool)> = Vec::new();
        let mut equal = false;
        for p in &parts {
            let Formula::Chain(c) = p else { return usage() };
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (self.scalar(&c.exprs[k])?, self.scalar(&c.exprs[k + 1])?);
                let sub = crate::diff::sub;
                margins.push(match r {
                    Rel::Le => (sub(b, a), false),
                    Rel::Lt => (sub(b, a), true),
                    Rel::Ge => (sub(a, b), false),
                    Rel::Gt => (sub(a, b), true),
                    Rel::Eq => {
                        equal = true;
                        (sub(Expr::Num(1e-9), Expr::Call(Func::Abs, vec![sub(a, b)])), false)
                    }
                });
            }
        }
        let put = |e: &Expr, v: Expr| e.substitute(&|n: &str| (n == t).then(|| v.clone()));
        let finite = match &base {
            SetE::Finite(_) | SetE::Named(_) => crate::relation::enumerate(&base, self.params).or_else(|| super::finite::listed(&base, self.params)),
            _ => None,
        };
        if let Some(items) = finite {
            let mut values: Vec<f64> = items.iter().filter(|p| p.len() == 1).map(|p| p[0]).collect();
            values.sort_by(f64::total_cmp);
            if up {
                values.reverse();
            }
            if margins.len() > 50 {
                return usage();
            }
            let strict: u64 = margins.iter().enumerate().map(|(k, m)| u64::from(m.1) << k).sum();
            let mut cases = Vec::new();
            for v in values {
                cases.push(Expr::Num(margins.len() as f64));
                cases.push(Expr::Num(strict as f64));
                cases.extend(margins.iter().map(|m| put(&m.0, Expr::Num(v))));
                cases.push(Expr::Num(v));
            }
            return Ok(Some(if cases.is_empty() { Expr::Num(f64::NAN) } else { Expr::Call(Func::Piece, cases) }));
        }
        let SetE::Interval { lo, hi, lo_open, hi_open } = &base else { return usage() };
        if equal || margins.is_empty() {
            return usage();
        }
        if attained && (margins.iter().any(|m| m.1) || if up { *hi_open } else { *lo_open }) {
            return Err("端を含まない条件（<）では最大・最小の元が無いことがあります。sup・inf を使うか、≤ で書いてください".into());
        }
        let ends = crate::expand::numbers(&[self.scalar(lo)?, self.scalar(hi)?], self.params);
        let Some([lo, hi]) = ends.as_deref().filter(|v| v.iter().all(|x| x.is_finite()) && v[0] < v[1]) else { return usage() };
        crate::expand::note_params(&free.iter().filter(|v| self.params.contains_key(*v)).cloned().collect::<Vec<_>>());
        // 余裕の全部が 0 以上 ⇔ max(−余裕) ≤ 0。下の端は、t の向きを逆にして上の端として求める
        let body = margins.into_iter().map(|m| crate::diff::neg(m.0)).reduce(|a, b| Expr::Call(Func::Max, vec![a, b])).unwrap_or(Expr::Num(0.0));
        crate::expand::add_note("max・min の端は、64 等分の点から二分法で詰めた値");
        let last = |body: Expr, lo: f64, hi: f64| Expr::Binder {
            op: crate::sweep::OP.into(),
            var: t.clone(),
            args: vec![Expr::Num(lo), Expr::Num(hi), Expr::Num(STEPS), Expr::Num(crate::sweep::LAST)],
            body: Box::new(body),
        };
        Ok(Some(if up { last(body, *lo, *hi) } else { crate::diff::neg(last(put(&body, crate::diff::neg(Expr::Var(t.clone()))), -hi, -lo)) }))
    }

    /// 動く範囲を書かない条件（不等式の「かつ」だけ）の上限・下限（[`super::roots`]）
    fn rootwise(&mut self, t: &str, parts: &[Formula], up: bool, attained: bool) -> Result<Option<Expr>, String> {
        let mut margins = Vec::new();
        for p in parts {
            let Formula::Chain(c) = p else { return Ok(None) };
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (self.scalar(&c.exprs[k])?, self.scalar(&c.exprs[k + 1])?);
                margins.push(match r {
                    Rel::Eq => return Ok(None),
                    Rel::Lt | Rel::Gt if attained => return Err("端を含まない条件（<）では最大・最小の元が無いことがあります。sup・inf を使うか、≤ で書いてください".into()),
                    Rel::Le | Rel::Lt => crate::diff::sub(b, a),
                    Rel::Ge | Rel::Gt => crate::diff::sub(a, b),
                });
            }
        }
        let Some(found) = super::roots::extent(&margins, t, up) else { return Ok(None) };
        let e = found?;
        crate::expand::add_note("条件の根を数で挟んで詰めた値（近似）。集合が空の所と、有界でない所は描きません");
        Ok(Some(e))
    }

    /// 正確に求まった上限・下限の値と、注
    fn exact_extent(&self, b: Result<Bound, Nowhere>, op: &str) -> Result<Expr, String> {
        let (side, name) = words(op);
        let b = b.map_err(|n| match n {
            Nowhere::Endless => format!("この集合はどの点でも{side}に有界でないので、{name}がありません"),
            Nowhere::Empty => format!("この集合はどの点でも空なので、{name}がありません"),
            Nowhere::Open => format!("端を含まない条件（<）なので、{name}の元がありません。sup・inf を使うか、≤ で書いてください"),
        })?;
        tell(&b, op);
        Ok(b.value)
    }
}

fn words(op: &str) -> (&'static str, &'static str) {
    match op.trim_end_matches("of") {
        "sup" => ("上", "上限"),
        "max" => ("上", "最大"),
        "inf" => ("下", "下限"),
        _ => ("下", "最小"),
    }
}

/// 求まった式と、値の無い所の注
pub(crate) fn tell(b: &Bound, op: &str) {
    let (side, name) = words(op);
    match &b.text {
        // 関数の本体の中では、下の told と同じ理由で、式を出さない
        Some(t) if t.contains("引数") => {}
        Some(t) => crate::expand::add_note(&format!("{name}は {t}")),
        None => crate::expand::add_note(&format!("{name}を、条件の境目の式で正確に求めています")),
    }
    // 関数の本体の中では、条件の文字がまだ「引数」としか言えない。そういう注は出さない
    let told = |c: &Option<String>| c.clone().filter(|c| !c.contains("引数"));
    if let Some(c) = told(&b.endless) {
        crate::expand::add_note(&format!("{c} では{side}に有界でないので描きません"));
    }
    if let Some(c) = told(&b.open) {
        crate::expand::add_note(&format!("{c} では{name}の元が無い（端が取られない）ので描きません"));
    }
    if let Some(c) = told(&b.empty) {
        crate::expand::add_note(&format!("{c} では集合が空なので描きません"));
    }
}
