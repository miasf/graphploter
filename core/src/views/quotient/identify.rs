//! 同一視の商（文書 27 の NQ3）を読む: 左の集合（ℝ・区間・長方形・S^n・D^n）と、割る側（`(0,t)∼(1,-t)`・`p∼-p`・`∂D^(2)`・`⦃0,1⦄`）。
//!
//! 貼り方は、同一視の式の変数に数を入れた**厳密な値**から決める（変数の名前・左右の順・同じ名前のスライダーによらない）。
//! 同じ類かも、[`Glue::class`] が厳密な値のまま、貼る相手を全部たどって決める

use super::super::table::number_text;
use super::super::{split_args, split_outside, Row};
use super::{float, letters, pretty, term_text, unwrapped, values, whole_term, zero, Factor, Written};
use crate::exact::num::{Int, Nat, Rat};
use crate::exact::term::{add, div, mul, neg, split_coeff, sub, Term};
use crate::parser::{tokenize, Tok};
use crate::topology::{classify_with_boundary, Glued};

/// 左の集合の書き方
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Left {
    Line,
    /// 区間 1 つか、2 つの積（端の文）
    Box(Vec<[String; 2]>),
    /// S^n・D^n の n の文
    Sphere(String),
    Ball(String),
}

/// 割る側の書き方
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Right {
    /// `(0,t)∼(1,-t), …`
    Items(Vec<[String; 2]>),
    /// 左の集合の縁 ∂X を 1 点に
    Boundary,
    /// 点の集まり ⦃0, 1⦄ を 1 点に
    Points(Vec<String>),
}

/// 同一視の商の書き方
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Sewn {
    pub text: String,
    /// 左の集合の文
    pub set: String,
    pub left: Left,
    pub right: Right,
}

const READABLE: &str = "ℝ・区間 [0, 1]・長方形 [0, 1]×[−1, 1]・S^1・S^2・D^2 のどれか";

fn peel(mut text: &str) -> &str {
    while let Some(inner) = unwrapped(text) {
        text = inner;
    }
    text.trim()
}

/// S^n・D^n の文字と n の文
pub(super) fn ball_name(text: &str) -> Option<(char, &str)> {
    let c = text.chars().next().filter(|c| matches!(c, 'S' | 'D'))?;
    let n = text[1..].trim_start().strip_prefix('^')?.trim();
    let n = unwrapped(n).unwrap_or(n);
    (!n.is_empty() && n.chars().all(char::is_alphanumeric)).then_some((c, n))
}

/// 左の集合。`None` は集合に見えない文
fn left_of(text: &str) -> Option<Result<Left, String>> {
    let open = || Some(Err(format!("{} の端は、両方とも含めて [a, b] の形で書いてください（貼り合わせるのは端の点なので）", pretty(text))));
    if split_outside(text, ',').is_some_and(|p| p.len() == 1) && text.starts_with('(') && unwrapped(text).and_then(split_args).is_some_and(|p| p.len() == 2) {
        return open();
    }
    let text = peel(text);
    if text == "ℝ" {
        return Some(Ok(Left::Line));
    }
    if let Some((c, n)) = ball_name(text) {
        return Some(Ok(if c == 'S' { Left::Sphere(n.into()) } else { Left::Ball(n.into()) }));
    }
    let mut list = Vec::new();
    let mut other = false;
    for part in split_outside(text, '×')? {
        let (base, n) = super::powered(&part.text);
        if let Some(inner) = base.strip_prefix('[').and_then(|t| t.strip_suffix(']')) {
            let ends = split_args(inner)?;
            let [a, b] = ends.as_slice() else { return None };
            list.extend(std::iter::repeat_n([a.text.clone(), b.text.clone()], n.min(9)));
        } else if base.starts_with(['(', '[']) && base.ends_with([')', ']']) {
            return split_args(&base[1..base.len() - 1]).filter(|p| p.len() == 2).and_then(|_| open());
        } else if letters(&part.text).is_some() || ball_name(&part.text).is_some() {
            other = true;
        } else {
            return None;
        }
    }
    if other || list.len() > 2 {
        return Some(Err(format!("{} の同一視は、まだ描けません。割る前の集合は、{READABLE}にしてください", pretty(text))));
    }
    (!list.is_empty()).then_some(Ok(Left::Box(list)))
}

/// 同一視の商か（全部の行で呼ばれるので、字の並びで早く返す）。`Some(Err)` は、同一視の形だが読めない文
pub(super) fn read(text: &str) -> Option<Result<Sewn, String>> {
    if !text.contains('/') || !text.contains(['∼', '∂', '⦃']) || text.contains(['∈', '∣', '=', '<', '>', '≤', '≥', '⇔']) {
        return None;
    }
    let text = peel(text);
    let sides = split_outside(text, '/')?;
    let [l, r] = sides.as_slice() else { return None };
    let right = peel(&r.text);
    let sewn = |right| match left_of(&l.text) {
        Some(Ok(left)) => Some(Ok(Sewn { text: text.into(), set: peel(&l.text).into(), left, right })),
        Some(Err(e)) => Some(Err(e)),
        None => None,
    };
    if let Some(edge) = right.strip_prefix('∂') {
        return if peel(edge) == peel(&l.text) { sewn(Right::Boundary) } else { None };
    }
    if let Some(list) = right.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')) {
        let list = split_args(list)?.into_iter().map(|p| p.text).collect();
        return matches!(left_of(&l.text)?, Ok(Left::Box(_))).then(|| sewn(Right::Points(list))).flatten();
    }
    if !split_outside(right, '∼').is_some_and(|p| p.len() > 1) {
        return None;
    }
    let grouped = right != r.text;
    if !grouped && left_of(&l.text).is_none() {
        // f/g ∼ h（漸近の主張など）
        return None;
    }
    let mut items = Vec::new();
    for item in split_args(right)? {
        match split_outside(&item.text, '∼').as_deref() {
            Some([a, b]) if !a.text.is_empty() && !b.text.is_empty() => items.push([a.text.clone(), b.text.clone()]),
            _ => return Some(Err("同一視は、(0, t) ∼ (1, −t) や x ∼ −x のように、同じ点にする 2 つを ∼ の左右に書いてください（2 組以上はカンマで並べます）".into())),
        }
    }
    sewn(Right::Items(items)).or_else(|| Some(Err(format!("同一視で割る左の「{}」を読めません。左は、{READABLE}にしてください", pretty(&l.text)))))
}

// ---------------------------------------------------------------------------
// 式の値
// ---------------------------------------------------------------------------

/// 実数の式の文の値（組なら成分ごと）
fn reals(row: &Row, text: &str, what: &str) -> Result<(Vec<Term>, bool), String> {
    let (v, rough) = values(row, text, what)?;
    match v.iter().any(|p| !zero(&p.1)) {
        true => Err(format!("{what}は、実数で書いてください")),
        false => Ok((v.into_iter().map(|p| p.0).collect(), rough)),
    }
}

fn real(row: &Row, text: &str, what: &str) -> Result<(Term, bool), String> {
    let (mut v, rough) = reals(row, text, what)?;
    if v.len() != 1 {
        return Err(format!("{what}は、数 1 つにしてください"));
    }
    Ok((v.remove(0), rough))
}

fn frac(n: i64, d: u32) -> Term {
    Term::Num(Rat::from_parts(Int::from(n), Nat::from(d)))
}

/// 組の成分の文（組でなければ 1 つ）
fn components(text: &str) -> Vec<String> {
    split_args(peel(text)).unwrap_or_default().into_iter().map(|p| p.text).collect()
}

/// 文に出る文字（名前, 文字の位置の始まりと終わり）
fn names_in(text: &str) -> Vec<(String, usize, usize)> {
    let Ok(toks) = tokenize(text) else { return Vec::new() };
    let chars: Vec<char> = text.chars().collect();
    let ends: Vec<usize> = toks.iter().skip(1).map(|t| t.pos).chain([chars.len()]).collect();
    toks.iter()
        .zip(ends)
        .filter_map(|(t, mut end)| {
            let Tok::Var(v) = &t.tok else { return None };
            while end > t.pos + 1 && chars[end - 1].is_whitespace() {
                end -= 1;
            }
            Some((v.clone(), t.pos, end))
        })
        .collect()
}

/// 文の中の文字 `var` を、数の文に置き換える
fn with(text: &str, vars: &[(&str, &str)]) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut from = 0;
    for (name, a, b) in names_in(text) {
        if let Some((_, value)) = vars.iter().find(|v| v.0 == name) {
            out.extend(&chars[from..a]);
            out.push_str(&format!(" ({value}) "));
            from = b;
        }
    }
    out.extend(&chars[from..]);
    out
}

/// 同一視の式の変数（スライダー・定義の名前と区別する）: 1 文字だけの成分（−t も）にある文字を先に、スライダーでない文字を先に
fn variable(row: &Row, parts: &[&str]) -> Result<Option<String>, String> {
    let defs = crate::expand::current_defs();
    let mut best: (u8, Vec<String>) = (0, Vec::new());
    for part in parts {
        let names = names_in(part);
        let bare = part.trim().trim_start_matches('-').trim();
        for (n, a, b) in &names {
            let alone = names.len() == 1 && bare.chars().count() == b - a;
            let known = row.params.contains_key(n) || defs.get(n).is_some();
            let score = 1 + 2 * u8::from(alone) + u8::from(!known);
            if score > best.0 {
                best = (score, vec![n.clone()]);
            } else if score == best.0 && !best.1.contains(n) {
                best.1.push(n.clone());
            }
        }
    }
    match best.1.as_slice() {
        [] => Ok(None),
        [v] => Ok(Some(v.clone())),
        list => Err(format!("∼ の左右で動かす文字が {} と違います。(0, t) ∼ (1, −t) のように、同じ文字で書いてください", list.join("・"))),
    }
}

// ---------------------------------------------------------------------------
// 貼り方
// ---------------------------------------------------------------------------

/// 長方形の辺: 一定の座標と、その大きい側か（左 = 横の小さい側、下 = 縦の小さい側）
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Side {
    pub axis: usize,
    pub high: bool,
}

impl Side {
    fn name(self) -> &'static str {
        match (self.axis, self.high) {
            (0, false) => "左の辺",
            (0, true) => "右の辺",
            (_, false) => "下の辺",
            _ => "上の辺",
        }
    }
}

/// 貼る 2 つの辺。`flip` は逆向き
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seam {
    pub from: Side,
    pub to: Side,
    pub flip: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Kind {
    /// 区間の両端を 1 点に
    Ring,
    /// x ∼ 2m − x の折り返し（m と、左が ℝ か）
    Fold(Term, bool),
    /// 長方形の辺の貼り合わせ
    Rect(Vec<Seam>),
    /// S^n の p ∼ −p（n = 1, 2）
    Opposite(usize),
    /// 縁の全部を 1 点に（円板か長方形か）
    Collapse { disc: bool },
}

/// 値を求めた、同一視の商
#[derive(Debug, Clone)]
pub(super) struct Glue {
    pub label: String,
    /// 左の集合の、読みやすい文
    pub set: String,
    pub kind: Kind,
    /// 区間・長方形の端（座標ごと）
    pub ends: Vec<[Term; 2]>,
    pub rough: bool,
}

/// 読んだ結果
pub(super) enum Found {
    /// ずらす同一視 x ∼ x + c は、群で割った商 ℝ/cℤ
    Group(Written),
    Glue(Glue),
}

/// 類 1 つ
pub(super) struct Class {
    pub points: Vec<Vec<Term>>,
    /// 縁の全部（[`Kind::Collapse`]）
    pub ring: bool,
}

/// 成分の文。小数で書いた点の cos 0.7 などは小数に、−cos 1 の符号は前に出す
fn part_text(x: &Term, decimal: bool) -> String {
    if x.as_rat().is_none() && decimal {
        return number_text(float(x)).replace('-', "−");
    }
    if x.as_rat().is_none() && float(x) < 0.0 && split_coeff(x).0 == Rat::from(Int::from(-1)) {
        return format!("−{}", term_text(&neg(x.clone()), decimal));
    }
    term_text(x, decimal)
}

pub(super) fn point_text(p: &[Term], decimal: bool) -> String {
    match p {
        [x] => part_text(x, decimal),
        p => format!("({})", p.iter().map(|x| part_text(x, decimal)).collect::<Vec<_>>().join(", ")),
    }
}

pub(super) fn interval_text(e: &[Term; 2]) -> String {
    format!("[{}, {}]", term_text(&e[0], false), term_text(&e[1], false))
}

struct Reader<'a> {
    row: &'a Row<'a>,
    rough: bool,
}

impl Reader<'_> {
    fn eq(&self, a: &Term, b: &Term) -> bool {
        equal(a, b, self.rough)
    }

    fn real(&mut self, text: &str, what: &str) -> Result<Term, String> {
        let (v, rough) = real(self.row, text, what)?;
        self.rough |= rough;
        Ok(v)
    }

    /// 変数に数を入れた値
    fn at(&mut self, text: &str, var: &str, value: &str) -> Result<Term, String> {
        self.real(&with(text, &[(var, value)]), &format!("同一視の式 {}", pretty(text)))
    }

    /// 1 次式なら（傾き, 切片）
    fn affine(&mut self, text: &str, var: &str) -> Result<Option<(Term, Term)>, String> {
        let b = self.at(text, var, "0")?;
        let a = sub(self.at(text, var, "1")?, b.clone());
        for (v, t) in [("2", frac(2, 1)), ("-1", frac(-1, 1)), ("1/2", frac(1, 2)), ("-7/3", frac(-7, 3))] {
            let want = add(vec![mul(vec![a.clone(), t]), b.clone()]);
            // ほかの所で値が無い（√t など）のも、1 次式ではない
            match self.at(text, var, v) {
                Ok(got) if self.eq(&got, &want) => {}
                _ => return Ok(None),
            }
        }
        Ok(Some((a, b)))
    }

    fn ends(&mut self, list: &[[String; 2]]) -> Result<Vec<[Term; 2]>, String> {
        list.iter()
            .map(|[a, b]| {
                let e = [self.real(a, "区間の端")?, self.real(b, "区間の端")?];
                match less(&e[0], &e[1]) {
                    true => Ok(e),
                    false => Err(format!("区間 {} は、左の端を右の端より小さくしてください", interval_text(&e))),
                }
            })
            .collect()
    }

    /// 1 つの座標の同一視: x ∼ c − x（折り返し）か x ∼ x + c（ずらし）。返すのは傾き（±1）と c
    fn line_map(&mut self, [l, r]: &[String; 2]) -> Result<(bool, Term), String> {
        let how = "x ∼ −x・x ∼ 2 − x（折り返し）か x ∼ x + 1（ずらし）の形で書いてください";
        let Some(var) = variable(self.row, &[l, r])? else {
            return Err(format!("数どうしの同一視 {} ∼ {} は、区間の両端だけ描けます。ℝ では {how}", pretty(l), pretty(r)));
        };
        let mut seen: Vec<(Term, Term)> = Vec::new();
        for v in ["0", "1", "2", "-1", "1/2"] {
            seen.push((self.at(l, &var, v)?, self.at(r, &var, v)?));
        }
        let total = |p: &(Term, Term)| add(vec![p.0.clone(), p.1.clone()]);
        let shift = |p: &(Term, Term)| sub(p.1.clone(), p.0.clone());
        let same = |f: &dyn Fn(&(Term, Term)) -> Term| seen.iter().all(|p| self.eq(&f(p), &f(&seen[0])));
        if self.eq(&seen[0].0, &seen[1].0) {
            return Err(format!("{} が動きません。{how}", pretty(l)));
        }
        match (same(&total), same(&shift)) {
            (true, _) => Ok((false, total(&seen[0]))),
            (_, true) if self.eq(&seen[0].0, &seen[0].1) => Err("どの点も自分自身と同じ点なので、何も貼り合わさりません".into()),
            (_, true) => Ok((true, shift(&seen[0]))),
            _ => Err(format!("同一視 {} ∼ {} は、まだ描けません。{how}", pretty(l), pretty(r))),
        }
    }

    /// p ∼ −p か（成分で書いた (x, y) ∼ (−x, −y) も）
    fn opposite(&mut self, [l, r]: &[String; 2], size: usize) -> Result<(), String> {
        let how = "球面と円周の同一視は、向かい合う点 p ∼ −p だけ描けます";
        let (a, b) = (components(l), components(r));
        let mut names: Vec<String> = Vec::new();
        for (n, ..) in a.iter().chain(&b).flat_map(|t| names_in(t)) {
            if !names.contains(&n) {
                names.push(n);
            }
        }
        if a.len() != b.len() || (a.len() != 1 && a.len() != size) || names.len() != a.len() {
            return Err(how.into());
        }
        let mut signs = Vec::new();
        for trial in 0..2 {
            let numbers: Vec<String> = (0..names.len()).map(|k| if trial == 0 { format!("{}", k + 2) } else { format!("1/{}", 2 * k + 3) }).collect();
            let vars: Vec<(&str, &str)> = names.iter().zip(&numbers).map(|(n, v)| (n.as_str(), v.as_str())).collect();
            for (x, y) in a.iter().zip(&b) {
                let (x, y) = (self.real(&with(x, &vars), "同一視の式")?, self.real(&with(y, &vars), "同一視の式")?);
                signs.push(if self.eq(&x, &y) { 1 } else if self.eq(&x, &neg(y)) { -1 } else { 0 });
            }
        }
        if signs.iter().all(|s| *s == 1) {
            return Err("どの点も自分自身と同じ点なので、何も貼り合わさりません".into());
        }
        if signs.iter().all(|s| *s == -1) { Ok(()) } else { Err(how.into()) }
    }

    /// 長方形の辺どうしの同一視 1 組
    fn seam(&mut self, item: &[String; 2], ends: &[[Term; 2]]) -> Result<Seam, String> {
        let shown = [pretty(&item[0]), pretty(&item[1])];
        let set = ends.iter().map(interval_text).collect::<Vec<_>>().join("×");
        let parts = [components(&item[0]), components(&item[1])];
        if parts.iter().any(|p| p.len() != 2) {
            return Err(format!("{set} の点は、(0, t) ∼ (1, −t) のように、数 2 つの組で書いてください"));
        }
        let all: Vec<&str> = parts.iter().flatten().map(String::as_str).collect();
        let Some(var) = variable(self.row, &all)? else {
            return Err(format!("{} ∼ {} は点どうしの同一視なので、まだ描けません。辺の全部を (0, t) ∼ (1, t) のように、文字を使って書いてください", shown[0], shown[1]));
        };
        // 座標ごとの 1 次式（動かないなら傾き 0）
        let mut lines: Vec<Vec<Option<(Term, Term)>>> = Vec::new();
        for p in &parts {
            lines.push(p.iter().map(|c| self.affine(c, &var)).collect::<Result<_, _>>()?);
        }
        let still = |l: &Option<(Term, Term)>| l.as_ref().is_some_and(|l| zero(&l.0));
        for k in 0..2 {
            match lines[k].iter().filter(|l| still(l)).count() {
                2 => return Err(format!("貼り方が 1 対 1 ではありません: {} は {var} を動かしても 1 点のままなので、{} の全部が 1 点に行きます", shown[k], shown[1 - k])),
                0 => return Err(format!("{} は長方形の辺に沿っていません。(0, t) や (t, 1) のように、片方の座標を区間の端の数にしてください", shown[k])),
                _ => {}
            }
        }
        let mut sides = Vec::new();
        for k in 0..2 {
            let axis = usize::from(!still(&lines[k][0]));
            let value = lines[k][axis].clone().map(|l| l.1).unwrap_or_else(Term::zero);
            let high = self.eq(&value, &ends[axis][1]);
            if !high && !self.eq(&value, &ends[axis][0]) {
                return Err(format!("{} の {} は、区間 {} の端ではありません。貼れるのは、長方形の辺どうしです", shown[k], term_text(&value, false), interval_text(&ends[axis])));
            }
            sides.push(Side { axis, high });
        }
        let free = [1 - sides[0].axis, 1 - sides[1].axis];
        // 変数の範囲: 式の値が辺の両端になる所
        let range = |k: usize| {
            lines[k][free[k]].as_ref().map(|(a, b)| [0, 1].map(|j| div(sub(ends[free[k]][j].clone(), b.clone()), a.clone())))
        };
        let (Some(u), Some(v)) = (range(0), range(1)) else {
            let known = range(0).or_else(|| range(1));
            let curved = usize::from(lines[0][free[0]].is_some());
            if known.is_some_and(|r| self.folds(&parts[curved][free[curved]], &var, &r)) {
                return Err(format!("貼り方が 1 対 1 ではありません: {} は、違う {var} で同じ点に行きます。辺の点が 1 つずつ対応する式にしてください", shown[curved]));
            }
            return Err(format!("{} は {var} の 1 次式ではないので、まだ描けません。(1, t)・(1, −t)・(1, 1 − t) のような 1 次式で書いてください", shown[curved]));
        };
        let (forward, backward) = (self.eq(&u[0], &v[0]) && self.eq(&u[1], &v[1]), self.eq(&u[0], &v[1]) && self.eq(&u[1], &v[0]));
        if !forward && !backward {
            // 左の辺を端から端まで動かしたときの、右の点
            let (a, b) = lines[1][free[1]].clone().unwrap_or((Term::zero(), Term::zero()));
            for t in &u {
                let x = add(vec![mul(vec![a.clone(), t.clone()]), b.clone()]);
                let e = &ends[free[1]];
                if !self.eq(&x, &e[0]) && !self.eq(&x, &e[1]) && (less(&x, &e[0]) || less(&e[1], &x)) {
                    let mut p = vec![x.clone(); 2];
                    p[sides[1].axis] = ends[sides[1].axis][usize::from(sides[1].high)].clone();
                    return Err(format!("{var} = {} のとき、{} の点 {} は {set} の外です。辺の全部が、相手の辺の全部に行く式にしてください", term_text(t, false), shown[1], point_text(&p, false)));
                }
            }
            return Err(format!("{} と {} は、辺の一部にしか対応していません。辺の全部が、相手の辺の全部に行く式にしてください", shown[0], shown[1]));
        }
        if sides[0] == sides[1] {
            return Err(match forward {
                true => "どの点も自分自身と同じ点なので、何も貼り合わさりません".into(),
                false => format!("{}を自分自身と貼る同一視は、まだ描けません", sides[0].name()),
            });
        }
        Ok(Seam { from: sides[0], to: sides[1], flip: backward })
    }

    /// 変数の範囲の中で、式の値が行って戻るか（同じ値に 2 回なる）
    fn folds(&mut self, text: &str, var: &str, [a, b]: &[Term; 2]) -> bool {
        let (a, b) = (float(a), float(b));
        let v: Vec<f64> = (0..=128).filter_map(|k| self.at(text, var, &format!("{}", a + (b - a) * f64::from(k) / 128.0)).ok()).map(|t| float(&t)).collect();
        let up = v.windows(2).filter(|w| w[1] > w[0]).count();
        v.len() < 129 || (up != 0 && up != v.len() - 1)
    }

    fn seams(&mut self, items: &[[String; 2]], ends: &[[Term; 2]]) -> Result<Vec<Seam>, String> {
        let mut out: Vec<Seam> = Vec::new();
        for item in items {
            let s = self.seam(item, ends)?;
            // 同じ貼り方を 2 回書いたもの（左右を入れ替えたものも）
            if out.iter().any(|o| o.flip == s.flip && ((o.from, o.to) == (s.from, s.to) || (o.from, o.to) == (s.to, s.from))) {
                continue;
            }
            if let Some(twice) = [s.from, s.to].into_iter().find(|e| out.iter().any(|o| o.from == *e || o.to == *e)) {
                return Err(format!("{}を 2 回貼っています（3 枚の面が 1 本の辺に集まって、面にならない）。1 つの辺は、1 回だけ貼ってください", twice.name()));
            }
            out.push(s);
        }
        Ok(out)
    }
}

/// S^n・D^n の n
pub(super) fn size(row: &Row, text: &str, letter: char) -> Result<usize, String> {
    if row.params.contains_key(&letter.to_string()) || crate::expand::current_defs().get(&letter.to_string()).is_some() {
        return Err(format!("{letter} がこの図で定義されているので、{letter}^{text} を{}と読めません。{letter} の名前を変えてください", if letter == 'S' { "球面" } else { "球" }));
    }
    let n = row.number(text, &format!("{letter}^n の n"))?;
    match n {
        1.0 => Ok(1),
        2.0 => Ok(2),
        n if letter == 'S' => Err(format!("S^{n} は {} 次元の中の球面なので、描けません。描けるのは S^1（円周）と S^2（球面）です", n + 1.0)),
        n => Err(format!("D^{n} は、まだ描けません。描けるのは D^1（区間 [−1, 1]）と D^2（円板）です")),
    }
}

impl Glue {
    pub fn new(row: &Row, w: &Sewn) -> Result<Found, String> {
        let mut r = Reader { row, rough: false };
        let label = pretty(&w.text);
        let set = pretty(&w.set);
        let done = |kind, ends, rough| Ok(Found::Glue(Glue { label: label.clone(), set: set.clone(), kind, ends, rough }));
        let cube = |n: usize| vec![[whole_term(-1.0), Term::one()]; n];
        match (&w.left, &w.right) {
            (Left::Line, Right::Items(items)) => {
                let [item] = items.as_slice() else { return Err("ℝ の同一視は、1 組だけ描けます".into()) };
                let (shift, c) = r.line_map(item)?;
                if !shift {
                    return done(Kind::Fold(mul(vec![frac(1, 2), c]), true), Vec::new(), r.rough);
                }
                // ずらす幅の式: 変数に 0 を入れた、右 − 左
                let var = variable(row, &[&item[0], &item[1]])?.unwrap_or_default();
                let [a, b] = [&item[0], &item[1]].map(|t| with(t, &[(&var, "0")]));
                Ok(Found::Group(Written { text: w.text.clone(), factors: vec![Factor { left: vec!['ℝ'], right: Some(format!("(({b})-({a}))ℤ")) }] }))
            }
            (Left::Line, _) => Err(format!("ℝ の同一視は、x ∼ −x のように書いてください。左は、{READABLE}です")),
            (Left::Sphere(n), Right::Items(items)) => {
                let n = size(row, n, 'S')?;
                let [item] = items.as_slice() else { return Err("球面と円周の同一視は、p ∼ −p の 1 組だけ描けます".into()) };
                r.opposite(item, n + 1)?;
                done(Kind::Opposite(n), Vec::new(), false)
            }
            (Left::Sphere(n), _) => {
                size(row, n, 'S')?;
                Err(format!("{set} には縁がありません（どの点のまわりも、同じように続いています）。∂ を使うのは、D^2/∂D^2 のように縁のある集合です"))
            }
            (Left::Ball(n), right) => match (size(row, n, 'D')?, right) {
                (1, Right::Boundary) => done(Kind::Ring, cube(1), false),
                (2, Right::Boundary) => done(Kind::Collapse { disc: true }, cube(2), false),
                _ => Err(format!("{set} の同一視は、縁の全部を 1 点にする {set}/∂{set} だけ描けます")),
            },
            (Left::Box(list), right) => {
                let ends = r.ends(list)?;
                if let [e] = ends.as_slice() {
                    let both = |r: &Reader, a: &Term, b: &Term| (r.eq(a, &e[0]) && r.eq(b, &e[1])) || (r.eq(a, &e[1]) && r.eq(b, &e[0]));
                    let pair = match right {
                        Right::Boundary => return done(Kind::Ring, ends, r.rough),
                        Right::Points(p) => p.iter().map(|t| r.real(t, "1 点にする点")).collect::<Result<Vec<_>, _>>()?,
                        Right::Items(items) => {
                            let [item] = items.as_slice() else { return Err("区間の同一視は、1 組だけ描けます".into()) };
                            if variable(row, &[&item[0], &item[1]])?.is_some_and(|v| !row.params.contains_key(&v)) {
                                let (shift, c) = r.line_map(item)?;
                                if shift || !r.eq(&c, &add(vec![e[0].clone(), e[1].clone()])) {
                                    return Err(format!("{} ∼ {} は、区間 {set} の点を区間の外へ移します。描けるのは、真ん中で折り返す式と、両端 {} ∼ {} です", pretty(&item[0]), pretty(&item[1]), term_text(&e[0], false), term_text(&e[1], false)));
                                }
                                return done(Kind::Fold(mul(vec![frac(1, 2), c]), false), ends.clone(), r.rough);
                            }
                            vec![r.real(&item[0], "同じ点にする点")?, r.real(&item[1], "同じ点にする点")?]
                        }
                    };
                    return match pair.as_slice() {
                        [a, b] if both(&r, a, b) => done(Kind::Ring, ends.clone(), r.rough),
                        _ => {
                            let off: Vec<String> = pair.iter().filter(|p| !r.eq(p, &e[0]) && !r.eq(p, &e[1])).map(|p| term_text(p, false)).collect();
                            let why = if off.is_empty() { "両端の 2 点になっていません".into() } else { format!("{} は区間の端ではありません", off.join("・")) };
                            Err(format!("{set} で 1 点にできるのは、両端 {} と {} だけです。{why}", term_text(&e[0], false), term_text(&e[1], false)))
                        }
                    };
                }
                match right {
                    Right::Boundary => done(Kind::Collapse { disc: false }, ends, r.rough),
                    Right::Points(_) => Err(format!("{set} の点を 1 点にする商は、まだ描けません。縁の全部を 1 点にするなら {set}/∂({set})、辺どうしなら (0, t) ∼ (1, t) です")),
                    Right::Items(items) => {
                        let seams = r.seams(items, &ends)?;
                        done(Kind::Rect(seams), ends, r.rough)
                    }
                }
            }
        }
    }

    fn eq(&self, a: &Term, b: &Term) -> bool {
        equal(a, b, self.rough)
    }

    /// 座標の数
    pub fn dims(&self) -> usize {
        match self.kind {
            Kind::Ring | Kind::Fold(..) => 1,
            Kind::Opposite(n) => n + 1,
            _ => 2,
        }
    }

    /// 縁の点か（[`Kind::Collapse`]）
    fn on_edge(&self, p: &[Term]) -> bool {
        match self.kind {
            Kind::Collapse { disc: true } => self.eq(&square_sum(p), &Term::one()),
            _ => p.iter().zip(&self.ends).any(|(x, e)| self.eq(x, &e[0]) || self.eq(x, &e[1])),
        }
    }

    /// 左の集合に入っているか
    fn contains(&self, p: &[Term]) -> bool {
        match self.kind {
            Kind::Fold(_, true) => true,
            Kind::Opposite(_) => self.eq(&square_sum(p), &Term::one()),
            Kind::Collapse { disc: true } => less(&square_sum(p), &Term::one()) || self.on_edge(p),
            _ => p.iter().zip(&self.ends).all(|(x, e)| (less(&e[0], x) || self.eq(x, &e[0])) && (less(x, &e[1]) || self.eq(x, &e[1]))),
        }
    }

    /// 点の文 → 左の集合の点（小数で代えた数があれば、`rough` に入れる）
    pub fn point(&mut self, row: &Row, text: &str) -> Result<Vec<Term>, String> {
        let text = text.trim();
        let wrapped = split_args(text).is_some_and(|p| p.len() > 1).then(|| format!("({text})"));
        let (p, rough) = reals(row, wrapped.as_deref().unwrap_or(text), "類の点")?;
        self.rough |= rough;
        let n = self.dims();
        if p.len() != n {
            let sample = match (&self.kind, n) {
                (_, 1) => "1/4",
                (Kind::Opposite(2), _) => "(0, 3/5, 4/5)",
                (Kind::Opposite(_), _) => "(3/5, 4/5)",
                _ => "(0, 1/2)",
            };
            return Err(format!("{} の点は、{sample} のように{}で書いてください", self.set, if n == 1 { "数 1 つ".into() } else { format!("数 {n} つの組") }));
        }
        if !self.contains(&p) {
            let how = if matches!(self.kind, Kind::Opposite(_)) { "（座標の 2 乗の和が 1 の点を書いてください）" } else { "" };
            return Err(format!("{} は {} に入っていません{how}", point_text(&p, false), self.set));
        }
        Ok(p)
    }

    /// 貼る相手の点（辺 `from` の上の点から）
    fn across(&self, p: &[Term], from: Side, to: Side, flip: bool) -> Vec<Term> {
        let ([c, d], [c2, d2]) = (&self.ends[1 - from.axis], &self.ends[1 - to.axis]);
        let part = div(sub(p[1 - from.axis].clone(), c.clone()), sub(d.clone(), c.clone()));
        let part = if flip { sub(Term::one(), part) } else { part };
        let mut q = vec![Term::zero(); 2];
        q[to.axis] = self.ends[to.axis][usize::from(to.high)].clone();
        q[1 - to.axis] = add(vec![c2.clone(), mul(vec![part, sub(d2.clone(), c2.clone())])]);
        q
    }

    /// p と同じ類の点の全部（貼る相手を、増えなくなるまでたどる。角は 4 つまで）
    pub fn class(&self, p: &[Term]) -> Class {
        let same = |a: &[Term], b: &[Term]| a.iter().zip(b).all(|(x, y)| self.eq(x, y));
        let mut points = vec![p.to_vec()];
        let mut ring = false;
        match &self.kind {
            Kind::Ring => {
                let e = &self.ends[0];
                for k in [0, 1] {
                    if self.eq(&p[0], &e[k]) {
                        points.push(vec![e[1 - k].clone()]);
                    }
                }
            }
            Kind::Fold(m, _) => {
                let q = sub(mul(vec![Term::Num(Rat::from(Int::from(2))), m.clone()]), p[0].clone());
                if !self.eq(&q, &p[0]) {
                    points.push(vec![q]);
                }
            }
            Kind::Opposite(_) => points.push(p.iter().cloned().map(neg).collect()),
            Kind::Collapse { .. } => ring = self.on_edge(p),
            Kind::Rect(seams) => {
                let mut k = 0;
                while k < points.len() {
                    let from = points[k].clone();
                    for s in seams {
                        for (a, b) in [(s.from, s.to), (s.to, s.from)] {
                            if self.eq(&from[a.axis], &self.ends[a.axis][usize::from(a.high)]) {
                                let q = self.across(&from, a, b, s.flip);
                                if !points.iter().any(|o| same(o, &q)) {
                                    points.push(q);
                                }
                            }
                        }
                    }
                    k += 1;
                }
            }
        }
        Class { points, ring }
    }

    /// 2 つの点が同じ類か
    pub fn same(&self, p: &[Term], q: &[Term]) -> bool {
        let c = self.class(p);
        (c.ring && self.on_edge(q)) || c.points.iter().any(|o| o.iter().zip(q).all(|(a, b)| self.eq(a, b)))
    }

    /// 4 つの辺を一回りした文字列（下・右・上・左。貼る辺は同じ文字、縁は 1 回だけの文字）
    pub fn word(&self) -> Vec<(char, bool)> {
        let Kind::Rect(seams) = &self.kind else { return Vec::new() };
        [Side { axis: 1, high: false }, Side { axis: 0, high: true }, Side { axis: 1, high: true }, Side { axis: 0, high: false }]
            .into_iter()
            .enumerate()
            .map(|(k, side)| {
                // 上と左の辺は、座標の小さくなる向きに回る
                let back = k >= 2;
                match seams.iter().enumerate().find(|(_, s)| s.from == side || s.to == side) {
                    Some((j, s)) => (['a', 'b'][j.min(1)], back != (s.to == side && s.flip)),
                    None => (['w', 'x', 'y', 'z'][k], back),
                }
            })
            .collect()
    }

    /// 曲面なら、分類
    pub fn surface(&self) -> Option<Glued> {
        let word: Vec<(char, bool)> = match &self.kind {
            Kind::Rect(_) => self.word(),
            Kind::Opposite(2) => vec![('a', false), ('a', false)],
            Kind::Collapse { .. } => vec![('a', false), ('a', true)],
            _ => return None,
        };
        classify_with_boundary(&word).ok()
    }
}

fn equal(a: &Term, b: &Term, rough: bool) -> bool {
    let d = sub(a.clone(), b.clone());
    zero(&d) || (rough && float(&d).abs() < 1e-9 * (1.0 + float(a).abs()))
}

/// a < b（差の符号で見る。10⁻²⁰ だけ違う数も分かる）
fn less(a: &Term, b: &Term) -> bool {
    float(&sub(b.clone(), a.clone())) > 0.0
}

fn square_sum(p: &[Term]) -> Term {
    add(p.iter().map(|x| mul(vec![x.clone(), x.clone()])).collect())
}

/// 分類の名前（括弧の補足は外す）・χ・縁・向き
pub(super) fn surface_text(g: &Glued) -> String {
    let name = g.name();
    let name = match name.split_once('（') {
        Some((n, rest)) if rest.ends_with('）') => n.to_string(),
        _ => name.replace("（穴 1 個）", ""),
    };
    let name = if name == "球" { "球面".into() } else { name };
    let edge = if g.boundaries == 0 { "縁なし".into() } else { format!("縁 {} 本", g.boundaries) };
    format!("{name}。χ = {}・{edge}・向き付け{}", g.chi.to_string().replace('-', "−"), if g.orientable { "可能" } else { "不可" })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_read() {
        let left = |t: &str| read(t).map(|r| r.map(|s| s.left));
        let ends = |a: &str, b: &str| [a.to_string(), b.to_string()];
        assert_eq!(left("ℝ/(x∼-x)"), Some(Ok(Left::Line)));
        assert_eq!(left("[0,1]×[-1,1]/((0,t)∼(1,-t))"), Some(Ok(Left::Box(vec![ends("0", "1"), ends("-1", "1")]))));
        assert_eq!(left("(([0,1]^(2))/((0,v)∼(1,v)))"), Some(Ok(Left::Box(vec![ends("0", "1"); 2]))));
        assert_eq!(left("D^(2)/∂D^(2)"), Some(Ok(Left::Ball("2".into()))));
        assert_eq!(left("S^n/(p∼-p)"), Some(Ok(Left::Sphere("n".into()))));
        assert_eq!(left("[0,1]/⦃0,1⦄"), Some(Ok(Left::Box(vec![ends("0", "1")]))));
        for no in ["ℝ/ℤ", "ℝ^(2)/(ℤ×⦃0⦄)", "X∼N(0,1/2)", "f/g∼h", "D^(2)/x", "ℝ/⦃0⦄", "x∼y/2", "u/∂x"] {
            assert_eq!(left(no), None, "{no}");
        }
        for bad in ["[0,1]/∼", "ℝ/(∼)", "(0,1)×[0,1]/((0,t)∼(1,t))", "x/(a∼b)", "ℝ^(2)/((x,y)∼(-x,-y))"] {
            assert!(matches!(left(bad), Some(Err(_))), "{bad}");
        }
    }

    #[test]
    fn letters_are_replaced_by_numbers() {
        assert_eq!(with("1-t", &[("t", "2")]).replace(' ', ""), "1-(2)");
        assert_eq!(with("tan(t)+ pi t", &[("t", "-1")]).replace(' ', ""), "tan((-1))+pi(-1)");
        assert_eq!(names_in("2 a t"), vec![("a".into(), 2, 3), ("t".into(), 4, 5)]);
    }
}
