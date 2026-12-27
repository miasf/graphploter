//! 複素関数の、実数の写像としてのヤコビ行列式 $\det_{\mathbb R}Df=\lvert f_z\rvert^2-\lvert f_{\bar z}\rvert^2$。
//!
//! - $f(z)=\dots$ の行があれば、$x,y$ の式（点 $Df(p)$ なら値）に。等式の行は、残りの $z$ も $x+iy$ と読んで、両辺を比べる
//! - 式を決めずに「$f$ は正則」と書いてあれば $f_{\bar z}=0$ なので $\lvert f'(z)\rvert^2$

use super::*;
use crate::derivatives::wirtinger::{split, BAR, Z};
use crate::exact::term::{add, mul, neg};
use crate::exact::{commands, diff, vanish};

/// 書き方 `@det Df`・`@det (Df)`・`@det Df(p)` 1 つ: 関数の名前・点・字句の始まりと終わり
fn find(s: &Scan, from: usize) -> Option<(String, Option<String>, usize, usize)> {
    (from..s.len_tokens()).find_map(|k| {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "det") {
            return None;
        }
        let wrapped = s.tok(k + 1) == Some(&Tok::LParen);
        let d = k + 1 + usize::from(wrapped);
        let (Some(Tok::Var(v)), Some(Tok::Var(f))) = (s.tok(d), s.tok(d + 1)) else { return None };
        if v != "D" {
            return None;
        }
        let (at, end) = match s.tok(d + 2) {
            Some(Tok::LParen) => {
                let e = s.close(d + 2)?;
                (Some(s.chars(s.end(d + 2), s.start(e))), e)
            }
            _ => (None, d + 1),
        };
        if wrapped && s.tok(end + 1) != Some(&Tok::RParen) {
            return None;
        }
        Some((f.clone(), at, k, end + usize::from(wrapped)))
    })
}

/// 「f は正則」の行の、関数の名前
fn holomorphic(page: &Page) -> Vec<String> {
    page.lines
        .iter()
        .filter_map(|l| {
            let t = tight(l);
            let inner = t.strip_prefix("{invertible}(").and_then(|r| r.strip_suffix(')')).or_else(|| ["は正則", "が正則", "は正則関数", "が正則関数"].iter().find_map(|w| t.strip_suffix(w)))?;
            crate::views::set_of_sets::name_of(inner.strip_suffix("(z)").unwrap_or(inner))
        })
        .collect()
}

fn half_plane(t: &Term) -> Term {
    // z = x + iy
    let (x, y) = (sym("x"), sym("y"));
    let z = add(vec![x.clone(), mul(vec![i(), y.clone()])]);
    let bar = add(vec![x, neg(mul(vec![i(), y]))]);
    commands::expand(&diff::subst(&diff::subst(t, Z, &z), BAR, &bar))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    if !rows.iter().any(|r| r.contains("@det") && r.contains('D')) || page.taken("D") {
        return Ok(edit);
    }
    let claimed = holomorphic(page);
    for (r, line) in rows.iter().enumerate() {
        let Some(s) = Scan::new(line) else { continue };
        let Some((f, _, _, _)) = find(&s, 0) else { continue };
        let known = page.function(&f).filter(|(a, body)| a.len() == 1 && (matches!(a[0].as_str(), "z" | "w" | "zeta") || body.contains("conj")) && crate::views::set_of_sets::split(body.strip_prefix('(').and_then(|b| b.strip_suffix(')')).unwrap_or("0"), |c| c == ',').len() == 1);
        let abstract_f = known.is_none() && !page.taken(&f) && claimed.contains(&f);
        if known.is_none() && !abstract_f {
            continue;
        }
        let told = Told { names: vec![f.clone()], notes: vec![if abstract_f { "f は正則なので、コーシー・リーマンの方程式から det Df = |f′(z)|²".replace('f', &crate::expand::screen_name(&f)) } else { "複素関数を実数の写像と見た行列式 det Df = |f_z|² − |f_z̄|²".replace("Df", &format!("D{f}")).replace("f_z", &format!("{f}_z")) }] };
        let (mut out, mut from, mut at) = (String::new(), 0, 0);
        while let Some((g, point, k, end)) = find(&s, at) {
            if g != f {
                break;
            }
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&match (&known, &point) {
                (None, p) => format!("abs({f}'({}))^(2)", p.as_deref().unwrap_or("z")),
                (Some(_), p) => {
                    let t = determinant(page, &f)?;
                    match p {
                        // 点の値: z と z̄ に入れる
                        Some(p) => {
                            let v = page.term(p, &[])?;
                            let bar = crate::exact::assume::conjugate(&v, &Default::default()).ok_or("点の共役を計算できません")?;
                            text(&neat(&diff::subst(&diff::subst(&t, Z, &v), BAR, &bar)))
                        }
                        None => text(&neat(&half_plane(&t))),
                    }
                }
            });
            from = s.end(end);
            at = end + 1;
        }
        out.push_str(&s.chars(from, s.len()));
        if abstract_f {
            edit.rows.push((r, unknown(page, &out, &f)?, told));
            continue;
        }
        // 正則でない f には、f′(z) が無い
        if known.is_some() && tight(&out).contains(&format!("{f}'(")) {
            let (args, _) = page.function(&f).ok_or("関数が決まっていません")?;
            let t = split(&page.term(&format!("{}({})", crate::views::written(&f), args[0]), &[(&args[0], sym(Z), Props::NONE)])?, false)?;
            if !vanish::vanishes(&neat(&diff::diff(&t, BAR).map_err(why)?)) {
                return Err(format!("{0} は正則でない（∂{0}/∂z̄ が 0 でない）ので、{0}′(z) がありません", crate::expand::screen_name(&f)));
            }
        }
        // 等式の、残りの z は x + iy
        let used_z = names(&out).iter().any(|n| n == "z") && !page.taken("z");
        match sides(&out).filter(|_| used_z) {
            None => edit.rows.push((r, out, told)),
            Some((a, b)) => {
                let put = |t: &str| -> Result<Term, String> {
                    let t = page.term(t, &[("z", sym(Z), Props::NONE), ("x", sym("x"), Props::REAL), ("y", sym("y"), Props::REAL)])?;
                    Ok(half_plane(&split(&t, false)?))
                };
                let d = add(vec![put(a)?, neg(put(b)?)]);
                let real = crate::exact::assume::Assumptions::new().with("x", Props::REAL).with("y", Props::REAL);
                let kind = page.with("0", |_| {
                    Ok(match vanish::decide(&commands::expand(&d), &real, &[], page.params) {
                        vanish::Zero::Always(_) => "成り立つ（真）。どの z = x+iy でも等しい".to_string(),
                        vanish::Zero::Never(p, _) => format!("成り立たない（偽）。{} で左右が違います", vanish::point_text(&p)),
                        vanish::Zero::Unknown => "真偽を決められません".into(),
                    })
                })?;
                edit.rows.push((r, said(kind, String::new()), told));
            }
        }
    }
    Ok(edit)
}

/// $\lvert f_z\rvert^2-\lvert f_{\bar z}\rvert^2$（$z,\bar z$ の式）
fn determinant(page: &Page, f: &str) -> Result<Term, String> {
    let (args, _) = page.function(f).ok_or("関数が決まっていません")?;
    let t = page.term(&format!("{}({})", crate::views::written(f), args[0]), &[(&args[0], sym(Z), Props::NONE)])?;
    let t = split(&t, false)?;
    let size = |v: &str| -> Result<Term, String> {
        let d = diff::diff(&t, v).map_err(|_| "この式の微分は、まだ計算できません".to_string())?;
        // 共役は、Z と BAR を入れ替えて i を −i に
        Ok(mul(vec![d.clone(), swapped(&d)?]))
    };
    Ok(commands::expand(&add(vec![size(Z)?, neg(size(BAR)?)])))
}

/// $z,\bar z$ の式の共役
fn swapped(t: &Term) -> Result<Term, String> {
    let c = split(&diff::subst(&diff::subst(t, BAR, &sym("#bar")), Z, &sym(Z)), true)?;
    Ok(diff::subst(&c, "#bar", &sym(Z)))
}

/// 式の決まっていない正則な f の行: $\lvert f'(z)\rvert^2$ と、残りの式を比べる
fn unknown(page: &Page, line: &str, f: &str) -> Result<String, String> {
    let shown = format!("|{f}′(z)|²");
    let Some((a, b)) = sides(line) else {
        let whole = tight(line) == format!("abs({f}'(z))^(2)");
        return Ok(if whole { said(format!("値は {shown}（{f} は正則）"), format!(r"\left|{f}'(z)\right|^{{2}}")) } else { line.to_string() });
    };
    // f'(z) を 1 つの複素数の文字に。ほかに z が残れば、f を決めないと比べられない
    let put = |t: &str| -> Result<Term, String> {
        let t = t.replace(&format!("{f}'(z)"), "{fǀd}").replace(&format!("{f}' (z)"), "{fǀd}");
        if names(&t).iter().any(|n| n == f || n == "z") {
            return Err(format!("{f} の式を決めていないので、比べられません（{shown} です）"));
        }
        split(&page.term(&t, &[("fǀd", sym(Z), Props::NONE)])?, false)
    };
    let d = commands::expand(&half_plane(&add(vec![put(a)?, neg(put(b)?)])));
    if vanish::vanishes(&d) {
        return Ok(said(format!("成り立つ（真）。{f} が正則なら、det D{f} = {shown}"), String::new()));
    }
    Ok(said(format!("いつも成り立つ式ではありません。{f} が正則なら、det D{f} = {shown} です"), String::new()))
}
