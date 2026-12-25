//! 集合の包含・等しさの主張の行のうち、$\mathbb Q$・分数の格子・番号の消せる ⋃・⋂ が出てくるもの（文書 34 の NS2）。
//!
//! $\{x\in\mathbb Q\mid x^2<2\}\subseteq[-2,2]$ は、図が描けなくても真偽が決まる。[`crate::claim`] の道（点と区間の並び・表示範囲の格子）より先に、
//! [`super::lattice::subset`] で決まる行だけを受ける。決まらない・関わりの無い行は None（今までの道と文のまま）

use super::lattice::{subset, Outcome};
use crate::equation::Plot;
use crate::eval::Params;
use crate::parser::{parse_set, Expr, Formula, SetE, SUBSET_CHARS};

/// 関係の記号
fn is_relation(c: char) -> bool {
    SUBSET_CHARS.contains(c) || matches!(c, '=' | '≠')
}

/// 括弧の外の関係で分けた、集合の文と記号。項目の並び（カンマ）・ほかの記号のある行は None
fn split(source: &str) -> Option<(Vec<String>, Vec<char>)> {
    let (mut sides, mut signs) = (vec![String::new()], Vec::new());
    let mut depth = 0i32;
    for c in source.chars() {
        depth += i32::from("([{⟦⦃".contains(c)) - i32::from(")]}⟧⦄".contains(c));
        if depth == 0 && is_relation(c) {
            signs.push(c);
            sides.push(String::new());
            continue;
        }
        if depth == 0 && ",;<>≤≥≈∈∉∋∣∧∨¬⇒⇐⇔".contains(c) {
            return None;
        }
        sides.last_mut()?.push(c);
    }
    (!signs.is_empty()).then_some((sides, signs))
}

/// 名前だけの集合を、定義の中身に開く
fn open(s: &SetE) -> SetE {
    let mut s = s.clone();
    for _ in 0..crate::expand::cycles::MAX_NESTING {
        let SetE::Named(n) = &s else { break };
        let Some(d) = crate::expand::set_def(n) else { break };
        s = d;
    }
    s
}

/// 条件に ∀・∃ のある集合 {a ∈ G ∣ ∃b ∈ G, ab = 1} の、要素が整数の有限個に決まれば、並べた集合（条件を「または」に開くと、すぐに多すぎる）
fn listed(s: &SetE) -> Option<String> {
    fn bound(f: &Formula) -> bool {
        match f {
            Formula::Quant { .. } => true,
            Formula::And(v) | Formula::Or(v) => v.iter().any(bound),
            Formula::Not(g) => bound(g),
            _ => false,
        }
    }
    if !matches!(s, SetE::Builder { point: Expr::Var(_), cond } if bound(cond)) {
        return None;
    }
    let whole = |n: &crate::views::setmath::Num| (n.q.is_some() && n.v.fract() == 0.0 && n.v.abs() < 9e15).then(|| format!("{}", n.v));
    let items = crate::views::set_of_sets::elements(s)?.iter().map(|p| if let [n] = p.as_slice() { whole(n) } else { None }).collect::<Option<Vec<_>>>()?;
    Some(if items.is_empty() { "∅".into() } else { format!("⦃{}⦄", items.join(",")) })
}

/// 1 つの関係の答え: 真偽と、偽のときの説明
enum Verdict {
    Known(bool, Option<String>),
    Unsure(String),
}

fn relation(sign: char, a: &SetE, b: &SetE, params: &Params) -> Option<Verdict> {
    let left = |w: Option<String>| w.map(|w| format!("{w} は左にあって右にありません"));
    let right = |w: Option<String>| w.map(|w| format!("{w} は右にあって左にありません"));
    let same = || Some("左と右が等しい集合です".to_string());
    // 含まれるか（含まれなければ反例の説明）・決められない理由
    let ask = |x: &SetE, y: &SetE| -> Option<Result<Option<Option<String>>, String>> {
        Some(match subset(x, y, params)? {
            Outcome::Holds => Ok(None),
            Outcome::Fails(w) => Ok(Some(w)),
            Outcome::Unsure(why) => Err(why),
        })
    };
    let both = || -> Option<Verdict> {
        let (p, q) = (ask(a, b)?, ask(b, a)?);
        Some(match (p, q) {
            (Ok(Some(w)), _) => Verdict::Known(false, left(w)),
            (_, Ok(Some(w))) => Verdict::Known(false, right(w)),
            (Err(why), _) | (_, Err(why)) => Verdict::Unsure(why),
            _ => Verdict::Known(true, None),
        })
    };
    let one = |x: &SetE, y: &SetE| {
        Some(match ask(x, y)? {
            Ok(None) => Verdict::Known(true, None),
            Ok(Some(w)) => Verdict::Known(false, w),
            Err(why) => Verdict::Unsure(why),
        })
    };
    let turned = |v: Verdict, why: Option<String>| match v {
        Verdict::Known(t, _) => Verdict::Known(!t, why.filter(|_| t)),
        v => v,
    };
    let explained = |v: Verdict, by: &dyn Fn(Option<String>) -> Option<String>| match v {
        Verdict::Known(false, w) => Verdict::Known(false, by(w)),
        v => v,
    };
    Some(match sign {
        '⊆' | '⊂' => explained(one(a, b)?, &left),
        '⊇' | '⊃' => explained(one(b, a)?, &right),
        '⊄' | '⊈' => turned(one(a, b)?, Some("左は右に含まれます".into())),
        '⊅' | '⊉' => turned(one(b, a)?, Some("右は左に含まれます".into())),
        '=' => both()?,
        '≠' => turned(both()?, same()),
        '⊊' | '⊋' => {
            let (x, y) = if sign == '⊊' { (a, b) } else { (b, a) };
            match (ask(x, y)?, ask(y, x)?) {
                (Ok(Some(w)), _) => Verdict::Known(false, if sign == '⊊' { left(w) } else { right(w) }),
                (Ok(None), Ok(None)) => Verdict::Known(false, Some("左と右が等しい集合です（真部分集合ではありません）".into())),
                (Ok(None), Ok(Some(_))) => Verdict::Known(true, None),
                (Err(why), _) | (_, Err(why)) => Verdict::Unsure(why),
            }
        }
        _ => return None,
    })
}

/// 包含・等しさの主張の行。受けない行は None
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !source.contains(is_relation) || ["@forall(", "@exists(", "@unique("].iter().any(|q| source.trim_start().starts_with(q)) {
        return None;
    }
    let (sides, signs) = split(source)?;
    // = だけの行は、集合どうしの等しさの主張と決まっているものと、左辺が ⋃・⋂ のもの（名前の定義ではない）
    let endless_left = ["@bigcup(", "@bigcap("].iter().any(|h| sides[0].trim_start().starts_with(h));
    if !signs.iter().any(|c| SUBSET_CHARS.contains(*c)) && !endless_left && !crate::claim::is_set_equality(source, params) {
        return None;
    }
    let names = crate::expand::names();
    let mut sets = Vec::new();
    for text in &sides {
        let s = parse_set(text.trim(), &names).ok()?;
        if crate::claim::undefined_name(text.trim(), Some(&s), params).is_some() || !matches!(crate::logic::arity(&s, &crate::expand::set_def), Ok(0 | 1)) {
            return None;
        }
        sets.push(open(&s));
    }
    // 並べた集合どうしの行にして、いつもの道で比べる
    let lists: Vec<Option<String>> = sets.iter().map(listed).collect();
    if lists.iter().any(Option::is_some) {
        let side = |k: usize| lists[k].clone().unwrap_or_else(|| sides[k].clone());
        let text = signs.iter().enumerate().fold(side(0), |t, (k, c)| format!("{t}{c}{}", side(k + 1)));
        crate::views::note_sliders(source, params);
        return row(&text, params).or_else(|| crate::claim::subset_row(&text, params));
    }
    if sets.iter().any(|s| crate::expand::broken_use(s).is_some()) {
        return None;
    }
    // 点・区間・等間隔の点・分数の格子の形に直せる集合は、形で比べる道が、読みやすい反例と理由まで出す
    if !endless_left && sets.windows(2).all(|w| crate::claim::shaped(&w[0], &w[1], params)) {
        return None;
    }
    let mut verdicts = Vec::new();
    for (k, c) in signs.iter().enumerate() {
        match relation(*c, &sets[k], &sets[k + 1], params) {
            Some(v) => verdicts.push(v),
            // 番号を消せない ⋃ … = …。消せる・並べられるものは、次の道（[`crate::claim`]）で比べる
            None if endless_left => {
                let why = sets.iter().filter(|s| s.has_big()).find_map(|s| crate::expand::expand_big(&Formula::Set(s.clone()), params).err())?;
                verdicts.push(Verdict::Unsure(why.trim_start_matches(crate::expand::UNDECIDED_INDEX).to_string()));
            }
            None => return None,
        }
    }
    crate::views::note_sliders(source, params);
    if signs.iter().any(|c| matches!(c, '⊂' | '⊃')) {
        crate::ellipsis::record_note(r"\subset\ \text{を}\ \subseteq\ \text{（等しくてもよい）と読みました}".into());
    }
    let failed = verdicts.iter().enumerate().find_map(|(k, v)| if let Verdict::Known(false, w) = v { Some((k, w.clone())) } else { None });
    let unsure = verdicts.iter().find_map(|v| if let Verdict::Unsure(why) = v { Some(why.clone()) } else { None });
    crate::expand::set_kind(match (failed, unsure) {
        (Some((_, why)), _) if signs.len() == 1 => format!("成り立たない（偽）{}", why.map(|w| format!(": {w}")).unwrap_or_default()),
        (Some((k, why)), _) => format!("成り立たない（偽）: {} つ目の {} が成り立ちません{}", k + 1, signs[k], why.map(|w| format!("（{w}）")).unwrap_or_default()),
        (None, Some(why)) => format!("真偽は決められません（{why}）"),
        (None, None) => "成り立つ（真）".into(),
    });
    Some(Ok(Plot::Multi(Vec::new())))
}
