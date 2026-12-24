//! 法則の検査。法則は表の 1 行ずつで、利用者が書いた `K⊨s=t` と同じ計算（有限なら [`super::models`]、無限なら今までの判定）を通す

use std::rc::Rc;

use super::eval::{judged, models, Algebra, Verdict};
use super::rewrite::Reader;
use crate::eval::Params;

/// 法則 1 つ
pub(crate) struct Law {
    pub name: &'static str,
    /// 等式（2 つなら、両方が成り立つとき）
    pub texts: &'static [&'static str],
}

/// 束の法則とブール代数の法則
pub(crate) const LAWS: &[Law] = &[
    Law { name: "べき等", texts: &["x∧x=x", "x∨x=x"] },
    Law { name: "交換", texts: &["x∧y=y∧x", "x∨y=y∨x"] },
    Law { name: "結合", texts: &["x∧(y∧z)=(x∧y)∧z", "x∨(y∨z)=(x∨y)∨z"] },
    Law { name: "吸収", texts: &["x∧(x∨y)=x", "x∨(x∧y)=x"] },
    Law { name: "0 と 1", texts: &["x∧1=x", "x∨0=x"] },
    Law { name: "分配", texts: &["x∧(y∨z)=(x∧y)∨(x∧z)", "x∨(y∧z)=(x∨y)∧(x∨z)"] },
    Law { name: "二重否定", texts: &["¬¬x=x"] },
    Law { name: "ド・モルガン", texts: &["¬(x∧y)=¬x∨¬y", "¬(x∨y)=¬x∧¬y"] },
    Law { name: "補元", texts: &["x∧¬x=0", "x∨¬x=1"] },
];

/// 法則 1 つの答え
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Outcome {
    /// 成り立つ
    Holds,
    /// 成り立たない（反例の文。分かれば）
    Fails(String),
    /// 決められない・途中
    Unknown,
    /// ¬ や 0・1 が決まっていないので、調べない
    Skipped,
}

/// 反例の文「x = 2, y = 3」
pub(crate) fn example(v: &[(String, String)]) -> String {
    v.iter().map(|(n, v)| format!("{n} = {v}")).collect::<Vec<_>>().join(", ")
}

/// 有限の代数の、法則 1 つの答え
fn finite(a: &Algebra, law: &Law, params: &Params) -> Outcome {
    for t in law.texts {
        match models(a, &[], t, params) {
            Ok(Verdict::Checked(_)) => {}
            Ok(Verdict::Counter(v)) => return Outcome::Fails(example(&v)),
            Ok(Verdict::Tried(_)) => return Outcome::Unknown,
            // ¬・0・1 が無い
            Err(_) => return Outcome::Skipped,
        }
    }
    Outcome::Holds
}

/// 無限の台の代数の、法則 1 つの答え（文書 31 の判定に、定義の文を渡す）
fn infinite(k: &str, law: &Law, params: &Params) -> Outcome {
    let world = super::world();
    for t in law.texts {
        let text = Reader::new(t, &world).and_then(|r| r.inside(k).ok()).and_then(|a| world.valid(k, &[], &a).ok());
        let Some(text) = text else { return Outcome::Skipped };
        match judged(&text, params) {
            Some(crate::judge::Answer::Known(true, _)) => {}
            Some(crate::judge::Answer::Known(false, w)) => return Outcome::Fails(w.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join(", ")),
            _ => return Outcome::Unknown,
        }
    }
    Outcome::Holds
}

/// 開集合の代数なら、切った開集合の代数（演算が開集合を出さなければ、その誤り）
pub(crate) fn open_sets(k: &str, params: &Params) -> Option<Result<Rc<Algebra>, String>> {
    let source = super::world().source(k).ok().filter(|s| super::opens::is(s))?;
    Some(super::opens::sample(&source, params))
}

/// 全部の法則の答え。時間が来たら途中まで返し、続きは次の頼みで調べる（2 つ目が偽）
pub(crate) fn all(a: &Rc<Algebra>, key: &str, params: &Params) -> (Vec<(&'static str, Outcome)>, bool) {
    let (mut done, job) = match crate::timing::resume::<Vec<Outcome>>(key) {
        crate::timing::Resumed::Done(v) => {
            crate::timing::save(key, v.clone(), true);
            return (named(v), true);
        }
        crate::timing::Resumed::Paused(v) => {
            crate::timing::save(key, v.clone(), false);
            return (named(v), false);
        }
        crate::timing::Resumed::Continue(v) => (v.unwrap_or_default(), crate::timing::job()),
    };
    while done.len() < LAWS.len() {
        let law = &LAWS[done.len()];
        let one = match (&a.finite, open_sets(&a.name, params)) {
            (Some(_), _) => finite(a, law, params),
            // 無限個の開集合: 反例だけを探す
            (None, Some(Ok(sample))) => match finite(&sample, law, params) {
                Outcome::Holds => Outcome::Unknown,
                o => o,
            },
            (None, Some(Err(_))) => Outcome::Unknown,
            (None, None) => infinite(&a.name, law, params),
        };
        // 有限の法則が決まらないのは、時間が来たときだけ
        let paused = a.finite.is_some() && one == Outcome::Unknown;
        if !paused {
            done.push(one);
        }
        if paused || done.len() < LAWS.len() && job.out_of_time() {
            crate::timing::note_unfinished(&format!("法則 {} / {} まで", done.len(), LAWS.len()));
            crate::timing::save(key, done.clone(), false);
            return (named(done), false);
        }
    }
    crate::timing::save(key, done.clone(), true);
    (named(done), true)
}

fn named(v: Vec<Outcome>) -> Vec<(&'static str, Outcome)> {
    LAWS.iter().map(|l| l.name).zip(v).collect()
}
