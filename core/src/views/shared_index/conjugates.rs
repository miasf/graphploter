//! 根号の数の体の埋め込み: $\sigma_k(x)$ を並べた図、2 次でない体のトレースとノルム、$\alpha^n+\beta^n\in\mathbb Z$ がいつも成り立つか。
//!
//! 計算は、基底の係数（有理数）で厳密に行う（[`crate::exact::radical_field`]）。埋め込みの小数は図のためだけで、整数かどうかの判断には使わない。
//! 2 次の体の $\operatorname{Tr}$・$\operatorname{N}$ の値と等式は、今までどおり `rings/numbers.rs` が読む

use super::read::{named, substitute, Sheet};
use super::{matching, short};
use crate::exact::num::{Int, Rat};
use crate::exact::radical_field::{coordinates, Field, Rad};
use crate::scene::{P3, Follow, Label, Layer, MiniSeries, Role, Scene, Series};
use crate::views::recursion::limit::shown;
use crate::views::set_of_sets::{bare, name_of, outside, split};
use crate::views::Row;

#[derive(Debug, Clone)]
pub(super) struct Reading {
    /// 体の文
    field: String,
    /// 底と冪（冪で書いていなければ 1）
    base: Rad,
    n: i64,
    /// $\alpha^n$ の形で書いてあるか
    power: bool,
    /// 底の、埋め込みごとの値
    values: Vec<(f64, f64)>,
    trace: Rat,
    norm: Rat,
}

/// 根号の数の文の厳密値
fn number(text: &str, sheet: &Sheet) -> Result<Option<Rad>, String> {
    sheet.note_text(text);
    // 別の行で決めた数 α=1+√2（スライダーでない名前）は、その右辺で
    let mut text = text.to_string();
    for _ in 0..8 {
        let named = crate::generic::Scan::new(&text).map_or(Vec::new(), |s| s.names()).into_iter().find_map(|n| {
            let r = sheet.right(&n).filter(|r| !sheet.params.contains_key(&n) && !r.contains(['⦃', 'ℚ', '⟦', '∈']))?;
            Some((n.clone(), format!("({r})")))
        });
        let Some((n, r)) = named else { break };
        let new = substitute(&substitute(&text, &format!("{{{n}}}"), &r), &n, &r);
        if new == text {
            break;
        }
        text = new;
    }
    let text = text.as_str();
    let t = match crate::exact::evaluate_term(text, sheet.params) {
        Ok(t) => t.0,
        // √−5 など、複素数は実部と虚部で
        Err(_) => return Ok(crate::views::numbers::radical(text, sheet.params)),
    };
    Ok(Rad::of_term(&t).or_else(|| crate::views::numbers::radical(text, sheet.params)))
}

/// `A^(n)` の A と n の文
fn split_power(text: &str) -> Option<(&str, &str)> {
    let t = bare(text);
    let k = t.rfind("^(")?;
    let base = t[..k].trim();
    let whole = matching(&t[k + 1..]) == Some(t.len() - k - 2);
    let single = base.starts_with('(') && matching(base) == Some(base.len() - 1) || base.chars().all(|c| c.is_alphanumeric() || "_{}".contains(c)) && !base.is_empty();
    (whole && single).then(|| (base, t[k + 2..t.len() - 1].trim()))
}

/// 体の文 `ℚ(√2)`・決めた名前 `K` の、生成元と文
fn field(text: &str, sheet: &Sheet) -> Result<Option<(Field, String)>, String> {
    let t = bare(text).trim().to_string();
    let t = match name_of(&t).and_then(|n| sheet.right(&n).map(|r| (n, r.to_string()))) {
        Some((n, r)) => {
            sheet.note(&n);
            bare(&r).trim().to_string()
        }
        None => t,
    };
    let Some(list) = t.strip_prefix('ℚ').map(|r| r.trim().trim_start_matches("@gauss")).filter(|r| r.starts_with('(') && matching(r) == Some(r.len() - 1)) else { return Ok(None) };
    let mut gens = Vec::new();
    for g in split(&list[1..list.len() - 1], |c| c == ',') {
        match number(g, sheet)? {
            Some(x) => gens.push(x),
            None => return Ok(None),
        }
    }
    let f = Field::new(&gens).ok_or("体の次数が大きすぎます（64 次まで）")?;
    let shown = format!("ℚ({})", gens.iter().map(Rad::shown).collect::<Vec<_>>().join(", "));
    Ok(Some((f, shown)))
}

/// `x` を掛ける写像の行列（基底の係数。行 = 基底の元の行き先）
fn matrix(x: &Rad, f: &Field) -> Option<Vec<Vec<Rat>>> {
    f.basis.iter().map(|b| coordinates(&b.mul(x), &f.basis).flatten()).collect()
}

/// 固有多項式 $\det(tI-A)=t^k+c_1t^{k-1}+\dots$ の係数 $c_1,\dots,c_k$（ファデーエフ・ルベリエの方法）
fn characteristic(a: &[Vec<Rat>]) -> Vec<Rat> {
    let k = a.len();
    let times = |x: &[Vec<Rat>]| -> Vec<Vec<Rat>> { (0..k).map(|i| (0..k).map(|j| (0..k).fold(Rat::ZERO, |s, m| s + &a[i][m] * &x[m][j])).collect()).collect() };
    let mut m: Vec<Vec<Rat>> = (0..k).map(|i| (0..k).map(|j| if i == j { Rat::ONE } else { Rat::ZERO }).collect()).collect();
    let mut out = Vec::new();
    for j in 1..=k {
        m = times(&m);
        let c = -((0..k).fold(Rat::ZERO, |s, i| s + &m[i][i]) / Rat::from(j as i64));
        (0..k).for_each(|i| m[i][i] += &c);
        out.push(c);
    }
    out
}

/// トレースとノルム
fn trace_norm(x: &Rad, f: &Field) -> Option<(Rat, Rat)> {
    let c = characteristic(&matrix(x, f)?);
    let last = c.last()?.clone();
    Some((-c[0].clone(), if c.len() % 2 == 0 { last } else { -last }))
}

pub(super) fn read(inner: &str, sheet: &Sheet) -> Result<Reading, String> {
    let args = split(inner, |c| c == ',');
    let (place, x) = match args[..] {
        [x] => (None, x),
        [k, x] => (Some(k), x),
        _ => return Err("embeddings は、数か、体と数を書いてください: embeddings((1+√2)^n)・embeddings(ℚ(√2), 1+√2)".into()),
    };
    let what = || format!("{} は、有理数と根号だけの数に決まりません", named(x));
    let raised_to = split_power(x).is_some();
    let (base, n) = match split_power(x).and_then(|(b, e)| Some((number(b, sheet).ok()??, sheet.integer(e, &[], "冪").ok()?))) {
        Some(v) => v,
        None => (number(x, sheet)?.ok_or_else(what)?, 1),
    };
    let own;
    let (f, shown) = match place {
        Some(k) => field(k, sheet)?.ok_or_else(|| format!("{} は、ℚ(√2) のように、有理数の体に根号の数を添加した体にしてください", named(k)))?,
        None => {
            own = Field::new(std::slice::from_ref(&base)).ok_or("体の次数が大きすぎます（64 次まで）")?;
            // 1+√2 で作った体は ℚ(√2) と書く（根号を 1 つずつ添加しても同じ体のとき）
            let roots: Vec<Rad> = base.keyed_parts().filter(|(k, _)| k.0 || !k.1.is_empty()).map(|(k, _)| Rad::root_of(k)).collect();
            let plain = Field::new(&roots).is_some_and(|f| f.degree() == own.degree());
            let name = match (plain, roots.is_empty()) {
                (true, true) => "ℚ".into(),
                (true, false) => format!("ℚ({})", roots.iter().map(Rad::shown).collect::<Vec<_>>().join(", ")),
                _ => format!("ℚ({})", base.shown()),
            };
            (own, name)
        }
    };
    if !f.has(&base) {
        return Err(format!("{} は {shown} の元ではありません", base.shown()));
    }
    let values = base.conjugates(&f).ok_or_else(|| format!("{shown} の埋め込みを、根号の取り替えだけでは並べられません"))?;
    let power = base.pow(n).ok_or(if base.is_zero() { "0 の負の冪は決まりません" } else { "冪が大きすぎます（200 乗まで）" })?;
    let (trace, norm) = trace_norm(&power, &f).ok_or("体の計算ができませんでした")?;
    Ok(Reading { field: shown, base, n, power: raised_to, values, trace, norm })
}

/// 複素数の文
fn complex((a, b): (f64, f64)) -> String {
    let real = short(a).replace('-', "−");
    if b == 0.0 { real } else { format!("{real} {} {}i", if b < 0.0 { "−" } else { "+" }, short(b.abs())) }
}

fn raised(z: (f64, f64), n: i64) -> (f64, f64) {
    if z.1 == 0.0 {
        return (z.0.powi(n as i32), 0.0);
    }
    let v = num_complex::Complex64::new(z.0, z.1).powi(n as i32);
    (v.re, v.im)
}

pub(super) fn draw(row: &Row, r: &Reading) -> Result<Scene, String> {
    let k = r.values.len();
    let x = if r.n == 1 { r.base.shown() } else { format!("({})^{}", r.base.shown(), r.n.to_string().replace('-', "−")) };
    let mut s = Scene::new(format!("{x} の、{} の {k} 個の埋め込み: Tr = {}、N = {}", r.field, shown(&r.trace), shown(&r.norm)));
    let now: Vec<(f64, f64)> = r.values.iter().map(|z| raised(*z, r.n)).collect();
    s.note(format!("埋め込みごとの値 ≈ {}{}", now.iter().take(8).map(|z| complex(*z)).collect::<Vec<_>>().join("・"), if k > 8 { "・…" } else { "" }));
    s.note("トレースはすべての埋め込みの和、ノルムは積。どちらも、根号の前の有理数の係数で計算した厳密な値（小数を丸めたものではありません）");
    s.note("片方の値が整数に近くても、その 1 つの値が整数なのではありません。整数になるのは、すべての埋め込みの和です");
    s.note(if r.power { "図の横は冪 m、縦は log₂|σ|^m。上へ行く側は大きくなり、下へ行く側は 0 に近づきます" } else { "図は、埋め込みごとの値（複素数の平面）" });
    if !row.draw {
        return Ok(s);
    }
    // 冪の形 α^n: 横が冪 m、縦が log₂|σ(α)|^m（値のままでは、片方がすぐ画面の外、片方が 0 に重なる）
    if r.power && !r.base.is_zero() {
        let step = 4.0 * super::gap(row);
        for (j, z) in r.values.iter().enumerate() {
            let tone = (j % 7) as u8 + 1;
            let slope = z.0.hypot(z.1).log2();
            let at: Vec<P3> = (0..=r.n.unsigned_abs()).map(|m| m as f64 * r.n.signum() as f64).map(|m| row.place(&[m, m * slope])).collect();
            let name = format!("σ{}", j + 1);
            if at.len() > 1 {
                s.line(Layer::new(Role::Aux, &at).tone(tone).named(&name));
            }
            s.point(Layer::new(Role::Main, &at).tone(tone).named(&name));
            let end = r.n as f64 * slope;
            s.labels.push(Label { at: row.place(&[r.n as f64, end + if end < 0.0 { -step } else { step }]), text: format!("σ{}: {}", j + 1, complex(now[j])), role: Role::Main });
        }
    }
    let real = now.iter().all(|z| z.1 == 0.0);
    let now: &[(f64, f64)] = if r.power { &[] } else { &now };
    for (j, z) in now.iter().enumerate() {
        let tone = (j % 7) as u8 + 1;
        let at = row.place(&[z.0, z.1]);
        s.point(Layer::new(Role::Main, &[at]).tone(tone).named(&format!("σ{}", j + 1)));
        s.line(Layer::new(Role::Aux, &[row.place(&[0.0, 0.0]), at]).tone(tone));
        s.labels.push(Label { at: row.place(&[z.0, z.1 + 4.0 * super::gap(row) * if real { 1.0 + (j % 3) as f64 } else { 1.0 }]), text: format!("σ{}: {}", j + 1, complex(*z)), role: Role::Main });
    }
    let sum = r.trace.to_f64().value();
    if !r.power {
        s.point(Layer::new(Role::Result, &[row.place(&[sum, 0.0])]).named("和 Tr"));
    }
    // 冪ごとの大きさ（縦は対数）: 増える側と減る側
    let last = r.n.unsigned_abs().clamp(8, 60) as usize;
    let xs: Vec<f64> = (0..=last).map(|m| m as f64).collect();
    let line = |name: String, f: &dyn Fn(f64) -> f64| Series { name, ys: xs.iter().map(|m| f(*m)).map(|v| if v > 0.0 && v.is_finite() { v } else { f64::NAN }).collect() };
    let series: Vec<Series> = r.values.iter().take(6).enumerate().map(|(j, z)| line(format!("|σ{}|^m", j + 1), &|m| z.0.hypot(z.1).powf(m))).collect();
    s.graphs.push(MiniSeries { title: format!("{} の m 乗の大きさ", r.base.shown()), xs, series, log: [false, true], follow: Follow::At(r.n as f64) });
    Ok(s)
}

// ---------------------------------------------------------------------------
// トレース・ノルムの値（2 次の体のほか・∈ の行）
// ---------------------------------------------------------------------------

/// 頭の `{Tr}_(K/ℚ)`・`N_(K/ℚ)` と、その後の `(x)`: (トレースか, 体の文, 中身, 使った長さ)
fn call(text: &str) -> Option<(bool, &str, &str, usize)> {
    let (trace, open) = [("{Tr}_(", true), ("{Nm}_(", false), ("{N}_(", false), ("N_(", false)].iter().find_map(|(h, t)| text.starts_with(h).then_some((*t, h.len() - 1)))?;
    let end = matching(&text[open..])? + open;
    let k = text[open + 1..end].trim();
    let k = k.strip_suffix("ℚ")?.trim_end().strip_suffix('/')?.trim();
    let after = &text[end + 1..];
    let from = end + 1 + (after.len() - after.trim_start().len());
    let close = matching(&text[from..]).filter(|_| text[from..].starts_with('('))? + from;
    Some((trace, k, text[from + 1..close].trim(), close + 1))
}

/// 今までの段が読む 2 次の体か
fn quadratic(f: &Field) -> bool {
    f.degree() == 2 && f.basis.iter().all(Rad::real)
}

/// ∀・∃ で有理数か整数を動く文字と、その範囲
fn bound(text: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for head in ["@forall(", "@exists("] {
        for (k, _) in text.match_indices(head) {
            let open = &text[k + head.len() - 1..];
            let Some((n, d)) = matching(open).and_then(|e| open[1..e].split_once('∈')) else { continue };
            if matches!(d.trim(), "ℚ" | "ℤ" | "ℕ" | "ℚ∖⦃0⦄" | "ℤ∖⦃0⦄") {
                out.push((n.to_string(), d.to_string()));
            }
        }
    }
    out
}

/// 有理数を動く文字の入った、2 次の体 $\mathbb Q(\sqrt m)$ の元 $x$: $\sqrt m\mapsto-\sqrt m$ と替えた $x'$ で、$x+x'$・$xx'$
fn lettered(k: &str, x: &str, trace: bool, quantified: &[(String, String)], sheet: &Sheet) -> Result<Option<(String, String)>, String> {
    let names = crate::generic::Scan::new(x).map_or(Vec::new(), |s| s.names());
    if !quantified.iter().any(|(n, _)| names.iter().any(|m| m == n)) {
        return Ok(None);
    }
    let Some((f, name)) = field(k, sheet)?.filter(|(f, _)| f.degree() == 2) else { return Ok(None) };
    let list = bare(k).trim().to_string();
    let list = name_of(&list).and_then(|n| sheet.right(&n).map(str::to_string)).unwrap_or(list);
    let list = bare(&list).trim_start_matches('ℚ').trim().trim_start_matches("@gauss").trim();
    let root = list.trim_start_matches('(').trim_start();
    let Some(root) = root.strip_prefix("sqrt").and_then(|r| matching(r).map(|e| &root[..e + 5])) else { return Ok(None) };
    // √m のほかは、有理数の文字と数の四則・整数の冪だけ
    let around = x.replace(root, "1");
    let plain = around.chars().all(|c| c.is_ascii_alphanumeric() || "+-*/^() ".contains(c));
    let known = names.iter().filter(|n| *n != "sqrt").all(|n| quantified.iter().any(|(m, _)| m == n));
    if !plain || !known || around.contains("sqrt") || around.contains("surd") || f.basis.len() != 2 {
        return Ok(None);
    }
    let other = x.replace(root, &format!("(-{root})"));
    let pair = if trace { format!("(({x})+({other}))") } else { format!("(({x})*({other}))") };
    Ok(Some((pair, format!("{name} の 2 つの埋め込み（{0} をそのままと、−{0} に）の{1}に書き直しました", named(root).replace("sqrt", "√"), if trace { "和" } else { "積" }))))
}

/// 式の中のトレース・ノルムを値に
pub(super) fn traces(text: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<String, String> {
    if !["{Tr}_(", "N_(", "{Nm}_(", "{N}_("].iter().any(|w| text.contains(w)) {
        return Ok(text.into());
    }
    // 行列式・行列のトレースと並んだ式も、ここで値に
    let quantified = bound(text);
    let member = {
        // ∀a∈ℚ の「∈」は、所属の主張ではない
        let rest = quantified.iter().fold(text.to_string(), |t, (n, d)| t.replace(&format!("({n}∈{d})"), ""));
        rest.contains(['∈', '∉', '⟦'])
    };
    let mut out = String::new();
    let mut rest = text;
    while !rest.is_empty() {
        let own = !out.ends_with(|c: char| c.is_alphanumeric() || "_{@".contains(c));
        if let Some((trace, k, x, used)) = call(rest).filter(|_| own) {
            if let Some((pair, note)) = lettered(k, x, trace, &quantified, sheet)? {
                out += &pair;
                if !notes.contains(&note) {
                    notes.push(note);
                }
                rest = &rest[used..];
                continue;
            }
            if let Some((f, name)) = field(k, sheet)?.filter(|(f, _)| member || !quadratic(f)) {
                let word = if trace { "トレース" } else { "ノルム" };
                let v = number(x, sheet)?.ok_or_else(|| format!("{} は、有理数と根号だけの数に決まりません", named(x)))?;
                if !f.has(&v) {
                    return Err(format!("{} は {name} の元ではありません", v.shown()));
                }
                let (t, n) = trace_norm(&v, &f).ok_or("体の計算ができませんでした")?;
                let q = if trace { t } else { n };
                notes.push(format!("{word}: {} の、{name} の {} 個の埋め込みの{} = {}（係数で計算した厳密な値）", v.shown(), f.degree(), if trace { "和" } else { "積" }, shown(&q)));
                out += &format!("(({})/({}))", q.numerator(), q.denominator());
                rest = &rest[used..];
                continue;
            }
        }
        let c = rest.chars().next().unwrap_or(' ');
        out.push(c);
        rest = &rest[c.len_utf8()..];
    }
    Ok(out)
}

// ---------------------------------------------------------------------------
// ∀n∈ℕ Σ c·αⁿ ∈ ℤ
// ---------------------------------------------------------------------------

const TRUE: &str = "0∈ℤ";
const FALSE: &str = "((1)/(2))∈ℤ";

/// 指数 `a n + b` の a, b（整数）
fn linear(e: &str, n: &str, sheet: &Sheet) -> Option<(i64, i64)> {
    let at = |v: i64| sheet.integer(e, &[(n.to_string(), v)], "冪").ok();
    let (b, one) = (at(0)?, at(1)?);
    // 1 次式だけ（3 点で確かめ、ほかの冪・積の無いこと）
    (at(2)? - one == one - b && at(5)? == b + 5 * (one - b) && !e.contains(['^', '@'])).then_some((one - b, b))
}

/// $\sum_jc_j\alpha_j^n$ の (c, α)
fn powers(text: &str, n: &str, sheet: &Sheet) -> Option<Vec<(Rad, Rad)>> {
    let t = bare(text);
    let mut out: Vec<(Rad, Rad)> = Vec::new();
    let (mut from, mut minus) = (0, false);
    let mut parts = Vec::new();
    for (k, c) in outside(t, |c| "+-−".contains(c)) {
        if !t[from..k].trim().is_empty() {
            parts.push((minus, t[from..k].trim()));
            minus = false;
        }
        minus ^= c != '+';
        from = k + c.len_utf8();
    }
    parts.push((minus, t[from..].trim()));
    for (minus, term) in parts {
        let sign = Rad::rational(Rat::from(if minus { -1 } else { 1 }));
        let has = |t: &str| crate::generic::Scan::new(t).is_some_and(|s| s.names().iter().any(|v| v == n));
        if !has(term) {
            out.push((sign.mul(&number(term, sheet).ok()??), Rad::rational(Rat::ONE)));
            continue;
        }
        if let Some((true, k, x, used)) = call(term).filter(|c| c.3 == term.len()) {
            // Tr(αⁿ) = Σσ(α)ⁿ は、係数だけで見る（下の `trace_rule`）
            let _ = (k, x, used);
            return None;
        }
        // 分数 ((αⁿ)/(c))
        let (body, under) = match outside(bare(term), |c| c == '/')[..] {
            [(k, _)] => (&bare(term)[..k], Some(&bare(term)[k + 1..])),
            _ => (term, None),
        };
        let inner = bare(body);
        if outside(inner, |c| "+-−".contains(c)).iter().any(|x| x.0 > 0) {
            // (αⁿ+βⁿ)/c
            let c = match under {
                Some(u) => number(u, sheet).ok()??.inverse()?,
                None => Rad::rational(Rat::ONE),
            };
            out.extend(powers(inner, n, sheet)?.into_iter().map(|(a, b)| (a.mul(&c).mul(&sign), b)));
            continue;
        }
        let k = inner.rfind("^(")?;
        let exponent = &inner[k + 1..];
        if matching(exponent) != Some(exponent.len() - 1) {
            return None;
        }
        let head = inner[..k].trim_end();
        let open = super::read::last_group(head).unwrap_or_else(|| head.char_indices().rev().take_while(|(_, c)| c.is_alphanumeric() || "_{}".contains(*c)).last().map_or(0, |x| x.0));
        let (coef, base) = (head[..open].trim().trim_end_matches(['*', '·']).trim(), &head[open..]);
        if has(coef) || has(base) || base.is_empty() {
            return None;
        }
        let base = number(base, sheet).ok()??;
        let (a, b) = linear(&exponent[1..exponent.len() - 1], n, sheet)?;
        let mut c = if coef.is_empty() { Rad::rational(Rat::ONE) } else { number(coef, sheet).ok()?? };
        if let Some(u) = under {
            c = c.mul(&number(u, sheet).ok()??.inverse()?);
        }
        out.push((sign.mul(&c).mul(&base.pow(b)?), base.pow(a)?));
    }
    // 同じ底はまとめる
    let mut joined: Vec<(Rad, Rad)> = Vec::new();
    for (c, a) in out {
        match joined.iter_mut().find(|x| x.1 == a) {
            Some(x) => x.0 = x.0.add(&c),
            None => joined.push((c, a)),
        }
    }
    joined.retain(|x| !x.0.is_zero());
    Some(joined)
}

fn integral(q: &Rat) -> bool {
    q.denominator().is_one()
}

/// 漸化式 $a_{m+k}=-c_1a_{m+k-1}-\dots$ の文
fn recurrence(c: &[Rat]) -> String {
    let k = c.len();
    let mut out = String::new();
    for (j, q) in c.iter().enumerate().filter(|x| !x.1.is_zero()) {
        let v = -q.clone();
        let minus = v < Rat::ZERO;
        let size = shown(&if minus { -v } else { v });
        out += match (out.is_empty(), minus) {
            (true, true) => "−",
            (true, false) => "",
            (false, true) => " − ",
            (false, false) => " + ",
        };
        let at = k - 1 - j;
        out += &format!("{}a_{}", if size == "1" { String::new() } else { size }, if at == 0 { "n".into() } else { format!("{{n+{at}}}") });
    }
    format!("a_{{n+{k}}} = {}", if out.is_empty() { "0".into() } else { out })
}

/// 冪の和がいつも整数か。行の全体が $\forall n\in\mathbb N\ \dots\in\mathbb Z$ のときだけ。決められなければ None（今までの道へ）
pub(super) fn whole_numbers(line: &str, sheet: &Sheet) -> Result<Option<(String, String)>, String> {
    let Some(rest) = line.trim().strip_prefix("@forall") else { return Ok(None) };
    let Some(end) = crate::views::set_of_sets::round(rest) else { return Ok(None) };
    let Some((n, set)) = rest[1..end].split_once('∈') else { return Ok(None) };
    let n = n.trim();
    // 調べる番号の始まり
    let start: i64 = match set.trim() {
        "ℕ" | "ℤ_(>0)" | "ℤ_(≥1)" | "ℤ_(>=1)" | "ℤ^(+)" => 1,
        "ℤ_(≥0)" | "ℤ_(>=0)" | "ℕ_0" | "ℕ_(0)" | "ℕ∪⦃0⦄" => 0,
        // ℤ_{≥0} は (ℤ∩[0,∞))
        t => match bare(t).strip_prefix("ℤ∩[").and_then(|t| t.strip_suffix(",∞)")).and_then(|t| t.trim().parse::<i64>().ok()).filter(|v| (0..=64).contains(v)) {
            Some(v) => v,
            None => return Ok(None),
        },
    };
    let body = rest[end + 1..].trim_start_matches([',', ' ', ':']);
    let body = body.trim();
    // 定義のまま書いた ∃m∈ℤ E = m（m = E）も、E ∈ ℤ
    let exists = || {
        let rest = body.strip_prefix("@exists")?;
        let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
        let (m, _) = rest[1..end].split_once('∈').filter(|(_, set)| set.trim() == "ℤ")?;
        let (l, r) = rest[end + 1..].trim_start_matches([',', ' ', ':']).split_once('=')?;
        let (m, l, r) = (m.trim(), l.trim(), r.trim());
        let other = if r == m { l } else if l == m { r } else { return None };
        let free = !crate::generic::Scan::new(other)?.names().iter().any(|w| w == m);
        (free && m != n).then_some(other)
    };
    let Some(e) = body.strip_suffix("∈ℤ").or_else(exists) else { return Ok(None) };
    if !n.chars().all(char::is_alphanumeric) || e.contains(['∈', '=', '<', '>', '∧', '∨', '⇒', '∀', '≤', '≥', '≠']) {
        return Ok(None);
    }
    // 数列の値と、満たす漸化式の係数
    let (value, rule): (Box<dyn Fn(i64) -> Option<Rad>>, Vec<Rad>) = match call(bare(e)) {
        Some((trace, k, x, used)) if used == bare(e).len() => {
            let Some((f, _)) = field(k, sheet)? else { return Ok(None) };
            let Some((base, power)) = split_power(x) else { return Ok(None) };
            let (Some(a), Some((1, 0))) = (number(base, sheet)?, linear(power, n, sheet)) else { return Ok(None) };
            if !f.has(&a) {
                return Err(format!("{} は {} の元ではありません", a.shown(), named(k)));
            }
            let Some(m) = matrix(&a, &f) else { return Ok(None) };
            let rule = if trace {
                characteristic(&m).into_iter().map(Rad::rational).collect()
            } else {
                let Some((_, norm)) = trace_norm(&a, &f) else { return Ok(None) };
                vec![Rad::rational(-norm)]
            };
            (Box::new(move |m| trace_norm(&a.pow(m)?, &f).map(|(t, n)| Rad::rational(if trace { t } else { n }))), rule)
        }
        _ => {
            let Some(list) = powers(e, n, sheet) else { return Ok(None) };
            if list.is_empty() {
                return Ok(None);
            }
            // ∏(t − α_j)
            let mut p = vec![Rad::rational(Rat::ONE)];
            for (_, a) in &list {
                let minus = a.scale(&Rat::from(-1));
                p.push(Rad::rational(Rat::ZERO));
                for j in (1..p.len()).rev() {
                    let add = p[j - 1].mul(&minus);
                    p[j] = p[j].add(&add);
                }
            }
            p.remove(0);
            (Box::new(move |m| list.iter().try_fold(Rad::default(), |s, (c, a)| Some(s.add(&c.mul(&a.pow(m)?))))), p)
        }
    };
    let whole = |r: &Rad| r.as_rational().is_some_and(|q| integral(&q));
    let k = rule.len() as i64;
    let first: Option<Vec<Rad>> = (start..start + k).map(&value).collect();
    let Some(first) = first else { return Ok(None) };
    let rational: Option<Vec<Rat>> = rule.iter().map(Rad::as_rational).collect();
    if let Some(c) = rational.filter(|c| c.iter().all(integral)) {
        if first.iter().all(whole) {
            let said = first.iter().enumerate().map(|(j, v)| format!("a_{} = {}", start + j as i64, v.shown())).collect::<Vec<_>>().join("・");
            return Ok(Some((TRUE.into(), format!("式の値 a_n は、整数の係数の漸化式 {} を満たし、始めの {k} 個（{said}）が整数なので、どの n でも整数", recurrence(&c)))));
        }
    }
    let bad = (start..start + k.max(1) + 24).find_map(|m| value(m).filter(|v| !whole(v)).map(|v| (m, v)));
    Ok(bad.map(|(m, v)| (FALSE.into(), format!("{n} = {m} のとき {} で、整数ではありません", v.shown()))))
}

impl Rad {
    /// 体 `f` の埋め込みごとの値（根号 $p^{a/b}$ を 1 の冪根倍に取り替えたもの・$i\mapsto\pm i$）。数が次数と合わなければ None
    fn conjugates(&self, f: &Field) -> Option<Vec<(f64, f64)>> {
        // 出てくる素数と、指数の分母の最小公倍数
        let mut roots: Vec<(Int, u32)> = Vec::new();
        let mut turned = false;
        for b in &f.basis {
            for ((i, e), _) in b.keyed_parts() {
                turned |= *i;
                for (p, _, d) in e {
                    match roots.iter_mut().find(|r| r.0 == *p) {
                        Some(r) => r.1 = num_integer_lcm(r.1, *d),
                        None => roots.push((p.clone(), *d)),
                    }
                }
            }
        }
        let count = roots.iter().try_fold(if turned { 2u64 } else { 1 }, |c, r| c.checked_mul(u64::from(r.1)).filter(|c| *c <= 100_000))?;
        // 基底の元の、偏角の取り替え（1 周 = 1。虚数単位の符号も）
        let turn = |choice: &[u32], minus: bool, i: bool, e: &[(Int, u32, u32)]| -> Rat {
            let half = if minus && i { Rat::ONE / Rat::from(2) } else { Rat::ZERO };
            let s = e.iter().fold(half, |s, (p, a, b)| {
                let k = roots.iter().position(|r| r.0 == *p).unwrap_or(0);
                s + Rat::from(choice[k] * a) / Rat::from(*b)
            });
            let floor = s.floor();
            s - Rat::from(floor)
        };
        let mut seen: Vec<Vec<Rat>> = Vec::new();
        let mut out = Vec::new();
        for c in 0..count {
            let (minus, mut left) = (turned && c % 2 == 1, if turned { c / 2 } else { c });
            let choice: Vec<u32> = roots
                .iter()
                .map(|r| {
                    let v = (left % u64::from(r.1)) as u32;
                    left /= u64::from(r.1);
                    v
                })
                .collect();
            let key: Vec<Rat> = f.basis.iter().flat_map(|b| b.keyed_parts().map(|((i, e), _)| turn(&choice, minus, *i, e))).collect();
            if seen.contains(&key) {
                continue;
            }
            seen.push(key);
            let mut z = num_complex::Complex64::new(0.0, 0.0);
            for ((i, e), q) in self.keyed_parts() {
                let size = e.iter().fold(q.to_f64().value(), |s, (p, a, b)| s * p.to_f64().value().powf(f64::from(*a) / f64::from(*b)));
                let t = turn(&choice, minus, *i, e);
                // 半周・4 分の 1 周は、丸めずに
                let quarter = (&t * Rat::from(4)).to_f64().value();
                let unit = match quarter {
                    0.0 => num_complex::Complex64::new(1.0, 0.0),
                    1.0 => num_complex::Complex64::new(0.0, 1.0),
                    2.0 => num_complex::Complex64::new(-1.0, 0.0),
                    3.0 => num_complex::Complex64::new(0.0, -1.0),
                    q => num_complex::Complex64::from_polar(1.0, q * std::f64::consts::FRAC_PI_2),
                };
                z += unit * size * if *i { num_complex::Complex64::new(0.0, 1.0) } else { num_complex::Complex64::new(1.0, 0.0) };
            }
            out.push((z.re, z.im + 0.0));
        }
        (out.len() == f.degree()).then_some(out)
    }
}

fn num_integer_lcm(a: u32, b: u32) -> u32 {
    let (mut x, mut y) = (a, b);
    while y > 0 {
        (x, y) = (y, x % y);
    }
    a / x * b
}
