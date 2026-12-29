//! 共有する添字の行の文を読む: 点の集合・共有の積 $\bigotimes_\nu D_{I_\nu}(d_\nu)$・標準の基底 $e_j$ で書いた和。
//! どれも「自分の書き方でない」なら `Ok(None)`、書き方は合っているのに決まらないなら `Err`

use std::cell::RefCell;

use crate::eval::Params;
use crate::exact::num::Rat;
use crate::tensors::shared::{half_perimeter, outline, sides, Sparse, P2};
use crate::views::set_of_sets::{braced, matching, outside, split};
use crate::views::{Row, Settings};

/// 点 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pt {
    /// 式の文（`P`・`P_1`・`(0,1)`）
    pub text: String,
    pub at: P2,
}

impl Pt {
    pub fn shown(&self) -> String {
        named(&self.text)
    }
}

/// 名前か式の、画面に出す形
pub(super) fn named(text: &str) -> String {
    let t = text.trim();
    if let Some(n) = crate::views::set_of_sets::name_of(t) {
        return crate::expand::pretty_name(&n);
    }
    // 番号つきの名前 Z_(n)
    if let Some((h, sub)) = t.strip_suffix(')').and_then(|t| t.split_once("_(")).filter(|(h, s)| crate::views::set_of_sets::name_of(h).is_some() && s.chars().all(char::is_alphanumeric)) {
        return format!("{}_{sub}", named(h));
    }
    // 点の集合の共有 @ddir((P,Q)) (2) は D_{P,Q}(2)
    let mut out = String::new();
    let mut rest = t;
    while let Some(k) = rest.find("@ddir(") {
        let open = &rest[k + "@ddir".len()..];
        let Some(end) = matching(open) else { break };
        let set = open[1..end].trim();
        let set = set.strip_prefix('(').and_then(|s| s.strip_suffix(')')).unwrap_or(set);
        out += &format!("{}D_{{{set}}}", rest[..k].trim_end_matches(' '));
        rest = open[end + 1..].trim_start();
    }
    (out + rest).replace('*', "·").replace('-', "−")
}

/// 添字 1 つの共有 $D_I(d)$（`times` 個の積）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Share {
    pub points: Vec<Pt>,
    pub d: u64,
    pub d_text: String,
    pub times: u64,
    /// 添字の文字（積和の形で書いたとき）
    pub letter: Option<String>,
}

/// $e_j$ の積 1 種類: 係数・動く文字（名前, 範囲）・軸ごとの番号の式
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Mono {
    pub coef: Rat,
    pub loops: Vec<(String, i64, i64)>,
    pub places: Vec<String>,
}

/// $e_j$ で書いたテンソル
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Explicit {
    pub axes: usize,
    pub monos: Vec<Mono>,
}

pub(super) struct Sheet<'a> {
    pub lines: Vec<String>,
    pub params: &'a Params,
    /// 使った名前（変わったら計算し直す）
    pub used: RefCell<Vec<String>>,
    /// $w$・$\Delta$ の中で、値の決まっていない文字のまま読んでよいもの（座標と、∀・∃・Σ の文字）
    pub loose: RefCell<Vec<Loose>>,
}

/// 値の決まっていない文字
#[derive(Debug, Clone)]
pub(super) struct Loose {
    pub name: String,
    /// 1 以上の整数だけを動くか（共有する値の個数 $d$ に使ってよいか）
    pub counts: bool,
}

/// 名前の一部の字か
fn wordy(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '{' || c == '}'
}

/// 文の中の文字 `name` を `new` に（名前の一部は替えない）
pub(super) fn substitute(text: &str, name: &str, new: &str) -> String {
    let mut out = String::new();
    let mut at = 0;
    while let Some(k) = text[at..].find(name).map(|k| k + at) {
        let end = k + name.len();
        let whole = !text[..k].ends_with(|c: char| wordy(c) || c == '@') && !text[end..].starts_with(wordy) || text[..k].ends_with(|c: char| c.is_ascii_digit()) && !text[end..].starts_with(wordy);
        out += &text[at..k];
        out += if whole { new } else { name };
        at = end;
    }
    let out = out + &text[at..];
    // P_(3) は P_3、P_(2+1) も P_3
    let mut fixed = String::new();
    let mut rest = out.as_str();
    while let Some(k) = rest.find("_(") {
        let sub: String = rest[k + 2..].chars().take_while(|c| c.is_ascii_digit() || "+-".contains(*c)).collect();
        let number = (rest[k + 2 + sub.len()..].starts_with(')') && sub.starts_with(|c: char| c.is_ascii_digit())).then(|| total(&sub)).flatten();
        if let Some(v) = number {
            fixed += &format!("{}_{v}", &rest[..k]);
            rest = &rest[k + 3 + sub.len()..];
        } else {
            fixed += &rest[..k + 2];
            rest = &rest[k + 2..];
        }
    }
    fixed + rest
}

/// 整数の足し算・引き算 `2+1` の値（負になれば None）
fn total(t: &str) -> Option<i64> {
    let mut sum = 0i64;
    let mut from = 0;
    let ends = t.char_indices().skip(1).filter(|(_, c)| "+-".contains(*c)).map(|x| x.0).chain([t.len()]).collect::<Vec<_>>();
    for e in ends {
        sum = sum.checked_add(t[from..e].trim_start_matches('+').parse::<i64>().ok()?)?;
        from = e;
    }
    (sum >= 0).then_some(sum)
}

/// `名前(中身)` の全体なら、中身（括弧の前の空白はあってよい）
pub(super) fn command<'t>(text: &'t str, name: &str) -> Option<&'t str> {
    let rest = text.trim().strip_prefix(name)?.trim_start();
    (rest.starts_with('(') && matching(rest) == Some(rest.len() - 1)).then(|| rest[1..rest.len() - 1].trim())
}

/// 全体をくくる丸括弧を 1 つ外す（組は外さない）
fn unwrapped(text: &str) -> &str {
    crate::views::set_of_sets::bare(text)
}

/// 頭の `@名前(引数)` を、引数と残りに
fn operator<'t>(text: &'t str, name: &str) -> Option<(Vec<&'t str>, &'t str)> {
    let rest = text.trim_start().strip_prefix(name)?;
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    Some((split(&rest[1..end], |c| c == ',' || c == ';'), rest[end + 1..].trim()))
}

impl<'a> Sheet<'a> {
    pub fn new(lines: Vec<String>, params: &'a Params) -> Sheet<'a> {
        Sheet { lines, params, used: RefCell::new(Vec::new()), loose: RefCell::new(Vec::new()) }
    }

    /// 文に出る、値の決まっていない文字
    fn loose_in(&self, text: &str) -> Vec<Loose> {
        let loose = self.loose.borrow();
        if loose.is_empty() {
            return Vec::new();
        }
        let names = crate::generic::Scan::new(text).map_or(Vec::new(), |s| s.names());
        // 続けて書いた cA は、c と A
        let joined = |n: &str, l: &str| n.strip_prefix(l).is_some_and(|rest| self.right(rest).is_some());
        loose.iter().filter(|l| names.iter().any(|n| *n == l.name || joined(n, &l.name))).cloned().collect()
    }

    pub fn note(&self, name: &str) {
        let mut u = self.used.borrow_mut();
        if !u.iter().any(|n| n == name) {
            u.push(name.into());
        }
    }

    /// 文に出る名前の全部を、使ったと数える
    pub fn note_text(&self, text: &str) {
        for n in crate::generic::Scan::new(text).map_or(Vec::new(), |s| s.names()) {
            self.note(&n);
        }
    }

    fn row<T>(&self, f: impl FnOnce(&Row) -> T) -> T {
        let (space, settings) = (crate::equation::Space::standard(), Settings::default());
        f(&Row { source: "", params: self.params, space: &space, view: [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0], flat: true, coarse: false, draw: false, settings: &settings })
    }

    /// 数・点の文の値
    pub fn numbers(&self, text: &str, what: &str) -> Result<Vec<f64>, String> {
        self.note_text(text);
        self.row(|r| r.numbers(text, what))
    }

    /// 整数の式の値（文字 `vars` に値を入れる）
    pub fn integer(&self, text: &str, vars: &[(String, i64)], what: &str) -> Result<i64, String> {
        let t = vars.iter().fold(text.to_string(), |t, (n, v)| substitute(&t, n, &format!("({v})")));
        let v = match self.numbers(&t, what)?.as_slice() {
            [v] => *v,
            _ => return Err(format!("{what}は、数 1 つにしてください")),
        };
        if v.fract() != 0.0 || v.abs() > 9e15 {
            return Err(format!("{what}は、整数にしてください（今は {}）", crate::views::partition::short(v)));
        }
        Ok(v as i64)
    }

    /// 有理数の式の、丸めない値
    pub fn rational(&self, text: &str, what: &str) -> Result<Rat, String> {
        self.note_text(text);
        crate::exact::evaluate_term(text, self.params)
            .ok()
            .and_then(|t| t.0.as_rat().cloned())
            .ok_or_else(|| format!("{what} {} は、有理数に決まりません", named(text)))
    }

    /// 名前を決める行 `名前=…` の右辺（新しく打った行の集合 `I=(⦃P,Q⦄)` は、外の括弧を外す）
    pub fn right(&self, name: &str) -> Option<&str> {
        self.lines.iter().find_map(|l| {
            let (h, r) = l.split_once('=')?;
            (crate::views::set_of_sets::name_of(h)? == name && !r.starts_with('=')).then(|| if unwrapped(r).starts_with('⦃') { unwrapped(r) } else { r.trim() })
        })
    }

    /// 利用者が、この名前の関数・数列・値を決めているか（`w(x)=…`・`D_(n)=…`・`w=…`）。引数がもう決めた名前の `w(Y)=3/2` は、定義でなく主張
    pub fn owns(&self, head: &str) -> bool {
        self.lines.iter().any(|l| {
            l.trim_start().strip_prefix(head).is_some_and(|r| {
                let r = r.trim_start();
                let letters = |t: &str| split(t, |c| c == ',').iter().all(|v| crate::views::set_of_sets::name_of(v).is_some_and(|n| self.right(&n).is_none()));
                r.starts_with('=') || matching(r).filter(|_| r.starts_with('(')).is_some_and(|e| letters(&r[1..e]) && r[e + 1..].trim_start().starts_with('='))
            })
        })
    }

    /// テンソルを決めた名前だけの文か
    pub fn tensor_name(&self, text: &str) -> bool {
        crate::views::set_of_sets::name_of(text).filter(|n| !self.params.contains_key(n)).and_then(|n| self.right(&n)).is_some_and(|r| tensorish(r) && crate::views::set_of_sets::name_of(r).is_none())
    }

    /// 点 1 つか（成分が 2 つ以上の組）
    fn point(&self, text: &str) -> Result<Option<Pt>, String> {
        let text = substitute(text, "\u{0}", "");
        let loose = self.loose_in(&text);
        if !loose.is_empty() {
            // 文字に数を入れてみて、平面の点になる式か（位置は決まらない）
            let tried = loose.iter().enumerate().fold(text.clone(), |t, (k, l)| substitute(&t, &l.name, &format!("(0.{}7)", k + 3)));
            return match self.numbers(&tried, "点") {
                Ok(v) if v.len() == 2 => Ok(Some(Pt { text, at: [f64::NAN; 2] })),
                _ => Ok(None),
            };
        }
        let Ok(v) = self.numbers(&text, "点") else { return Ok(None) };
        match v.as_slice() {
            [_] | [] => Ok(None),
            [x, y] => Ok(Some(Pt { text, at: [*x, *y] })),
            _ => Err(format!("{} は平面の点ではありません（成分が {} 個）。添字を共有する点は、平面の点にしてください", named(&text), v.len())),
        }
    }

    /// 有限個の点の集合 `(P,Q,R)`・`⦃P,Q⦄`・`I`・`⦃P_1,…,P_4⦄`
    pub fn points(&self, text: &str) -> Result<Option<Vec<Pt>>, String> {
        let t = text.trim();
        // I∪J・I∩J・I∖J（全体が括弧の中のこともある）
        let inside = unwrapped(t);
        if let Some(&(k, c)) = outside(inside, |c| "∪∩∖".contains(c)).last() {
            let (Some(a), Some(b)) = (self.points(&inside[..k])?, self.points(&inside[k + c.len_utf8()..])?) else { return Ok(None) };
            if a.iter().chain(&b).any(|p| p.at[0].is_nan()) {
                return Ok(None);
            }
            let within = |p: &Pt, v: &[Pt]| v.iter().any(|q| q.at == p.at);
            return Ok(Some(match c {
                '∪' => a.iter().cloned().chain(b.iter().filter(|p| !within(p, &a)).cloned()).collect(),
                '∩' => a.iter().filter(|p| within(p, &b)).cloned().collect(),
                _ => a.iter().filter(|p| !within(p, &b)).cloned().collect(),
            }));
        }
        if let Some(n) = crate::views::set_of_sets::name_of(t) {
            if let Some(r) = self.right(&n).filter(|r| braced(r).is_some()) {
                let found = self.points(r)?;
                if found.is_some() {
                    self.note(&n);
                }
                return Ok(found);
            }
            return Ok(self.point(t)?.map(|p| vec![p]));
        }
        let inner = match braced(t) {
            Some(i) => i,
            None if t.starts_with('(') && matching(t) == Some(t.len() - 1) => t[1..t.len() - 1].trim(),
            None => return Ok(self.point(t)?.map(|p| vec![p])),
        };
        let parts = split(inner, |c| c == ',');
        if parts.len() == 1 {
            return self.points(inner);
        }
        let mut out: Vec<Pt> = Vec::new();
        for (k, part) in parts.iter().enumerate() {
            let list: Vec<String> = if matches!(*part, "…" | "@dots" | "...") {
                let end = |k: Option<usize>| {
                    let (h, d) = parts.get(k?)?.split_once('_')?;
                    Some((h.to_string(), d.trim_matches(['(', ')']).parse::<i64>().ok()?))
                };
                let (Some((a, lo)), Some((b, hi))) = (end(k.checked_sub(1)), end(Some(k + 1))) else { return Ok(None) };
                if a != b {
                    return Ok(None);
                }
                (lo + 1..hi).map(|j| format!("{a}_{j}")).collect()
            } else {
                vec![part.to_string()]
            };
            for p in list {
                match self.point(&p)? {
                    Some(p) if out.iter().any(|q| q.text == p.text) => {}
                    Some(p) => out.push(p),
                    // (0, 0) は、点 1 つ
                    None => return Ok(self.point(t)?.map(|p| vec![p])),
                }
            }
        }
        Ok((!out.is_empty()).then_some(out))
    }

    fn size(&self, text: &str) -> Result<u64, String> {
        let loose = self.loose_in(text);
        if !loose.is_empty() {
            if let Some(l) = loose.iter().find(|l| !l.counts) {
                return Err(format!("共有する値の個数 d は、1 以上の整数にしてください（{} は、1 以上の整数だけを動く文字ではありません）", l.name));
            }
            // 文字のまま（w の式にだけ使う）。3 を入れて、整数の式かを見る
            let tried: Vec<(String, i64)> = loose.iter().map(|l| (l.name.clone(), 3)).collect();
            self.integer(text, &tried, "共有する値の個数 d ")?;
            return Ok(1);
        }
        let v = self.integer(text, &[], "共有する値の個数 d ")?;
        if v < 1 {
            return Err(format!("共有する値の個数 d は、1 以上の整数にしてください（今は {v}）"));
        }
        Ok(v as u64)
    }

    fn share(&self, points: Vec<Pt>, d: &str) -> Result<Share, String> {
        Ok(Share { points, d: self.size(d)?, d_text: d.trim().into(), times: 1, letter: None })
    }

    /// 共有の積
    pub fn product(&self, text: &str) -> Result<Option<Vec<Share>>, String> {
        self.product_in(text, 0)
    }

    /// 点の集合を番号にした $\bigotimes_{x\in I}T_x$ の、点ごとの因子（この形でなければ None）
    fn over_points(&self, t: &str) -> Result<Option<Vec<String>>, String> {
        let Some((args, body)) = operator(t, "@bigotimes") else { return Ok(None) };
        let [x, cond] = args[..] else { return Ok(None) };
        let Some(set) = cond.split_once('∈').filter(|(l, _)| l.trim() == x.trim()).map(|c| c.1) else { return Ok(None) };
        let points = self.points(set)?.ok_or_else(|| format!("⨂ の下の {} が、平面の点の集合に決まりません", named(set)))?;
        Ok(Some(points.iter().map(|p| substitute(body, x.trim(), &p.text)).collect()))
    }

    fn product_in(&self, text: &str, depth: usize) -> Result<Option<Vec<Share>>, String> {
        if depth > 32 {
            return Err("テンソルの決め方が、自分自身を使っています".into());
        }
        let t = unwrapped(text);
        if let Some(parts) = self.over_points(t)? {
            let mut out = Vec::new();
            for p in parts {
                match self.product_in(&p, depth + 1)? {
                    Some(v) => out.extend(v),
                    None => return Ok(None),
                }
            }
            return Ok(Some(out));
        }
        if let Some((args, body)) = operator(t, "@bigotimes") {
            let [k, lo, hi] = args[..] else { return Ok(None) };
            let (lo, hi) = (self.integer(lo, &[], "⨂ の番号の端")?, self.integer(hi, &[], "⨂ の番号の端")?);
            let mut out = Vec::new();
            for j in lo..=hi {
                match self.product_in(&substitute(body, k, &j.to_string()), depth + 1)? {
                    Some(v) => out.extend(v),
                    None => return Ok(None),
                }
            }
            return Ok((!out.is_empty()).then_some(out));
        }
        let factors = split(t, |c| c == '⊗');
        if factors.len() > 1 {
            let mut out = Vec::new();
            let mut odd = None;
            for f in &factors {
                match self.product_in(f, depth + 1)? {
                    Some(v) => out.extend(v),
                    None => odd = Some(*f),
                }
            }
            return match odd {
                None => Ok(Some(out)),
                Some(_) if out.is_empty() => Ok(None),
                Some(f) => Err(format!("⊗ の中の {} は、添字の共有 D_I(d) ではありません", named(f))),
            };
        }
        // (…)^{⊗m}
        if let Some((base, m)) = power(t) {
            let Some(mut v) = self.product_in(base, depth + 1)? else { return Ok(None) };
            let m = self.integer(m, &[], "⊗ の冪")?;
            if m < 1 {
                return Err("⊗ の冪は、1 以上の整数にしてください".into());
            }
            v.iter_mut().for_each(|s| s.times *= m as u64);
            return Ok(Some(v));
        }
        if let Some(inner) = command(t, "{share}").filter(|_| !self.owns("{share}")) {
            let args = split(inner, |c| c == ',');
            if args.first().is_some_and(|a| a.starts_with("@sum")) {
                return self.multilinear(&args).map(Some);
            }
            let [set, d] = args[..] else { return Err("share は、点の集合と値の個数の 2 つを書いてください: share({P, Q, R}, 2)".into()) };
            let points = self.points(set)?.ok_or_else(|| format!("{} が点の集合に決まりません。P=(0,0) のように決めた平面の点を {{P, Q, R}} と並べてください", named(set)))?;
            return Ok(Some(vec![self.share(points, d)?]));
        }
        if let Some((set, d)) = script(t, "@ddir(").filter(|_| !self.owns("D_")) {
            // 点を 1 つだけ書いた D_P f・D_(1,0) f は、方向微分のまま
            let Some(points) = self.points(set)?.filter(|p| p.len() > 1) else { return Ok(None) };
            return Ok(Some(vec![self.share(points, d)?]));
        }
        if let Some((set, d)) = script(t, "D_(").filter(|_| !self.owns("D_") && !self.owns("D")) {
            // 点 1 つの集合 D_{\{P\}} は、小数部分の形で届く
            if let Some(p) = command(set, "@fracpart") {
                return match self.points(p)? {
                    Some(points) => Ok(Some(vec![self.share(points, d)?])),
                    None => Ok(None),
                };
            }
            let own = set.contains(['∪', '∩', '∖']) || crate::views::set_of_sets::name_of(set).and_then(|n| self.right(&n).map(str::to_string)).is_some_and(|r| braced(&r).is_some());
            let Some(points) = (if own { self.points(set)? } else { None }) else { return Ok(None) };
            return Ok(Some(vec![self.share(points, d)?]));
        }
        if let Some(n) = crate::views::set_of_sets::name_of(t).filter(|n| !self.params.contains_key(n)) {
            if let Some(r) = self.right(&n).map(str::to_string).filter(|r| tensorish(r)) {
                let found = self.product_in(&r, depth + 1)?;
                if found.is_some() {
                    self.note(&n);
                }
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// 積和の形 $\sum_{i,j,k}a_{ij}b_{jk}c_{ki}$ と、因子を置く点・値の個数
    fn multilinear(&self, args: &[&str]) -> Result<Vec<Share>, String> {
        let bad = || "積和の形は share(Σ_{i,j,k} a_{ij}b_{jk}c_{ki}, (P, Q, R), 2) のように、式・因子を置く点・値の個数を書いてください".to_string();
        let mut body = args[0];
        // (文字, 値の個数の式)
        let mut letters: Vec<(String, Option<String>)> = Vec::new();
        loop {
            if let Some((v, rest)) = operator(body, "@sumset") {
                let head = v.first().ok_or_else(bad)?;
                let inner = head.trim().trim_start_matches('(').trim_end_matches(')');
                letters.extend(split(inner, |c| c == ',').into_iter().map(|l| (l.to_string(), None)));
                body = rest;
            } else if let Some((v, rest)) = operator(body, "@sum") {
                let [l, lo, hi] = v[..] else { return Err(bad()) };
                letters.push((l.into(), Some(format!("({hi})-({lo})+1"))));
                body = rest;
            } else {
                break;
            }
        }
        // 因子 a_(ij)
        let mut factors: Vec<(String, String)> = Vec::new();
        let mut rest = unwrapped(body);
        while !rest.is_empty() {
            rest = rest.trim_start_matches(['*', ' ', '·']);
            let Some(k) = rest.find("_(") else { return Err(bad()) };
            let end = matching(&rest[k + 1..]).ok_or_else(bad)? + k + 1;
            let name = rest[..k].trim();
            if !name.chars().all(|c| c.is_alphanumeric() || "{}".contains(c)) || name.is_empty() {
                return Err(bad());
            }
            factors.push((name.into(), rest[k + 2..end].into()));
            rest = rest[end + 1..].trim();
        }
        let points = self.points(args.get(1).ok_or_else(bad)?)?.ok_or_else(bad)?;
        if points.len() != factors.len() {
            return Err(format!("因子が {} 個なので、点も {0} 個にしてください（今は {} 個）", factors.len(), points.len()));
        }
        let sizes: Vec<String> = match args.get(2) {
            Some(d) => split(d.trim().strip_prefix('(').and_then(|d| d.strip_suffix(')')).unwrap_or(d), |c| c == ',').into_iter().map(String::from).collect(),
            None if letters.iter().all(|l| l.1.is_some()) => Vec::new(),
            None => return Err("添字の値の個数 d を、3 つ目に書いてください".into()),
        };
        if sizes.len() > 1 && sizes.len() != letters.len() {
            return Err(format!("添字が {} 個なので、値の個数も {0} 個にしてください（1 つだけ書けば、全部同じ）", letters.len()));
        }
        // 添字に使っている文字（続けて書いた ij は i と j）
        let uses = |sub: &str, l: &str| sub.split(|c: char| !wordy(c)).any(|w| w == l || l.chars().count() == 1 && w.chars().all(char::is_alphabetic) && w.contains(l));
        let mut out = Vec::new();
        for (k, (l, own)) in letters.iter().enumerate() {
            let on: Vec<Pt> = factors.iter().zip(&points).filter(|(f, _)| uses(&f.1, l)).map(|(_, p)| p.clone()).collect();
            if on.is_empty() {
                return Err(format!("添字 {l} を使う因子がありません"));
            }
            let d = sizes.get(k).or(sizes.first().filter(|_| sizes.len() == 1)).cloned().or(own.clone()).ok_or_else(bad)?;
            let mut s = self.share(on, &d)?;
            s.letter = Some(l.clone());
            out.push(s);
        }
        Ok(out)
    }

    /// $e_j$ で書いた和（名前は決めた行の右辺）
    pub fn explicit(&self, text: &str) -> Result<Option<Explicit>, String> {
        self.explicit_in(text, 0)
    }

    fn explicit_in(&self, text: &str, depth: usize) -> Result<Option<Explicit>, String> {
        if depth > 32 {
            return Err("テンソルの決め方が、自分自身を使っています".into());
        }
        let t = unwrapped(text);
        let signs = outside(t, |c| "+-−".contains(c));
        // 項に分ける（頭の符号は、項の符号）
        let mut terms: Vec<(bool, &str)> = Vec::new();
        let (mut from, mut minus) = (0, false);
        for (k, c) in signs {
            if !t[from..k].trim().is_empty() {
                terms.push((minus, t[from..k].trim()));
                minus = false;
            }
            minus ^= c != '+';
            from = k + c.len_utf8();
        }
        terms.push((minus, t[from..].trim()));
        if terms.len() > 1 || terms[0].0 {
            let mut out: Option<Explicit> = None;
            for (minus, term) in terms {
                let Some(mut e) = self.explicit_in(term, depth + 1)? else { return Ok(None) };
                if minus {
                    e.monos.iter_mut().for_each(|m| m.coef = -m.coef.clone());
                }
                match &mut out {
                    None => out = Some(e),
                    Some(o) if o.axes == e.axes => o.monos.extend(e.monos),
                    Some(o) => return Err(format!("因子の数の違うテンソルは足せません（{} 個と {} 個）", o.axes, e.axes)),
                }
            }
            return Ok(out);
        }
        if let Some((args, body)) = operator(t, "@sum") {
            let [k, lo, hi] = args[..] else { return Ok(None) };
            let Some(mut e) = self.explicit_in(body, depth + 1)? else { return Ok(None) };
            let range = (self.integer(lo, &[], "Σ の番号の端")?, self.integer(hi, &[], "Σ の番号の端")?);
            e.monos.iter_mut().for_each(|m| m.loops.insert(0, (k.trim().to_string(), range.0, range.1)));
            return Ok(Some(e));
        }
        let listed = match self.over_points(t)? {
            Some(parts) => Some(parts),
            None => match operator(t, "@bigotimes") {
                Some((args, body)) if args.len() == 3 => {
                    let (lo, hi) = (self.integer(args[1], &[], "⨂ の番号の端")?, self.integer(args[2], &[], "⨂ の番号の端")?);
                    Some((lo..=hi).map(|j| substitute(body, args[0], &j.to_string())).collect())
                }
                _ => None,
            },
        };
        let factors: Vec<&str> = match &listed {
            Some(parts) => parts.iter().map(String::as_str).collect(),
            None => split(t, |c| c == '⊗'),
        };
        if factors.len() > 1 || listed.as_ref().is_some_and(|l| l.len() == 1) {
            let mut out = Explicit { axes: 0, monos: vec![Mono { coef: Rat::ONE, loops: Vec::new(), places: Vec::new() }] };
            for f in factors {
                let Some(e) = self.explicit_in(f, depth + 1)? else { return Ok(None) };
                out.axes += e.axes;
                out.monos = out
                    .monos
                    .iter()
                    .flat_map(|a| {
                        e.monos.iter().map(|b| Mono { coef: &a.coef * &b.coef, loops: a.loops.iter().chain(&b.loops).cloned().collect(), places: a.places.iter().chain(&b.places).cloned().collect() })
                    })
                    .collect();
            }
            return Ok(Some(out));
        }
        // 係数 × e_j・係数 × (…)・係数 × 名前
        let unit = t.rfind("e_").filter(|k| t[..*k].matches('(').count() == t[..*k].matches(')').count()).filter(|k| !t[..*k].ends_with(|c: char| c.is_alphabetic() || c == '{' || c == '@' || c == '_'));
        if let Some(k) = unit {
            let sub = t[k + 2..].trim();
            let index = if sub.starts_with('(') && matching(sub) == Some(sub.len() - 1) { &sub[1..sub.len() - 1] } else { sub };
            if index.is_empty() || sub.starts_with('(') && matching(sub) != Some(sub.len() - 1) || !sub.starts_with('(') && !sub.chars().all(char::is_alphanumeric) {
                return Ok(None);
            }
            return Ok(Some(Explicit { axes: 1, monos: vec![Mono { coef: self.coefficient(&t[..k])?, loops: Vec::new(), places: vec![index.trim().into()] }] }));
        }
        if let Some(open) = last_group(t).filter(|k| *k > 0 && t[*k..].contains("e_")) {
            let Some(mut e) = self.explicit_in(&t[open..], depth + 1)? else { return Ok(None) };
            let c = self.coefficient(&t[..open])?;
            e.monos.iter_mut().for_each(|m| m.coef *= &c);
            return Ok(Some(e));
        }
        if let Some(n) = crate::views::set_of_sets::name_of(t).filter(|n| !self.params.contains_key(n)) {
            if let Some(r) = self.right(&n).map(str::to_string).filter(|r| r.contains("e_") || crate::views::set_of_sets::name_of(r).is_some()) {
                let found = self.explicit_in(&r, depth + 1)?;
                if found.is_some() {
                    self.note(&n);
                }
                return Ok(found);
            }
        }
        Ok(None)
    }

    /// 式の頭の係数（空なら 1）
    pub fn coefficient(&self, text: &str) -> Result<Rat, String> {
        let t = text.trim().trim_end_matches(['*', '·']).trim();
        if t.is_empty() { Ok(Rat::ONE) } else { self.rational(t, "係数") }
    }

    /// 成分（添字は 0 始まり）。時間切れなら None
    pub fn components(&self, e: &Explicit, stop: &dyn Fn() -> bool) -> Result<Option<Sparse>, String> {
        let mut out = Sparse { shape: vec![0; e.axes], entries: Default::default() };
        for m in &e.monos {
            if m.loops.iter().any(|l| l.1 > l.2) {
                continue;
            }
            let mut at: Vec<(String, i64)> = m.loops.iter().map(|l| (l.0.clone(), l.1)).collect();
            loop {
                if stop() {
                    return Ok(None);
                }
                let place = |p: &String| -> Result<usize, String> {
                    let v = match at.iter().rev().find(|(n, _)| n == p) {
                        Some((_, v)) => *v,
                        None => match p.parse::<i64>() {
                            Ok(v) => v,
                            Err(_) => self.integer(p, &at, "e の番号")?,
                        },
                    };
                    if v < 1 { Err(format!("e_{v} はありません（番号は 1 から）")) } else { Ok(v as usize - 1) }
                };
                out.put(m.places.iter().map(place).collect::<Result<_, _>>()?, &m.coef);
                let Some(k) = (0..at.len()).rev().find(|k| at[*k].1 < m.loops[*k].2) else { break };
                at[k].1 += 1;
                (k + 1..at.len()).for_each(|j| at[j].1 = m.loops[j].1);
            }
        }
        Ok(Some(out))
    }
}

impl Mono {
    /// 動く文字ごとの、使っている軸の番号と値の個数。`j+1` のような番号があれば None（共有の形でない）
    pub fn shares(&self) -> Option<Vec<(Vec<usize>, u64)>> {
        let plain = |p: &String| p.parse::<i64>().is_ok() || self.loops.iter().any(|l| l.0 == *p);
        self.places.iter().all(plain).then(|| {
            self.loops
                .iter()
                .map(|(n, lo, hi)| ((0..self.places.len()).filter(|k| self.places[*k] == *n).collect(), (hi - lo + 1).max(0) as u64))
                .collect()
        })
    }

    /// 1 つも値が無い和か
    pub fn empty(&self) -> bool {
        self.loops.iter().any(|l| l.1 > l.2)
    }
}

/// 終わりが共有 1 つ（$D_I(d)$・$\operatorname{share}(I,d)$）なら、その始まり
pub(super) fn share_start(t: &str) -> Option<usize> {
    let t = t.trim_end();
    ["@ddir(", "D_(", "{share}"].iter().flat_map(|h| t.match_indices(h).map(|x| x.0)).find(|k| {
        let own = &t[*k..];
        !t[..*k].ends_with(|c: char| c.is_alphanumeric() || c == '_') && (script(own, "@ddir(").is_some() || script(own, "D_(").is_some() || command(own, "{share}").is_some())
    })
}

/// `X^{⊗n}` の X と n
pub(super) fn power(t: &str) -> Option<(&str, &str)> {
    let k = t.rfind("^(⊗")?;
    let rest = &t[k + 1..];
    let base = t[..k].trim();
    let shared = share_start(base) == Some(0);
    let whole = matching(rest) == Some(rest.len() - 1) && (shared || outside(base, |c| "+-*⊗ ".contains(c)).is_empty());
    // 係数が付いた 2X^{⊗n} は、ここでは読まない
    let single = shared || base.starts_with('(') && matching(base) == Some(base.len() - 1) || crate::views::set_of_sets::name_of(base).is_some();
    (whole && single).then(|| (base, rest[1 + '⊗'.len_utf8()..rest.len() - 1].trim()))
}

/// `頭 集合)(値)` を、集合と値に
fn script<'t>(t: &'t str, head: &str) -> Option<(&'t str, &'t str)> {
    let rest = t.strip_prefix(head)?;
    let open = &t[head.len() - 1..];
    let end = matching(open)?;
    let after = open[end + 1..].trim();
    (after.starts_with('(') && matching(after) == Some(after.len() - 1)).then(|| (rest[..end - 1].trim(), after[1..after.len() - 1].trim()))
}

/// 終わりの丸括弧のかたまりの始まり
pub(super) fn last_group(t: &str) -> Option<usize> {
    t.ends_with(')').then(|| t.char_indices().filter(|(_, c)| *c == '(').map(|(k, _)| k).find(|k| matching(&t[*k..]) == Some(t.len() - k - 1)))?
}

/// テンソルの式に見える右辺か（字だけで）
pub(super) fn tensorish(r: &str) -> bool {
    r.contains('⊗') || r.contains("{share}") || r.contains("@ddir(") || r.contains("D_(") || crate::views::set_of_sets::name_of(r).is_some()
}

/// 2 点の距離の式の文（式で書いた点 `Q+(1,0)` は括弧に入れる）
pub(super) fn distance(a: &Pt, b: &Pt) -> String {
    let own = |p: &Pt| if outside(&p.text, |c| "+-−".contains(c)).is_empty() { p.text.clone() } else { format!("({})", p.text) };
    format!("abs({}-{})", own(a), own(b))
}

/// 位置の決まらない点が入っていれば、周の式に直せるのは 3 点まで
pub(super) fn expressible(points: &[Pt]) -> Result<(), String> {
    match points.iter().find(|p| p.at[0].is_nan()) {
        Some(p) if points.len() > 3 => Err(format!("点 {} の位置が決まっていないので、4 点以上では凸包の辺が決まりません（3 点までなら、位置の決まらない点も使えます）", p.shown())),
        _ => Ok(()),
    }
}

/// $\Delta(I)$ の式の文
pub(super) fn delta(points: &[Pt]) -> String {
    let gap = distance;
    match points {
        [] | [_] => "0".into(),
        [a, b] => gap(a, b),
        // 3 点は、どう並んでいても 3 辺の和の半分
        [a, b, c] => format!("(({}+{}+{})/(2))", gap(a, b), gap(b, c), gap(c, a)),
        v => {
            let at: Vec<P2> = v.iter().map(|p| p.at).collect();
            let (sides, half) = sides(&outline(&at));
            if sides.is_empty() {
                return "0".into();
            }
            let sum = sides.iter().map(|[i, j]| gap(&v[*i], &v[*j])).collect::<Vec<_>>().join("+");
            if half { format!("(({sum})/(2))") } else { sum }
        }
    }
}

impl Share {
    /// この共有の長さの式の文
    pub fn cost(&self) -> String {
        if self.points.len() < 2 {
            return "0".into();
        }
        let times = if self.times == 1 { String::new() } else { format!("{}*", self.times) };
        format!("{times}{}* @logbase(2)({})", delta(&self.points), self.d_text)
    }

    pub fn value(&self) -> f64 {
        half_perimeter(&self.at()) * (self.d as f64).log2() * self.times as f64
    }

    pub fn at(&self) -> Vec<P2> {
        self.points.iter().map(|p| p.at).collect()
    }
}

/// $w(Y)$ の式の文
pub(super) fn weight(shares: &[Share]) -> String {
    let parts: Vec<String> = shares.iter().map(Share::cost).filter(|t| t != "0").collect();
    if parts.is_empty() { "0".into() } else { parts.join("+") }
}
