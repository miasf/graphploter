//! 体の拡大 $\mathbb Q(\sqrt2)$・$\mathbb Q(\sqrt2,\sqrt3)$・$\mathbb Q(i)$ と、添加した環 $\mathbb Z[\sqrt2]$・$\mathbb Z[\tfrac12]$。
//!
//! | 書き方 | 答え |
//! |---|---|
//! | $\mathbb Q(\sqrt2,\sqrt3)$・$K=\mathbb Q(\sqrt2)$ | 次数と基底・数直線（平面）の上の点 |
//! | $1+\sqrt2\in\mathbb Q(\sqrt2)$・$\sqrt[3]4\in\mathbb Z[\sqrt[3]2]$ | 根号の数の計算で決める（[`crate::exact::radical_field`]） |
//! | $\mathbb Q(\sqrt2+\sqrt3)=\mathbb Q(\sqrt2,\sqrt3)$・$\mathbb Q(\sqrt2)\subset\mathbb R$ | 生成元が互いに入るか |
//! | $[\mathbb Q(\sqrt2,\sqrt3):\mathbb Q]=4$ | 次数を数にして、いつもの式として読む |
//!
//! $\mathbb Q(1,2)$ のように有理数だけを並べたものは、今までどおり有理数倍のベクトル。根号で書けない数（$\pi$ の入った式は、超越数の定理で決まるときだけ）は
//! 決められないと答える。テストは `core/tests/view_extensions.rs`

use std::rc::Rc;

use super::scaled;
use crate::eval::Params;
use crate::exact::radical_field::{Field, Rad, Ring};
use crate::exact::term::{Atom, Term};
use crate::parser::Tok;
use crate::scene::Scene;
use crate::textbook::Sheet;
use crate::views::quotient::dense;
use crate::views::set_of_sets::{bare, name_of, outside, split};
use crate::views::{Claim, Known, Row, Settings, Shaped};

/// 書いたまま: 有理数の体の上か（偽なら整数の環の上）・添加した数の文
#[derive(Debug, Clone, PartialEq)]
struct Adjoined {
    field: bool,
    gens: Vec<String>,
}

/// 有理数の文（`1`・`-3/2`・`((1)/(2))`）か
fn rational(text: &str) -> bool {
    text.chars().any(|c| c.is_ascii_digit()) && text.chars().all(|c| c.is_ascii_digit() || " ()/+-*.".contains(c))
}

/// 文に、値の決まっていない文字があるか（`ℤ[x]` は多項式の環）
pub(super) fn open_letters(text: &str, params: &Params) -> bool {
    crate::parser::tokenize(text).map_or(true, |t| t.iter().any(|t| matches!(&t.tok, Tok::Var(v) if !params.contains_key(v))))
}

/// `ℚ(√2)`・`ℤ[√2]`・`ℚ`。`ℚ(1,0)` はベクトル
fn read(text: &str) -> Option<Adjoined> {
    let t = bare(text).trim();
    let field = match t.chars().next()? {
        'ℚ' => true,
        'ℤ' => false,
        _ => return None,
    };
    let rest = t['ℚ'.len_utf8()..].trim();
    if rest.is_empty() {
        return Some(Adjoined { field, gens: Vec::new() });
    }
    let square = rest.starts_with("@gauss(");
    let list = rest.strip_prefix("@gauss").unwrap_or(rest);
    let whole = list.starts_with('(') && crate::views::set_of_sets::matching(list) == Some(list.len() - 1);
    if !whole || !square && !field {
        return None;
    }
    let gens: Vec<String> = split(&list[1..list.len() - 1], |c| c == ',').iter().map(|g| g.trim().to_string()).collect();
    if gens.iter().any(String::is_empty) || !square && gens.iter().all(|g| rational(g)) {
        return None;
    }
    // 集合を並べたもの・範囲は、別の書き方
    let odd = |g: &String| g.contains(['ℤ', 'ℚ', 'ℝ', 'ℂ', '⦃', '∈', '=', '∣', '⟦', ';', ':']);
    (!gens.iter().any(odd)).then_some(Adjoined { field, gens })
}

/// 書き直しの段が見る前の、`ℚ(√2)` の形か（`scaled.rs` が、ℚ を √2 倍した集合と読まないため）
pub(super) fn is_field(text: &str) -> bool {
    read(text).is_some_and(|a| a.field && !a.gens.is_empty())
}

impl Adjoined {
    fn shown(&self) -> String {
        let base = if self.field { "ℚ" } else { "ℤ" };
        let one = |g: &String| match value(g, &Params::new()) {
            // ∛2 は、surd(2, 3) と書かない
            Ok(Some(v)) if g.contains("surd") || g.contains("^((1)") => v.shown(),
            _ => dense::readable(bare(g)),
        };
        let list = self.gens.iter().map(one).collect::<Vec<_>>().join(", ");
        match (self.gens.is_empty(), self.field) {
            (true, _) => base.into(),
            (_, true) => format!("{base}({list})"),
            (_, false) => format!("{base}[{list}]"),
        }
    }

    fn values(&self, params: &Params) -> Result<Vec<Rad>, String> {
        self.gens.iter().map(|g| value(g, params)?.ok_or_else(|| format!("{} の {} は、有理数と根号だけの式にしてください", self.shown(), dense::readable(g)))).collect()
    }

    fn field(&self, params: &Params) -> Result<Field, String> {
        Field::new(&self.values(params)?).ok_or_else(|| format!("{} の次数が大きすぎます（64 次まで）", self.shown()))
    }

    fn ring(&self, params: &Params) -> Result<Ring, String> {
        Ring::new(&self.values(params)?).ok_or_else(|| format!("{} の元が、有限個の数の整数倍の和では書けないので、判定できません", self.shown()))
    }

    /// `x` が入るか
    fn has(&self, x: &Rad, params: &Params) -> Result<bool, String> {
        Ok(if self.field { self.field(params)?.has(x) } else { self.ring(params)?.has(x) })
    }
}

/// 数の文の厳密値。根号で書けない数は None、値の無い文は Err
pub(crate) fn value(text: &str, params: &Params) -> Result<Option<Rad>, String> {
    let z = exact(text, params)?;
    Ok(z.and_then(|z| Rad::of_pair(&z)))
}

fn exact(text: &str, params: &Params) -> Result<Option<(Term, Term)>, String> {
    let (space, settings) = (crate::equation::Space::standard(), Settings::default());
    let row = scaled::blank(params, &space, &settings);
    let what = "体に添加する数・∈ の左の数";
    // √−5 は i√5
    let (v, rough) = match dense::read_values(&row, text, what) {
        Err(e) => dense::read_values(&row, &negative_roots(text).ok_or(e)?, what)?,
        Ok(v) => v,
    };
    Ok(<[_; 1]>::try_from(v).ok().map(|[z]| z).filter(|_| !rough))
}

/// 負の数の平方根 `sqrt(-5)` を `(i*sqrt(5))` に。無ければ None
pub(super) fn negative_roots(text: &str) -> Option<String> {
    let mut out = text.to_string();
    let mut found = false;
    while let Some(k) = out.find("sqrt(-") {
        let open = k + "sqrt".len();
        let end = open + crate::views::set_of_sets::matching(&out[open..])?;
        let inner = &out[open + 2..end];
        // √(−a) = i√a は a が 0 以上の実数のときだけ。i や文字・別の符号の入った中身（√(−2i) = 1−i）は、書いたままの主値で計算する
        let plain = inner.replace("sqrt", "").replace("pi", "");
        if !inner.trim_start().starts_with(|c: char| c.is_ascii_digit()) || !outside(inner, |c| "+-".contains(c)).is_empty() || plain.contains(|c: char| c.is_alphabetic() || "-−@".contains(c)) {
            return None;
        }
        out = format!("{}(i*sqrt({inner})){}", &out[..k], &out[end + 1..]);
        found = true;
    }
    found.then_some(out)
}

/// 集合の文 `ℚ(√2)`・`ℤ[i]`・その名前の、係数の集合と基底。体の拡大・環でなければ None
pub(super) fn module(text: &str, sheet: &Sheet) -> Option<(&'static str, Vec<Rad>)> {
    let own = name_of(bare(text)).and_then(|n| names(sheet).into_iter().find(|k| k.0 == n)).map(|k| k.1);
    let a = own.or_else(|| read(text)).filter(|a| !a.gens.is_empty() && !a.gens.iter().any(|g| open_letters(g, sheet.params)))?;
    if a.field {
        return Some(("ℚ", a.field(sheet.params).ok()?.basis));
    }
    Some(("ℤ", a.ring(sheet.params).ok()?.module()?))
}

/// 集合の文に `x` が入るか。体の拡大・環でないか、決められなければ None
pub(super) fn contains(text: &str, x: &Rad, sheet: &Sheet) -> Option<bool> {
    let own = name_of(bare(text)).and_then(|n| names(sheet).into_iter().find(|k| k.0 == n)).map(|k| k.1);
    own.or_else(|| read(text))?.has(x, sheet.params).ok()
}

/// $\pi$ か $e$ の 1 次式（係数は根号の数）・その冪。根号の数の体には入らない
fn transcendental(t: &Term) -> bool {
    let rest = |v: &[Term], sum: bool| {
        let (a, b): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|t| transcendental(t));
        a.len() == 1 && b.iter().all(|t| Rad::of_term(t).is_some_and(|r| sum || !r.is_zero()))
    };
    match t {
        Term::Atom(Atom::Pi | Atom::E) => true,
        Term::Mul(v) => rest(v, false),
        Term::Add(v) => rest(v, true),
        Term::Pow(b, e) => transcendental(b) && e.as_rat().is_some_and(|e| !e.is_zero()),
        _ => false,
    }
}

/// 基底の一覧の文
fn basis(f: &Field) -> String {
    let list: Vec<String> = f.basis.iter().take(8).map(Rad::shown).collect();
    list.join(", ") + if f.basis.len() > 8 { ", …" } else { "" }
}

// ---------------------------------------------------------------------------
// 主張の行（`textbook.rs` の段から）
// ---------------------------------------------------------------------------

pub(super) const TRUE: &str = "0∈ℤ";
pub(super) const FALSE: &str = "((1)/(2))∈ℤ";

/// 一覧の行 `K=ℚ(√2)` の名前と中身
fn names(sheet: &Sheet) -> Vec<(String, Adjoined)> {
    let read = |l: &String| {
        let (h, r) = l.split_once('=')?;
        let a = read(r).filter(|a| !a.gens.is_empty() && !a.gens.iter().any(|g| open_letters(g, sheet.params)))?;
        Some((name_of(h).filter(|n| !sheet.params.contains_key(n))?, a))
    };
    sheet.lines.iter().filter(|l| l.contains(['ℚ', 'ℤ'])).filter_map(read).collect()
}

/// 体・環の主張と次数。関係のない行は None
pub(crate) fn statement(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let known = names(sheet);
    if !line.contains(['ℚ', 'ℤ']) && !known.iter().any(|n| line.contains(n.0.as_str())) {
        return Ok(None);
    }
    let mut used: Vec<String> = Vec::new();
    let mut set = |t: &str| -> Option<Adjoined> {
        let found = name_of(bare(t)).and_then(|n| known.iter().find(|k| k.0 == n));
        if let Some((n, a)) = found {
            used.push(n.clone());
            return Some(a.clone());
        }
        read(t).filter(|a| !a.gens.iter().any(|g| open_letters(g, sheet.params)))
    };
    // 定義の行
    if let Some((h, r)) = line.split_once('=') {
        let first = |n: &String| sheet.lines.iter().find(|l| l.split_once('=').is_some_and(|(h, r)| name_of(h).as_ref() == Some(n) && read(r).is_some_and(|a| !a.gens.is_empty())));
        if read(r).is_some() && name_of(h).is_some_and(|n| first(&n).is_none_or(|l| l.trim() == line.trim())) {
            return Ok(None);
        }
    }
    let new = match degrees(line, &mut set, sheet.params, notes)? {
        Some(t) => Some(t),
        None => claim_of(line, &mut set, sheet.params, notes)?,
    };
    if let Some(t) = &new {
        crate::textbook::depends(t, used);
    }
    Ok(new)
}

/// `[L:K]` を次数の数に
fn degrees(line: &str, set: &mut dyn FnMut(&str) -> Option<Adjoined>, params: &Params, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let (mut out, mut from, mut at) = (String::new(), 0, 0);
    while let Some(k) = line[at..].find('[').map(|k| k + at) {
        at = k + 1;
        let Some(end) = crate::views::set_of_sets::matching(&line[k..]).map(|e| k + e) else { continue };
        let inside = &line[k + 1..end];
        let [l, r] = split(inside, |c| c == ':')[..] else { continue };
        let (Some(top), Some(low)) = (set(l), set(r)) else { continue };
        if !top.field || !low.field {
            continue;
        }
        let (a, b) = (top.field(params)?, low.field(params)?);
        if !low.values(params)?.iter().all(|x| a.has(x)) {
            return Err(format!("{} は {} の部分体ではないので、次数 [{0}:{1}] はありません", low.shown(), top.shown()).replace("[{0}:{1}]", ""));
        }
        out += &line[from..k];
        out += &format!("({})", a.degree() / b.degree());
        from = end + 1;
        at = from;
        if low.gens.is_empty() {
            notes.push(format!("{} の ℚ の上の基底は {}", top.shown(), basis(&a)));
        } else {
            notes.push(format!("ℚ の上の次数は {} が {}、{} が {}", top.shown(), a.degree(), low.shown(), b.degree()));
        }
    }
    Ok((from > 0).then(|| out + &line[from..]))
}

fn claim_of(line: &str, set: &mut dyn FnMut(&str) -> Option<Adjoined>, params: &Params, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    let signs = outside(line, |c| "∈∉=≠⊆⊂⊊⊄⊈⊇⊃∧∨¬⇒⇔<>≤≥".contains(c));
    let [(at, sign)] = signs[..] else { return Ok(None) };
    let (l, r) = (line[..at].trim(), line[at + sign.len_utf8()..].trim());
    let truth = |t: bool| Ok(Some(if t { TRUE } else { FALSE }.to_string()));
    if matches!(sign, '∈' | '∉') {
        let Some(a) = set(r).filter(|a| !a.gens.is_empty()) else { return Ok(None) };
        if l.contains(['ℤ', 'ℚ', '⦃', '@']) {
            return Ok(None);
        }
        if open_letters(l, params) {
            // x ∈ ℚ(√2) の点は、数直線に詰まっている
            let named = matches!(l, "x" | "y" | "z");
            return if named && a.field { Err(format!("{} に入る点はどの区間にも詰まっているので、範囲の図は描けません（√2 ∈ {0} のように、数が入るかは答えます）", a.shown()).replace("{0}", &a.shown())) } else { Ok(None) };
        }
        let Ok(z) = exact(l, params) else { return Ok(None) };
        let inside = match z.as_ref().and_then(Rad::of_pair) {
            Some(x) => a.has(&x, params)?,
            None if z.is_some_and(|z| z.1.is_zero() && transcendental(&z.0)) => {
                notes.push("π・e は、有理数の係数のどんな方程式の解にもならない数（超越数）です".into());
                false
            }
            None => return Err(format!("{} が {} に入るかは、式の形からは判定できません", dense::readable(l), a.shown())),
        };
        if notes.is_empty() && a.field {
            notes.push(format!("{} の元は、{} の有理数倍の和", a.shown(), basis(&a.field(params)?)));
        }
        return truth(inside == (sign == '∈'));
    }
    if !"=≠⊆⊂⊊⊄⊈⊇⊃".contains(sign) {
        return Ok(None);
    }
    let (l, r) = if "⊇⊃".contains(sign) { (r, l) } else { (l, r) };
    let Some(a) = set(l) else { return Ok(None) };
    // ℚ(√2) ⊂ ℝ・⊂ ℂ
    if matches!(bare(r).trim(), "ℝ" | "ℂ") && !a.gens.is_empty() {
        let inside = bare(r).trim() == "ℂ" || a.values(params)?.iter().all(Rad::real);
        return truth(match sign {
            '=' => false,
            '≠' => true,
            '⊄' | '⊈' => !inside,
            _ => inside,
        });
    }
    let Some(b) = set(r) else { return Ok(None) };
    if a.gens.is_empty() && b.gens.is_empty() {
        return Ok(None);
    }
    // 部分体・部分環: 生成元が入るか。体 ⊆ 環 は、環が体でないので成り立たない
    let within = |a: &Adjoined, b: &Adjoined| -> Result<bool, String> {
        if a.field && !b.field {
            return Ok(false);
        }
        for x in a.values(params)? {
            if !b.has(&x, params)? {
                return Ok(false);
            }
        }
        Ok(true)
    };
    let one = within(&a, &b)?;
    let both = one && within(&b, &a)?;
    if a.field && b.field {
        let (f, g) = (a.field(params)?, b.field(params)?);
        notes.push(if both { format!("どちらも {} 次で、基底は {}", g.degree(), basis(&g)) } else { format!("次数は {} が {}、{} が {}", a.shown(), f.degree(), b.shown(), g.degree()) });
    }
    truth(match sign {
        '=' => both,
        '≠' => !both,
        '⊊' => one && !both,
        '⊄' | '⊈' => !one,
        _ => one,
    })
}

// ---------------------------------------------------------------------------
// 集合の行
// ---------------------------------------------------------------------------

/// 定義の行 `K=ℚ(√2)` を引き受ける
pub(super) fn claim(line: &str, known: &Known) -> Option<Claim> {
    let (h, r) = line.split_once('=')?;
    let a = read(r).filter(|a| !a.gens.is_empty())?;
    let name = name_of(h).filter(|n| !known.params.contains_key(n))?;
    if a.gens.iter().any(|g| open_letters(g, known.params)) || !a.field && a.gens.iter().all(|g| !rational(g)) && a.gens.len() == 1 && scaled::simple(line) {
        return None;
    }
    let mut c = Claim::new("数の集合", line, &[&name]);
    // ほかの行の中では、条件で書いた集合
    if let ([g], true) = (a.gens.as_slice(), a.field) {
        if a.field(known.params).is_ok_and(|f| f.degree() == 2) {
            c.instead = Some(format!("{h}=⦃a+b*({g})∣a,b∈ℚ⦄"));
        }
    }
    c.data = Some(Rc::new(a));
    Some(c)
}

/// 体・環だけの行・その定義の行・名前だけの行
pub(super) fn row(row: &Row) -> Result<Option<Shaped>, String> {
    let (name, right) = match row.source.split_once('=') {
        Some((h, r)) => match name_of(h) {
            Some(n) => (Some(n), r),
            None => return Ok(None),
        },
        None => (None, row.source),
    };
    let held = |n: String| {
        let defs = crate::expand::current_defs();
        let a = defs.views.get(&n)?.data.as_ref()?.downcast_ref::<Adjoined>().cloned()?;
        row.claim(&n);
        Some(a)
    };
    let own = if name.is_none() { name_of(right).filter(|n| !row.params.contains_key(n)).and_then(held) } else { None };
    let Some(a) = own.or_else(|| read(right)).filter(|a| !a.gens.is_empty() && !a.gens.iter().any(|g| open_letters(g, row.params))) else { return Ok(None) };
    let values = a.values(row.params)?;
    let real = values.iter().all(Rad::real);
    let f = Field::new(&values).ok_or_else(|| format!("{} の次数が大きすぎます（64 次まで）", a.shown()))?;
    // 描く点: 基底の整数倍の和（1 次の体と ℚ(i) の形は、分母を付けた格子）
    let engine = |x: &Rad, q: &str| format!("({})*({q})ℤ", x.engine());
    let list = f.basis.iter().take(6);
    let (text, note) = if a.field {
        let fine = if f.degree() <= if real { 1 } else { 2 } { "(1)/(12)" } else { "1" };
        (list.map(|b| engine(b, fine)).collect::<Vec<_>>().join("+"), if fine == "1" { "描いた点は、基底の整数倍の和だけ（どの元も、有理数倍の和で書けます）" } else { "描いた点は、分母が 12 の約数のものだけ" })
    } else {
        match Ring::new(&values).and_then(|r| r.module()) {
            Some(b) => (b.iter().take(6).map(|b| engine(b, "1")).collect::<Vec<_>>().join("+"), ""),
            None => {
                let d = values.iter().filter_map(Rad::as_rational).fold(crate::exact::num::Int::ONE, |d, q| d * crate::exact::num::Int::from(q.denominator().clone()));
                if d == crate::exact::num::Int::ONE {
                    return Err(format!("{} は、有限個の数の整数倍の和では書けないので、まだ描けません", a.shown()));
                }
                let mut q = d.clone();
                while q.clone() * &d <= crate::exact::num::Int::from(64) {
                    q *= &d;
                }
                (list.map(|b| engine(b, &format!("(1)/({q})"))).collect::<Vec<_>>().join("+"), "分母に、添加した分数の分母の冪だけが出る数の環です。描いた点は、その一部")
            }
        }
    };
    let drawn = Row { source: &text, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: row.draw, settings: row.settings };
    let mut s: Scene = scaled::drawn(&drawn, &a.shown())?;
    if a.field {
        let place = if f.degree() == 1 { "" } else if real { "数直線の上で稠密。" } else { "複素平面の上で稠密。" };
        s.kind = format!("{}（{place}ℚ の上の次数 {}。基底 {}）", a.shown(), f.degree(), basis(&f));
    }
    if row.draw && !note.is_empty() {
        s.note(note);
    }
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(s.kind.clone()));
    }
    Ok(Some(Shaped::Scene(s)))
}
