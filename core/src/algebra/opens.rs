//! 数直線の開集合の代数 `K=({cal_O}(ℝ),∩,∪,U↦@interior(ℝ∖U),∅,ℝ)`・`K=({cal_O}(ℝ),⊆)`（文書 32 の BA10）。
//!
//! - 演算は集合の式に直す（`Flavor::Sets`）ので、$\lnot_KU$ は $\operatorname{int}(\mathbb R\setminus U)$ の行と同じ道・同じ答え
//! - 決めていない ⇒ は、$U\cap Z\subseteq V$ となる最大の開集合 $\operatorname{int}((\mathbb R\setminus U)\cup V)$
//! - 開集合は無限個あるので、$K\models\varphi$ は**反例を探すだけ**: 3 個の点で切った開集合 34 個の全部の組を、演算の式そのもので計算して調べる。
//!   反例があれば「成り立たない」、無ければ「決められません」（調べた組の数を添える）。「成り立つ」とは言わない

use std::cell::RefCell;
use std::rc::Rc;

use fieldnum::finite_algebra::Finite;
use fieldnum::kripke::Fence;

use super::eval::{from_tables, Algebra, Elem};
use super::read::{Form, OpDef, Role, Source};
use super::rewrite::substitute;
use crate::eval::Params;

/// 数直線を切る点
const CUTS: [i32; 3] = [-1, 0, 1];
/// 覚えておく代数の数
const KEPT: usize = 6;

type Kept = Result<Rc<Algebra>, String>;

thread_local! {
    static MADE: RefCell<Vec<(String, Kept)>> = const { RefCell::new(Vec::new()) };
}

/// 台が開集合の全部か
pub(super) fn is(s: &Source) -> bool {
    s.carrier.as_ref().is_some_and(|c| c.form == Form::Opens)
}

/// 決めていない ⇒ の集合の式
pub(super) fn implication(a: &str, b: &str) -> String {
    format!("@interior((ℝ∖({a}))∪({b}))")
}

/// 升の集まりの、計算エンジンの集合の文
fn set_text(f: Fence, set: u32) -> String {
    let end = |k: Option<usize>, inf: &str| k.map_or(inf.to_string(), |k| CUTS[k].to_string());
    match &f.spans(set)[..] {
        [] => "∅".into(),
        [(None, None)] => "ℝ".into(),
        v => v.iter().map(|(a, b)| format!("({},{})", end(*a, "-∞"), end(*b, "∞"))).collect::<Vec<_>>().join("∪"),
    }
}

/// 見せる文
fn shown(f: Fence, set: u32) -> String {
    set_text(f, set).replace(',', ", ").replace('∪', " ∪ ").replace('-', "−")
}

/// 集合の式を、切った升の集まりに直す。升の和でなければ None
fn cells(f: Fence, text: &str, params: &Params) -> Option<u32> {
    let set = crate::parser::parse_set(text, &crate::expand::names()).ok()?;
    let set = match crate::views::topology::resolved(&set) {
        Some(r) => r.ok()?,
        None => set,
    };
    let mut out = 0u32;
    for ((lo, _, lo_open), (hi, _, hi_open)) in crate::views::line_ends(&set, params)? {
        // 端の升の番号（切る点なら奇数の升）
        let at = |v: f64| CUTS.iter().position(|c| f64::from(*c) == v).map(|k| 2 * k + 1);
        let from = if lo == f64::NEG_INFINITY { 0 } else { at(lo)? + usize::from(lo_open) };
        let to = if hi == f64::INFINITY { f.cells() - 1 } else { at(hi)?.checked_sub(usize::from(hi_open))? };
        (from..=to).for_each(|k| out |= 1 << k);
    }
    Some(out)
}

/// 3 個の点で切った開集合の全部の代数。演算の値が開集合にならなければ、その例を言う誤り
pub(super) fn sample(s: &Source, params: &Params) -> Kept {
    let key = crate::timing::digest(&[&"open sets", s, params, &crate::expand::current_defs()]);
    if let Some(a) = MADE.with(|m| m.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return a;
    }
    let made = build(s, params).map(Rc::new);
    MADE.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() >= KEPT {
            let _ = m.remove(0);
        }
        m.push((key, made.clone()));
    });
    made
}

fn build(s: &Source, params: &Params) -> Result<Algebra, String> {
    let f = Fence { cuts: CUTS.len() };
    let opens = f.opens();
    let n = opens.len();
    let find = |set: u32| opens.iter().position(|o| *o == set).map(|k| k as u32);
    let texts: Vec<String> = opens.iter().map(|o| set_text(f, *o)).collect();
    let table = |role: Role, op: Option<&OpDef>| -> Result<Vec<u32>, String> {
        let sides = if role == Role::Not { 1 } else { 2 };
        let one = |at: &[usize]| -> Result<u32, String> {
            let args: Vec<String> = at.iter().map(|k| texts[*k].clone()).collect();
            let value = match op {
                Some(OpDef::Sign('∩')) => Some(opens[at[0]] & opens[at[1]]),
                Some(OpDef::Sign('∪')) => Some(opens[at[0]] | opens[at[1]]),
                Some(OpDef::Rule(names, body)) => {
                    let names: Vec<&String> = names.iter().flatten().collect();
                    substitute(body, &names, &args).and_then(|t| cells(f, &t, params))
                }
                None => Some(f.interior(!opens[at[0]] & ((1 << f.cells()) - 1) | opens[at[1]])),
                Some(op) => return Err(format!("{} の演算 {} は、開集合の代数では使えません（{op:?}）", s.name, role.sign())),
            };
            let shown = at.iter().map(|k| shown(f, opens[*k])).collect::<Vec<_>>().join(" と ");
            let value = value.ok_or_else(|| format!("{} の {} の値を、{shown} で計算できません", s.name, role.sign()))?;
            find(value).ok_or_else(|| format!("{} の {} の値が開集合になりません（{shown} のとき）。∩・∪・U ↦ int(ℝ ∖ U) のように、値がいつも開集合になる演算にしてください", s.name, role.sign()))
        };
        if sides == 1 { (0..n).map(|a| one(&[a])).collect() } else { (0..n * n).map(|k| one(&[k / n, k % n])).collect() }
    };
    let need = |role: Role| s.ops.get(&role).ok_or_else(|| format!("{} の {} が決まっていません", s.name, role.sign()));
    let mut t = Finite { n, ..Finite::default() };
    t.meet = table(Role::And, Some(need(Role::And)?))?;
    t.join = table(Role::Or, Some(need(Role::Or)?))?;
    if let Some(op) = s.ops.get(&Role::Not) {
        t.not = Some(table(Role::Not, Some(op))?);
    }
    t.imp = Some(table(Role::Imp, s.ops.get(&Role::Imp))?);
    (t.zero, t.one) = t.bounds();
    t.designated = (0..n as u32).map(|k| Some(k) == t.one).collect();
    Ok(from_tables(&s.name, opens.iter().map(|o| Elem::Tag(shown(f, *o))).collect(), t))
}
