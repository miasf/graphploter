//! 確率積分の分布（文書 41 の CG9）: $\int_0^\infty e^{-t}\,dW_t\sim N(0,\frac12)$ の行と、端が ∞ の積分だけの行。
//!
//! 中身が道に依らない（時間だけの）積分と、ブラウン運動の値の 1 次結合は、独立な正規分布の和の極限なので正規分布。平均と分散（等長性
//! $V=\int f^2\,dt$）を式で求めて、右辺の母数と比べる。中身が道に依るものは、平均・分散か 4 次のモーメントが違うと示せたときだけ「偽」、
//! ほかは「決められません」。標本の形が似ていることは、どちらの根拠にもしない

use super::super::random::{num, short};
use super::super::sde::{is_noise, meaning_of, state_letter, Kind, Meaning};
use super::super::{split_args, split_outside, Row};
use super::form::{self, nodes, only_paths, symbolic, Reached};
use super::{hidden_note, opened, parsed, written, ENDLESS};
use crate::diff::{diff, mul, sub};
use crate::eval::Params;
use crate::parser::Expr;
use crate::scene::{Layer, Role, Scene, P3};

/// 式が、いつも正規分布か（形で分かるときだけ真）
fn gaussian(e: &Expr) -> bool {
    if !only_paths(e) {
        return false;
    }
    let all = nodes(e);
    let hole = |k: usize| format!("sdepart{k}");
    let whole = e.rewrite(&|n| all.iter().position(|m| m == n).map(|k| Expr::Var(hole(k))));
    let linear = (0..all.len()).all(|k| diff(&whole, &hole(k)).is_ok_and(|c| (0..all.len()).all(|j| !c.uses_var(&hole(j)))));
    let fixed = |b: &Expr| {
        let mut vars = Vec::new();
        b.collect_vars(&mut vars);
        !vars.iter().any(|v| v.starts_with("sdestate_"))
    };
    !all.is_empty()
        && linear
        && all.iter().all(|n| match meaning_of(n) {
            Some((Meaning::Wiener(_), ..)) => true,
            Some((Meaning::Integral(i), ..)) => i.inner.is_empty() && match i.kind {
                Kind::Ito | Kind::Strat => is_noise(&i.by) && fixed(&i.body),
                // ∫ W_t dt も正規分布
                Kind::Time => {
                    let mut vars = Vec::new();
                    i.body.collect_vars(&mut vars);
                    let own: Vec<&String> = vars.iter().filter(|v| v.starts_with("sdestate_")).collect();
                    own.iter().all(|v| v.strip_prefix("sdestate_").is_some_and(|n| is_noise(n) && state_letter(n) == **v) && diff(&i.body, v).is_ok_and(|c| fixed(&c)))
                }
            },
            _ => false,
        })
}

/// 平均か分散の式と、値（文字が残れば NaN）
fn moment(e: &Expr, spread: bool, params: &Params) -> Result<Option<(Expr, f64)>, String> {
    let factors: Vec<&Expr> = if spread { vec![e, e] } else { vec![e] };
    if let Ok((v, e)) = symbolic(&factors, spread, params, false) {
        return Ok(Some((e, v)));
    }
    match form::moment(e, spread, params) {
        Reached::Found(f) => Ok(f.form.map(|e| (e, f.value))),
        Reached::Endless => Err(ENDLESS.into()),
        _ => Ok(None),
    }
}

/// 道の入らない 2 つの式が等しいか（どちらとも示せなければ `None`）
fn equal(a: &Expr, b: &Expr, params: &Params) -> Option<bool> {
    use crate::exact::vanish::{decide, expr_with, Zero};
    use crate::limits_state::{eval, same};
    let d = sub(a.clone(), b.clone());
    let mut vars = Vec::new();
    d.collect_vars(&mut vars);
    if let Ok((t, s)) = expr_with(&d, params, &vars) {
        match decide(&t, &s, &[], params) {
            Zero::Always(_) => return Some(true),
            Zero::Never(..) => return Some(false),
            Zero::Unknown => {}
        }
    }
    let state = |e: &Expr| eval::of_expr(e, params, eval::WORK).0.ok();
    same(&state(a)?, &state(b)?)
}

/// `N(m,v)` の母数の文
fn law(text: &str) -> Option<[String; 2]> {
    let t: String = text.trim().chars().filter(|c| *c != ' ').collect();
    let inner = t.strip_prefix("{N}").or_else(|| t.strip_prefix('N'))?.strip_prefix('(')?.strip_suffix(')')?.to_string();
    let v = split_args(&inner)?;
    let [m, s] = v.as_slice() else { return None };
    Some([m.text.clone(), s.text.clone()])
}

/// 行 `@ito(…)∼N(m,v)`
pub(super) fn row(row: &Row) -> Result<Option<Scene>, String> {
    let Some(sides) = split_outside(row.source, '∼').filter(|s| s.len() == 2) else { return Ok(None) };
    let left = &sides[0].text;
    if !written(left) || left.contains(['=', ',']) && split_args(left).is_none_or(|v| v.len() > 1) {
        return Ok(None);
    }
    let Some([m, v]) = law(&sides[1].text) else {
        return Err("確率積分の分布は、正規分布 N(平均, 分散) と比べる形で書いてください（例: ∫_0^∞ e^{-t} dW_t ∼ N(0, 1/2)）".into());
    };
    let params = row.params;
    let mut notes = Vec::new();
    let e = opened(&parsed(row, left, &mut notes)?, params)?;
    let number = |t: &str| -> Result<Expr, String> { opened(&crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?, params) };
    let (m, v) = (number(&m)?, number(&v)?);
    if !nodes(&m).is_empty() || !nodes(&v).is_empty() {
        return Err("正規分布 N(平均, 分散) の母数に、道ごとに変わる値は使えません".into());
    }
    let normal = gaussian(&e);
    let (mean, var) = (moment(&e, false, params)?, moment(&e, true, params)?);
    let shown = |e: &Expr| form::plain(e, params).unwrap_or_else(|| "…".into());
    let mut why = String::new();
    let mut open = false;
    for (name, own, want) in [("平均", &mean, &m), ("分散", &var, &v)] {
        match own.as_ref().map(|(e, _)| (e, equal(e, want, params))) {
            Some((_, Some(true))) => {}
            Some((e, Some(false))) => {
                why = format!("{name}は {}", shown(e));
                break;
            }
            _ => open = true,
        }
    }
    // 正規分布なら E[(X − m)⁴] = 3V²
    if why.is_empty() && !normal {
        if let (Some((m, _)), Some((v, _))) = (&mean, &var) {
            let c = sub(e.clone(), m.clone());
            let want = mul(num(3.0), mul(v.clone(), v.clone()));
            if let Ok((_, fourth)) = symbolic(&[&c, &c, &c, &c], false, params, false) {
                if equal(&fourth, &want, params) == Some(false) {
                    why = format!("正規分布なら 4 次のモーメント E[(X − E[X])⁴] は 3V² = {} ですが、{} です", shown(&want), shown(&fourth));
                }
            }
        }
    }
    let mut s = Scene::new(if !why.is_empty() {
        format!("成り立たない（偽）。{why}")
    } else if normal && !open {
        "成り立つ（真）。正規分布に従う".to_string()
    } else {
        "真か偽か、この方法では決められません".into()
    });
    s.note(if normal { "中身が道に依らない積分は、独立な正規分布の和の極限なので正規分布。平均 0・分散 ∫f² dt（等長性）を式で比べました" } else { "中身が道に依る積分なので、正規分布とは限りません。平均・分散・4 次のモーメントを式で比べました" });
    if let (Some((_, m)), Some((_, v)), true) = (mean, var, normal) {
        bell(row, m, v, &mut s);
    }
    hidden_note(&mut s);
    Ok(Some(s))
}

/// 端が ∞ の積分だけの行: 道の値の代わりに、分布
pub(super) fn endless(row: &Row, e: &Expr) -> Result<Scene, String> {
    let params = row.params;
    let normal = gaussian(e);
    let found = match (moment(e, false, params)?, moment(e, true, params)?) {
        (Some(m), Some(v)) => Some((m, v)),
        _ => tail(e, params)?.map(|v| ((num(0.0), 0.0), v)),
    };
    let Some(((mean, m), (var, v))) = found else {
        return Err("∞ までの確率積分は、平均と分散が式で求まるときだけ答えられます（中身の 2 乗の平均の積分 ∫E[f²]dt を計算できません）".into());
    };
    let shown = |e: &Expr, v: f64| form::plain(e, params).filter(|t| t.chars().count() < 24).unwrap_or_else(|| short(v));
    let mut s = Scene::new(if normal { format!("正規分布 N({}, {}) に従う", shown(&mean, m), shown(&var, v)) } else { format!("平均 {}・分散 {}", shown(&mean, m), shown(&var, v)) });
    s.note(if normal {
        "∞ までの確率積分は、∫_0^T の T → ∞ の極限（2 乗平均）。中身が道に依らないので正規分布で、分散は ∫f² dt（等長性）"
    } else {
        "∞ までの確率積分は、∫_0^T の T → ∞ の極限（2 乗平均）。中身が道に依るので、正規分布とは限りません"
    });
    s.note("1 本の道の値は、終わりまで足せないので出しません（∫_0^T の行なら出ます）");
    if normal {
        bell(row, m, v, &mut s);
    }
    hidden_note(&mut s);
    Ok(s)
}

/// 積分 1 つだけの式 $\int_a^\infty f\,dW$ の分散 $\int_a^\infty E[f^2]\,dt$。発散すれば誤り
fn tail(e: &Expr, params: &Params) -> Result<Option<(Expr, f64)>, String> {
    use crate::limits_state::{eval, State};
    let Some((Meaning::Integral(i), at, _)) = meaning_of(e) else { return Ok(None) };
    let Some(g) = form::second_moment(&i, params) else { return Ok(None) };
    let whole = Expr::Binder { op: "int".into(), var: "t".into(), args: vec![i.from.clone(), at.clone()], body: Box::new(g) };
    match eval::of_expr(&whole, params, eval::WORK).0 {
        Ok(State::Value(t)) => {
            let Some(v) = crate::exact::ball::value(&t, 80).ok().filter(|v| v.is_real()).map(|v| v.to_f64().0) else { return Ok(None) };
            Ok(crate::parser::parse_with(&crate::exact::latex::to_engine(&t), &[]).ok().map(|e| (e, v)))
        }
        Ok(State::Infinite(_)) => Err(ENDLESS.into()),
        _ => Ok(None),
    }
}

/// 密度の曲線と、平均から標準偏差 1 つ分の塗り
fn bell(row: &Row, m: f64, v: f64, s: &mut Scene) {
    if !row.draw || !m.is_finite() || !v.is_finite() || v <= 0.0 {
        return;
    }
    let sd = v.sqrt();
    let at = |x: f64| (-(x - m).powi(2) / (2.0 * v)).exp() / (std::f64::consts::TAU * v).sqrt();
    let xs = |a: f64, b: f64, n: usize| (0..=n).map(move |k| a + (b - a) * k as f64 / n as f64);
    let line: Vec<P3> = xs(m - 5.0 * sd, m + 5.0 * sd, 240).map(|x| row.place(&[x, at(x)])).collect();
    let inside: Vec<f64> = xs(m - sd, m + sd, 48).collect();
    let mut fill: Vec<P3> = Vec::new();
    for w in inside.windows(2) {
        let [a, b, c, d] = [[w[0], 0.0], [w[1], 0.0], [w[1], at(w[1])], [w[0], at(w[0])]].map(|p| row.place(&p));
        fill.extend([a, b, c, a, c, d]);
    }
    s.fill(Layer::new(Role::Main, &fill).named("平均から標準偏差 1 つ分（確率 約 0.683）"));
    s.line(Layer::new(Role::Main, &line).named("密度"));
    s.note(format!("標準偏差 {}", short(sd)));
}
