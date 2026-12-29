//! 2 つの誤差を持つ分解 $Y^{\otimes n}=Z_n+G_n+L_n$ の、有限の $n$ での確かめ。
//!
//! $Z_n,G_n,L_n$ は $\sum_ic_i(n)T_i^{\otimes n}$ の形で書く（別の行 $Z_n=\dots$ の名前でもよい）。$n$ が大きくても成分は並べず、
//! 成分の組の種類が何個ずつかで決める（[`crate::tensors::shared::Powers`]）。確かめるのは等式・$G_n$ の 2 で割れる回数 $q_n$・$Z_n$ の分母 $2^{b_n}$・
//! $\lVert L_n\rVert_F/\lVert Y\rVert_F^n$・$Z_n$ の項に使った線の長さ。$n\to\infty$ の条件は、有限個の $n$ では決まらないので、別の欄に分ける

use super::read::{last_group, named, power, weight, Explicit, Pt, Share, Sheet};
use super::{exactly, group, LONG};
use crate::exact::num::Rat;
use crate::scene::Scene;
use crate::tensors::shared::{half_perimeter, times, Powers, Sparse};
use crate::views::partition::short;
use crate::views::set_of_sets::{bare, name_of, outside, split};
use crate::views::Row;

/// もとになるテンソル $T_i$
#[derive(Debug, Clone)]
pub(super) struct Base {
    shown: String,
    form: Form,
    entries: Sparse,
}

#[derive(Debug, Clone)]
pub(super) enum Form {
    Shares(Vec<Share>),
    Listed(Explicit),
    /// 成分で決めたテンソル $T_{ijk}=\dots$（形も決まっている）
    Known(Sparse),
}

#[derive(Debug, Clone)]
pub(super) enum Reading {
    /// $Y^{\otimes n}=Z_n+G_n+L_n$（全体・$Z$・$G$・$L$）
    Split { n: u32, bases: Vec<Base>, at: Vec<Pt>, whole: Powers, parts: Box<[Powers; 3]>, names: [String; 3] },
    /// 3 つに分けていない等式
    Equal { n: u32, bases: Vec<Base>, left: Powers, right: Powers },
    /// 形（点ごとの次元か、因子の数）が違うので等しくない
    Differ(String),
    /// 番号つきの式 $Z_n=\dots$ の定義
    Member { base: String, name: String, now: Option<(u32, usize)> },
}

/// 形の違うテンソルを足すときの文の終わり
const DIFFERENT: &str = "ので足せません";

/// 読む途中: もとのテンソルの一覧と、冪 $n$
struct Terms<'a, 'b> {
    sheet: &'a Sheet<'b>,
    /// (名前か式, 形)
    forms: Vec<(String, Form)>,
    n: Option<u32>,
    /// 冪の付かない等式 $D_I(d)=\sum_j\bigotimes_{x\in I}e_j$（冪 1 として比べる）
    plain: bool,
}

impl Terms<'_, '_> {
    /// 成分で決めた行 `T_(ijk)=…` のある名前の、成分
    fn known(&self, t: &str) -> Option<Result<Sparse, String>> {
        let n = name_of(t).filter(|_| self.plain)?;
        let heads = [format!("{n}_("), format!("{}_(", t.trim())];
        self.sheet.lines.iter().any(|l| l.contains('=') && heads.iter().any(|h| l.trim_start().starts_with(h))).then(|| {
            let job = crate::timing::job();
            let lines: Vec<String> = self.sheet.lines.iter().filter(|l| name_of(l.split('=').next().unwrap_or("")).is_none_or(|m| !self.sheet.tensor_name(&m))).cloned().collect();
            super::outside(self.sheet.params, t.trim(), &lines, &|| job.out_of_time())
        })
    }

    fn base(&mut self, text: &str) -> Result<usize, String> {
        let t = bare(text).to_string();
        if let Some(k) = self.forms.iter().position(|f| f.0 == t) {
            return Ok(k);
        }
        let form = if let Some(v) = self.sheet.product(&t)? {
            Form::Shares(v)
        } else if let Some(e) = self.sheet.explicit(&t)? {
            Form::Listed(e)
        } else if let Some(t) = self.known(&t) {
            Form::Known(t?)
        } else {
            return Err(format!("{} は、添字の共有の積 D_I(d)⊗… か、e_j で書いた和で決めてください", named(&t)));
        };
        self.forms.push((t, form));
        Ok(self.forms.len() - 1)
    }

    fn exponent(&mut self, text: &str) -> Result<(), String> {
        let n = self.sheet.integer(text, &[], "⊗ の冪 n ")?;
        let n = u32::try_from(n).ok().filter(|n| *n >= 1).ok_or_else(|| format!("⊗ の冪 n は、1 以上の整数にしてください（今は {n}）"))?;
        match self.n {
            Some(m) if m != n => Err(format!("⊗ の冪がそろっていません（{m} と {n}）")),
            _ => {
                self.n = Some(n);
                Ok(())
            }
        }
    }

    /// $\sum_ic_iT_i^{\otimes n}$
    fn sum(&mut self, text: &str, depth: usize) -> Result<Powers, String> {
        if depth > 32 {
            return Err("Z_n などの決め方が、自分自身を使っています".into());
        }
        let t = bare(text);
        let mut out = Powers::default();
        for (minus, term) in terms(t) {
            let sign = if minus { Rat::from(-1) } else { Rat::ONE };
            let v = self.term(term, depth)?;
            out.join(&v, &sign);
        }
        Ok(out)
    }

    fn term(&mut self, t: &str, depth: usize) -> Result<Powers, String> {
        let t = t.trim();
        if terms(bare(t)).len() > 1 {
            return self.sum(t, depth + 1);
        }
        let t = bare(t);
        if t == "0" {
            return Ok(Powers::default());
        }
        let bad = || format!("{} は、c(n)·T^{{⊗n}} の形の項に読めません", named(t));
        // 分数 ((A)/(B))
        if let [(k, _)] = outside(t, |c| c == '/')[..] {
            let v = self.term(&t[..k], depth + 1)?;
            let c = self.sheet.rational(&t[k + 1..], "分母")?;
            if c.is_zero() {
                return Err("0 で割る項があります".into());
            }
            let mut out = Powers::default();
            out.join(&v, &(Rat::ONE / c));
            return Ok(out);
        }
        if self.plain {
            // 係数 × テンソル。いちばん長く読める所から
            for k in t.char_indices().map(|x| x.0) {
                if k > 0 && t[..k].ends_with(|c: char| c.is_alphabetic() || "_{@".contains(c)) {
                    continue;
                }
                if self.sheet.product(&t[k..])?.is_none() && self.sheet.explicit(&t[k..])?.is_none() && self.known(&t[k..]).is_none() {
                    continue;
                }
                let Ok(c) = self.sheet.coefficient(&t[..k]) else { continue };
                let base = self.base(&t[k..])?;
                let mut out = Powers::default();
                out.add(base, &c);
                return Ok(out);
            }
            return Err(format!("{} は、添字の共有の積 D_I(d)⊗… か、e_j で書いた和で決めてください", named(t)));
        }
        // 番号つきの名前 Z_(n)・Z_40
        let found = |t: &str| -> Option<(String, String)> {
            let (h, sub) = t.split_once("_(").map(|(h, s)| (h, s.strip_suffix(')'))).or_else(|| t.split_once('_').map(|(h, s)| (h, Some(s))))?;
            let sub = sub.filter(|s| !s.contains(['(', ')']))?;
            h.chars().all(|c| c.is_alphanumeric() || "{}".contains(c)).then(|| (h.to_string(), sub.to_string()))
        };
        if let Some((h, sub)) = found(t) {
            if let Some(body) = super::member(self.sheet, &h, &sub) {
                self.sheet.note(&h);
                self.sheet.note_text(&sub);
                return self.sum(&body, depth + 1);
            }
            if self.sheet.right(&t.replace(['_', '(', ')'], "")).is_none() {
                return Err(format!("{} を決める行（{} = …）がありません", named(t), named(t)));
            }
        }
        // 係数 × X^{⊗n}
        let Some(k) = t.rfind("^(⊗") else {
            // 係数 × (…)
            if let Some(open) = last_group(t).filter(|k| *k > 0 && t[*k..].contains(['⊗', '_'])) {
                let v = self.sum(&t[open..], depth + 1)?;
                let c = self.sheet.coefficient(&t[..open])?;
                let mut out = Powers::default();
                out.join(&v, &c);
                return Ok(out);
            }
            // 係数 × 名前 Z_(n)
            let k = t.char_indices().map(|x| x.0).skip(1).find(|k| found(&t[*k..]).is_some_and(|(h, s)| super::member(self.sheet, &h, &s).is_some())).ok_or_else(bad)?;
            let v = self.term(&t[k..], depth + 1)?;
            let c = self.sheet.coefficient(&t[..k])?;
            let mut out = Powers::default();
            out.join(&v, &c);
            return Ok(out);
        };
        let head = t[..k].trim_end();
        let from = base_start(head).ok_or_else(bad)?;
        let (_, n) = power(&t[from..]).ok_or_else(bad)?;
        self.exponent(n)?;
        let base = self.base(&head[from..])?;
        let mut out = Powers::default();
        out.add(base, &self.sheet.coefficient(&t[..from])?);
        Ok(out)
    }

    /// 成分を計算する。点の並びは、共有の積に出てくる順
    fn finish(self) -> Result<(u32, Vec<Base>, Vec<Pt>), String> {
        let n = self.n.ok_or("T^{⊗n} の項がありません")?;
        let mut at: Vec<Pt> = Vec::new();
        for (_, f) in &self.forms {
            if let Form::Shares(v) = f {
                for p in v.iter().flat_map(|s| &s.points) {
                    if !at.iter().any(|q| q.text == p.text) {
                        at.push(p.clone());
                    }
                }
            }
        }
        let job = crate::timing::job();
        let mut shape: Option<(String, Vec<usize>)> = None;
        let mut out = Vec::new();
        for (t, form) in self.forms {
            let shown = named(&t);
            let entries = match &form {
                Form::Shares(v) => {
                    let mut list = Vec::new();
                    let mut count = 1f64;
                    for s in v {
                        let on: Vec<usize> = s.points.iter().filter_map(|p| at.iter().position(|q| q.text == p.text)).collect();
                        count *= (s.d as f64).powf(s.times as f64);
                        if count > 1e6 {
                            return Err(LONG.into());
                        }
                        (0..s.times).for_each(|_| list.push((on.clone(), s.d as usize)));
                    }
                    let e = Sparse::shared(at.len(), &list);
                    // 同じ点での大きさは、どのテンソルも同じ
                    match &shape {
                        Some((first, s)) if *s != e.shape => return Err(format!("{first} と {shown} は、点ごとの次元が違う（{s:?} と {:?}）{DIFFERENT}", e.shape)),
                        Some(_) => {}
                        None => shape = Some((shown.clone(), e.shape.clone())),
                    }
                    e
                }
                Form::Known(t) => {
                    if let Some((first, s)) = shape.as_ref().filter(|(_, s)| *s != t.shape) {
                        return Err(format!("{first} と {shown} は、点ごとの次元が違う（{s:?} と {:?}）{DIFFERENT}", t.shape));
                    }
                    shape.get_or_insert_with(|| (shown.clone(), t.shape.clone()));
                    t.clone()
                }
                Form::Listed(e) => {
                    if !at.is_empty() && e.axes != at.len() {
                        return Err(format!("{shown} の因子は {} 個ですが、点は {} 個な{DIFFERENT}", e.axes, at.len()));
                    }
                    self.sheet.components(e, &|| job.out_of_time())?.ok_or(LONG)?
                }
            };
            out.push(Base { shown, form, entries });
        }
        if let Some(b) = out.iter().find(|b| b.entries.shape.len() != out[0].entries.shape.len()) {
            return Err(format!("{} と {} は、因子の数が違う{DIFFERENT}", out[0].shown, b.shown));
        }
        Ok((n, out, at))
    }
}

/// 項に分ける（引くか, 項）
fn terms(t: &str) -> Vec<(bool, &str)> {
    let mut out = Vec::new();
    let (mut from, mut minus) = (0, false);
    for (k, c) in outside(t, |c| "+-−".contains(c)) {
        if !t[from..k].trim().is_empty() {
            out.push((minus, t[from..k].trim()));
            minus = false;
        }
        minus ^= c != '+';
        from = k + c.len_utf8();
    }
    out.push((minus, t[from..].trim()));
    out
}

pub(super) fn read(line: &str, sheet: &Sheet) -> Result<Option<Reading>, String> {
    let split_four = |v: &[&str], sheet: &Sheet| -> Result<Reading, String> {
        let mut r = Terms { sheet, forms: Vec::new(), n: None, plain: false };
        let whole = r.sum(v[0], 0)?;
        let parts = [r.sum(v[1], 0)?, r.sum(v[2], 0)?, r.sum(v[3], 0)?];
        let (n, bases, at) = r.finish()?;
        let name = |t: &str, k: usize| if name_of(t.trim_end_matches(')').split("_(").next().unwrap_or("")).is_some() { named(t) } else { ["Z_n", "G_n", "L_n"][k].to_string() };
        let names = [name(v[1], 0), name(v[2], 1), name(v[3], 2)];
        let [one] = whole.0.iter().collect::<Vec<_>>()[..] else { return Err("分ける全体は、1 つのテンソルの冪 Y^{⊗n} にしてください".into()) };
        if *one.1 != Rat::ONE {
            return Err("分ける全体は、係数の無い冪 Y^{⊗n} にしてください".into());
        }
        Ok(Reading::Split { n, bases, at, whole, parts: Box::new(parts), names })
    };
    if let Some(inner) = super::command(line, "{twoerrors}").filter(|_| !sheet.owns("{twoerrors}")) {
        let v = split(inner, |c| c == ',');
        if v.len() != 4 {
            return Err("twoerrors は、全体と 3 つの部分を書いてください: twoerrors(Y^{⊗n}, Z_n, G_n, L_n)".into());
        }
        return split_four(&v, sheet).map(Some);
    }
    if let Some(r) = same_tensor(line, sheet)? {
        return Ok(Some(r));
    }
    // w(Y^{⊗4}) = 6 は、長さの式。行列の A^{⊗2} は、今までどおりクロネッカー積
    if !line.contains("^(⊗") || line.contains("w(") && !sheet.owns("w") || !ours(line, sheet) {
        return Ok(None);
    }
    let Some((h, r)) = line.split_once('=') else { return Ok(None) };
    if r.contains(['=', '<', '>', '≤', '≥', '∈', '∀']) {
        return Ok(None);
    }
    // 定義 Z_n = …
    if let Some((base, letter)) = h.trim().strip_suffix(')').and_then(|h| h.split_once("_(")).filter(|(b, l)| name_of(b).is_some() && l.chars().all(char::is_alphanumeric) && !l.starts_with(|c: char| c.is_ascii_digit())) {
        let now = if sheet.params.contains_key(letter) {
            let mut t = Terms { sheet, forms: Vec::new(), n: None, plain: false };
            let sum = t.sum(r, 0)?;
            sheet.note(letter);
            t.n.map(|n| (n, sum.0.len()))
        } else {
            None
        };
        return Ok(Some(Reading::Member { base: name_of(base).unwrap_or_default(), name: format!("{}_{letter}", named(base)), now }));
    }
    // 名前を決める行 Y = D^{⊗2} は、共有の積として読む
    if name_of(h).is_some() {
        return Ok(None);
    }
    let right = terms(r.trim());
    if right.len() == 3 && right.iter().all(|t| !t.0) && !h.contains('+') {
        return split_four(&[h.trim(), right[0].1, right[1].1, right[2].1], sheet).map(Some);
    }
    let mut t = Terms { sheet, forms: Vec::new(), n: None, plain: false };
    let (left, right) = (t.sum(h, 0)?, t.sum(r, 0)?);
    let (n, bases, _) = t.finish()?;
    Ok(Some(Reading::Equal { n, bases, left, right }))
}

/// 冪の付かない等式。片方が添字の共有の積で、もう片方も共有の積か $e_j$ の和のとき（`Y=…` は、`Y` をもう別の行が決めているときだけ等式）
fn same_tensor(line: &str, sheet: &Sheet) -> Result<Option<Reading>, String> {
    let Some((h, r)) = line.split_once('=') else { return Ok(None) };
    // 冪のある行は、下の Y^{⊗n}=Z_n+G_n+L_n の読みで。D(2)^{⊗2}=D(4) のように、冪の無い項があって冪が数字なら、ここ
    if line.contains("^(⊗") {
        let digits = line.match_indices("^(⊗").all(|(k, m)| line[k + m.len()..].split(')').next().is_some_and(|d| !d.is_empty() && d.chars().all(|c| c.is_ascii_digit())));
        let bare_term = [h, r].iter().flat_map(|t| terms(bare(t))).any(|(_, t)| !t.contains("^(⊗") && (t.contains("e_") || !matches!(sheet.product(t), Ok(None))));
        if !digits || !bare_term {
            return Ok(None);
        }
    }
    if r.contains(['=', '<', '>', '≤', '≥', '∈', '∀']) && !r.contains("@bigotimes(") || h.contains(['<', '>', '≠', '¬']) || line.contains("w(") && !sheet.owns("w") {
        return Ok(None);
    }
    if let Some(n) = name_of(h) {
        if sheet.right(&n).is_none_or(|first| first == r.trim()) {
            return Ok(None);
        }
    }
    let shared = |t: &str| terms(bare(t)).iter().any(|(_, t)| {
        t.char_indices().take_while(|(k, _)| !t[..*k].contains('@')).any(|(k, c)| (k == 0 || !t[..k].ends_with(|c: char| c.is_alphanumeric() || "_{@".contains(c)) || t[..k].ends_with(|c: char| c.is_ascii_digit())) && !c.is_ascii_digit() && matches!(sheet.product(&t[k..]), Ok(Some(_))))
    });
    if !shared(h) && !shared(r) {
        return Ok(None);
    }
    let mut t = Terms { sheet, forms: Vec::new(), n: Some(1), plain: true };
    let (left, right) = (t.sum(h, 0)?, t.sum(r, 0)?);
    match t.finish() {
        Ok((n, bases, _)) => Ok(Some(Reading::Equal { n, bases, left, right })),
        Err(why) if why.ends_with(DIFFERENT) => Ok(Some(Reading::Differ(why.trim_end_matches(DIFFERENT).into()))),
        Err(why) => Err(why),
    }
}

/// 冪 $X^{\otimes n}$ の底の始まり（文 `head` の終わりが底）
fn base_start(head: &str) -> Option<usize> {
    // D_{\{P,Q\}}(2) は、頭から
    if let Some(k) = super::read::share_start(head) {
        return Some(k);
    }
    match last_group(head) {
        Some(open) => Some(open),
        None => {
            // 名前 1 つ: 続けて書いた 2^(n)Y は Y から
            let name = head.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || "_{}".contains(*c)).last().map(|x| x.0)?;
            Some(name + head[name..].find(|c: char| !c.is_ascii_digit())?)
        }
    }
}

/// 冪の底のどれかが、添字の共有の積か、Σ と e_j で書いたテンソルか
pub(super) fn ours(line: &str, sheet: &Sheet) -> bool {
    line.match_indices("^(⊗").any(|(k, _)| {
        let head = line[..k].trim_end();
        base_start(head).is_some_and(|b| {
            let t = &head[b..];
            let listed = || name_of(bare(t)).and_then(|n| sheet.right(&n)).unwrap_or(t).contains("@sum(");
            !matches!(sheet.product(t), Ok(None)) || listed() && !matches!(sheet.explicit(t), Ok(None))
        })
    })
}

fn truth(t: bool) -> &'static str {
    if t { "真" } else { "偽" }
}

/// $2^k$ の文
fn two(k: i64) -> String {
    format!("2^{}", if k < 0 { format!("(−{})", -k) } else { k.to_string() })
}

/// 有理数の 2 乗の平方根の、小数の文
fn root(q: &Rat) -> String {
    // f64 の範囲を外れても、対数で書く
    let log = |n: &crate::exact::num::Int| {
        let bits = dashu::base::BitTest::bit_len(n) as i64;
        let cut = (bits - 60).max(0) as usize;
        (n.clone() >> cut).to_f64().value().log2() + cut as f64
    };
    if q.is_zero() {
        return "0".into();
    }
    let l = 0.5 * (log(q.numerator()) - log(&crate::exact::num::Int::from(q.denominator().clone())));
    if l.abs() < 60.0 { short(l.exp2()) } else { format!("2^{}", short(l).replace('-', "−")) }
}

pub(super) fn draw(row: &Row, r: &Reading) -> Result<Scene, String> {
    let job = crate::timing::job();
    let stop = || job.out_of_time();
    match r {
        Reading::Member { base, name, now } => {
            let mut s = Scene::new(format!("{name} の定義（テンソルの冪の式）"));
            crate::expand::mark_def_line(base, Some(s.kind.clone()));
            s.note(match now {
                Some((n, k)) => format!("冪が {n} のとき、c·T^{{⊗{n}}} の形の項 {k} 個の和"),
                None => "番号の文字をスライダーにするか、Y^{⊗n} = Z_n + G_n + L_n の行から使ってください".into(),
            });
            Ok(s)
        }
        Reading::Differ(why) => {
            let mut s = Scene::new("成り立たない（偽）");
            s.note(format!("{why}ので、等しいテンソルにはなりません"));
            Ok(s)
        }
        Reading::Equal { n, bases, left, right } => {
            let tensors: Vec<Sparse> = bases.iter().map(|b| b.entries.clone()).collect();
            let mut gap = left.clone();
            gap.join(right, &Rat::from(-1));
            let same = gap.vanishes(&tensors, *n, &stop).ok_or(LONG)?;
            let mut s = Scene::new(if same { "成り立つ（真）" } else { "成り立たない（偽）" });
            s.note(if *n == 1 { "全部の成分を比べました（丸めなし。軸は、点が出てくる順）".into() } else { format!("冪が {n} のとき、全部の成分を種類ごとに比べました（丸めなし）") });
            Ok(s)
        }
        Reading::Split { n, bases, at, whole, parts, names } => split_scene(row, *n, bases, at, whole, parts, names, &stop),
    }
}

/// $Z_n$ の 1 項 $cT^{\otimes n}$ に使った線
struct Used {
    /// 展開した項の数の底
    terms: usize,
    /// 1 個あたりの長さのいちばん長いもの
    longest: f64,
    /// 線だけの積でなければ、その理由
    odd: Option<String>,
}

fn used(b: &Base, at: &[Pt]) -> Used {
    match &b.form {
        Form::Shares(v) => {
            let odd = v.iter().find(|s| s.points.len() > 2).map(|s| format!("{} は、1 つの添字を {} の {} 点で共有しています", b.shown, group(&s.points), s.points.len()));
            Used { terms: 1, longest: v.iter().map(Share::value).sum(), odd }
        }
        Form::Known(_) => Used { terms: 1, longest: 0.0, odd: Some(format!("{} は、成分で決めたテンソルです", b.shown)) },
        Form::Listed(e) => {
            let mut out = Used { terms: 0, longest: 0.0, odd: None };
            for m in e.monos.iter().filter(|m| !m.empty()) {
                out.terms += 1;
                let Some(v) = m.shares() else {
                    out.odd = Some(format!("{} の項が、添字の共有の形ではありません", b.shown));
                    continue;
                };
                if let Some(x) = v.iter().find(|x| x.0.len() > 2 && x.1 > 1) {
                    out.odd = Some(format!("{} の項が、1 つの添字を {} 点で共有しています", b.shown, x.0.len()));
                }
                let cost = v.iter().map(|(p, d)| half_perimeter(&p.iter().filter_map(|k| at.get(*k)).map(|p| p.at).collect::<Vec<_>>()) * (*d as f64).log2()).sum::<f64>();
                out.longest = out.longest.max(cost);
            }
            out
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn split_scene(row: &Row, n: u32, bases: &[Base], at: &[Pt], whole: &Powers, parts: &[Powers; 3], names: &[String; 3], stop: &dyn Fn() -> bool) -> Result<Scene, String> {
    let tensors: Vec<Sparse> = bases.iter().map(|b| b.entries.clone()).collect();
    let [z, g, l] = parts;
    let [zn, gn, ln] = names;
    let y = &bases[*whole.0.keys().next().ok_or(LONG)?];
    let mut gap = whole.clone();
    parts.iter().for_each(|p| gap.join(p, &Rat::from(-1)));
    let same = gap.vanishes(&tensors, n, stop).ok_or(LONG)?;
    let (q, whole_g) = g.dyadic(&tensors, n, stop).ok_or(LONG)?;
    let (low, clean) = z.dyadic(&tensors, n, stop).ok_or(LONG)?;
    let b = low.map_or(0, |v| (-v).max(0));
    let mut bad: Vec<String> = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    // 1. 等式
    notes.push(format!("{}: 等式 {}^{{⊗{n}}} = {zn} + {gn} + {ln}（全部の成分）", truth(same), y.shown));
    if !same {
        bad.push("等式が成り立たない".into());
    }
    // 2. G は 2^q で割り切れる
    let good = whole_g && q.is_none_or(|q| q >= 1);
    notes.push(match q {
        None => format!("真: {gn} は 0 なので、2 の何乗でも割り切れる"),
        Some(q) if good => format!("真: {gn} の成分は全部 {} で割り切れる（いちばん大きく取れる q_n = {q}）", two(q)),
        Some(_) if !whole_g => format!("偽: {gn} の成分に、奇数の分母がある（2 の冪の倍数の整数ではない）"),
        Some(q) if q < 0 => format!("偽: {gn} の成分が整数でない（分母に {}）", two(-q)),
        Some(_) => format!("偽: {gn} に奇数の成分がある（q_n ≥ 1 に取れない）"),
    });
    if !good {
        bad.push(format!("{gn} が 2 で割り切れない"));
    }
    // 3. Z の分母
    notes.push(if clean { format!("真: {zn} の成分は {} の整数倍（b_n = {b}）", two(-b)) } else { format!("偽: {zn} の成分に、奇数の分母がある（2^(−b_n) の整数倍に書けない）") });
    if !clean {
        bad.push(format!("{zn} の分母が 2 の冪でない"));
    }
    // 4. L の大きさ
    let size = whole.norm_squared(&tensors, n);
    if size.is_zero() {
        return Err(format!("{} が 0 なので、比 ‖{ln}‖/‖{0}‖^n が決まりません", y.shown));
    }
    let ratio = l.norm_squared(&tensors, n) / size;
    let small = ratio < Rat::ONE;
    notes.push(format!("{}: ‖{ln}‖ < ‖{}‖^{n}（フロベニウスのノルムの比 ≈ {}。0 に近いほど小さい誤差）", truth(small), y.shown, root(&ratio)));
    if !small {
        bad.push(format!("{ln} が小さくない"));
    }
    // 5. Z に使った線
    let list: Vec<Used> = z.0.keys().map(|k| used(&bases[*k], at)).collect();
    let need = match &y.form {
        Form::Shares(v) => Some(exactly(row, &format!("{n}*({})", weight(v)))),
        Form::Listed(_) | Form::Known(_) => None,
    };
    let need_text = need.as_ref().map_or(format!("{} は共有の積でないので、w は決まりません", y.shown), |w| format!("{n}·w({}) {}", y.shown, w.0));
    match list.iter().find_map(|u| u.odd.clone()) {
        Some(why) => {
            notes.push(format!("偽: {zn} は線（2 点の共有）だけの積の和（{why}）。{need_text}"));
            bad.push(format!("{zn} が線だけで書けていない"));
        }
        None => {
            let longest = list.iter().map(|u| u.longest).fold(0.0, f64::max) * f64::from(n);
            let count = list.iter().fold(crate::exact::num::Int::ZERO, |s, u| s + times(u.terms, n)).to_string();
            let count = if count.len() > 12 { format!("約 10^{}", count.len() - 1) } else { count };
            notes.push(format!("真: {zn} は線だけの積の和（{count} 項。いちばん長い項の長さ ≈ {}）。{need_text}", short(longest)));
        }
    }
    let mut s = Scene::new(if bad.is_empty() { format!("2 つの誤差の分解（n = {n}）: この n で確かめられる条件は全部成り立つ") } else { format!("2 つの誤差の分解（n = {n}）: 使えない条件がある — {}", bad.join("・")) });
    notes.into_iter().for_each(|t| s.note(t));
    let part = match q {
        Some(q) if q >= 1 => format!("今の n では b_n/q_n = {}", short(b as f64 / q as f64)),
        Some(_) => "q_n ≥ 1 に取れないので、b_n/q_n は決まらない".into(),
        None => format!("今の n では b_n = {b}、q_n はいくらでも大きく取れる"),
    };
    s.note(format!("有限個の n では決まらない条件（n → ∞）: b_n/q_n → 0（{part}）・‖{ln}‖/‖{}‖^n → 0・{zn} の項の数が 2^{{o(n)}}", y.shown));
    s.note("プレプリントの主張（Arithmetic tensor geometry、OpenAI、2026-12-11、1.1 節）: 全部の n で上の条件が成り立ち、極限の条件も満たすなら、ある項の線の長さは n·w(Y) − o(n) 以上。この行は、その主張を確かめたものではありません");
    if row.draw && !at.is_empty() {
        super::mark_points(row, &mut s, at);
        if let Form::Shares(v) = &y.form {
            super::hulls(row, &mut s, &v.iter().map(|x| (x.points.clone(), format!("{}: ", y.shown))).collect::<Vec<_>>());
        }
    }
    Ok(s)
}
