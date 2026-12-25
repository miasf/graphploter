//! 空間の言葉のうち、値が数・行列・ふつうの集合になるものを、その文に書き直す（文書 37 の LN5）。書き直した後は、今までの道が計算して描く。
//!
//! | 書き方 | 書き直した文 |
//! |---|---|
//! | `@dim (U∩W)` | `1` |
//! | `{repr}(T,B,C)`・`@class(T,B)`（B が基底のとき） | `⟦…⟧`（元なら座標の組） |
//! | `{Lambda}^(2)A` | `⟦…⟧`（小行列式の行列） |
//! | `@det T`・`@rank T`（T は写像） | `@det ⟦…⟧` |
//! | 定義の行 `U=@ker T` | `U=@span(…)`・`U=⦃(x,y,z)∣…⦄` |

use fieldnum::elimination::Grid;
use fieldnum::multilinear::Rat;
use fieldnum::subspace::coordinates;

use super::element::Reader;
use super::read::{big, numbers, unwrapped};
use super::{definition, maps, named_text, plain, say, shown_name, tidy, words, worded_space, Def, Field, Kind, Space, World};
use crate::views::{matching, split_args, written};

/// 分数の文（計算エンジンの文。式の中でも 1 つの値に読める形）
pub(super) fn fraction(r: &Rat) -> String {
    let body = if r.d == 1 { format!("{}", r.n) } else { format!("{}/{}", r.n, r.d) };
    if r.n < 0 || r.d != 1 { format!("({body})") } else { body }
}

pub(super) fn matrix_text(g: &Grid<Rat>) -> String {
    if g.rows * g.cols == 1 {
        return fraction(&g.a[0]);
    }
    let row = |i: usize| g.row(i).iter().map(fraction).collect::<Vec<_>>().join(",");
    format!("⟦{}⟧", (0..g.rows).map(row).collect::<Vec<_>>().join(";"))
}

/// 複素数の文 `(1-2i)`
fn complex_text((a, b): &(Rat, Rat)) -> String {
    let i = |b: &Rat| match (b.n, b.d) { (1, 1) => "i".to_string(), (-1, 1) => "-i".into(), (n, 1) => format!("{n}i"), (n, d) => format!("{n}i/{d}") };
    match (a.is_zero(), b.is_zero()) {
        (_, true) => fraction(a),
        (true, false) => format!("({})", i(b)),
        (false, false) => format!("({}{}{})", fraction(a), if b.n > 0 { "+" } else { "" }, i(b)),
    }
}

fn complex_matrix(g: &Grid<(Rat, Rat)>) -> String {
    if g.rows * g.cols == 1 {
        return complex_text(&g.a[0]);
    }
    let row = |i: usize| g.row(i).iter().map(complex_text).collect::<Vec<_>>().join(",");
    format!("⟦{}⟧", (0..g.rows).map(row).collect::<Vec<_>>().join(";"))
}

/// 複素の座標の並び（実部・虚部の順）を、$v,iv$ の組の並びに
fn doubled(b: &[Vec<Rat>]) -> Vec<Vec<Rat>> {
    b.iter().flat_map(|v| [v.clone(), super::turned(v)]).collect()
}

/// 標準の基底での行列の文。始域・終域が部分空間・商の写像には、標準の基底が無い
fn standard_matrix(o: &super::read::Operator, name: &str) -> Result<String, String> {
    if !o.free() {
        return Err(format!("{} は、始域か終域が部分空間・商の写像なので、決まった基底がありません。[{0}]_{{C ← B}} のように基底を書いてください", plain(name)));
    }
    Ok(o.linear.complex_entries().map_or_else(|| matrix_text(&o.linear.matrix), |g| complex_matrix(&g)))
}

fn tuple_text(v: &[Rat]) -> String {
    let t: Vec<String> = v.iter().map(fraction).collect();
    if t.len() == 1 { t[0].clone() } else { format!("({})", t.join(",")) }
}

/// 平面・空間の部分空間（平行移動つき）を、条件で書いた集合の文に
///
/// `loose`: スライダーがあるときは、0・1 の係数も書く（動かしている間、式の形が変わらないように）
fn set_text(s: &Space, loose: bool) -> Option<String> {
    let n = if let (Kind::Tuple(n @ 2..=3), None, None) = (&s.kind, s.field.0, &s.over) { *n } else { return None };
    let names = &["x", "y", "z"][..n];
    let eqs = s.span.annihilator(&s.field)?.basis;
    if eqs.is_empty() {
        return Some(format!("ℝ^({n})"));
    }
    let conds: Vec<String> = eqs
        .iter()
        .map(|w| {
            let left: Vec<String> = w.iter().zip(names).filter(|(c, _)| loose || !c.is_zero()).map(|(c, x)| if *c == Rat::ONE && !loose { x.to_string() } else { format!("{}{x}", fraction(c)) }).collect();
            let right = s.shift.as_ref().and_then(|v| fieldnum::subspace::apply(&s.field, &Grid::new(1, n, w.clone()), v)).map_or(Rat::ZERO, |v| v[0]);
            format!("({}={})", left.join("+"), fraction(&right))
        })
        .collect();
    Some(format!("⦃({})∣{}⦄", names.join(","), conds.join("∧")))
}

/// 平面・空間の部分空間を `@span(…)` の文に
fn span_text(s: &Space) -> Option<String> {
    let n = if let (Kind::Tuple(n @ 2..=3), None, true) = (&s.kind, s.field.0, s.plain()) { *n } else { return None };
    let v: Vec<String> = if s.span.basis.is_empty() { vec![tuple_text(&vec![Rat::ZERO; n])] } else { s.span.basis.iter().map(|b| tuple_text(&say::cleared(b, s.field))).collect() };
    Some(format!("@span({})", v.join(",")))
}

/// `cs[from..to]` を数 `new` に替えるとき、隣とつながって別の数・別の式にならないように括弧で囲む（$2\dim U$ → `2(3)`、`23` ではない）
fn apart(cs: &[char], from: usize, to: usize, new: String) -> String {
    let Some(first) = new.chars().next().filter(|c| c.is_ascii_digit() || *c == '-') else { return new };
    let before = cs[..from].iter().rev().find(|c| **c != ' ');
    let after = cs[to.min(cs.len())..].iter().find(|c| **c != ' ');
    let glued = before.is_some_and(|c| c.is_alphanumeric() || matches!(c, ')' | '⟧' | '.') || first == '-' && *c != '(');
    if glued || after.is_some_and(|c| c.is_ascii_digit() || matches!(c, '^' | '.')) { format!("({new})") } else { new }
}

/// 値にする印
const MARKS: &[&str] = &["@dim", "{repr}", "@class", "{Lambda}^", "@det", "@tr", "@rank"];

/// 印の後ろの、1 つの空間・写像の文の終わり
fn operand(cs: &[char], mut k: usize) -> usize {
    let at = |k: usize, w: &str| cs[k.min(cs.len())..].iter().collect::<String>().starts_with(w);
    let group = |k: usize| if matches!(cs.get(k), Some('(' | '⦃' | '⟦')) { matching(cs, k).map(|e| e + 1) } else { None };
    // ker・Im の後ろは、行列の式 A^T B・A−2I でなく、積まで
    let mut product = false;
    loop {
        // 頭に付く名前
        loop {
            while cs.get(k) == Some(&' ') {
                k += 1;
            }
            if at(k, "@ker") {
                k += 4;
                product = true;
            } else if at(k, "Im") && !cs.get(k + 2).is_some_and(|c| c.is_alphanumeric()) {
                k += 2;
                product = true;
            } else if let Some(w) = ["{scalars}", "{Lambda}^", "{ann}"].iter().find(|w| at(k, w)) {
                k += w.chars().count();
                while cs.get(k) == Some(&' ') {
                    k += 1;
                }
                if *w != "{ann}" {
                    k = group(k).unwrap_or(k + 1);
                }
            } else {
                break;
            }
        }
        // 本体
        let mut first = true;
        while first || product && cs.get(k).is_some_and(|c| c.is_alphabetic() || matches!(c, '(' | '{' | '⟦' | '∘')) {
            first = false;
            if cs.get(k) == Some(&'∘') {
                k += 1;
            }
            if at(k, "@span") {
                k += 5;
            }
            if let Some(e) = group(k) {
                k = e;
            } else {
                match cs.get(k) {
                    Some('{') => k = cs[k..].iter().position(|c| *c == '}').map_or(cs.len(), |j| k + j + 1),
                    Some(_) => k += 1,
                    None => return cs.len(),
                }
                while cs.get(k).is_some_and(|c| c.is_ascii_digit()) {
                    k += 1;
                }
                if cs.get(k) == Some(&'_') {
                    k += 1;
                    match group(k) {
                        Some(e) => k = e,
                        None => while cs.get(k).is_some_and(|c| c.is_ascii_digit()) { k += 1; },
                    }
                }
                // T(U)・M_2(ℝ)・{polys}(…)
                if let Some(e) = group(k).filter(|_| !product) {
                    k = e;
                }
            }
            while cs.get(k) == Some(&'^') {
                match group(k + 1) {
                    Some(e) => k = e,
                    None => return k,
                }
                // T^{-1}(S)
                if let Some(e) = group(k).filter(|_| !product) {
                    k = e;
                }
            }
        }
        match cs.get(k) {
            Some('∩' | '⊗' | '×') => k += 1,
            Some('/') if !cs.get(k + 1).is_none_or(|c| c.is_ascii_digit()) && !at(k + 1, "@dim") && !at(k + 1, "(@dim") => k += 1,
            _ => return k,
        }
    }
}

impl World<'_> {
    /// 今までの道が答える形（写像の名前の無い ker A・Im A・数の組の span）か
    pub(super) fn ordinary(&self, text: &str) -> bool {
        let t = unwrapped(&tidy(text)).unwrap_or_else(|| tidy(text));
        if self.imaginary(&t) {
            return false;
        }
        let head = t.starts_with("@ker") || t.starts_with("Im") || t.starts_with("@span");
        if !head || super::read::cuts(&t, &['+', '-', '⊕', '∩', '/', '⊗', '×', '=']).len() > 1 && !t.starts_with("@ker") {
            return false;
        }
        if self.uses_map(&t) || t.contains("{polys}") || t.contains("{Lambda}") {
            return false;
        }
        if !t.starts_with("@span") {
            return super::read::cuts(&t, &['+', '⊕', '∩', '/', '⊗']).len() == 1;
        }
        // 多項式・行列の span は、今までの道には無い
        let inner = t.strip_prefix("@span").and_then(|r| r.strip_prefix('(')).and_then(|r| r.strip_suffix(')')).unwrap_or("");
        split_args(inner).unwrap_or_default().iter().all(|a| {
            let a = a.text.trim();
            let text = named_text(a).and_then(|n| self.constant(&n)).unwrap_or_else(|| a.to_string());
            text.starts_with('(') && split_args(text.trim_start_matches('(').trim_end_matches(')')).is_some_and(|v| v.len() > 1) || text.starts_with('⟦') && !(text.contains(',') && text.contains(';')) || a.starts_with("{vec_")
        })
    }

    /// `Im`・`@ker` のほかに空間の言葉が無く、空間の間の写像（宣言した写像・2 変数以上の関数）も使わない行か
    pub(super) fn shared(&self, line: &str) -> bool {
        (line.contains("Im") || line.contains("@ker"))
            && !["@span", "@dim", "{polys}", "{scalars}", "{Lambda}", "{vec_F}", "{Hom}", "{repr}", "{ann}", "≃", "≅", "ℝ^("].iter().any(|w| line.contains(w))
            && !words(line).iter().any(|w| self.declared.get(w).is_some_and(|d| d.spacey()) || self.function(w).is_some_and(|f| f.0.len() > 1))
    }

    /// 写像の名前（線型かどうかは見ない）を使っているか
    pub(super) fn uses_map(&self, text: &str) -> bool {
        words(text).iter().any(|w| self.is_map(w) || self.function(w).is_some())
    }

    /// 文か、文が使う名前の定義に、虚数単位 $i$ があるか（今までの道の部分空間は、実数の成分だけ）
    pub(super) fn imaginary(&self, text: &str) -> bool {
        let has = |t: &str| {
            t.contains('i') && self.parse(t.trim_start_matches("@ker").trim_start_matches("Im").trim_start_matches("{scalars}(ℂ)").trim_start_matches("{scalars}(ℝ)"), &Default::default()).is_some_and(|e| {
                let found = std::cell::Cell::new(false);
                e.rewrite(&|x| {
                    found.set(found.get() || matches!(x, crate::parser::Expr::Const(crate::parser::Constant::I)));
                    None
                });
                found.get()
            })
        };
        has(text) || self.reach(text).iter().filter_map(|n| self.constant(n)).any(|t| has(&t))
    }

    /// 平面の部分空間だけの行（今までの `modal/plane.rs` が、√2 の入った向きでも答える）
    pub(super) fn planar(&self, line: &str) -> bool {
        if self.imaginary(line) || self.uses_map(line) || line.contains(['/', '⊕', '∈', '∉', '≃', '≅', '⊗', '[']) || MARKS.iter().any(|m| line.contains(m)) || ["@ker", "Im", "{polys}", "{scalars}", "M_", "{vec_F}"].iter().any(|w| line.contains(w)) {
            return false;
        }
        // 点を足した行 (3,1)+U は、ここの平行移動
        let mut rest = line.to_string();
        while let Some(at) = rest.find("@span") {
            let cs: Vec<char> = rest[at + 5..].trim_start().chars().collect();
            let Some(end) = matching(&cs, 0) else { return false };
            rest = format!("{}{}", &rest[..at], cs[end + 1..].iter().collect::<String>());
        }
        if rest.contains(',') && !rest.contains("L=") && !rest.contains("⦃") {
            return false;
        }
        let two = |t: &str| {
            let spans: Vec<&str> = t.split("@span").skip(1).collect();
            spans.iter().all(|s| {
                let cs: Vec<char> = s.trim_start().chars().collect();
                let Some(end) = matching(&cs, 0) else { return false };
                let inner: String = cs[1..end].iter().collect();
                split_args(&inner).is_some_and(|v| {
                    v.iter().all(|a| {
                        let a = a.text.trim().to_string();
                        let t = named_text(&a).and_then(|n| self.constant(&n)).unwrap_or(a);
                        t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(split_args).is_some_and(|v| v.len() == 2) || t.starts_with('⟦') && t.matches(';').count() == 1 && !t.contains(',')
                    })
                })
            })
        };
        let names = self.reach(line);
        let spaces: Vec<String> = names.iter().filter_map(|n| self.constant(n)).filter(|t| worded_space(t)).collect();
        (line.contains("@span") || !spaces.is_empty()) && two(line) && spaces.iter().all(|t| t.trim_start().starts_with("@span") && two(t)) && !names.iter().any(|n| self.is_map(n))
            && names.iter().filter(|n| self.constant(n).is_some()).all(|n| spaces.contains(&self.constant(n).unwrap_or_default()) || !line_uses(line, n))
    }

    /// 一覧の行 `l` の書き直し（変わらなければ None、ほかの行に渡せない行は空）
    pub(super) fn listed(&self, l: &str) -> Option<String> {
        if let Some((name, d)) = maps::declaration(l).filter(|(_, d)| d.spacey()) {
            let m = self.map(&name).ok().flatten()?;
            let plane = |s: &Space| matches!(s.kind, Kind::Tuple(_)) && s.field.0.is_none();
            if d.rule.is_empty() || !plane(&m.from) || !plane(&m.to) {
                return Some(String::new());
            }
            let vars: Vec<String> = d.vars.iter().map(|v| written(v)).collect();
            return Some(format!("{}({})={}", written(&name), vars.join(","), d.rule));
        }
        if let Some((name, Def::Value(right))) = definition(l) {
            if self.constant(&name).as_deref() == Some(&right) && self.strict(&right) {
                if let Ok(Some(s)) = self.space(&right) {
                    let loose = !self.params.is_empty();
                    let flat = matches!(s.kind, Kind::Tuple(2));
                    if flat && right.starts_with("@span") {
                        return None;
                    }
                    let text = if flat { span_text(&s).filter(|_| !s.is_whole()).or_else(|| set_text(&s, loose)) } else { set_text(&s, loose) };
                    return Some(text.map_or(String::new(), |t| format!("{}={t}", written(&name))));
                }
                // 今までの道が読む行（√2 の入った向きの直線など）
                if right.starts_with("@span") {
                    return None;
                }
            }
        }
        self.values(l).ok().flatten()
    }

    /// 数・行列になる書き方を書き直した文（変わらなければ None）
    pub(super) fn values(&self, line: &str) -> Result<Option<String>, String> {
        // 定義の行 `U=@ker T`・名前だけの行 `U` は、張る空間の行の図で描く
        if let Some((name, Def::Value(right))) = definition(line) {
            if self.constant(&name).as_deref() == Some(&right) && self.strict(&right) && !self.ordinary(&right) || self.constant(&name).as_deref() == Some(&right) && right.starts_with("@ker") {
                let s = match self.space(&right) {
                    // 分数で書けない成分（cos 1・π）の張る空間は、今までの道が答える
                    Err(_) if right.starts_with("@span") => return Ok(None),
                    s => s?,
                };
                if let Some(t) = s.as_ref().and_then(span_text) {
                    return Ok(Some(format!("{}={t}", written(&name))));
                }
            }
            if right.starts_with("Im") && self.constant(&name).as_deref() == Some(&right) {
                if let Some(t) = self.space(&right)?.as_ref().and_then(span_text) {
                    return Ok(Some(format!("{}={t}", written(&name))));
                }
            }
        } else if let Some(n) = named_text(line).filter(|n| self.constant(n).is_some_and(|t| self.strict(&t) && !t.starts_with('⦃'))) {
            if !self.planar(line) {
                return Ok(self.named(&n)?.as_ref().and_then(span_text));
            }
        }
        let bracket = line.contains('[') && self.uses_map(line);
        if !MARKS.iter().any(|m| line.contains(m)) && !bracket {
            return Ok(None);
        }
        let mut cs: Vec<char> = tidy(line).chars().collect();
        let mut k = 0;
        let mut changed = false;
        while k < cs.len() {
            let here: String = cs[k..cs.len().min(k + 10)].iter().collect();
            // 標準の基底での行列 [T]・[S∘T]
            if bracket && cs[k] == '[' {
                if let Some(end) = matching(&cs, k) {
                    let inner: String = cs[k + 1..end].iter().collect();
                    let o = if inner.contains([',', '∣', '=']) || !words(&inner).iter().any(|w| self.is_map(w) || self.function(w).is_some_and(|f| f.0.len() > 1)) || Reader::new(self).text(&inner, &Default::default()).is_ok_and(|v| inner.contains('(') && !matches!(v.shape, super::element::Shape::Mat(..))) { None } else { self.operator(&inner).ok().flatten() };
                    if let Some(o) = o {
                        let new: Vec<char> = apart(&cs, k, end + 1, standard_matrix(&o, &inner)?).chars().collect();
                        let size = new.len();
                        cs.splice(k..=end, new);
                        k += size;
                        changed = true;
                        continue;
                    }
                }
            }
            let Some(mark) = MARKS.iter().find(|m| here.starts_with(**m)) else {
                k += 1;
                continue;
            };
            let from = k + mark.chars().count();
            let (end, new) = match *mark {
                "{repr}" | "@class" => {
                    let open = cs[from..].iter().position(|c| *c != ' ').map_or(from, |j| from + j);
                    let Some(end) = (cs.get(open) == Some(&'(')).then(|| matching(&cs, open)).flatten() else {
                        k = from;
                        continue;
                    };
                    let inner: String = cs[open + 1..end].iter().collect();
                    let args: Vec<String> = split_args(&inner).unwrap_or_default().into_iter().map(|a| a.text).collect();
                    let new = if *mark == "{repr}" { self.represented(&args).map(Some)? } else { self.class(&args)? };
                    (end + 1, new)
                }
                "{Lambda}^" => {
                    let end = operand(&cs, k);
                    let text: String = cs[k..end].iter().collect();
                    let new = if self.space(&text).is_ok_and(|s| s.is_some()) { None } else { self.operator(&text)?.map(|o| if o.linear.matrix.rows * o.linear.matrix.cols == 0 { Err("次数が次元より大きいので、大きさ 0 の行列です".to_string()) } else { Ok(matrix_text(&o.linear.matrix)) }).transpose()? };
                    (end, new)
                }
                "@dim" => {
                    let end = operand(&cs, from);
                    let text: String = cs[from..end].iter().collect();
                    let new = if self.ordinary(&text) { None } else if let Some(n) = self.custom_dim(&text)? { Some(n.to_string()) } else { self.space(&text)?.map(|s| s.dim().to_string()) };
                    (end, new)
                }
                _ => {
                    let end = operand(&cs, from);
                    let text: String = cs[from..end].iter().collect();
                    let name = named_text(&unwrapped(&text).unwrap_or(text));
                    let new = match name.filter(|n| self.is_map(n) || self.function(n).is_some_and(|f| f.0.len() > 1)) {
                        Some(n) => self.operator(&written(&n))?.map(|o| self.measured(mark, &o, &n)).transpose()?,
                        // 複素数の成分の行列の階数は、今までの道に無い
                        None if *mark == "@rank" && self.imaginary(&cs[from..end].iter().collect::<String>()) => self.operator(&cs[from..end].iter().collect::<String>())?.map(|o| big(o.image()).map(|s| s.dim().to_string())).transpose()?,
                        None => None,
                    };
                    (end, new)
                }
            };
            let Some(new) = new else {
                k = from;
                continue;
            };
            changed = true;
            let new: Vec<char> = apart(&cs, k, end, new).chars().collect();
            let size = new.len();
            cs.splice(k..end, new);
            k += size;
        }
        Ok(changed.then(|| cs.into_iter().collect()))
    }

    /// 写像の $\det T$・$\operatorname{tr}T$・$\operatorname{rank}T$ の文
    fn measured(&self, mark: &str, o: &super::read::Operator, name: &str) -> Result<String, String> {
        if mark == "@rank" && !(o.free() && !o.linear.over_c()) {
            return big(o.image()).map(|s| s.dim().to_string());
        }
        let t = if o.free() {
            standard_matrix(o, name)?
        } else {
            // 部分空間・商の上の変換: どの基底で書いても同じ値なので、計算しやすい基底で
            let (a, b) = (o.from(), o.to());
            if a.kind != b.kind || a.span != b.span || a.over != b.over {
                return Err(format!("{}T は、始域と終域が同じ写像 T: U → U だけで決まります", if mark == "@det" { "det " } else { "tr " }));
            }
            let basis = match &a.over { None => a.rows(), Some(n) => big(n.extend(&a.field, &a.span))? };
            if basis.is_empty() {
                return Ok(if mark == "@det" { "1" } else { "0" }.into());
            }
            self.matrix_of(o, &basis, &basis, name, ["", ""])?
        };
        Ok(format!("{mark}{}", if t.starts_with('⟦') { t } else { format!("⟦{t}⟧") }))
    }

    /// 基底 `b`・`c`（座標）での表現行列の文。複素の空間では、本数が ℂ の上の次元なら ℂ の上の基底と読む
    fn matrix_of(&self, o: &super::read::Operator, b: &[Vec<Rat>], c: &[Vec<Rat>], name: &str, texts: [&str; 2]) -> Result<String, String> {
        let l = &o.linear;
        let f = &l.field;
        let (from, to) = (o.from(), o.to());
        let complex = from.complex && to.complex && !(b.len() == from.real_dim() && c.len() == to.real_dim());
        if complex && !l.over_c() {
            return Err(format!("{} は ℂ の上では線型でないので、ℂ の上の基底での表現行列はありません（ℝ の上の基底 {} 本でなら書けます）", plain(name), from.real_dim()));
        }
        let place = |s: &Space, given: &[Vec<Rat>], text: &str| -> Result<Vec<Vec<Rat>>, String> {
            let count = if complex { s.real_dim() / 2 } else { s.real_dim() };
            let mut rows = if complex { doubled(given) } else { given.to_vec() };
            // 商の基底は、分母の基底と合わせて、もとの空間の基底
            rows.extend(s.over.iter().flat_map(|n| n.basis.clone()));
            let span = big(fieldnum::subspace::Span::of(f, &rows, s.kind.dim()))?;
            if given.len() != count || span.dim() < rows.len() || span != s.span {
                return Err(format!("{} は {} の基底ではありません（独立な元が {count} 個要ります）", plain(text), say::space_name(s)));
            }
            Ok(rows)
        };
        let (rows, target) = (place(&from, b, texts[0])?, place(&to, c, texts[1])?);
        let step = if complex { 2 } else { 1 };
        let mut columns: Vec<Vec<Rat>> = Vec::new();
        for v in rows[..b.len() * step].iter().step_by(step) {
            let image = big(fieldnum::subspace::apply(f, &l.matrix, v))?;
            let x = big(coordinates(f, &target, &image))?.map_err(|_| format!("{} の値が、{} の張る空間の外へ出ます", plain(name), plain(texts[1])))?;
            columns.push(x[..c.len() * step].to_vec());
        }
        let (m, n) = (c.len(), b.len());
        Ok(if complex {
            complex_matrix(&Grid::new(m, n, (0..m * n).map(|k| (columns[k % n][2 * (k / n)], columns[k % n][2 * (k / n) + 1])).collect()))
        } else {
            matrix_text(&Grid::new(m, n, (0..m * n).map(|k| columns[k % n][k / n]).collect()))
        })
    }

    /// $[a]_R$ の R が基底の並びのときだけ、表現行列・座標
    fn class(&self, args: &[String]) -> Result<Option<String>, String> {
        let [x, b] = args else { return Ok(None) };
        let Some(text) = named_text(b).and_then(|n| self.constant(&n)) else { return Ok(None) };
        // 基底の並び: 組の並び、多項式の並び、列が基底の行列
        let cs: Vec<char> = text.chars().collect();
        let list = matches!(cs.first(), Some('(' | '[' | '⦃')) && matching(&cs, 0) == Some(cs.len() - 1) && !text.contains(['∣', '∈']);
        let vectors = list && split_args(&cs[1..cs.len() - 1].iter().collect::<String>()).is_some_and(|v| {
            v.len() > 1 && v.iter().all(|a| {
                let t = a.text.trim();
                let t = named_text(t).and_then(|n| self.constant(&n)).unwrap_or_else(|| t.to_string());
                t.starts_with(['(', '⟦'])
            }) && !(text.starts_with('⦃') && self.relation_like(x))
        });
        if !vectors && !text.starts_with('⟦') {
            // (1,t,t^2)
            let r = Reader::new(self);
            let poly = list && split_args(&cs[1..cs.len() - 1].iter().collect::<String>()).is_some_and(|v| v.iter().any(|a| r.text(&a.text, &Default::default()).is_ok_and(|v| v.items.iter().any(|p| p.number().is_none()))));
            if !poly {
                return Ok(None);
            }
        }
        self.represented(args).map(Some)
    }

    /// 関係 $R=\{(1,1),(1,2)\}$ の同値類 $[1]_R$（中が数 1 つ）
    fn relation_like(&self, x: &str) -> bool {
        Reader::new(self).text(x, &Default::default()).is_ok_and(|v| v.items.len() == 1)
    }

    /// $[T]_{\mathcal C\leftarrow\mathcal B}$・$[v]_{\mathcal B}$（引数は、中身・始域の基底・終域の基底）
    fn represented(&self, args: &[String]) -> Result<String, String> {
        let (x, from, to) = match args {
            [x, b] => (x, b, b),
            [x, b, c] => (x, b, c),
            _ => return Err("表現行列は [T]_{C ← B}、座標は [v]_B の形で書いてください".into()),
        };
        // 点・多項式は、1 列の行列でなく元と読む
        let element = !self.uses_map(x) && Reader::new(self).text(x, &Default::default()).is_ok_and(|v| !matches!(v.shape, super::element::Shape::Mat(..)));
        if let Some(o) = if element { None } else { self.operator(x)? } {
            let l = &o.linear;
            if args.len() == 2 && o.from().dim() != o.to().dim() {
                return Err(format!("{} は {} から {} への写像なので、[ ]_{{C ← B}} のように基底を 2 つ書いてください", plain(x), say::space_name(&o.from()), say::space_name(&o.to())));
            }
            let (b, c) = (self.basis(from, l.field, &l.from)?, self.basis(to, l.field, &l.to)?);
            return self.matrix_of(&o, &b, &c, x, [from, to]);
        }
        // 元の座標: 基底が張る空間の中で
        let r = Reader::new(self);
        let (kind, field, complex) = self.basis_kind(from)?;
        let v = r.text(x, &Default::default()).map_err(super::element::Halt::text)?;
        let v = big(numbers(&r, &kind, &v)?.into_iter().map(|x| field.reduce(x)).collect::<Option<Vec<_>>>())?;
        let b = self.basis(from, field, &kind)?;
        let b = if complex { doubled(&b) } else { b };
        match big(coordinates(&field, &b, &v))? {
            Ok(c) if complex => {
                let t: Vec<String> = c.chunks(2).map(|c| complex_text(&(c[0], c[1]))).collect();
                Ok(if t.len() == 1 { t[0].clone() } else { format!("({})", t.join(",")) })
            }
            Ok(c) => Ok(tuple_text(&c)),
            Err(true) => Err(format!("{} は独立でないので、座標が 1 つに決まりません", plain(from))),
            Err(false) => Err(format!("{} は、{} の張る空間の元ではありません", plain(x), plain(from))),
        }
    }

    /// 基底の並びの入る、いちばん狭い全体の空間
    fn basis_kind(&self, text: &str) -> Result<(Kind, Field, bool), String> {
        let t = tidy(text);
        let source = named_text(&t).and_then(|n| self.constant(&n)).unwrap_or(t);
        let inner = if source.starts_with('⟦') { source.clone() } else { source.trim_start_matches(['⦃', '[']).trim_end_matches(['⦄', ']']).to_string() };
        let inner = inner.strip_prefix('(').and_then(|s| s.strip_suffix(')')).filter(|_| matching(&inner.chars().collect::<Vec<_>>(), 0) == Some(inner.chars().count() - 1)).map(String::from).unwrap_or(inner);
        // 組 1 つだけの基底 ((1,2)) は、もう外してある
        let s = self.space(&format!("@span({inner})"))?.ok_or_else(|| format!("{} を、基底の並びとして読めません", shown_name(text)))?;
        Ok((s.kind, s.field, s.complex))
    }
}

/// 行の文そのものに、その名前があるか
fn line_uses(line: &str, name: &str) -> bool {
    words(line).iter().any(|w| w == name)
}
