//! 二項関係（`docs/plan-relations.md`。文書 13 の RL1）。
//!
//! 関係は「2 つ組の集合」（平面の点どうしの関係は 4 つ組の集合）。定義は今の集合の定義（M11）にそのまま乗る:
//! - `R = ⦃(x, y) ∣ 条件⦄`・`R = ⦃(x, y) ∣ ((x, y) ∈ A × B) ∧ 条件⦄`（台つき）
//! - `x ∼ y ⇔ 条件`・`(x, y) ≼ (u, v) ⇔ 条件`（[`crate::parser::relation_head`]。`∼ = ⦃(x, y) ∣ 条件⦄` と同じ定義）
//!
//! 名前が 2 つ組・4 つ組の集合として定義されているときだけ、条件の中の `x R y` を `(x, y) ∈ R` と読む（解析器の `rels`）。
//! 未定義・スライダーの `R` は今までどおり掛け算。判定（RL5〜）・逆関係と合成（RL4）は、ここの [`Relation`] を読む

use crate::expand::{relation_line, set_def};
use crate::parser::{Expr, Formula, SetE};

/// 判定の核（3 値の所属・ファイバー・反例の探し方。RL5）
pub mod judge;
/// 逆関数の枝（文書 13 の MP1。単調な区間に分ける）
pub mod branches;
/// 有限集合の数え上げと、全部の組を調べる判定（文書 13 の FN0）
pub mod finite;
pub use finite::enumerate;
/// 有限の関係の閉包 R⁺・R*
pub(crate) mod closure;
/// 条件の形だけから言える同値関係（文書 42 の ST7）
pub(crate) mod forms;
/// 同値類 [a]_R と類ごとの塗り分け（文書 13 の QT0）
pub mod class;
/// 順序: 上界と上限・極大元と最大元（文書 13 の PO0）
pub mod order;
/// 条件の上の上限・下限（文書 33 の TI4）
pub(crate) mod optimum;
mod optimum_line;
/// 式で解けない写像の値 f(x) を数で解く（文書 13 の RL9）
pub mod implicit;

/// 関係の片側（左の変数と定義域、右の変数と終域）
#[derive(Debug, Clone, PartialEq)]
pub struct Side {
    /// 変数（1 つか、平面の点なら 2 つ）
    pub vars: Vec<String>,
    /// 書かれた台（`(x, y) ∈ A × B` の A・B）。書かれていなければ None（全体）
    pub set: Option<SetE>,
}

/// 関係の定義のしかた
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declared {
    /// 集合の定義 `R = ⦃(x, y) ∣ …⦄`
    Set,
    /// ⇔ の定義 `x R y ⇔ …`
    Iff,
    /// 矢印の書き方 `f: A → B, x ↦ 式`（文書 13 の RL2。条件は `新 = 式`）
    Arrow,
    /// 逆関係・合成の定義 `Q = R^(-1)`・`T = S ∘ R`（文書 13 の RL4。合成の条件は ∃ を消した形。消せなければ ∃ のまま）
    Derived,
}

/// 関係の形
#[derive(Debug, Clone, PartialEq)]
pub struct Relation {
    pub name: String,
    pub left: Side,
    pub right: Side,
    /// 左右の変数についての条件（台の所属は入れない）
    pub cond: Formula,
    pub declared: Declared,
}

/// 点を座標の名前の順 (x, y, z, w, …) で書いた、成分が 4 個以上の集合か。平面の点どうしの関係 (x, y, u, v) でなく、4 次元以上の図形として扱う
/// （関係の性質の表を出さず、断面・影で描く。中置の x S y と点の所属は、今までどおり使える）
pub(crate) fn figure(set: &SetE) -> bool {
    let SetE::Builder { point: Expr::Tuple(items), .. } = set else { return false };
    items.len() >= 4 && items.iter().enumerate().all(|(k, e)| matches!(e, Expr::Var(v) if *v == crate::equation::coord_name(k)))
}

/// 点の成分に式のある集合 {(i, i², k, −k) ∣ …}。関係の左右の文字に分けられないので、名前を付けても、関係でなく点の集まり
pub(crate) fn spelled(set: &SetE) -> bool {
    matches!(set, SetE::Builder { point: Expr::Tuple(items), .. } if items.len() >= 4 && items.iter().any(|e| !matches!(e, Expr::Var(_))))
}

/// 名前の定義から関係の形を作る。点が変数だけの 2 つ組・4 つ組の集合（中置で読む名前）、3 つ組の集合（値が 1 つの平面の写像
/// `(x, y, w) ∣ w = x + y`・平面の曲線 `(t, y, w) ∣ …`。左右の分け方は [`crate::logic::split_point`]。文書 13 の RL4）、
/// 逆関係・合成の定義（[`Declared::Derived`]）でなければ None
pub fn of(name: &str) -> Option<Relation> {
    let set = set_def(name)?;
    let infix = names().iter().any(|n| n == name);
    let SetE::Builder { point: Expr::Tuple(items), cond } = set else {
        return if matches!(set, SetE::Inverse(_) | SetE::Compose(..)) { derived(name, &set) } else { None };
    };
    let vars: Vec<String> = items
        .iter()
        .map(|e| match e {
            Expr::Var(v) => Some(v.clone()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let half = match vars.len() {
        2 | 4 if infix => vars.len() / 2,
        3 => crate::logic::split_point(&items, &cond),
        _ => return None,
    };
    // (x, y) ∈ {0,1}^4×[0,1] の x はベクトル: 数どうしの関係の表（単射・全射など）は作らない
    let mut parts = Vec::new();
    conjuncts(&cond, &mut parts);
    let vector = |f: &Formula| matches!(f, Formula::In(Expr::Tuple(p), s @ SetE::Product(_)) if *p == items && crate::logic::arity(s, &set_def).is_ok_and(|n| n != p.len()));
    if parts.iter().any(vector) {
        return None;
    }
    let declared = if relation_line(name).is_some() {
        Declared::Iff
    } else if crate::expand::arrow_defined(name) {
        Declared::Arrow
    } else {
        Declared::Set
    };
    // 台 `(x, y) ∈ A × B` を条件から外す（latex.ts の `\{(x,y)\in A\times B\mid …\}` は `((x,y) ∈ A × B) ∧ (…)` で届く）。
    // 左右を別々に書いた台 `x ∈ A ∧ y ∈ B` は、⇔ の定義か、A・B が有限集合のときだけ（集合の定義 `⦃(x, y) ∣ x ∈ [0, 1] ∧ y ∈ [0, 1]⦄` は
    // 積分の領域にも使うので、台つきの関係（D3 の自動の判定）にしない。文書 13 の FN1）
    let point = Expr::Tuple(items.clone());
    let (sets, cond) = match split_carrier_with(&cond, &point, half, false) {
        (None, _) => {
            let (sets, rest) = split_carrier_with(&cond, &point, half, true);
            let finite = |s: &SetE| enumerate(s, &crate::eval::Params::new()).is_some();
            match sets {
                Some((a, b)) if declared == Declared::Iff || (finite(&a) && finite(&b)) => (Some((a, b)), rest),
                _ => (None, (*cond).clone()),
            }
        }
        found => found,
    };
    let (lset, rset) = match sets {
        Some((a, b)) => (Some(a), Some(b)),
        None => (None, None),
    };
    Some(Relation {
        name: name.to_string(),
        left: Side { vars: vars[..half].to_vec(), set: lset },
        right: Side { vars: vars[half..].to_vec(), set: rset },
        cond,
        declared,
    })
}

/// 逆関係・合成の定義（`Q = R^(-1)`・`T = S ∘ R`。文書 13 の RL4）の関係の形。名前の逆関係 R⁻¹ は R の左右を入れ替えたもの。
/// ほかは標準の変数（x と y・(x, y) と (u, v)）の所属の条件で、∃ は正確に消せるときだけ消す（写像として使う `T(2)` のため）
fn derived(name: &str, set: &SetE) -> Option<Relation> {
    let lookup = |n: &str| set_def(n);
    if let SetE::Inverse(a) = set {
        if let SetE::Named(n) = &**a {
            if let Some(base) = of(n) {
                return Some(Relation { name: name.to_string(), left: base.right, right: base.left, cond: base.cond, declared: Declared::Derived });
            }
        }
    }
    let (l, r) = crate::logic::sides(set, &lookup).ok()?;
    let (lv, rv): (&[&str], &[&str]) = match (l, r) {
        (1, 1) => (&["x"], &["y"]),
        (2, 2) => (&["x", "y"], &["u", "v"]),
        (2, 1) => (&["x", "y"], &["w"]),
        (1, 2) => (&["t"], &["y", "w"]),
        _ => return None,
    };
    let names = |vs: &[&str]| vs.iter().map(|v| v.to_string()).collect::<Vec<_>>();
    let point = Expr::Tuple(lv.iter().chain(rv).map(|v| Expr::Var(v.to_string())).collect());
    let cond = crate::logic::member(&point, set, &lookup).ok()?;
    let cond = if crate::logic::has_quantifier(&cond, &lookup) {
        let opts = crate::logic::QuantOptions { samples: 24, view: (-10.0, 10.0), coords: Vec::new(), ranges: Vec::new() };
        match crate::logic::eliminate(&cond, &crate::eval::Params::new(), &opts, &lookup) {
            Ok((f, notes)) if notes.is_empty() => f,
            _ => cond,
        }
    } else {
        cond
    };
    // 台: 合成 S ∘ R は R の定義域と S の終域
    let side = |s: &SetE, right: bool| match s {
        SetE::Named(n) => of(n).and_then(|r| if right { r.right.set } else { r.left.set }),
        _ => None,
    };
    let (lset, rset) = match set {
        SetE::Compose(s2, r1) => (side(r1, false), side(s2, true)),
        _ => (None, None),
    };
    Some(Relation {
        name: name.to_string(),
        left: Side { vars: names(lv), set: lset },
        right: Side { vars: names(rv), set: rset },
        cond,
        declared: Declared::Derived,
    })
}

/// 条件の「点 ∈ 直積」（∧ でつないだどこか。左右を別々に書いた `x ∈ A ∧ y ∈ B` も）を、左右の台に分ける（左の成分の数は `half`）。
/// 直積が無ければ (None, 条件そのまま)
pub(crate) fn split_carrier(cond: &Formula, point: &Expr, half: usize) -> (Option<(SetE, SetE)>, Formula) {
    split_carrier_with(cond, point, half, true)
}

/// [`split_carrier`] の本体。`separate` なら左右を別々に書いた台 `x ∈ A ∧ y ∈ B` も台にする
fn split_carrier_with(cond: &Formula, point: &Expr, half: usize, separate: bool) -> (Option<(SetE, SetE)>, Formula) {
    let total = match point {
        Expr::Tuple(items) => items.len(),
        _ => 1,
    };
    let carrier = |f: &Formula| -> Option<(SetE, SetE)> {
        let Formula::In(p, SetE::Product(parts)) = f else { return None };
        if p != point {
            return None;
        }
        let product = |v: &[SetE]| if v.len() == 1 { v[0].clone() } else { SetE::Product(v.to_vec()) };
        match parts.len() {
            2 => Some((parts[0].clone(), parts[1].clone())),
            // 成分ごとの直積（ℝ × ℝ × [0, ∞) など。文書 13 の RL4 の 3 つ組も）
            n if n == total && half > 0 && half < n => Some((product(&parts[..half]), product(&parts[half..]))),
            _ => None,
        }
    };
    match cond {
        Formula::And(_) => {
            // ⇔ の定義の `(x, y) ∈ A × A ∧ 条件 1 ∧ 条件 2` は入れ子の ∧ で届くので、平らにしてから探す（文書 13 の FN1。FN0 の質問 3）
            let mut v = Vec::new();
            conjuncts(cond, &mut v);
            let found = match v.iter().position(|f| carrier(f).is_some()) {
                Some(k) => carrier(&v[k]).map(|sets| (sets, vec![k])),
                // 左右を別々に書いた台 `x ∈ A ∧ y ∈ B`（`(x, y) ∈ A ∧ (u, v) ∈ B`）
                None if separate => separate_carrier(&v, point, half),
                None => None,
            };
            let Some((sets, used)) = found else { return (None, cond.clone()) };
            let mut rest: Vec<Formula> = v.iter().enumerate().filter(|(i, _)| !used.contains(i)).map(|(_, f)| f.clone()).collect();
            let rest = if rest.len() == 1 { rest.remove(0) } else if rest.is_empty() { Formula::True } else { Formula::And(rest) };
            (Some(sets), rest)
        }
        f => match carrier(f) {
            Some(sets) => (Some(sets), Formula::True),
            None => (None, f.clone()),
        },
    }
}

/// ∧ でつないだ条件を、入れ子をほどいて並べる
pub(crate) fn conjuncts(f: &Formula, out: &mut Vec<Formula>) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| conjuncts(g, out)),
        f => out.push(f.clone()),
    }
}

/// 左右の点の所属を別々に書いた台 `x ∈ A ∧ y ∈ B`（平面の点は `(x, y) ∈ A ∧ (u, v) ∈ B`）: ((A, B), 使った条件の番号)。両方なければ None
fn separate_carrier(parts: &[Formula], point: &Expr, half: usize) -> Option<((SetE, SetE), Vec<usize>)> {
    let Expr::Tuple(items) = point else { return None };
    if half == 0 || half >= items.len() {
        return None;
    }
    let side = |vs: &[Expr]| if vs.len() == 1 { vs[0].clone() } else { Expr::Tuple(vs.to_vec()) };
    let (lp, rp) = (side(&items[..half]), side(&items[half..]));
    let find = |p: &Expr| parts.iter().position(|f| matches!(f, Formula::In(q, _) if q == p));
    let (kl, kr) = (find(&lp)?, find(&rp)?);
    let (Formula::In(_, a), Formula::In(_, b)) = (&parts[kl], &parts[kr]) else { return None };
    Some(((a.clone(), b.clone()), vec![kl, kr]))
}

/// 関係の記号を、画面に書く字に（`x≈y⇔…` で決めた ≈ は、近似の記号と分けて持つ。[`crate::parser::DEFINED_APPROX`]）
pub(crate) fn sign_text(name: &str) -> String {
    name.replace(crate::parser::DEFINED_APPROX, "≈")
}

/// 中置で読む名前（解析器に渡す）
pub fn names() -> Vec<String> {
    crate::expand::relation_names().to_vec()
}

// ---------------------------------------------------------------------------
// 写像として使う `f(x)`（文書 13 の RL2）
// ---------------------------------------------------------------------------

/// 枝を選ぶときに調べる、定義域の標本の点の数
const BRANCH_SAMPLES: usize = 33;

/// 関係を `値 = 式` の形に解いた写像の値（左の変数の式。平面の写像は成分の組）。左が定義域に入り、値が終域に入るときだけ式、
/// ほかは NaN（場合分け [`crate::functions::Func::Piece`]）。解が 2 つ以上で終域でも絞れなければ Err、解けなければ None
/// （不等式がある・等式の数が右の変数の数と違う・解けない）。定義を展開した式は [`crate::expand::expand`] で作る
pub fn as_function(r: &Relation, params: &crate::eval::Params) -> Result<Option<Expr>, String> {
    Ok(function_of(r, params, &mut |e| crate::expand::expand(e, params))?.map(|(e, _)| e))
}

/// [`as_function`] の本体。`expand` は定義を展開する関数（枝を選ぶときに数で確かめるため）。
/// 戻り値の 2 つ目は、終域で枝を選んだときの説明
pub fn function_of(
    r: &Relation,
    params: &crate::eval::Params,
    expand: &mut dyn FnMut(&Expr) -> Result<Expr, String>,
) -> Result<Option<(Expr, Option<String>)>, String> {
    let Some(eqs) = equations(&r.cond) else { return Ok(None) };
    let outs = &r.right.vars;
    if eqs.len() != outs.len() {
        return Ok(None);
    }
    // 右の変数がそのまま `新 = 式` の形（矢印の書き方はいつもこの形）
    let mut values = Vec::new();
    let mut taken = vec![false; eqs.len()];
    for v in outs {
        let hit = eqs.iter().enumerate().find_map(|(k, (a, b))| if taken[k] { None } else { direct(a, b, v, outs).map(|e| (k, e)) });
        let Some((k, e)) = hit else { break };
        taken[k] = true;
        values.push(e);
    }
    if values.len() == outs.len() {
        let conds = conditions(r, &values, None)?;
        let wrapped: Vec<Expr> = values.into_iter().map(|v| guarded(v, &conds)).collect::<Result<_, _>>()?;
        return Ok(Some((tuple_or_one(wrapped), None)));
    }
    // 等式 1 本を右の変数について解く（2 つ組の関係だけ）
    if outs.len() != 1 || r.left.vars.len() != 1 {
        return Ok(None);
    }
    let v = &outs[0];
    let (a, b) = (expand(&eqs[0].0)?, expand(&eqs[0].1)?);
    let g = Expr::Bin(crate::parser::BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let names: Vec<&str> = r.left.vars.iter().map(String::as_str).chain([v.as_str()]).collect();
    let Some(roots) = crate::solve::roots(&g, v, &names, params) else { return Ok(None) };
    // 解いた式は余分な解（2 乗した枝）を含むことがあるので、元の等式に戻して確かめる
    let check = |root: &Expr| {
        let put = |e: &Expr| e.substitute(&|n: &str| (n == v).then(|| root.clone()));
        crate::logic::Lit { l: put(&a), op: crate::logic::Op::Eq, r: put(&b) }
    };
    let mut wrapped = Vec::new();
    for root in &roots {
        let conds = conditions(r, std::slice::from_ref(root), Some(check(root)))?;
        wrapped.push(guarded(root.clone(), &conds)?);
    }
    if wrapped.len() == 1 {
        return Ok(Some((wrapped.remove(0), None)));
    }
    let k = choose_branch(r, &wrapped, params, expand)?.ok_or_else(|| format!("{v} が 2 つ以上あります"))?;
    let note = r.right.set.as_ref().map(|s| match set_text(s) {
        Some(t) => format!("{}({}) は、終域 {t} で {v} の枝を選びました", r.name, r.left.vars.join(", ")),
        None => format!("{}({}) は、終域で {v} の枝を選びました", r.name, r.left.vars.join(", ")),
    });
    Ok(Some((wrapped.swap_remove(k), note)))
}

/// 条件を等式の並び（左辺, 右辺）にする。等式でないもの（不等式・「または」など）があれば None
fn equations(f: &Formula) -> Option<Vec<(Expr, Expr)>> {
    let mut out = Vec::new();
    fn go(f: &Formula, out: &mut Vec<(Expr, Expr)>) -> Option<()> {
        match f {
            Formula::True => Some(()),
            Formula::And(v) => v.iter().try_for_each(|g| go(g, out)),
            Formula::Chain(c) if c.rels == [crate::parser::Rel::Eq] => {
                out.push((c.exprs[0].clone(), c.exprs[1].clone()));
                Some(())
            }
            _ => None,
        }
    }
    go(f, &mut out)?;
    Some(out)
}

/// 等式 `a = b` が `v = 式`（か `式 = v`）で、式が右の変数を使わなければ、その式
fn direct(a: &Expr, b: &Expr, v: &str, outs: &[String]) -> Option<Expr> {
    let free = |e: &Expr| !outs.iter().any(|o| e.uses_var(o));
    match (a, b) {
        (Expr::Var(n), e) if n == v && free(e) => Some(e.clone()),
        (e, Expr::Var(n)) if n == v && free(e) => Some(e.clone()),
        _ => None,
    }
}

/// 値が成り立つための条件（選言標準形）: 左の点が定義域に入り、値が終域に入る（と、解いたときは元の等式）。
/// 定義域・終域が書かれていなければ、空のかたまり 1 つ（いつも成り立つ）
fn conditions(r: &Relation, values: &[Expr], check: Option<crate::logic::Lit>) -> Result<Vec<Vec<crate::logic::Lit>>, String> {
    let lookup = |n: &str| set_def(n);
    let point = |vs: Vec<Expr>| if vs.len() == 1 { vs.into_iter().next().unwrap_or(Expr::Num(0.0)) } else { Expr::Tuple(vs) };
    let mut parts = Vec::new();
    if let Some(s) = &r.left.set {
        parts.push(crate::logic::member(&point(r.left.vars.iter().map(|v| Expr::Var(v.clone())).collect()), s, &lookup)?);
    }
    if let Some(s) = &r.right.set {
        parts.push(crate::logic::member(&point(values.to_vec()), s, &lookup)?);
    }
    let mut out = if parts.is_empty() { vec![Vec::new()] } else { crate::logic::clauses(&Formula::And(parts), &r.left.vars, &lookup)? };
    if let Some(c) = check {
        out.iter_mut().for_each(|clause| clause.push(c.clone()));
    }
    Ok(out)
}

/// 値を条件で包む: どれかのかたまりが成り立てば値、どれも成り立たなければ NaN（[`crate::functions::Func::Piece`]。余裕の作り方は
/// 場合分け `@cases` と同じ。等式は相対 10⁻⁹ まで許す）。条件がいつも成り立てば値そのまま
fn guarded(value: Expr, clauses: &[Vec<crate::logic::Lit>]) -> Result<Expr, String> {
    use crate::functions::Func;
    use crate::logic::Op;
    use crate::parser::BinOp;
    if clauses.iter().any(Vec::is_empty) {
        return Ok(value);
    }
    if clauses.is_empty() {
        return Ok(Expr::Num(f64::NAN));
    }
    let b = |op: BinOp, x: Expr, y: Expr| Expr::Bin(op, Box::new(x), Box::new(y));
    let abs = |e: Expr| Expr::Call(Func::Abs, vec![e]);
    let mut args = Vec::new();
    for clause in clauses {
        if clause.len() > 60 {
            return Err("定義域・終域の条件が複雑すぎます".into());
        }
        let mut strict: u64 = 0;
        let mut margins = Vec::new();
        for (j, lit) in clause.iter().enumerate() {
            let (l, r) = (lit.l.clone(), lit.r.clone());
            let m = match lit.op {
                Op::Lt => {
                    strict |= 1 << j;
                    b(BinOp::Sub, r, l)
                }
                Op::Le => b(BinOp::Sub, r, l),
                Op::Eq => {
                    let tol = b(BinOp::Mul, Expr::Num(1e-9), b(BinOp::Add, b(BinOp::Add, Expr::Num(1.0), abs(l.clone())), abs(r.clone())));
                    b(BinOp::Sub, tol, abs(b(BinOp::Sub, l, r)))
                }
                Op::Ne => {
                    strict |= 1 << j;
                    abs(b(BinOp::Sub, l, r))
                }
            };
            margins.push(m);
        }
        args.push(Expr::Num(margins.len() as f64));
        args.push(Expr::Num(strict as f64));
        args.extend(margins);
        args.push(value.clone());
    }
    Ok(Expr::Call(Func::Piece, args))
}

fn tuple_or_one(mut v: Vec<Expr>) -> Expr {
    if v.len() == 1 { v.remove(0) } else { Expr::Tuple(v) }
}

/// 解が 2 つ以上あるとき、定義域の標本 33 点で、ほかの解が全部 NaN（定義域・終域の外・元の等式に乗らない）か同じ値になる解の番号。
/// どの点でも値の無い解は選ばない。どの解にも値が無ければ最初の解。絞れなければ None
fn choose_branch(
    r: &Relation,
    wrapped: &[Expr],
    params: &crate::eval::Params,
    expand: &mut dyn FnMut(&Expr) -> Result<Expr, String>,
) -> Result<Option<usize>, String> {
    let (lo, hi) = sample_range(r.left.set.as_ref(), params, expand);
    let xs: Vec<f64> = (0..BRANCH_SAMPLES).map(|k| lo + (hi - lo) * k as f64 / (BRANCH_SAMPLES - 1) as f64).collect();
    let var = r.left.vars[0].as_str();
    let mut table: Vec<Vec<f64>> = Vec::new();
    for w in wrapped {
        let e = expand(w)?;
        let prog = crate::eval::Program::compile_with(&e, &[var], params)?;
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
        prog.eval_batch(&[xs.as_slice()], &mut out);
        table.push(out.iter().map(|c| crate::eval::as_real(*c)).collect());
    }
    let valid = |v: f64| v.is_finite();
    if table.iter().all(|col| !col.iter().any(|v| valid(*v))) {
        return Ok(Some(0));
    }
    let same = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (1.0 + a.abs());
    Ok((0..table.len()).find(|&k| {
        table[k].iter().any(|v| valid(*v))
            && (0..xs.len()).all(|p| (0..table.len()).filter(|&j| j != k).all(|j| !valid(table[j][p]) || (valid(table[k][p]) && same(table[k][p], table[j][p]))))
    }))
}

/// 枝を選ぶ標本の範囲: 定義域が数の端の区間ならその区間（無限の端は、もう片方の端から 20）、ほかは [−10, 10]
fn sample_range(set: Option<&SetE>, params: &crate::eval::Params, expand: &mut dyn FnMut(&Expr) -> Result<Expr, String>) -> (f64, f64) {
    let mut value = |e: &Expr| -> Option<f64> {
        let e = expand(e).ok()?;
        let prog = crate::eval::Program::compile_with(&e, &[], params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        (!v.is_nan()).then_some(v)
    };
    let (lo, hi) = match set {
        Some(SetE::Interval { lo, hi, .. }) => (value(lo).unwrap_or(f64::NEG_INFINITY), value(hi).unwrap_or(f64::INFINITY)),
        _ => (f64::NEG_INFINITY, f64::INFINITY),
    };
    match (lo.is_finite(), hi.is_finite()) {
        (true, true) if lo < hi => (lo, hi),
        (true, false) => (lo, lo + 20.0),
        (false, true) => (hi - 20.0, hi),
        _ => (-10.0, 10.0),
    }
}

/// 終域の説明の文字（端が数の区間と ℝ・ℤ などだけ）
fn set_text(s: &SetE) -> Option<String> {
    let num = |e: &Expr| -> Option<String> {
        let v = match e {
            Expr::Num(v) => *v,
            Expr::Neg(a) => match **a {
                Expr::Num(v) => -v,
                _ => return None,
            },
            _ => return None,
        };
        Some(if v == f64::INFINITY {
            "∞".into()
        } else if v == f64::NEG_INFINITY {
            "−∞".into()
        } else if v < 0.0 {
            format!("−{}", -v)
        } else {
            format!("{v}")
        })
    };
    match s {
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            Some(format!("{}{}, {}{}", if *lo_open { '(' } else { '[' }, num(lo)?, num(hi)?, if *hi_open { ')' } else { ']' }))
        }
        SetE::Numbers(c) => Some(c.to_string()),
        _ => None,
    }
}
