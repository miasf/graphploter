//! 決めていない文字の入った行列の順序 $M\succ0$・$M\succeq N$。文字の条件（小行列式の符号）に直して、文字の平面の領域に描く。
//!
//! - 正定値: 左上からの小行列式が全部正（シルベスターの判定）。半正定値: 対角を選んだ小行列式が**全部** 0 以上（左上だけでは足りない）
//! - 定義の式のままの $\forall v\ne0,\ v^\top Mv>0$・$\forall v,\ v^\top Mv\ge0$ も、同じ条件になる
//! - 文字が座標なら、その座標の領域。ほかの文字なら、行列に出てくる順に横・縦・奥。4 つからは条件の文だけ
//! - 対称（複素数ならエルミート）でなければ、順序で比べられないので答えない。文字の値で決まるときは、いつ対称かを書く
//! - $M\succ0\iff a>0\land ab>1$ は、どの文字の値でも成り立つかを今までの判定に聞く

use super::{said, undecided, Drawn};
use crate::equation::coord_index;
use crate::eval::Params;
use crate::exact::convert::Converter;
use crate::exact::matrix::{det, EMat};
use crate::exact::term::{add, neg, Term};
use crate::generic::Scan;
use crate::parser::{Constant, Expr, Tok};

const SIGNS: [char; 4] = ['≻', '≽', '≺', '≼'];
/// 条件を書き並べる行列の大きさの目安（半正定値は $2^n-1$ 個の条件になる）
const LARGEST: usize = 6;

/// 順序の行 `左 ≻ 右` の、差が正（半正）定値か
struct Asked {
    /// 大きい方・小さい方の文
    big: String,
    small: String,
    strict: bool,
}

impl Asked {
    /// 「正定値」「負定値」「差が正定値」
    fn what(&self) -> String {
        let zero = |t: &str| matches!(t.trim(), "0" | "O");
        let half = if self.strict { "" } else { "半" };
        if zero(&self.big) { format!("{half}負定値") } else if zero(&self.small) { format!("{half}正定値") } else { format!("差が{half}正定値") }
    }

    /// 小行列式を取る行列の言い方
    fn whose(&self) -> &'static str {
        let zero = |t: &str| matches!(t.trim(), "0" | "O");
        if zero(&self.big) { "符号を変えた行列の、" } else if zero(&self.small) { "" } else { "差の、" }
    }
}

fn asked(source: &str) -> Option<Asked> {
    if let Some(a) = by_definition(source) {
        return Some(a);
    }
    if source.contains(['⇔', '⇒', '∧', '∨', '¬', '∀', '∃', '⦃', '∣', '@', '∈', '=']) || crate::views::split_args(source).is_none_or(|p| p.len() != 1) {
        return None;
    }
    let at: Vec<(usize, char)> = source.char_indices().filter(|(_, c)| SIGNS.contains(c)).collect();
    let [(k, c)] = at[..] else { return None };
    let (l, r) = (source[..k].trim().to_string(), source[k + c.len_utf8()..].trim().to_string());
    let (big, small) = if matches!(c, '≻' | '≽') { (l, r) } else { (r, l) };
    Some(Asked { big, small, strict: matches!(c, '≻' | '≺') })
}

/// 定義の式 `@forall(v∈…∖⦃0⦄) v^(T)Mv>0`・`@forall(v∈…) v≠0⇒v^(T)Mv>0`・`@forall(v∈…) v^(T)Mv>=0`
fn by_definition(source: &str) -> Option<Asked> {
    let t: String = source.trim().strip_prefix("@forall")?.to_string();
    let c: Vec<char> = t.chars().collect();
    let close = crate::views::matching(&c, 0)?;
    let head: String = c[1..close].iter().filter(|c| !c.is_whitespace()).collect();
    let mut body: String = c[close + 1..].iter().collect::<String>().trim().to_string();
    let (v, set) = head.split_once('∈').map_or((head.clone(), String::new()), |(v, s)| (v.to_string(), s.to_string()));
    let mut punctured = set.ends_with("∖⦃0⦄") || set.ends_with("∖⦃(0,0)⦄") || set.ends_with("∖⦃(0,0,0)⦄");
    if let Some((cond, rest)) = body.clone().split_once('⇒') {
        let plain: String = cond.chars().filter(|c| !c.is_whitespace()).collect();
        if plain.trim_matches(['(', ')']) != format!("{v}≠0") {
            return None;
        }
        punctured = true;
        body = rest.trim().trim_start_matches('(').to_string();
        if rest.trim().starts_with('(') {
            body = body.trim_end().strip_suffix(')')?.to_string();
        }
    }
    let (left, strict) = [(">=0", false), ("≥0", false), (">0", true)].iter().find_map(|(end, s)| {
        let squeezed = body.trim_end();
        squeezed.strip_suffix(end).or_else(|| squeezed.strip_suffix(&end.replace('0', " 0"))).map(|l| (l.trim().to_string(), *s))
    })?;
    // 0 のベクトルでは 0 なので、> は 0 を除いたときだけ
    if strict && !punctured {
        return None;
    }
    let s = Scan::new(&left)?;
    let n = s.len_tokens();
    let is_v = |k: usize| matches!(s.tok(k), Some(Tok::Var(x)) if *x == v);
    // v ^ ( T ) M v
    let transposed = is_v(0) && s.tok(1) == Some(&Tok::Caret) && s.tok(2) == Some(&Tok::LParen) && matches!(s.tok(3), Some(Tok::Var(t)) if t == "T") && s.tok(4) == Some(&Tok::RParen);
    if n < 7 || !transposed || !is_v(n - 1) || s.uses(&v).count() != 2 {
        return None;
    }
    let middle = s.chars(s.start(5), s.start(n - 1)).trim().trim_matches('*').trim().to_string();
    Some(Asked { big: middle, small: "0".into(), strict })
}

/// 文の行列の成分。`size` は、0・I の大きさ
fn entries(text: &str, size: Option<usize>, params: &Params) -> Option<(usize, Vec<Expr>)> {
    if let (Some(n), "0" | "O") = (size, text) {
        return Some((n, vec![Expr::Num(0.0); n * n]));
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).ok()?;
    let e = match size {
        // 単位行列は、足し合わせると大きさが決まる
        Some(n) => Expr::Bin(crate::parser::BinOp::Add, Box::new(e), Box::new(Expr::Matrix { rows: n, cols: n, items: vec![Expr::Num(0.0); n * n] })),
        None => e,
    };
    let (r, c, items) = crate::expand::isolated(|| crate::expand::matrix_value(&e, params)).ok()??;
    (r == c && r > 1).then_some((r, items))
}

fn conjugate(e: &Expr) -> Expr {
    e.rewrite(&|e| matches!(e, Expr::Const(Constant::I)).then(|| Expr::Neg(Box::new(Expr::Const(Constant::I)))))
}

fn tidy(t: &Term) -> Term {
    crate::exact::commands::expand(t)
}

/// 対角 `pick` を選んだ小行列式
fn minor(m: &EMat, pick: &[usize]) -> Option<Term> {
    let a = pick.iter().flat_map(|i| pick.iter().map(|j| m.at(*i, *j).clone())).collect();
    det(&EMat { rows: pick.len(), cols: pick.len(), a }).ok().map(|t| tidy(&t))
}

/// 行列を数の行・決めた名前・文字から作る。順序の行でなければ None
pub(super) fn row(source: &str, params: &Params, failed: bool, again: &dyn Fn(&str) -> Drawn) -> Option<Drawn> {
    let ordered = source.contains(SIGNS);
    if !ordered && !source.contains("^(T)") {
        return None;
    }
    if ordered && source.contains('⇔') && !source.contains('@') {
        return if failed { equivalent(source, params, again) } else { None };
    }
    // 集合 {(a, b) | M ≻ 0}・{(a, b) | ∀v ≠ 0, vᵀMv > 0} の条件を、文字の条件に
    if source.trim_start().starts_with('⦃') {
        let text = if failed { in_set(source, params)? } else { return None };
        return Some(again(&text)).filter(Result::is_ok);
    }
    let a = asked(source)?;
    let Solved { letters, all, coordinates, conditions } = match solved(&a, params)? {
        Ok(s) => s,
        Err(kind) => return Some(said(kind)),
    };
    let say = |t: &Term| crate::textbook::hypercomplex::coefficient(t);
    let what = a.what();
    let faces = letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>();
    let sign = if a.strict { ">" } else { "≥" };
    let words = conditions.iter().map(|t| format!("{} {sign} 0", say(t))).collect::<Vec<_>>().join(" かつ ");
    let texts: Vec<String> = conditions.iter().map(|t| format!("({}){}0", crate::exact::latex::to_engine(t), if a.strict { ">" } else { ">=" })).collect();
    let names: Vec<String> = letters.iter().map(|v| crate::views::written(v)).collect();
    let quantified = |q: &str, body: &str| format!("{}{body}", names.iter().map(|v| format!("@{q}({v}∈ℝ) ")).collect::<String>());
    let ask = |text: String| crate::expand::isolated(|| again(&text).ok().and_then(|_| crate::expand::kind_label()));
    let all_of = texts.iter().map(|t| format!("({t})")).collect::<Vec<_>>().join("∧");
    if conditions.is_empty() || texts.iter().all(|t| ask(quantified("forall", t)).is_some_and(|k| k.starts_with("成り立つ（真）"))) {
        return Some(said(format!("成り立つ（真）。どの実数 {} でも{what}です", faces.join("・"))));
    }
    if ask(quantified("exists", &all_of)).is_some_and(|k| k.starts_with("成り立たない（偽）")) {
        return Some(said(never(&a, &letters, &format!("{words} を満たす値は無い"))));
    }
    let used: Vec<String> = all.iter().filter(|v| params.contains_key(*v)).cloned().collect();
    let why = format!("{}{}", a.whose(), if a.strict { "左上からの小行列式が全部正" } else { "対角を選んだ小行列式が全部 0 以上" });
    let kind = format!("{what}になるのは {words} のとき（{why}）");
    let text = if coordinates {
        texts.join(",")
    } else {
        match names.as_slice() {
            [one] => format!("⦃{one}∣{all_of}⦄"),
            v @ ([_, _] | [_, _, _]) => format!("⦃({})∣{all_of}⦄", v.join(",")),
            _ => {
                let out = said(format!("{kind}。文字が {} 個なので、図は描きません", names.len()));
                crate::expand::note_params(&used);
                return Some(out);
            }
        }
    };
    let plot = match again(&text) {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    crate::expand::clear_notes();
    let axes = ["横", "縦", "奥"];
    let place = if coordinates { String::new() } else { format!("。{}に描いています", faces.iter().zip(axes).map(|(f, a)| format!("{f} を{a}")).collect::<Vec<_>>().join("、")) };
    crate::expand::set_kind(format!("{kind}{place}"));
    crate::expand::note_params(&used);
    Some(Ok(plot))
}

/// 順序の条件を解いたもの
struct Solved {
    letters: Vec<String>,
    /// スライダーも含めた文字
    all: Vec<String>,
    coordinates: bool,
    /// 小行列式（正・0 以上になるもの）
    conditions: Vec<Term>,
}

impl Solved {
    fn texts(&self, strict: bool) -> Vec<String> {
        self.conditions.iter().map(|t| format!("({}){}0", crate::exact::latex::to_engine(t), if strict { ">" } else { ">=" })).collect()
    }
}

/// 行列の文字の条件。文字の無い行列・読めない行列なら None、文字に関わらず決まるなら種類の文（`Err`）
fn solved(a: &Asked, params: &Params) -> Option<Result<Solved, String>> {
    let (n, big, small) = match entries(&a.big, None, params) {
        Some((n, b)) => (n, b, entries(&a.small, Some(n), params)?.1),
        None => {
            let (n, s) = entries(&a.small, None, params)?;
            (n, entries(&a.big, Some(n), params)?.1, s)
        }
    };
    if n > LARGEST {
        return None;
    }
    let difference: Vec<Expr> = big.into_iter().zip(small).map(|(p, q)| Expr::Bin(crate::parser::BinOp::Sub, Box::new(p), Box::new(q))).collect();
    let mut all: Vec<String> = Vec::new();
    for e in &difference {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        for v in names {
            if !all.contains(&v) {
                all.push(v);
            }
        }
    }
    let letters: Vec<String> = all.iter().filter(|v| !params.contains_key(*v)).cloned().collect();
    // 文字が無い（数の行列）なら、今までの道
    if letters.is_empty() {
        return None;
    }
    let coordinates = letters.iter().all(|v| coord_index(v).is_some());
    if !coordinates && !letters.iter().all(|v| undecided(v, params) || matches!(v.as_str(), "t")) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let term = |e: &Expr| Converter::new(&defs, params).with_letters(&all, &[], e).ok().map(|t| tidy(&t));
    let m = EMat { rows: n, cols: n, a: difference.iter().map(term).collect::<Option<_>>()? };
    // 対称か
    let mut uneven = Vec::new();
    for i in 0..n {
        for j in 0..=i {
            let gap = tidy(&add(vec![m.at(i, j).clone(), neg(term(&conjugate(&difference[j * n + i]))?)]));
            if !gap.is_zero() {
                uneven.push(gap);
            }
        }
    }
    let say = |t: &Term| crate::textbook::hypercomplex::coefficient(t);
    if !uneven.is_empty() {
        let when = if uneven.iter().any(Term::is_number) { "どの値でも対称になりません".to_string() } else { format!("対称になるのは {} のときだけ", uneven.iter().map(|t| format!("{} = 0", say(t))).collect::<Vec<_>>().join("、")) };
        return Some(Err(format!("真偽が決まりません（対称行列ではないので、正定値の順序で比べられません。{when}）")));
    }
    let picks: Vec<Vec<usize>> = if a.strict { (1..=n).map(|k| (0..k).collect()).collect() } else { (1u32..1 << n).map(|b| (0..n).filter(|i| b >> i & 1 == 1).collect()).collect() };
    let mut conditions: Vec<Term> = Vec::new();
    for p in picks {
        let t = minor(&m, &p)?;
        if crate::exact::latex::to_engine(&t).split(|c: char| !c.is_alphabetic()).any(|w| w == "i") {
            return None;
        }
        if t.is_number() {
            let zero = crate::exact::ball::is_zero(&t, &mut Vec::new())?;
            let negative = !zero && crate::exact::ball::value(&t, 64).ok()?.to_f64().0 < 0.0;
            if negative || zero && a.strict {
                return Some(Err(never(a, &letters, &format!("小行列式の 1 つが {}", say(&t)))));
            }
        } else if !conditions.contains(&t) {
            conditions.push(t);
        }
    }
    Some(Ok(Solved { letters, all, coordinates, conditions }))
}

fn never(a: &Asked, letters: &[String], why: &str) -> String {
    let faces = letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join("・");
    format!("成り立たない（偽）。どの実数 {faces} でも{}になりません（{why}）", a.what())
}

/// 文字の条件との同値 $M\succ0\iff a>0\land ab>1$ を、文字を動かした文に
fn equivalent(source: &str, params: &Params, again: &dyn Fn(&str) -> Drawn) -> Option<Drawn> {
    let s = Scan::new(source)?;
    let letters: Vec<String> = s.names().into_iter().filter(|v| undecided(v, params)).collect();
    if letters.is_empty() || s.names().iter().any(|v| coord_index(v).is_some()) {
        return None;
    }
    let head: String = letters.iter().map(|v| format!("@forall({}) ", crate::views::written(v))).collect();
    let known = |text: &str| crate::expand::isolated(|| again(text).ok().and_then(|_| crate::expand::kind_label())).is_some_and(|k| k.starts_with("成り立"));
    let direct = format!("{head}{source}");
    if known(&direct) {
        return Some(again(&direct));
    }
    // 順序の所を、小行列式の条件に替えて
    let sides = crate::views::split_outside(source, '⇔').filter(|p| p.len() == 2)?;
    let put = |t: &str| conditions_of(t, params).map_or_else(|| format!("({t})"), |c| format!("({c})"));
    let text = format!("{head}{}⇔{}", put(&sides[0].text), put(&sides[1].text));
    known(&text).then(|| again(&text))
}

/// 順序の文 `M≻0`・`@forall(v∈…) …>0` の、文字の条件の文
fn conditions_of(text: &str, params: &Params) -> Option<String> {
    let a = asked(text)?;
    let s = solved(&a, params)?.ok()?;
    Some(s.texts(a.strict).join("∧")).filter(|t| !t.is_empty())
}

/// 集合の条件の中の順序を、文字の条件に
fn in_set(source: &str, params: &Params) -> Option<String> {
    let inner = source.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (point, cond) = inner.split_once('∣')?;
    let mut hit = false;
    let parts: Vec<String> = crate::views::split_outside(cond, '∧')?
        .iter()
        .map(|p| {
            let c: Vec<char> = p.text.chars().collect();
            let bare: String = if c.first() == Some(&'(') && crate::views::matching(&c, 0) == Some(c.len() - 1) { c[1..c.len() - 1].iter().collect() } else { p.text.clone() };
            match conditions_of(&bare, params) {
                Some(t) => {
                    hit = true;
                    t
                }
                None => p.text.clone(),
            }
        })
        .collect();
    hit.then(|| format!("⦃{point}∣{}⦄", parts.join("∧")))
}
