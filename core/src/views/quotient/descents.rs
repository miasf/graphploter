//! 商の写像 $q(x)=[x]$ の行と、商の上の写像 $\bar f([x])=f(x)$ が代表元の選び方によらないかの行（文書 42 の ST7。文は `textbook/descents.rs` が作る）。
//!
//! - 台が有限集合なら、元を全部調べる: 同じ類の 2 つの元で値が違えば、それが反例。図は、元 → 類 → 値の 3 段の線（値が分かれる類は破線）
//! - 無限の台では、文 $\forall x\,\forall y\,(x\sim y\Rightarrow f(x)=f(y))$ か、差で書いた同じ意味の文を、文の判定に渡す。示せたときだけ「よらない」と言う
//! - $\bar f([2])$ を使った行は、よらないと確かめられたときだけ計算する

use super::super::{Row, Shaped};
use super::finite::{self, Parted};
use crate::exact::term::sub;
use crate::parser::Formula;
use crate::relation::sign_text;
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::textbook::descents::{self, Descent};

/// 商の写像の行 `{projection}(q,X,∼)` の頭
pub(crate) const PROJECTION: &str = "{projection}(";
/// 図の段の間・字を書く元の数・線を引く元の数の上限
const STEP: f64 = 1.6;
const LETTERED: usize = 40;
const DRAWN: usize = 400;

/// 有限の台の上の写像
struct Table {
    parted: Parted,
    /// 元ごとの値の番号と、値の文（小さい順でなく、出た順）
    value: Vec<usize>,
    texts: Vec<String>,
}

impl Table {
    /// 値が違う、同じ類の 2 つの元
    fn split(&self) -> Option<(usize, usize)> {
        let c = &self.parted.class;
        (0..c.len()).find_map(|j| (0..j).find(|&i| c[i] == c[j] && self.value[i] != self.value[j]).map(|i| (i, j)))
    }
}

/// 値の文（代表元の文字に、元を入れる）
fn body_at(d: &Descent, point: &str) -> Option<String> {
    let args: Vec<String> = match d.vars.len() {
        1 => vec![format!("({point})")],
        _ => super::super::split_args(point.strip_prefix('(')?.strip_suffix(')')?)?.into_iter().map(|a| format!("({})", a.text)).collect(),
    };
    (args.len() == d.vars.len()).then(|| crate::algebra::put(&d.body, &d.vars.iter().collect::<Vec<_>>(), &args)).flatten()
}

fn table(row: &Row, d: &Descent) -> Option<Result<Table, String>> {
    let set = d.set.as_deref()?;
    let parted = match finite::parted(set, &d.rel)? {
        Ok(p) => p,
        Err(e) => return Some(Err(e)),
    };
    let read = || -> Result<Table, String> {
        super::super::note_sliders(&d.body, row.params);
        let (mut value, mut texts) = (Vec::new(), Vec::new());
        let mut seen: Vec<(String, Vec<super::Pair>)> = Vec::new();
        for p in &parted.points {
            let body = body_at(d, p).ok_or("商の上の写像の右辺に、元を入れられません")?;
            // 類が値なら、代表元どうしが関係を持つか
            let hit = if d.class {
                let mut hit = None;
                for (k, (other, _)) in seen.iter().enumerate() {
                    if joined(row, &body, other, &d.rel).ok_or_else(|| format!("値の類 [{}] と [{}] が同じかを決められません", super::shown(&body), super::shown(other)))? {
                        hit = Some(k);
                        break;
                    }
                }
                if hit.is_none() {
                    let shown = value_text(row, &body).unwrap_or_else(|| super::shown(&body));
                    texts.push(format!("[{shown}]"));
                    seen.push((body, Vec::new()));
                }
                hit
            } else {
                let (v, rough) = super::values(row, &body, &format!("{} の値", d.left))?;
                if rough {
                    return Err(format!("{} の値を厳密に計算できないので、同じ値かを決められません", d.left));
                }
                let hit = seen.iter().position(|(_, w)| w.len() == v.len() && w.iter().zip(&v).all(|(a, b)| super::zero(&sub(a.0.clone(), b.0.clone())) && super::zero(&sub(a.1.clone(), b.1.clone()))));
                if hit.is_none() {
                    texts.push(value_text(row, &body).unwrap_or_else(|| super::shown(&body)));
                    seen.push((body, v));
                }
                hit
            };
            value.push(hit.unwrap_or(seen.len() - 1));
        }
        Ok(Table { parted: parted.clone(), value, texts })
    };
    Some(read())
}

fn value_text(row: &Row, text: &str) -> Option<String> {
    let (v, _) = super::values(row, text, "値").ok()?;
    let one = |p: &super::Pair| -> Option<String> { super::zero(&p.1).then(|| crate::generic::atoms::name_of(super::float(&p.0)).unwrap_or_else(|| super::term_text(&p.0, false))) };
    let all = v.iter().map(one).collect::<Option<Vec<_>>>()?;
    Some(if let [one] = all.as_slice() { one.clone() } else { format!("({})", all.join(", ")) })
}

fn joined(row: &Row, a: &str, b: &str, rel: &str) -> Option<bool> {
    let r = crate::relation::class::relation_of(rel).ok();
    let truth = |t: &str| crate::parser::parse_formula(t, &crate::expand::names()).ok().and_then(|f: Formula| crate::relation::class::settled(&f, row.params));
    match r {
        Some(r) => {
            let (p, q) = (row.exprs(a).ok()?, row.exprs(b).ok()?);
            (p.len() == r.left.vars.len() && q.len() == p.len()).then(|| crate::relation::class::settled(&crate::relation::class::related(&r, &p, &q), row.params)).flatten()
        }
        None => truth(&format!("(({a}),({b}))∈{rel}")),
    }
}

/// 無限の台で、代表元によらないか（示せたときだけ真、反例があるときだけ偽）
fn judged(row: &Row, d: &Descent) -> Option<bool> {
    let truth = |t: &str| crate::parser::parse_formula(t, &crate::expand::names()).ok().and_then(|f| crate::judge::truth(&f, row.params));
    truth(d.shifted.as_deref().unwrap_or(&d.sentence))
}

fn pair_text(t: &Table, d: &Descent, (i, j): (usize, usize)) -> String {
    let p = |k: usize| t.parted.shown[k].clone();
    let sign = sign_text(&d.rel);
    let at = |k: usize| format!("{} の値は {}", p(k), t.texts[t.value[k]]);
    format!("{} {sign} {} なのに、{}、{}", p(i), p(j), at(i), at(j))
}

/// 商の写像・商の上の写像の行と、その値を使った行
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(t) = row.source.strip_prefix(PROJECTION).and_then(|t| t.strip_suffix(')')) {
        return projection(row, t);
    }
    // 値を使った行: よらないと確かめてから
    for d in descents::required() {
        crate::expand::note_used(&d.rel);
        let refuse = |why: String| Err(format!("{} は代表元の選び方で値が変わるので、商の上の写像になりません（{why}）", d.left));
        match table(row, &d) {
            Some(t) => {
                let t = t?;
                if let Some(pair) = t.split() {
                    return refuse(pair_text(&t, &d, pair));
                }
            }
            None => match judged(row, &d) {
                Some(true) => {}
                Some(false) => return refuse(format!("同じ類の 2 つの代表元で、値の違うものがあります。{} の行に反例を書いています", d.left)),
                None => return Err(format!("{} が代表元の選び方によらないことを確かめられないので、値を決められません", d.left)),
            },
        }
    }
    let Some(d) = descents::of(row.source) else { return Ok(Shaped::No) };
    let Some(t) = table(row, &d) else {
        if judged(row, &d) == Some(true) {
            return Ok(Shaped::Scene(Scene::new(format!("成り立つ（真）: {} の値は、代表元の選び方で変わりません", d.left))));
        }
        crate::expand::add_note(&format!("{} の値が代表元の選び方で変わらないか、つまり x {} y なら値が同じかを調べました", d.left, sign_text(&d.rel)));
        // 反例は、差で書いた文から（組の数が少なく、早い）
        return Ok(d.shifted.clone().map_or(Shaped::No, |t| {
            crate::expand::add_note("もう 1 つの代表元を、もとの代表元 + 周期の整数倍と書いて調べました");
            Shaped::Rewrite(t)
        }));
    };
    let t = t?;
    let mut s = Scene::new(match t.split() {
        None => format!("成り立つ（真）: {} の値は、代表元の選び方で変わりません", d.left),
        Some(p) => format!("成り立たない（偽）: {}", pair_text(&t, &d, p)),
    });
    if row.draw && t.parted.points.len() <= DRAWN {
        draw(row, &t.parted, Some((&t.value, &t.texts)), &mut s);
        s.note("上の段が元、真ん中が類、下の段が値。どの類からも値へ線が 1 本だけなら、代表元の選び方によらない写像です");
    }
    Ok(Shaped::Scene(s))
}

fn projection(row: &Row, text: &str) -> Result<Shaped, String> {
    let parts = super::super::set_of_sets::split(text, |c| c == ',');
    let [name, set, rel] = parts.as_slice() else { return Ok(Shaped::No) };
    let (space, sign) = (super::shown(set), sign_text(rel));
    crate::expand::note_used(rel);
    super::super::note_sliders(set, row.params);
    if set.is_empty() {
        return Ok(Shaped::Scene(Scene::new(format!("商の写像 {name}: x ↦ [x]（x に、関係 {sign} の同値類を対応させます）"))));
    }
    let head = format!("商の写像 {name}: {space} → {space}/{sign}, x ↦ [x]");
    let Some(parted) = finite::parted(set, rel) else {
        return Ok(Shaped::Scene(Scene::new(format!("{head}（x に、その同値類を対応させます）"))));
    };
    let p = parted?;
    let count = p.class.iter().max().map_or(0, |k| k + 1);
    let mut s = Scene::new(format!("{head}（{} 個の元を {count} 個の類へ。どの類にも元があるので全射）", p.points.len()));
    if row.draw && p.points.len() <= DRAWN {
        draw(row, &p, None, &mut s);
    }
    Ok(Shaped::Scene(s))
}

/// 元 → 類（→ 値）の段の図。元が数なら、その数の所に置く
fn draw(row: &Row, p: &Parted, values: Option<(&Vec<usize>, &Vec<String>)>, s: &mut Scene) {
    let n = p.points.len();
    let line = p.at.iter().all(|a| a.len() == 1);
    let top: Vec<f64> = if line { p.at.iter().map(|a| a[0]).collect() } else { (0..n).map(|k| k as f64).collect() };
    let (lo, hi) = top.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
    let count = p.class.iter().max().map_or(0, |k| k + 1);
    // 段の中は、同じ間で並べる
    let spread = |k: usize, m: usize| lo + (hi - lo).max(1.0) * (k as f64 + 0.5) / m as f64;
    let place = |x: f64, y: f64| row.place(&[x, y]);
    let (mid, low) = (-STEP, -2.0 * STEP);
    for k in 0..count {
        let tone = (k as i128 % super::COLORS) as u8;
        let own: Vec<usize> = (0..n).filter(|&i| p.class[i] == k).collect();
        let node = spread(k, count);
        let mut join: Vec<P3> = Vec::new();
        own.iter().for_each(|&i| join.extend([place(top[i], 0.0), place(node, mid), BREAK]));
        s.line(Layer::new(Role::Aux, &join).tone(tone));
        if let Some((value, texts)) = values {
            let mut out: Vec<usize> = own.iter().map(|&i| value[i]).collect();
            out.sort_unstable();
            out.dedup();
            let mut join: Vec<P3> = Vec::new();
            for v in &out {
                let (a, b) = ((node, mid), (spread(*v, texts.len()), low));
                if out.len() == 1 {
                    join.extend([place(a.0, a.1), place(b.0, b.1), BREAK]);
                } else {
                    // 値が分かれる類は、破線
                    for q in 0..8 {
                        let at = |t: f64| place(a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
                        join.extend([at(f64::from(q) / 8.0), at((f64::from(q) + 0.55) / 8.0), BREAK]);
                    }
                }
            }
            s.line(Layer::new(Role::Aux, &join).tone(tone));
        }
        let dots: Vec<P3> = own.iter().map(|&i| place(top[i], 0.0)).collect();
        s.point(Layer::new(Role::Main, &dots).tone(tone));
        s.point(Layer::new(Role::Closed, &[place(node, mid)]).tone(tone));
        if n <= LETTERED {
            let first = own.first().map_or(String::new(), |&i| p.shown[i].clone());
            s.labels.push(Label { at: place(node + 0.12, mid - 0.32), text: format!("[{first}]"), role: Role::Main });
        }
    }
    if n <= LETTERED {
        (0..n).for_each(|i| s.labels.push(Label { at: place(top[i], 0.35), text: p.shown[i].clone(), role: Role::Main }));
    }
    if let Some((_, texts)) = values {
        let dots: Vec<P3> = (0..texts.len()).map(|v| place(spread(v, texts.len()), low)).collect();
        s.point(Layer::new(Role::Result, &dots));
        if texts.len() <= LETTERED {
            texts.iter().enumerate().for_each(|(v, t)| s.labels.push(Label { at: place(spread(v, texts.len()), low - 0.35), text: t.clone(), role: Role::Result }));
        }
    }
}
