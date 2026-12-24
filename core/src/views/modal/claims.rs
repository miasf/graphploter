//! ◇・□ の定義の集合が入った、有限の集合どうしの文（`□P⊆P`・`∀P∈𝒫(W) (P⊆□◇P)`）を、分数で全部調べる。
//!
//! 今までの集合の主張の道は、関係が「割り切る」・余りで書いてあると ∀ の中身を決められない。ここは、集合の要素を並べて（[`finite::points`]）
//! 比べるだけなので、有限の範囲ならどの関係でも決まる。並べられない集合があれば None で、今までの道へ返す

use super::notation::plain_name;
use crate::exact::num::Rat;
use crate::parser::Formula;
use crate::scene::Scene;
use crate::value_logic::finite::{self, Truth};
use crate::views::set_of_sets::{bare, matching, outside};
use crate::views::Row;

const RELATIONS: &str = "⊆⊂⊊⊇⊃⊋⊄⊈⊅⊉=≠";

/// 部分集合を動く ∀・∃ の頭
struct Head {
    exists: bool,
    var: String,
    range: String,
}

/// 調べる途中
struct Walk<'a> {
    row: &'a Row<'a>,
    job: crate::timing::Job,
    /// 調べた組の数（前の頼みで調べた `skip` 個は飛ばす）
    seen: u64,
    skip: u64,
}

/// 調べられない理由
enum Halt {
    /// この道では決められない
    Unknown,
    Time,
}

type Step<T> = Result<T, Halt>;

/// 文の頭の `@forall(P∈{cal_P} (W))` を外す
fn head(text: &str) -> Option<(Head, &str)> {
    let t = text.trim_start();
    let exists = t.starts_with("@exists(");
    if !exists && !t.starts_with("@forall(") {
        return None;
    }
    let open = "@exists".len();
    let end = open + matching(&t[open..])?;
    let (var, range) = t[open + 1..end].split_once('∈')?;
    let range = bare(range.trim().strip_prefix("{cal_P}")?.trim()).to_string();
    plain_name(var)?;
    Some((Head { exists, var: var.trim().to_string(), range }, t[end + 1..].trim()))
}

/// 名前 `v` を集合の文に入れ替える
pub(crate) fn put(text: &str, v: &str, set: &str) -> String {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "_{}@".contains(c));
    let mut out = String::new();
    let mut from = 0;
    for (k, _) in text.match_indices(v) {
        if !word(text[..k].chars().next_back()) && !word(text[k + v.len()..].chars().next()) {
            out += &text[from..k];
            out += set;
            from = k + v.len();
        }
    }
    out + &text[from..]
}

fn number(v: &Rat) -> String {
    v.to_string()
}

fn shown(v: &[Vec<Rat>]) -> String {
    let one = |p: &Vec<Rat>| if let [v] = &p[..] { number(v) } else { format!("({})", p.iter().map(number).collect::<Vec<_>>().join(", ")) };
    if v.is_empty() { "∅".into() } else { format!("{{{}}}", v.iter().map(one).collect::<Vec<_>>().join(", ")) }
}

/// 計算エンジンの集合の文
fn written(v: &[Vec<Rat>]) -> String {
    let n = |v: &Rat| match number(v).split_once('/') {
        Some((p, q)) => format!("(({p})/({q}))"),
        None => format!("({})", number(v)),
    };
    let one = |p: &Vec<Rat>| if let [v] = &p[..] { n(v) } else { format!("({})", p.iter().map(n).collect::<Vec<_>>().join(",")) };
    if v.is_empty() { "∅".into() } else { format!("⦃{}⦄", v.iter().map(one).collect::<Vec<_>>().join(",")) }
}

/// 文 1 つの答えと、偽の理由（「1 は左にあって右にありません」）
type Truthful = (bool, String);

impl Walk<'_> {
    fn points(&self, text: &str) -> Step<Vec<Vec<Rat>>> {
        let t = bare(text);
        if t == "∅" {
            return Ok(Vec::new());
        }
        finite::points(t, self.row.params).ok_or(Halt::Unknown)
    }

    /// 動く文字の無い文
    fn holds(&mut self, text: &str) -> Step<Truthful> {
        let t = bare(text);
        if let Some((h, body)) = head(t) {
            let (h, body) = (h, body.to_string());
            return self.every(&h, &body, &mut Vec::new()).map(|v| (v, String::new()));
        }
        // 量化の作用域は終わりまでなので、その前の記号でだけ分ける
        let stop = ["@forall", "@exists"].iter().filter_map(|q| t.find(q)).min().unwrap_or(t.len());
        for signs in ["⇔", "⇒", "∨", "∧"] {
            let cuts: Vec<usize> = outside(t, |c| signs.contains(c)).into_iter().map(|c| c.0).filter(|k| *k < stop).collect();
            let Some(k) = (if signs == "⇒" { cuts.first() } else { cuts.last() }) else { continue };
            let (l, r) = (t[..*k].to_string(), t[k + signs.len()..].to_string());
            let l = self.holds(&l)?;
            let r = self.holds(&r)?;
            return Ok(match signs {
                "⇔" => (l.0 == r.0, String::new()),
                "⇒" => (!l.0 || r.0, r.1),
                "∨" => (l.0 || r.0, String::new()),
                _ => (l.0 && r.0, if l.0 { r.1 } else { l.1 }),
            });
        }
        if let Some(r) = t.strip_prefix('¬') {
            let r = r.to_string();
            return Ok((!self.holds(&r)?.0, String::new()));
        }
        let signs: Vec<(usize, char)> = outside(t, |c| RELATIONS.contains(c));
        if let [(k, c)] = signs[..] {
            if let (Ok(l), Ok(r)) = (self.points(&t[..k]), self.points(&t[k + c.len_utf8()..])) {
                return Ok(compare(&l, c, &r));
            }
        }
        let f: Formula = crate::parser::parse_formula(t, &crate::expand::names()).map_err(|_| Halt::Unknown)?;
        let mut truth = Truth::new(self.row.params);
        let v = truth.at(Vec::new(), &f).map_err(|_| Halt::Unknown)?;
        crate::expand::note_params(&truth.used);
        Ok((v, String::new()))
    }

    /// 部分集合の全部を動かす。決め手になった集合を `found` に入れる（外側の ∀・∃ から）
    fn every(&mut self, h: &Head, body: &str, found: &mut Vec<(String, String, String)>) -> Step<bool> {
        let of = self.points(&h.range)?;
        let n = of.len();
        if n > 60 {
            return Err(Halt::Unknown);
        }
        // 元の少ない集合から
        for size in 0..=n {
            let mut set: Vec<usize> = (0..size).collect();
            loop {
                let chosen: Vec<Vec<Rat>> = set.iter().map(|k| of[*k].clone()).collect();
                let text = put(body, &h.var, &written(&chosen));
                let mut inner = Vec::new();
                let (value, why) = match head(&text) {
                    Some((next, rest)) => {
                        let rest = rest.to_string();
                        (self.every(&next, &rest, &mut inner)?, String::new())
                    }
                    None => {
                        self.seen += 1;
                        if self.seen <= self.skip {
                            (!h.exists, String::new())
                        } else {
                            if self.job.out_of_time() {
                                self.seen -= 1;
                                return Err(Halt::Time);
                            }
                            self.holds(&text)?
                        }
                    }
                };
                if value == h.exists {
                    found.push((crate::expand::screen_name(&crate::views::unwritten(&h.var)), shown(&chosen), why));
                    found.extend(inner);
                    return Ok(value);
                }
                // 次の組合せ
                let Some(j) = (0..size).rev().find(|j| set[*j] < n - size + j) else { break };
                set[j] += 1;
                for i in j + 1..size {
                    set[i] = set[i - 1] + 1;
                }
            }
        }
        Ok(!h.exists)
    }
}

fn compare(l: &[Vec<Rat>], c: char, r: &[Vec<Rat>]) -> Truthful {
    let lost = l.iter().find(|p| !r.contains(p));
    let more = r.iter().find(|p| !l.contains(p));
    let name = |p: &Vec<Rat>| shown(std::slice::from_ref(p)).trim_matches(['{', '}']).to_string();
    let left = |p: &Vec<Rat>| format!("{} は左にあって右にありません", name(p));
    let right = |p: &Vec<Rat>| format!("{} は右にあって左にありません", name(p));
    let same = "両方の集合が同じです".to_string();
    match c {
        '⊆' | '⊂' => (lost.is_none(), lost.map(left).unwrap_or_default()),
        '⊇' | '⊃' => (more.is_none(), more.map(right).unwrap_or_default()),
        '⊊' => (lost.is_none() && more.is_some(), lost.map(left).unwrap_or(same)),
        '⊋' => (more.is_none() && lost.is_some(), more.map(right).unwrap_or(same)),
        '⊄' | '⊈' => (lost.is_some(), String::new()),
        '⊅' | '⊉' => (more.is_some(), String::new()),
        '=' => (lost.is_none() && more.is_none(), lost.map(left).or(more.map(right)).unwrap_or_default()),
        _ => (lost.is_some() || more.is_some(), same),
    }
}

/// ◇・□ の定義の集合が入った文の行の答え。この道で決められなければ None
pub(super) fn row(row: &Row) -> Option<Scene> {
    let text = row.source;
    let first = head(text);
    if first.is_none() && outside(text, |c| RELATIONS.contains(c)).len() != 1 {
        return None;
    }
    let key = row.key("modal claim");
    // 量化が入れ子なら、飛ばした組の答えが分からないので、毎回初めから
    let nested = first.as_ref().is_some_and(|f| head(f.1).is_some());
    let skip = match crate::timing::resume::<u64>(&key) {
        crate::timing::Resumed::Continue(k) => k.filter(|_| !nested).unwrap_or(0),
        crate::timing::Resumed::Paused(k) | crate::timing::Resumed::Done(k) => {
            crate::timing::save(&key, k, false);
            return Some(partial(k));
        }
    };
    let mut w = Walk { row, job: crate::timing::job(), seen: 0, skip };
    let Some((h, body)) = first else {
        let (value, why) = w.holds(text).ok()?;
        return Some(Scene::new(match (value, why.is_empty()) {
            (true, _) => "成り立つ（真）".to_string(),
            (false, true) => "成り立たない（偽）".into(),
            (false, false) => format!("成り立たない（偽）: {why}"),
        }));
    };
    let mut found = Vec::new();
    match w.every(&h, body, &mut found) {
        Ok(value) => {
            let all = format!("{} 個の組の全部で確かめた", crate::timing::count_text(w.seen as f64));
            // 決め手になるのは、外側と同じ向きの量化が続く所まで
            let list = found.iter().take(1).map(|f| format!("{} = {}", f.0, f.1)).collect::<String>();
            let mut s = Scene::new(match (value, list.is_empty()) {
                (true, true) => format!("成り立つ（真）。{all}"),
                (true, false) => format!("成り立つ（真）。例: {list}"),
                (false, true) => format!("成り立たない（偽）。{all}"),
                (false, false) => format!("成り立たない（偽）。反例: {list}"),
            });
            if let Some(why) = found.last().map(|f| &f.2).filter(|w| !w.is_empty() && !value) {
                s.note(format!("このとき、{why}"));
            }
            Some(s)
        }
        Err(Halt::Unknown) => None,
        Err(Halt::Time) => {
            crate::timing::save(&key, w.seen, false);
            Some(partial(w.seen))
        }
    }
}

fn partial(n: u64) -> Scene {
    let n = crate::timing::count_text(n as f64);
    crate::timing::note_unfinished(&format!("集合の組 {n} 個まで"));
    Scene::new(format!("調べている途中（{n} 個の組まで。まだ決まらない）"))
}
