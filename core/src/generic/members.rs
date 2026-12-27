//! 番号でなく、実数・点で決まる関数の族の 1 つ: $\gamma_a(t)=e_1\cos t+v(a)\sin t$・$g_v(t)=\frac{f(tv)-f(0)}t$。
//!
//! 下付きの文字の値が分かれば（スライダー・ほかの行の `v=(1,0,-1)`）、その行はその値の関数 `{g_vǀ}(t)=…` として、ふつうの定義と同じに描く。
//! 値がまだ無ければ、ベクトルの要る文字は「v（3 成分のベクトル）を決めてください」、数の文字は [`crate::views::steps`] がスライダーを案内する。
//! 番号の文字（i〜q・N など）の、値が数の列 $f_n(x)=x^n$ は、今までどおり段の列。

use super::body::written;
use super::{left_name, World, MARK};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};

/// 番号に使う文字か（i〜q と、大文字 1 つ）
pub(crate) fn numbering(v: &str) -> bool {
    matches!(v, "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q") || v.len() == 1 && v.bytes().all(|b| b.is_ascii_uppercase())
}

/// 族の 1 つに付けた隠れた名前 `g_vǀ` か
pub(crate) fn is(name: &str) -> bool {
    name.strip_suffix(MARK).is_some_and(|n| n.contains('_') && !n.contains(MARK))
}

/// 名前を引数の無い値に決めた行 `v=(1,0,-1)` か
fn gives(line: &str, v: &str) -> bool {
    left_name(line).is_some_and(|n| n == v) && Scan::new(line).is_some_and(|s| s.tok(1) == Some(&Tok::Rel(Rel::Eq)))
}

/// 族の頭 `g_(v)(t)=` なら、名前・下付きの文字・引数・右辺の始まりの字句
fn head(s: &Scan) -> Option<(String, String, Vec<String>, usize)> {
    let (name, args, from) = s.indexed_function()?;
    let Some(Tok::Var(v)) = s.tok(3) else { return None };
    let plain = s.close(2) == Some(4) && !args.contains(v) && *v != name && (v == "w" || crate::equation::coord_index(v).is_none());
    plain.then(|| (name, v.clone(), args, from))
}

/// 引数のどれかが、行列に決めた名前か。$m_A(B)=O$ は、最小多項式に行列 B を入れた等式で、関数の定義ではない
fn takes_matrix(lines: &[&str], args: &[String]) -> bool {
    args.iter().any(|a| lines.iter().any(|l| gives(l, a) && l.replace(' ', "").split_once('=').is_some_and(|(_, r)| r.starts_with('⟦') || r.starts_with("{diag}("))))
}

/// 右辺が点か（書いた組・`e_1` の和・点の式）
fn pointed(world: Option<&mut World>, body: &Scan, args: &[String]) -> bool {
    let unit = |n: &String| n.strip_prefix('e').is_some_and(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit()));
    // 内積・長さの中の e_1 は、値が数
    let bare = || (0..body.len_tokens()).any(|k| matches!(body.tok(k), Some(Tok::Var(n)) if unit(n)) && body.around(k).iter().all(|&o| o == 0 || !matches!(body.tok(o - 1), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_)))));
    body.tuple().is_some() || bare() || world.is_some_and(|w| w.point(&body.from(0), args).ok().flatten().is_some())
}

/// 描く行 `rows` のうち、下付きの文字の値が分かる族を、その値の関数の行に書き直す。返すのは、足した定義の行と、（見せる名前つきの隠れた名前, 下付きの文字）
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<(String, Vec<(String, Vec<String>)>)>, String> {
    if !rows.iter().any(|r| r.contains("_(") && r.contains(")(")) {
        return Ok(None);
    }
    let own = rows.to_vec();
    let lines: Vec<&str> = src.lines().chain(own.iter().map(String::as_str)).map(str::trim).filter(|l| !l.is_empty()).collect();
    let mut world: Option<Option<World>> = None;
    let (mut added, mut names) = (Vec::new(), Vec::new());
    for r in rows.iter_mut() {
        let Some(s) = Scan::new(r.trim()) else { continue };
        let Some((name, v, args, from)) = head(&s) else { continue };
        let Some(body) = Scan::new(&s.from(from)) else { continue };
        // 自分を使う漸化式・同じ名前の別の定義・ほかの機能の行（連立の方程式など）は、今までの道
        let taken = !(crate::expand::definable(&name) || matches!(name.as_str(), "phi" | "theta" | "rho")) || params.contains_key(&name) || lines.iter().any(|l| left_name(l).is_some_and(|n| n == name));
        // 行列 A の最小多項式・固有多項式 m_A(λ)=… は、多項式の等式の主張で、番号の族の定義ではない
        let polynomial = matches!(name.as_str(), "m" | "chi") && takes_matrix(&lines, std::slice::from_ref(&v));
        if taken || polynomial || takes_matrix(&lines, &args) || body.uses(&name).next().is_some() || !crate::views::steps::explicit(r.trim()) {
            continue;
        }
        let given = lines.iter().any(|l| gives(l, &v));
        let slider = params.contains_key(&v);
        let w = world.get_or_insert_with(|| World::read(&lines, params));
        if !given && !slider {
            // 点を受ける関数に渡しているなら、要るのはベクトル
            if let Some(n) = w.as_ref().and_then(|w| w.wanted(&body, &v)) {
                return Err(format!("{}（{n} 成分のベクトル）を決めてください", crate::expand::pretty_name(&v)));
            }
            continue;
        }
        let vector = w.as_ref().is_some_and(|w| w.points.contains_key(&v) || w.matrices.contains(&v)) || lines.iter().any(|l| gives(l, &v) && (l.contains("=(") || l.contains("=⟦")));
        if numbering(&v) && !(given && vector) && !pointed(w.as_mut(), &body, &args) {
            continue;
        }
        let hidden = format!("{name}_{v}{MARK}");
        let line = format!("{{{hidden}}}({})={}", args.iter().map(|a| written(a)).collect::<Vec<_>>().join(","), body.from(0));
        crate::textbook::follow_row(r.trim(), &line);
        added.push(line.clone());
        names.push((hidden, vec![v]));
        *r = line;
    }
    Ok((!added.is_empty()).then(|| (format!("{src}\n{}", added.join("\n")), names)))
}

/// 下付きの文字が点の族の名前（値を決めた行があるか、点を受ける関数に渡している）。使う所 `g_(w)(2)` は、w を渡した関数
pub(super) fn by_point(lines: &[&str], params: &Params) -> Vec<String> {
    let heads: Vec<(String, String, Scan)> = lines.iter().filter(|l| l.contains("_(") && l.contains(")(")).filter_map(|l| {
        let s = Scan::new(l)?;
        let (name, v, args, from) = head(&s)?;
        let body = Scan::new(&s.from(from))?;
        (body.uses(&name).next().is_none() && !params.contains_key(&v) && !takes_matrix(lines, &args)).then_some((name, v, body))
    }).collect();
    if heads.is_empty() {
        return Vec::new();
    }
    let world = World::read(lines, params);
    heads.into_iter().filter(|(_, v, body)| world.as_ref().is_some_and(|w| w.points.contains_key(v) || w.wanted(body, v).is_some())).map(|h| h.0).collect()
}

impl World<'_> {
    /// 文 `body` の中で、文字 `v` が、n 成分の点を受ける関数の引数に入っているときの n
    fn wanted(&self, body: &Scan, v: &str) -> Option<usize> {
        body.uses(v).find_map(|k| {
            body.around(k).into_iter().find_map(|o| {
                let Some(Tok::Var(f)) = o.checked_sub(1).and_then(|j| body.tok(j)) else { return None };
                let parts = body.arguments(o, body.close(o)?);
                let j = parts.iter().position(|a| Scan::new(a).is_some_and(|a| a.uses(v).next().is_some()))?;
                self.point_size(f, j)
            })
        })
    }
}
