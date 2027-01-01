//! クリフォード代数の行（文書 40 の EA6）: $v^2=g(v,v)$ の決まりの行を見つけ、並べて書いた積 $uv$・$e_1e_2$ をその代数の積として読む。
//!
//! 始め方は 3 通り。どれも**同じ**連立方程式（[`rules::System`]）で $e_ie_j+e_je_i$ と $e_i^2$ の値を解き、同じ計量になる:
//!
//! | 行 | 例 |
//! |---|---|
//! | 生成元の決まり | $e_1^2=1$、$e_2^2=-1$、$e_1e_2=-e_2e_1$ ／ $e_ie_j+e_je_i=2\delta_{ij}$ ／ $\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2g_{\mu\nu}$ ／ $i^2=j^2=k^2=ijk=-1$ |
//! | $v^2$ の決まり | $\forall v\in V,\ v^2=g(v,v)$（$-g$・2 次形式 $q(v)$ も） |
//! | 商 | $\operatorname{Cl}(V,g)=T(V)/\langle v\otimes v-g(v,v)\rangle$ |
//!
//! - 決まりの行が 1 つも無い一覧では、[`fates`] は None を返し、$uv$・$e_1$・$i$・$\gamma$ の読みは今までのまま
//! - 決まりの行があっても、変えるのは、生成元かクリフォードの積を使った行（[`calc::Setting::touched`]）だけ
//! - 符号の約束（$v^2=+g$ か $-g$ か）は決めつけず、行の決まりから読んで、行の下に書く
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`rules`] | 決まりの行の見つけ方と、計量を解く連立方程式 |
//! | [`matrices`] | 自分で決めた行列 $\gamma_0,\gamma_1,\dots$ が決まりを満たすかの確かめ |
//! | [`calc`] | 積・べき・逆元・逆順・計量の値・指数 |
//! | ここ | 行の答え |
//!
//! テストは `core/tests/clifford.rs`

use fieldnum::trees::CollectTree as _;
use std::rc::Rc;

use fieldnum::canonical::Ring;
use fieldnum::exterior::clifford::Form;

use super::answer::{self, Claim};
use super::read::{self, Def, Env, Reader, Sheet};
use super::say::{Sign, Style};
use super::scalar::{power, C};
use super::value::{Elem, Got, Halt, Kind, Value};
use super::{Arrows, Fate, Part, Shown};
use crate::eval::Params;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;

mod calc;
mod matrices;
mod rules;

pub(super) use calc::Setting;
use rules::{Kind as By, Recipe};

/// クリフォードの決まりかもしれない行か（字の並びだけの、早い見分け）
pub(super) fn hint(line: &str) -> bool {
    line.contains("{ideal}")
        || line.contains("@cl ") && (line.contains("@dim") || line.contains(','))
        || line.contains('=') && (line.contains("^(2)") || line.contains('_') || line.contains("vv") || line.contains('+') && line.contains(',')) && rules::shaped(line)
}

/// 決まりを書かずに i, j, k を四元数の単位として使った一覧か
pub(super) fn supposed(lines: &mut dyn Iterator<Item = &str>) -> bool {
    let lines: Vec<String> = lines.map(super::normal).collect();
    rules::units_only(&lines)
}

/// 決まりの行がある一覧か
pub(super) fn page(lines: &[&str], params: &Params) -> bool {
    (lines.iter().any(|l| hint(l)) || supposed(&mut lines.iter().copied())) && rules::find(&lines.iter().filter(|l| !l.is_empty()).map(|l| super::normal(l)).collect::<Vec<_>>(), params).is_some()
}

/// 一覧の行の行き先。決まりの行が無ければ None。クリフォードの行でない所は、中が None
pub(super) fn fates(lines: &[String], params: &Params) -> Option<Vec<Option<Fate>>> {
    if !lines.iter().any(|l| hint(l)) && !supposed(&mut lines.iter().map(String::as_str)) {
        return None;
    }
    let normal: Vec<String> = lines.iter().map(|l| super::normal(l)).collect();
    let Some(recipe) = rules::find(&normal, params) else {
        // 自分で決めた行列なら、決まりではなく、確かめる等式
        let sheet = Sheet::new(normal.iter().map(|l| matrices::spelled(l)).collect(), params);
        let mut out: Vec<Option<Fate>> = sheet.lines.iter().map(|l| matrices::check(l, &sheet, params)).collect();
        if out.iter().any(Option::is_some) {
            // 計量の行 g=diag(1,−1,−1,−1) は、行列の行としては描けない大きさ
            for (k, l) in normal.iter().enumerate().filter(|(_, l)| l.contains("{diag}")) {
                out[k] = matrices::metric(l, &sheet);
            }
        }
        return Some(out);
    };
    let sheet = Sheet::new(recipe.lines.clone(), params);
    Some((0..lines.len()).map(|k| fate(&recipe, &sheet, k, &lines[k])).collect())
}

/// この行を読む体。計量は、決まりの行から解く
fn reader<'a>(recipe: &Recipe, sheet: &'a Sheet<'a>) -> Reader<'a> {
    let (field, _) = super::setting(sheet, &recipe.space.clone().unwrap_or_default());
    let mut r = Reader::new(sheet, field, Some(recipe.n));
    r.sure.set(true);
    r.cliff = Some(recipe.setting());
    let form = recipe.solve(&r);
    if let Some(c) = &r.cliff {
        c.touched.set(false);
        c.dotted.set(false);
        c.imaginary.set(false);
        c.divided.borrow_mut().clear();
        *c.form.borrow_mut() = form.map(Rc::new);
    }
    r.used.borrow_mut().clear();
    r
}

fn touched(r: &Reader) -> bool {
    r.cliff.as_ref().is_some_and(|c| c.touched.get())
}

fn fate(recipe: &Recipe, sheet: &Sheet, k: usize, original: &str) -> Option<Fate> {
    let line = &sheet.lines[k];
    if recipe.foreign(original) {
        return None;
    }
    let r = reader(recipe, sheet);
    if recipe.declared.contains(&k) {
        return Some(declared(recipe, &r, k));
    }
    if recipe.metric.as_deref().is_some_and(|m| matches!(read::definition(line), Some((n, d)) if n == m && super::same_definition(sheet.defs.get(m), &d))) {
        return metric(recipe, &r, line);
    }
    let out = row(recipe, &r, line);
    if !touched(&r) {
        return None;
    }
    if r.cliff.as_ref().is_some_and(|c| c.imaginary.get()) {
        return Some(Fate::Fail("虚数単位 i は、クリフォードの積とはまだ一緒に使えません（i=e_1e_2 のように決めれば、その元として使えます）".into()));
    }
    if r.s.stopped() {
        return Some(Fate::Fail(Halt::Big.text()));
    }
    // u·v は標準の内積か g(u,v) か、計量が標準でなければ決まらない
    let standard = r.form().is_ok_and(|f| f.rows == r.standard(recipe.n));
    if r.cliff.as_ref().is_some_and(|c| c.dotted.get()) && !standard && out.is_ok() {
        let g = recipe.metric.clone().map_or("g".into(), |g| screen_name(&g));
        return Some(Fate::Fail(format!("この代数の計量は標準の内積ではないので、u·v が標準の内積か {g}(u,v) か決まりません。{g}(u,v) と書くか、成分で書いてください")));
    }
    Some(match out {
        Ok(Fate::Mine(mut s)) if recipe.supposed => {
            s.notes.insert(0, "i, j, k を四元数の単位と読みました（i² = j² = k² = ijk = −1）".into());
            Fate::Mine(s)
        }
        Ok(f) => f,
        Err(Halt::Not) => Fate::Fail("クリフォード代数の元を使ったこの書き方は、まだ読めません（積・+・−・∧・x⁻¹・x̃・g(u,v)・= が使えます）".into()),
        Err(e) => Fate::Fail(e.text()),
    })
}

/// 使った名前。決まりの行を決めている定義（計量・空間）も
fn used(recipe: &Recipe, r: &Reader, line: &str, more: &[String]) -> Vec<String> {
    let mut more = more.to_vec();
    more.extend(recipe.metric.iter().chain(&recipe.space).cloned());
    recipe.declared.iter().for_each(|k| more.extend(super::reach(r.sheet, &recipe.lines[*k])));
    super::used(r, line, &more)
}

// ---- 決まりの行 ----

/// 計量の表の文: `e₁² = 1、e₂² = −1、e₁e₂ = −e₂e₁`
fn table(recipe: &Recipe, r: &Reader, form: &Form<C>) -> String {
    let name = |k: usize| Style::Plain.basis(&[k], Sign::Product(recipe.names));
    let zero = |c: &C| r.s.ring.is_zero(c);
    let n = recipe.n;
    let mut out: Vec<String> = (0..n.min(6)).map(|i| format!("{}² = {}", name(i), Style::Plain.coef(&r.s, &form.rows[i][i]))).collect();
    if n > 6 {
        out.push("…".into());
    }
    let mut crossed = false;
    for i in 0..n {
        for j in i + 1..n {
            if zero(&form.rows[i][j]) {
                crossed = true;
            } else if out.len() < 12 {
                let both = r.s.ring.add(&form.rows[i][j], &form.rows[j][i]);
                out.push(format!("{0}{1} + {1}{0} = {2}", name(i), name(j), Style::Plain.coef(&r.s, &both)));
            }
        }
    }
    if crossed && n >= 2 {
        out.push(if form.diagonal(&r.s.ring) {
            if n == 2 { format!("{0}{1} = −{1}{0}", name(0), name(1)) } else { "ちがう番号どうしは、入れ替えると符号が変わる".into() }
        } else {
            "ほかの組は、入れ替えると符号が変わる".into()
        });
    }
    out.join("、")
}

fn declared(recipe: &Recipe, r: &Reader, k: usize) -> Fate {
    let line = &recipe.lines[k];
    let last = recipe.declared.iter().max() == Some(&k);
    let own = read::definition(line).map(|d| d.0).filter(|n| recipe.algebras.contains(n));
    let mut out = Shown { uses: used(recipe, r, line, &[]), name: own.clone(), ..Shown::default() };
    if own.is_none() {
        out.part_of = Some(recipe.tag().into());
    }
    let form = r.form();
    let g = recipe.metric.clone().map(|g| screen_name(&g));
    out.kind = match (recipe.by, &form) {
        (By::Rules, _) => format!("クリフォード代数の積の決まり（生成元 {}）", recipe.generators()),
        (_, Ok(_)) => format!("クリフォード代数 Cl({}{})（{} 次元）", recipe.space.clone().unwrap_or(format!("ℝ{}", super::say::raised(recipe.n))), g.as_ref().map_or(String::new(), |g| format!(", {g}")), power(2, recipe.n)),
        _ => "クリフォード代数の決まり".into(),
    };
    match &form {
        Err(e) if last => out.notes.push(e.text()),
        Err(_) => {}
        Ok(form) => {
            if last {
                out.notes.push(format!("{}。全部で 2{} = {} 次元", table(recipe, r, form), super::say::raised(recipe.n), power(2, recipe.n)));
                out.notes.extend(promise(recipe, r, form));
                if form.rows.iter().flatten().all(|c| r.s.ring.is_zero(c)) {
                    out.notes.push("v² = 0 なので、積は外積 ∧ と同じ".into());
                }
            }
            if let Some(name) = recipe.moving.first().filter(|n| recipe.by == By::Square && matches!(r.sheet.defs.get(*n), Some(Def::Value(_)))) {
                // v を行で決めてあれば、その値も
                if let Ok(Value::Elem(v)) = r.name(name, &Env::new()) {
                    if let Ok(Value::Num(q)) = r.clifford(&v, &v) {
                        out.uses.push(name.clone());
                        out.notes.push(format!("今の {0} = {1} では {0}² = {2}", screen_name(name), r.plain(&v), Style::Plain.coef(&r.s, &q)));
                    }
                }
            }
        }
    }
    out.notes.extend(if last { recipe.notes.clone() } else { Vec::new() });
    if let (Some(t), Ok(_)) = (&recipe.space, &form) {
        out.latex = Some(format!("\\operatorname{{Cl}}({t}{})", recipe.metric.as_ref().map_or(String::new(), |g| format!(",{}", crate::axioms::latex_name(g)))));
    }
    out.uses.sort();
    out.uses.dedup();
    Fate::Mine(Box::new(out))
}

/// 符号の約束の文
fn promise(recipe: &Recipe, r: &Reader, form: &Form<C>) -> Option<String> {
    let name = recipe.metric.clone().unwrap_or("g".into());
    let g = screen_name(&name);
    let unnamed = !r.sheet.defs.contains_key(&name) && !r.sheet.params.contains_key(&name);
    if recipe.by == By::Rules && recipe.metric.is_none() {
        return unnamed.then(|| format!("符号の約束: v² = {g}(v,v) となる計量 {g} を、この決まりから読みます（uv = {g}(u,v) + u∧v）"));
    }
    let quadratic = matches!(r.sheet.defs.get(&name), Some(Def::Function(p, _)) if p.len() == 1);
    let own = if quadratic { None } else { (0..recipe.n).map(|i| (0..recipe.n).map(|j| r.metric_entry(&name, i, j).ok()).collect::<Option<Vec<C>>>()).collect::<Option<Vec<_>>>() };
    let ring = &r.s.ring;
    let same = |minus: bool| own.as_ref().is_some_and(|rows| rows.iter().flatten().zip(form.rows.iter().flatten()).all(|(a, b)| if minus { ring.neg(a) == *b } else { a == b }));
    let args = if quadratic { "v" } else { "v,v" };
    let words = if same(false) || own.is_none() && !recipe.lines.iter().enumerate().any(|(k, l)| recipe.declared.contains(&k) && l.contains(&format!("-{}(", crate::views::written(&name)))) {
        if quadratic { format!("符号の約束: v² = +{g}({args})") } else { format!("符号の約束: v² = +{g}({args})（uv = {g}(u,v) + u∧v）") }
    } else if same(true) || own.is_none() {
        if quadratic { format!("符号の約束: v² = −{g}({args})") } else { format!("符号の約束: v² = −{g}({args})（uv = −{g}(u,v) + u∧v）") }
    } else {
        return None;
    };
    Some(if unnamed && recipe.metric.is_some() { format!("{words}。{g} を決める行が無いので、標準の内積としました") } else { words })
}

/// 計量の行 `g=diag(1,−1,−1,−1)`: 大きい行列は、前からの行列の行では描けない
fn metric(recipe: &Recipe, r: &Reader, line: &str) -> Option<Fate> {
    let (name, Def::Value(_)) = read::definition(line)? else { return None };
    let Ok(Value::Map(m)) = r.name(&name, &Env::new()) else { return None };
    let a = m.matrix()?;
    if a.cols <= 3 && !line.contains("diag") {
        return None;
    }
    if a.cols != a.rows.len() || !a.rows.iter().enumerate().all(|(i, row)| (0..i).all(|j| row[j] == a.rows[j][i])) {
        return Some(Fate::Fail(format!("計量 {} は、対称な行列にしてください（g(u,v) = g(v,u)）", screen_name(&name))));
    }
    let named = r.s.named(&a.rows.iter().flatten().collect::<Vec<_>>());
    if a.cols <= 3 && named.iter().all(|n| r.sheet.params.contains_key(n)) {
        let text = format!("{}={}", crate::views::written(&name), Style::Engine.matrix(&r.s, a));
        return Some(Fate::Pass(text, vec!["クリフォード代数の計量".into()], super::used(r, line, &[])));
    }
    let latex = Style::Latex.matrix(&r.s, a);
    let add = named.iter().filter(|n| !r.sheet.params.contains_key(*n)).cloned().collect();
    Some(Fate::Mine(Box::new(Shown { kind: format!("計量（{0}×{0} の行列。{1} の決まりに使います）", a.cols, recipe.generators()), latex: Some(latex), name: Some(name), uses: super::used(r, line, &[]), add, ..Shown::default() })))
}

// ---- 値と等式の行 ----

fn row(recipe: &Recipe, r: &Reader, line: &str) -> Got<Fate> {
    if line.starts_with("@arrow") {
        let (name, v, body) = read::arrow(line).ok_or(Halt::Not)?;
        return function(recipe, r, line, &name, &[v], &body);
    }
    let t = Scan::new(line).ok_or(Halt::Not)?;
    let n = t.len_tokens();
    // 同じ名前を 2 行で決めた 2 行目は、等式
    match read::definition(line).filter(|(name, d)| super::same_definition(r.sheet.defs.get(name), d)) {
        Some((name, Def::Value(body))) if read::unit(&name).is_none() && !recipe.is_generator(&name) => {
            let v = r.text(&body, &Env::new())?;
            return value(recipe, r, line, Some(&name), &v);
        }
        Some((name, Def::Function(letters, body))) => return function(recipe, r, line, &name, &letters, &body),
        _ => {}
    }
    let relation = t.outside(|x| matches!(x, Tok::Rel(_) | Tok::Sym('≠' | '∈' | '∉' | '≅'))) || t.tok(0) == Some(&Tok::Op("forall".into()));
    if relation {
        return statement(recipe, r, line, &t);
    }
    let v = r.range(&t, 0, n, &Env::new())?;
    value(recipe, r, line, None, &v)
}

/// 決めていない文字のうち、ベクトルとしてしか読めないもの（$g(u,v)$ の引数・∧ の両側）。教科書の「どの $u,v$ でも」
fn implied(recipe: &Recipe, r: &Reader, t: &Scan) -> Vec<String> {
    let free = |k: usize| match t.tok(k) {
        Some(Tok::Var(v)) if !r.sheet.defs.contains_key(v) && !r.sheet.params.contains_key(v) && read::unit(v).is_none() && v != "vec_e" && !matches!(v.as_str(), "x" | "y" | "z") && v.chars().count() == 1 => Some(v.clone()),
        _ => None,
    };
    let metric = |k: usize| matches!(t.tok(k), Some(Tok::Var(v)) if recipe.metric.as_ref().map_or(v.chars().count() == 1 && !r.sheet.defs.contains_key(v) && !r.sheet.params.contains_key(v), |m| m == v));
    let mut out: Vec<String> = Vec::new();
    let mut add = |v: Option<String>| out.extend(v);
    for k in 0..t.len_tokens() {
        match t.tok(k) {
            Some(Tok::LParen) if k > 0 && metric(k - 1) => {
                let Some(close) = t.close(k) else { continue };
                // g(u,v)・q(v) の形だけ
                if (k + 1..close).all(|j| (j - k) % 2 == 1 && free(j).is_some() || (j - k) % 2 == 0 && t.tok(j) == Some(&Tok::Comma)) && (close == k + 4 || recipe.metric.is_some()) {
                    (k + 1..close).step_by(2).for_each(|j| add(free(j)));
                }
            }
            Some(Tok::Sym('∧')) if k > 0 => {
                add(free(k - 1));
                add(free(k + 1));
            }
            _ => {}
        }
    }
    let quantified: Vec<String> = (0..t.len_tokens()).filter(|k| t.tok(*k) == Some(&Tok::Op("forall".into()))).filter_map(|k| if let Some(Tok::Var(v)) = t.tok(k + 2) { Some(v.clone()) } else { None }).collect();
    out.sort();
    out.dedup();
    out.retain(|v| !quantified.contains(v));
    out
}

fn statement(recipe: &Recipe, r: &Reader, line: &str, t: &Scan) -> Got<Fate> {
    // `e_1^2=1, e_2^2=1` のように並べた等式は、1 つずつ
    let parts = rules::pieces(line);
    let mut claims: Vec<Claim> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    let mut scope = Vec::new();
    let mut env = Env::new();
    for v in implied(recipe, r, t) {
        env.insert(v.clone(), Value::Elem(r.moving(&v, recipe.n)));
        names.push(screen_name(&v));
    }
    // ∀ を書いていない u, v は、この代数の空間を動く
    if !names.is_empty() && recipe.space.is_none() {
        scope.push(format!("ℝ{} の中で", super::say::raised(recipe.n)));
    }
    // 座標の入った数の式 x²+y²=v² は、積を計算した図の行として今までの道へ
    let coordinates = t.names().iter().any(|v| coordinate(r, v));
    if let (true, Some(k)) = (coordinates, t.find_outside(|x| matches!(x, Tok::Rel(_)))) {
        if let (Ok(Value::Num(a)), Ok(Value::Num(b)), true) = (r.range(t, 0, k, &env), r.range(t, k + 1, t.len_tokens(), &env), touched(r)) {
            let text = format!("{}{}{}", Style::Engine.coef(&r.s, &a), t.chars(t.start(k), t.end(k)), Style::Engine.coef(&r.s, &b));
            return Ok(Fate::Pass(text, vec!["クリフォードの積を計算して、数の式にしました".into()], used(recipe, r, line, &[])));
        }
    }
    // 不等式などの両辺に積があれば、読めないと言う（成分の積と読む今までの道に渡さない）
    if let Some(k) = t.find_outside(|x| matches!(x, Tok::Rel(o) if *o != crate::parser::Rel::Eq)) {
        let _ = (r.range(t, 0, k, &env), r.range(t, k + 1, t.len_tokens(), &env));
        return Err(Halt::Not);
    }
    if let Some(k) = t.find_outside(|x| *x == Tok::Sym('≠')) {
        return if names.is_empty() { differs(recipe, r, line, t, k) } else { Err(Halt::Not) };
    }
    let base = names.clone();
    let mut wrong = None;
    for text in &parts {
        let s = Scan::new(text).ok_or(Halt::Not)?;
        let every = r.every_index(text, &env, Some(recipe.n))?;
        if let Some((at, _)) = every.first().filter(|x| !x.0.is_empty()) {
            let letters = at.iter().map(|x| screen_name(&x.0)).collect::<Vec<_>>().join(", ");
            let words = format!("どの番号 {letters} でも");
            if !scope.contains(&words) {
                scope.push(words);
            }
        }
        // e_ie_j=−e_je_i は、i≠j の決まり
        let distinct = recipe.soft(text);
        for (at, env) in every {
            if distinct && at.len() > 1 && at.windows(2).any(|w| w[0].1 == w[1].1) {
                continue;
            }
            let mut inner = base.clone();
            let one = answer::claim(r, &s, 0, s.len_tokens(), &env, &mut inner)?;
            if wrong.is_none() && one.iter().any(|c| matches!(c, Claim::Gaps(g) if g.iter().any(|x| !r.s.ring.is_zero(&r.s.cleared(&x.1))))) {
                wrong = r.sides.borrow().clone();
            }
            names = inner;
            let place = at.iter().map(|(l, k)| format!("{} = {}", screen_name(l), k + recipe.names.first - 1)).collect::<Vec<_>>().join(", ");
            let place = if place.is_empty() { place } else { format!("{place} のとき、") };
            claims.extend(one.into_iter().map(|c| match c {
                Claim::Gaps(g) => Claim::Gaps(g.into_iter().map(|(n, c)| (format!("{place}{n}"), c)).collect()),
                Claim::Fixed(v, w) => Claim::Fixed(v, format!("{place}{w}")),
            }));
        }
        if distinct && !scope.iter().any(|s| s.contains("ちがう番号")) {
            scope.push("ちがう番号どうしで".into());
        }
    }
    names.sort();
    names.dedup();
    if !names.is_empty() {
        scope.insert(0, format!("どの {} でも", names.join(", ")));
    }
    if wrong.is_some() {
        r.sides.replace(wrong);
    }
    if r.s.stopped() {
        return Err(Halt::Big);
    }
    if claims.iter().all(|c| matches!(c, Claim::Fixed(true, _))) && !scope.is_empty() {
        claims.clear();
    }
    let mut out = answer::verdict(r, claims, &scope.join("・"));
    out.notes.extend(r.said.take());
    out.notes.extend(divided(r));
    out.uses = used(recipe, r, line, &out.uses);
    // 計算できる値は、右下にも
    Ok(Fate::Mine(Box::new(out)))
}

/// 等しくないこと `j≠±1`（右辺の ± は、どちらとも等しくないこと）。文字の残る差は決めない
fn differs(recipe: &Recipe, r: &Reader, line: &str, t: &Scan, k: usize) -> Got<Fate> {
    let (left, right) = (t.chars(0, t.start(k)), t.from(k + 1));
    let right = right.trim();
    let others = match right.strip_prefix('±') {
        Some(rest) => vec![rest.to_string(), format!("-{rest}")],
        None => vec![right.to_string()],
    };
    let mut same = None;
    for other in others {
        let s = Scan::new(&format!("{left}={other}")).ok_or(Halt::Not)?;
        let claims = answer::claim(r, &s, 0, s.len_tokens(), &Env::new(), &mut Vec::new())?;
        let mut equal = true;
        for c in claims {
            match c {
                Claim::Fixed(v, _) => equal &= v,
                Claim::Gaps(g) => {
                    for (_, gap) in g {
                        let gap = r.s.cleared(&gap);
                        if !r.s.named(&[&gap]).is_empty() {
                            return Err(Halt::Not);
                        }
                        equal &= r.s.ring.is_zero(&gap);
                    }
                }
            }
        }
        if equal {
            same = Some(other);
        }
    }
    let kind = same.map_or("成り立つ（真）".into(), |o| format!("成り立たない（偽）。{} = {} です", screen_name(left.trim()), o.trim()));
    Ok(Fate::Mine(Box::new(Shown { kind, uses: used(recipe, r, line, &[]), ..Shown::default() })))
}

/// 決めていない座標の文字か
fn coordinate(r: &Reader, v: &str) -> bool {
    matches!(v, "x" | "y" | "z") && !r.sheet.params.contains_key(v) && !r.sheet.defs.contains_key(v)
}

/// 文字で割った行の断り
fn divided(r: &Reader) -> Option<String> {
    let all = r.cliff.as_ref()?.divided.borrow().iter().filter(|t| t.chars().count() <= 60).cloned().collect::<Vec<_>>();
    (!all.is_empty()).then(|| format!("割っている {} が 0 でないとき", all.join("・")))
}

/// 値の行・値に名前を付ける行
fn value(recipe: &Recipe, r: &Reader, line: &str, name: Option<&str>, v: &Value) -> Got<Fate> {
    if r.s.stopped() {
        return Err(Halt::Big);
    }
    let head = name.map_or(String::new(), |n| format!("{}=", crate::views::written(n)));
    let uses = used(recipe, r, line, &[]);
    let known = |c: &[&C]| r.field.p().is_none() && r.s.named(c).iter().all(|n| r.sheet.params.contains_key(n));
    match v {
        // 座標の式（y=v^2x のグラフ）
        Value::Num(c) if r.field.p().is_none() && r.s.named(&[c]).iter().any(|n| coordinate(r, n)) || matches!(v, Value::Num(c) if name.is_some_and(|n| matches!(n, "x" | "y" | "z")) && known(&[c])) => {
            let Value::Num(c) = v else { return Err(Halt::Not) };
            Ok(Fate::Pass(format!("{head}{}", Style::Engine.coef(&r.s, c)), vec!["クリフォードの積を計算して、数の式にしました".into()], uses))
        }
        Value::Num(c) if known(&[c]) => {
            let text = Style::Engine.coef(&r.s, c);
            let text = if name.is_some() { format!("{head}@det ⟦{text}⟧") } else { text };
            let mut notes = if r.s.opaque(c) { vec!["クリフォードの積で計算した値".into()] } else { vec![format!("クリフォードの積で計算した値: {}", Style::Plain.coef(&r.s, c))] };
            notes.extend(divided(r));
            Ok(Fate::Pass(text, notes, uses))
        }
        Value::Num(_) | Value::Elem(_) => {
            let Some(e) = v.element(&r.s) else { return Err(Halt::Not) };
            let mut out = element(recipe, r, &e);
            out.name = name.map(Into::into);
            // 平面・空間のベクトルになったら、ほかの行からも使える組に。行には文字の式を出すので、スライダーを動かしても高さが変わらない
            if name.is_some() {
                if let Some(a) = out.arrows.as_ref().filter(|a| a.items.len() > 1) {
                    out.given = Some(format!("{head}({})", a.items.join(",")));
                }
            }
            out.uses = used(recipe, r, line, &out.uses);
            out.notes.extend(divided(r));
            Ok(Fate::Mine(Box::new(out)))
        }
        Value::Space(_) | Value::General(_) => {
            let mut out = answer::value(r, v)?;
            if matches!(v, Value::Space(s) if s.kind == Kind::Base) {
                return Err(Halt::Not);
            }
            out.name = name.map(Into::into);
            out.uses = used(recipe, r, line, &out.uses);
            Ok(Fate::Mine(Box::new(out)))
        }
        Value::Map(m) => {
            let Some(a) = m.matrix().filter(|a| known(&a.rows.iter().flatten().collect::<Vec<_>>())) else { return Err(Halt::Not) };
            Ok(Fate::Pass(format!("{head}{}", Style::Engine.matrix(&r.s, a)), Vec::new(), uses))
        }
        _ => Err(Halt::Not),
    }
}

/// 元の答え: 名前・係数・スライダーの今の値
fn element(recipe: &Recipe, r: &Reader, e: &Elem) -> Shown {
    let (x, sign) = r.terms(e);
    let s = &r.s;
    let vector = e.is_degree(1) && recipe.names.triple.is_none();
    let what = match recipe.names.triple {
        Some(_) => "四元数",
        None if vector && !e.x.is_zero() => "ベクトル",
        None => "クリフォード代数の元",
    };
    let what = if recipe.names.triple.is_some() && !recipe.quaternions(r) { "クリフォード代数の元" } else { what };
    let coefs: Vec<&C> = x.terms.values().collect();
    let mut out = Shown { uses: s.named(&coefs), ..Shown::default() };
    out.add = out.uses.iter().filter(|n| !r.sheet.params.contains_key(*n)).cloned().collect();
    let mut keys: Vec<_> = x.terms.iter().collect();
    keys.sort_by_key(|(k, _)| k.len());
    out.latex = Some(Style::Latex.terms(s, x.terms.iter(), sign));
    if coefs.iter().any(|c| s.opaque(c)) {
        out.kind = what.into();
        out.parts = keys.into_iter().map(|(k, c)| Part { plain: Style::Plain.basis(k, sign), latex: Style::Latex.basis(k, sign), coef: Style::Engine.coef(s, c) }).collect();
    } else {
        out.kind = format!("{what} {}", Style::Plain.terms(s, x.terms.iter(), sign));
        // 直交していない基底では、∧ の形も
        if e.x.terms.keys().any(|k| k.len() > 1) && r.form().is_ok_and(|f| !f.diagonal(&s.ring)) {
            let wedge: Vec<String> = [Style::Plain.terms(s, e.x.terms.iter(), Sign::Wedge)].into();
            let shift = recipe.names.first != 1 || recipe.names.plain != "e";
            if !shift {
                out.notes.push(format!("∧ で書くと {}（直交していない基底では e₁e₂ = g₁₂ + e₁∧e₂）", wedge[0]));
            }
        }
        let now: Option<Vec<(Vec<usize>, C)>> = x.terms.iter().map(|(k, c)| s.at_sliders(c, r.sheet.params).map(|c| (k.clone(), c))).collect();
        // 矢印の先の札に今の成分が出るベクトルには書かない
        if let Some(now) = now.filter(|_| !out.uses.is_empty() && out.add.is_empty() && !(vector && recipe.n <= 3)) {
            let now: Vec<_> = now.into_iter().filter(|(_, c)| !s.ring.is_zero(c)).collect();
            out.notes.push(format!("スライダーの今の値では {}", Style::Plain.terms(s, now.iter().map(|(k, c)| (k, c)), sign)));
        }
    }
    if vector && !e.x.is_zero() && recipe.n <= 3 && out.add.is_empty() && r.field.p().is_none() {
        out.arrows = Some(Arrows { items: e.components(s, recipe.n).iter().map(|c| Style::Engine.coef(s, c)).collect() });
    }
    out
}

/// 関数の行 `f(v)=Rv\tilde R`・`R(t)=cos t−sin t e_1e_2`
fn function(recipe: &Recipe, r: &Reader, line: &str, name: &str, letters: &[String], body: &str) -> Got<Fate> {
    if recipe.metric.as_deref() == Some(name) || letters.iter().any(|l| r.sheet.spaces.contains(l)) {
        return Err(Halt::Not);
    }
    // 引数をベクトルと読むのは、右辺にクリフォードの積が見えるときだけ（`f(x)=x^2` は、いつもの関数）
    let plain = r.text(body, &Env::new());
    let t = Scan::new(body).ok_or(Halt::Not)?;
    if !touched(r) && !implied(recipe, r, &t).iter().any(|v| letters.contains(v)) {
        return Err(Halt::Not);
    }
    let uses = used(recipe, r, line, &[]);
    let head = format!("{}({})", crate::views::written(name), letters.join(","));
    // ベクトルを受ける線型写像なら、行列で書ける
    if let [v] = letters {
        if let Ok(m) = r.linear(name, Some(recipe.n)) {
            let a = m.matrix().ok_or(Halt::Not)?;
            let entries: Vec<&C> = a.rows.iter().flatten().collect();
            if recipe.n <= 3 && a.cols > 1 && r.s.named(&entries).iter().all(|n| r.sheet.params.contains_key(n)) && recipe.names.triple.is_none() {
                let letter = crate::views::written(v);
                let mut notes = vec![if r.s.opaque_any(&entries) { "線型写像です。行列にして計算します".into() } else { format!("線型写像です。行列にすると {}", Style::Plain.matrix(&r.s, a)) }];
                notes.extend(divided(r));
                return Ok(Fate::Pass(format!("{}({letter})={}{letter}", crate::views::written(name), Style::Engine.matrix(&r.s, a)), notes, uses));
            }
            let shown = Style::Latex.matrix(&r.s, a);
            return Ok(Fate::Mine(Box::new(Shown { kind: format!("{}({}) の定義（ベクトルの線型写像）", screen_name(name), screen_name(v)), latex: (!r.s.opaque_any(&entries)).then_some(shown), part_of: Some(name.into()), uses, ..Shown::default() })));
        }
    }
    // 数を受けて元を返す関数・ベクトルを受けて元を返す関数
    let vectors: Env = letters.iter().map(|l| (l.clone(), Value::Elem(r.moving(l, recipe.n)))).collect_tree();
    let v = match plain {
        Ok(v @ Value::Elem(_)) => v,
        first => r.text(body, &vectors).or(first)?,
    };
    if !touched(r) {
        return Err(Halt::Not);
    }
    let Some(e) = v.element(&r.s) else { return Err(Halt::Not) };
    let mut out = element(recipe, r, &e);
    out.kind = format!("{head} の定義。{}", if out.parts.is_empty() { out.kind } else { "クリフォード代数の元を返す関数".into() });
    out.parts.clear();
    out.add.clear();
    out.arrows = None;
    out.latex = None;
    out.part_of = Some(name.into());
    out.uses = uses;
    Ok(Fate::Mine(Box::new(out)))
}

/// 式のままの塊の文。束縛された文字が数なら、その数を入れる（`R(t)=cos t+…` を `R(2)` と呼んだとき）。入れる数が無ければ None
pub(super) fn filled(r: &Reader, t: &Scan, a: usize, b: usize, env: &Env) -> Option<String> {
    let number = |k: usize| match t.tok(k) {
        Some(Tok::Var(v)) => match env.get(v) {
            Some(Value::Num(c)) if !c.letters().iter().any(|l| r.s.moves(*l)) => Some(c.clone()),
            _ => None,
        },
        _ => None,
    };
    if !(a..b).any(|k| number(k).is_some()) || (a..b).any(|k| matches!(t.tok(k), Some(Tok::Var(v)) if env.contains_key(v)) && number(k).is_none()) {
        return None;
    }
    let mut out = String::new();
    let mut from = t.start(a);
    for k in a..b {
        if let Some(c) = number(k) {
            out.push_str(&t.chars(from, t.start(k)));
            out.push_str(&format!("({})", Style::Engine.coef(&r.s, &c)));
            from = t.end(k);
        }
    }
    let end = if b < t.len_tokens() { t.start(b) } else { t.len() };
    out.push_str(&t.chars(from, end));
    for k in a..b {
        if let Some(Tok::Var(v)) = t.tok(k) {
            if r.sheet.params.contains_key(v) || r.sheet.defs.contains_key(v) {
                r.note(v);
            }
        }
    }
    Some(format!("({})", out.trim()))
}
