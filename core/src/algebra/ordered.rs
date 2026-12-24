//! 順序だけで決めた代数の行 `K=(D,≼)`・`K=(D,∣)`・`K=(F,⊆)`・`K=(D,R)`（文書 32 の BA5）: 台の元の間の順序を全部調べ、
//! 束なら ∧（最大の下界）・∨（最小の上界）・¬（擬補元）・⇒ の表を作る。計算の芯は `fieldnum::poset`
//!
//! 数の代数の演算は、表ができてから、値を並べた場合分けの隠れた関数にする（[`listed_operation`]）。だから組の行 $K=(D,\gcd,\dots)$ と
//! 同じように、ほかの式・∀・厳密値の中で使える

use std::cell::RefCell;
use std::rc::Rc;

use fieldnum::poset::{implication, pseudo, Broken, Order};

use super::eval::{Algebra, Elem};
use super::read::{Role, Source};
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::value_logic::finite::Truth;

/// 順序を調べた台
#[derive(Debug, Clone)]
pub(crate) struct Poset {
    /// 元と、その見せ方（演算の表は、束のときだけ）
    pub algebra: Rc<Algebra>,
    pub order: Order,
    /// 束でない理由の文
    pub problem: Option<String>,
}

type Kept = Result<Rc<Poset>, String>;

thread_local! {
    static POSETS: RefCell<Vec<(String, Kept)>> = const { RefCell::new(Vec::new()) };
}

/// 覚えておく数
const KEPT: usize = 12;

/// 順序の見せ方（関係の名前・記号）
pub(crate) fn shown(sign: &str) -> String {
    match sign {
        "<=" => "≤".into(),
        ">=" => "≥".into(),
        s => crate::expand::screen_name(&crate::views::unwritten(s)),
    }
}

/// 順序を調べる。途中で時間が来たら Ok(None)
pub(super) fn poset(s: &Source, elems: Algebra, params: &Params, key: &str) -> Result<Option<Rc<Poset>>, String> {
    let key = format!("{key} order");
    if let Some(p) = POSETS.with(|p| p.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return p.map(Some);
    }
    let made = match build(s, elems, params, &key) {
        Ok(None) => return Ok(None),
        Ok(Some(p)) => Ok(Rc::new(p)),
        Err(e) => Err(e),
    };
    POSETS.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() >= KEPT {
            let _ = p.remove(0);
        }
        p.push((key, made.clone()));
    });
    made.map(Some)
}

/// 元 2 つの順序の調べ方
enum Test {
    /// 部分集合の包含（`true` なら逆向き）
    Subset(bool),
    /// 書き並べた組（番号）
    Pairs(Vec<(usize, usize)>),
    /// 数の文（2 つの元の成分の文字と、文）
    Formula(Vec<String>, crate::parser::Formula),
}

fn build(s: &Source, a: Algebra, params: &Params, key: &str) -> Result<Option<Poset>, String> {
    let sign = s.order.clone().unwrap_or_default();
    let n = a.elems.len();
    let test = test(s, &a, &sign, params)?;
    let (mut done, job) = match crate::timing::resume::<Vec<bool>>(key) {
        crate::timing::Resumed::Done(v) | crate::timing::Resumed::Continue(Some(v)) => (v, crate::timing::job()),
        crate::timing::Resumed::Continue(None) => (Vec::new(), crate::timing::job()),
        crate::timing::Resumed::Paused(v) => {
            crate::timing::save(key, v, false);
            return Ok(None);
        }
    };
    let mut truth = Truth::new(params);
    for k in done.len()..n * n {
        if k % 64 == 63 && job.out_of_time() {
            crate::timing::note_unfinished(&format!("{} の順序の組 {k} / {} まで", s.name, n * n));
            crate::timing::save(key, done, false);
            return Ok(None);
        }
        let (x, y) = (k / n, k % n);
        done.push(match &test {
            Test::Subset(back) => {
                let (x, y) = if *back { (y, x) } else { (x, y) };
                match (&a.elems[x], &a.elems[y]) {
                    (Elem::Set(p), Elem::Set(q)) => p.iter().all(|k| q.contains(k)),
                    _ => false,
                }
            }
            Test::Pairs(v) => v.contains(&(x, y)),
            Test::Formula(vars, f) => {
                let values = [x, y].into_iter().flat_map(|k| match &a.elems[k] {
                    Elem::Num(v) => vec![v.clone()],
                    Elem::Tuple(v) => v.clone(),
                    _ => Vec::new(),
                });
                let env: Vec<(String, Rat)> = vars.iter().cloned().zip(values).collect();
                truth.at(env, f).map_err(|_| format!("{} の順序 {} が、{} と {} で決まりません", s.name, shown(&sign), a.text(x as u32), a.text(y as u32)))?
            }
        });
    }
    crate::expand::note_params(&truth.used);
    let order = Order::new(n, &mut |x, y| done[x * n + y]);
    finish(&s.name, &shown(&sign), a, order).map(Some)
}

/// 半順序かを調べ、束なら演算の表を作る（`r` は順序の見せ方）
pub(crate) fn finish(name: &str, r: &str, mut a: Algebra, order: Order) -> Result<Poset, String> {
    let t = |k: usize| a.text(k as u32);
    if let Some(b) = order.broken() {
        let why = match b {
            Broken::Reflexive(x) => format!("反射律: {0} {r} {0} が成り立ちません", t(x)),
            Broken::Antisymmetric(x, y) => format!("反対称律: {0} {r} {1} と {1} {r} {0} が両方成り立ちます", t(x), t(y)),
            Broken::Transitive(x, y, z) => format!("推移律: {0} {r} {1}、{1} {r} {2} なのに {0} {r} {2} が成り立ちません", t(x), t(y), t(z)),
        };
        return Err(if name == r { format!("{r} は半順序ではありません（{why}）") } else { format!("{name} の {r} は半順序ではありません（{why}）") });
    }
    let problem = match order.lattice() {
        Ok(mut f) => {
            f.not = pseudo(&f).ok();
            f.imp = implication(&f).ok();
            a.finite = Some(f);
            None
        }
        Err(b) => {
            let what = if b.up { "最小の上界" } else { "最大の下界" };
            let list = b.best.iter().map(|k| t(*k)).collect::<Vec<_>>().join(", ");
            let more = match (b.best.len(), b.up) {
                (0, true) => "上界が 1 つもありません".to_string(),
                (0, false) => "下界が 1 つもありません".to_string(),
                (_, true) => format!("上界の中の極小の元は {list}"),
                (_, false) => format!("下界の中の極大の元は {list}"),
            };
            Some(format!("{name} は束ではありません: {} と {} の{what}が無い（{more}）", t(b.a), t(b.b)))
        }
    };
    Ok(Poset { algebra: Rc::new(a), order, problem })
}

fn test(s: &Source, a: &Algebra, sign: &str, params: &Params) -> Result<Test, String> {
    let bad = |why: &str| format!("{} の順序 {} を、この台で使えません（{why}）", s.name, shown(sign));
    let sets = a.elems.iter().any(|e| matches!(e, Elem::Set(_)));
    if matches!(sign, "⊆" | "⊂" | "⊇" | "⊃") {
        return if sets || a.elems.is_empty() { Ok(Test::Subset(matches!(sign, "⊇" | "⊃"))) } else { Err(bad("台の元が集合ではありません")) };
    }
    if sets {
        return Err(bad("集合を並べた台の順序は、⊆ か ⊇ にしてください"));
    }
    if s.pairs.is_some() || a.elems.iter().any(|e| matches!(e, Elem::Tag(_))) {
        // 書き並べた組 R = {(a, b), …}（札の台は、これだけ）
        let pairs = s.pairs.as_ref().ok_or_else(|| bad("元が値の無い文字のときは、順序を組の集合 R = {(a, a), (a, b), …} で書いてください"))?;
        let at = |t: &str| a.element(t, params).map(|k| k as usize);
        let mut out = Vec::new();
        for (x, y) in pairs {
            let place = |t: &str| at(t).ok_or_else(|| bad(&format!("組の {} が台にありません", crate::views::unwritten(t))));
            out.push((place(x)?, place(y)?));
        }
        return Ok(Test::Pairs(out));
    }
    let d = a.elems.first().map_or(1, |e| if let Elem::Tuple(v) = e { v.len() } else { 1 });
    let free = super::eval::fresh(2 * d, true).ok_or_else(|| bad("元の成分が多すぎます"))?;
    let side = |v: &[String]| if d == 1 { v[0].clone() } else { format!("({})", v.join(",")) };
    let (l, r) = free.split_at(d);
    let text = match sign {
        "<=" | ">=" if d == 1 => format!("{}{sign}{}", l[0], r[0]),
        // 成分ごと
        "<=" | ">=" => l.iter().zip(r).map(|(x, y)| format!("{x}{sign}{y}")).collect::<Vec<_>>().join("∧"),
        "∣" if d > 1 => return Err(bad("組の台では ∣ を使えません")),
        s => format!("{} {s} {}", side(l), side(r)),
    };
    let f = crate::parser::parse_formula(&text, &crate::expand::names()).map_err(|e| bad(&e.to_string()))?;
    Ok(Test::Formula(free, f))
}

/// 元の、計算エンジンの式
pub(super) fn number_text(v: &Rat) -> String {
    let t = v.to_string();
    match t.split_once('/') {
        Some((p, q)) => format!("(({p})/({q}))"),
        None if t.starts_with('-') => format!("({t})"),
        None => t,
    }
}

/// 数の代数の演算の表を、場合分けの隠れた関数の行にしたもの
pub(super) fn listed_operation(head: &str, role: Role, a: &Algebra, table: &[u32]) -> Option<String> {
    let texts = a.elems.iter().map(|e| if let Elem::Num(v) = e { Some(number_text(v)) } else { None }).collect::<Option<Vec<_>>>()?;
    let n = texts.len();
    if role == Role::Not {
        let cases: Vec<String> = table.iter().zip(&texts).map(|(v, x)| format!("{},x={x}", texts[*v as usize])).collect();
        return Some(format!("{head}(x)=@cases({})", cases.join(";")));
    }
    let rows: Vec<String> = (0..n)
        .map(|x| {
            let row: Vec<String> = table[x * n..(x + 1) * n].iter().zip(&texts).map(|(v, y)| format!("{},y={y}", texts[*v as usize])).collect();
            format!("@cases({}),x={}", row.join(";"), texts[x])
        })
        .collect();
    Some(format!("{head}(x,y)=@cases({})", rows.join(";")))
}
