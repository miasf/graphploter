//! 文字の入った行列の核と階数 $\ker A$・$\operatorname{rank}A$・$\dim\ker A$ を、文字の値で場合に分けて答える。
//!
//! 掃き出し法で、0 でないと分かっている成分（数）を先に軸に選ぶ。文字の式 $p$ しか残らなければ、$p\ne0$（割ってよい）と、
//! $p$ の因子ごとの $q=0$ に分ける。$q=0$ の側では、$q$ が 1 つの文字について解ければその文字を消し、解けなければ $q$ で割り切れる成分を 0 とする。
//! 条件が 2 つ以上重なって、割り切れるかだけでは 0 か決まらないときは、答えない（None）。
//! 近似は使わない。係数は平方根の数の複素数

use fieldnum::trees::CollectTree as _;
use super::field::{Field, Poly};
use super::pieces::{fraction, leading, rational, text, Pc};
use crate::complex_rows::{said, Page, Told};
use crate::views::singular::numbers::{self, Cx};

/// 場合の数の目安（超えれば答えない）
const CASES: usize = 24;

#[derive(Clone, Default)]
struct State {
    /// 0 とした式（書いた順）・0 でないとした式
    zero: Vec<Pc>,
    apart: Vec<Pc>,
    /// 文字について解けなかった条件
    kept: Vec<Pc>,
}

/// 場合 1 つの答え: 条件・階数・核の基底
struct Leaf {
    state: State,
    rank: usize,
    kernel: Vec<Vec<Pc>>,
}

struct Work {
    rows: Vec<Vec<Pc>>,
    /// 軸の（行, 列）
    pivots: Vec<(usize, usize)>,
}

fn same(p: &Pc, q: &Pc) -> bool {
    p.monic() == q.monic()
}

/// 既約な因子（係数が有理数でなければ、1 次式だけ）
fn factors(p: &Pc) -> Option<Vec<Pc>> {
    match rational(p) {
        Some(q) => Some(super::factor::factors(&q)?.into_iter().map(|r| super::factor::from_exact(&r.poly).map(&Cx::of)).collect()),
        None if p.degree() == 1 => Some(vec![p.monic()]),
        None => None,
    }
}

/// 0 でないと分かっている式か
fn unit(p: &Pc, s: &State) -> bool {
    if p.is_zero() {
        return false;
    }
    p.as_constant().is_some() || factors(p).is_some_and(|v| v.iter().all(|q| s.apart.iter().any(|a| same(a, q))))
}

/// 条件の下で 0 になる成分を 0 に
fn reduced(p: &Pc, s: &State) -> Pc {
    if s.kept.iter().any(|q| p.over(q).is_some()) { Poly::zero(p.n) } else { p.clone() }
}

/// 条件 q = 0 を足す。成り立たない組み合わせなら Some(false)、答えられなければ None
fn impose(q: &Pc, s: &mut State, w: &mut Work) -> Option<bool> {
    let n = q.n;
    s.zero.push(q.clone());
    // q = c x_k + r（c は数、r は x_k を含まない）なら x_k = −r/c
    let solved = (0..n).rev().find_map(|k| {
        let own: Vec<_> = q.t.iter().filter(|(e, _)| e[k] > 0).collect();
        let [(e, c)] = own[..] else { return None };
        if e.iter().sum::<u32>() != 1 {
            return None;
        }
        let rest = Poly { n, t: q.t.iter().filter(|(e, _)| e[k] == 0).map(|(e, c)| (e.clone(), c.clone())).collect_tree() };
        Some((k, rest.scale(&Field::inverse(c)?.neg())))
    });
    if let Some((k, by)) = solved {
        let into: Vec<Pc> = (0..n).map(|j| if j == k { by.clone() } else { Poly::var(n, j) }).collect();
        let put = |p: &Pc| p.composed(&into, n);
        w.rows.iter_mut().flatten().for_each(|p| *p = put(p));
        for p in s.apart.iter_mut() {
            *p = put(p);
            if p.is_zero() {
                return Some(false);
            }
        }
        s.apart.retain(|p| p.as_constant().is_none());
        let kept = std::mem::take(&mut s.kept);
        for p in kept {
            let p = put(&p);
            if p.is_zero() {
                continue;
            }
            if p.as_constant().is_some() {
                return Some(false);
            }
            // 代入で分かれた条件は、因子が 1 つのときだけ
            let v = factors(&p)?;
            let [p] = &v[..] else { return None };
            s.zero.pop();
            if !impose(p, s, w)? {
                return Some(false);
            }
        }
    } else {
        if !s.kept.is_empty() {
            return None;
        }
        s.kept.push(q.clone());
        if s.apart.iter().any(|p| p.over(q).is_some()) {
            return Some(false);
        }
    }
    let state = s.clone();
    w.rows.iter_mut().flatten().for_each(|p| *p = reduced(p, &state));
    Some(true)
}

fn go(mut w: Work, mut s: State, out: &mut Vec<Leaf>) -> Option<()> {
    let (m, n) = (w.rows.len(), w.rows[0].len());
    loop {
        if out.len() > CASES {
            return None;
        }
        let open: Vec<(usize, usize)> = (0..m).filter(|r| !w.pivots.iter().any(|p| p.0 == *r)).flat_map(|r| (0..n).map(move |c| (r, c))).filter(|(r, c)| !w.rows[*r][*c].is_zero()).collect();
        if open.is_empty() {
            let kernel = (0..n).filter(|c| !w.pivots.iter().any(|p| p.1 == *c)).map(|free| {
                let k = w.rows[0][0].n;
                // x_free = Π p、x_軸 = −a Π(ほかの p)
                let own: Vec<(usize, Pc, Pc)> = w.pivots.iter().map(|(r, c)| (*c, w.rows[*r][*c].clone(), w.rows[*r][free].clone())).collect();
                let whole = own.iter().filter(|x| !x.2.is_zero()).fold(Poly::constant(k, Cx::one()), |a, x| a.mul(&x.1));
                let mut v = vec![Poly::zero(k); n];
                v[free] = whole.clone();
                for (c, p, a) in &own {
                    if !a.is_zero() {
                        v[*c] = whole.over(p).unwrap_or_else(|| whole.clone()).mul(a).neg();
                    }
                }
                tidied(v)
            }).collect();
            out.push(Leaf { rank: w.pivots.len(), state: s, kernel });
            return Some(());
        }
        // 数の軸 → 0 でないと分かっている軸 → 文字の式の、いちばん短いもの
        let pick = open.iter().find(|(r, c)| w.rows[*r][*c].as_constant().is_some()).or_else(|| open.iter().find(|(r, c)| unit(&w.rows[*r][*c], &s)));
        let Some(&(r, c)) = pick else {
            let (r, c) = *open.iter().min_by_key(|(r, c)| { let p = &w.rows[*r][*c]; (p.degree(), p.t.len()) })?;
            let v = factors(&w.rows[r][c])?;
            // どれかの因子が 0（前の因子は 0 でないとして、重ならないように分ける）
            let mut before = s.clone();
            for q in v.iter().filter(|q| !s.apart.iter().any(|a| same(a, q))) {
                let mut state = before.clone();
                let mut next = Work { rows: w.rows.clone(), pivots: w.pivots.clone() };
                if impose(q, &mut state, &mut next)? {
                    go(next, state, out)?;
                }
                before.apart.push(q.clone());
            }
            s = before;
            continue;
        };
        let p = w.rows[r][c].clone();
        let own = w.rows[r].clone();
        let number = p.as_constant().and_then(|c| Field::inverse(&c));
        for i in (0..m).filter(|i| *i != r) {
            let a = w.rows[i][c].clone();
            if a.is_zero() {
                continue;
            }
            for j in 0..n {
                let now = match &number {
                    Some(k) => w.rows[i][j].sub(&own[j].mul(&a).scale(k)),
                    None => w.rows[i][j].mul(&p).sub(&own[j].mul(&a)),
                };
                w.rows[i][j] = reduced(&now, &s);
            }
        }
        w.pivots.push((r, c));
    }
}

/// 公約数で割り、初めの 0 でない数の成分を 1 に
fn tidied(v: Vec<Pc>) -> Vec<Pc> {
    let own: Option<Vec<_>> = v.iter().map(|p| {
        let c = p.t.values().map(Cx::as_rational).collect::<Option<Vec<_>>>();
        c.map(|_| crate::exact::mpoly::MPoly { n: p.n, t: p.t.iter().filter_map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect_tree().into() })
    }).collect();
    let v = own.and_then(|own| {
        let g = own.iter().filter(|p| !p.is_zero()).try_fold(None, |g: Option<crate::exact::mpoly::MPoly>, p| Some(Some(match g { None => numbers::tidy(p), Some(g) => numbers::common(&g, p)? })))??;
        own.iter().map(|p| if p.is_zero() { Some(Poly::zero(p.n)) } else { Some(super::factor::from_exact(&numbers::divided(p, &g)?).map(&Cx::of)) }).collect::<Option<Vec<Pc>>>()
    }).unwrap_or(v);
    let Some(c) = v.iter().find(|p| !p.is_zero()).and_then(|p| p.t.values().next_back()).and_then(Field::inverse) else { return v };
    v.iter().map(|p| p.scale(&c)).collect()
}

/// 条件 p = 0（`apart` なら ≠）の文。定数の項は右辺へ
fn condition(p: &Pc, names: &[String], apart: bool) -> String {
    let p = leading(p);
    let zero = vec![0; p.n];
    let right = p.t.get(&zero).map_or_else(|| "0".into(), |c| numbers::number(&c.neg()));
    let left = Poly { n: p.n, t: p.t.iter().filter(|(e, _)| **e != zero).map(|(e, c)| (e.clone(), c.clone())).collect_tree() };
    let sign = if apart { "≠" } else { "=" };
    // z − w = 0 は z = w
    if right == "0" && left.t.len() == 2 {
        let mut one = left.t.iter().rev().map(|(e, c)| Poly { n: p.n, t: [(e.clone(), c.clone())].into() });
        if let (Some(a), Some(b)) = (one.next(), one.next()) {
            return format!("{} {sign} {}", text(&a, names), text(&b.neg(), names));
        }
    }
    format!("{} {sign} {right}", text(&left, names))
}

fn conditions(s: &State, names: &[String]) -> String {
    let mut v: Vec<String> = Vec::new();
    for t in s.zero.iter().map(|p| condition(p, names, false)).chain(s.apart.iter().map(|p| condition(p, names, true))) {
        if !v.contains(&t) {
            v.push(t);
        }
    }
    v.join(", ")
}

/// 上付きの数字を LaTeX に
fn tex(t: &str) -> String {
    const UP: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";
    let mut out = String::new();
    let mut open = false;
    for c in t.chars() {
        let k = UP.chars().position(|u| u == c);
        if k.is_some() != open {
            out.push_str(if open { "}" } else { "^{" });
            open = !open;
        }
        match (k, c) {
            (Some(k), _) => out.push_str(&k.to_string()),
            (_, '−') => out.push('-'),
            (_, '≠') => out.push_str("\\ne "),
            (_, '√') => out.push_str("\\surd "),
            (_, c) => out.push(c),
        }
    }
    if open {
        out.push('}');
    }
    out
}

/// 頼みの種類
#[derive(Clone, Copy, PartialEq)]
enum Want {
    Kernel,
    Rank,
    Nullity,
}

/// 行が `@ker A`・`@rank A`・`@dim @ker A` なら、その行列の文
fn asked(line: &str) -> Option<(Want, &str)> {
    let t = crate::views::set_of_sets::bare(line).trim();
    let t = t.strip_prefix("{scalars} (ℂ)").unwrap_or(t).trim();
    if let Some(r) = t.strip_prefix("@rank") {
        return Some((Want::Rank, r.trim()));
    }
    if let Some(r) = t.strip_prefix("@dim") {
        return Some((Want::Nullity, crate::views::set_of_sets::bare(r.trim()).trim().strip_prefix("@ker")?.trim()));
    }
    Some((Want::Kernel, t.strip_prefix("@ker")?.trim()))
}

/// $\ker A=\{0\}$ の行。文字の値で真偽が変わるなら、場合ごとに
fn trivial(page: &Page, line: &str) -> Option<(String, Told)> {
    let v = crate::views::set_of_sets::split(line, |c| c == '=');
    let [a, b] = v[..] else { return None };
    let zero = |t: &str| matches!(t.chars().filter(|c| !c.is_whitespace()).collect::<String>().as_str(), "@fracpart(0)" | "⦃0⦄");
    let side = if zero(b) { a } else if zero(a) { b } else { return None };
    let (Want::Kernel, inner) = asked(side)? else { return None };
    let (names, leaves) = if inner.starts_with('⟦') { page.with("0", |_| Ok(cases(inner, page))) } else { page.with(inner, |t| Ok(cases(t, page))) }.ok()??;
    let shown: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let part = |yes: bool| leaves.iter().filter(|l| l.kernel.is_empty() == yes).map(|l| conditions(&l.state, &shown)).collect::<Vec<_>>();
    let (yes, no) = (part(true), part(false));
    let own = |c: &[String]| if c.len() == 1 { format!("{} なら", c[0]) } else { format!("{}なら", c.iter().map(|c| format!("「{c}」")).collect::<Vec<_>>().join("か")) };
    let kind = if no.is_empty() {
        format!("成り立つ（真）（{} がどんな値でも）", shown.join(", "))
    } else if yes.is_empty() {
        format!("成り立たない（偽）（{} がどんな値でも、0 でない元があります）", shown.join(", "))
    } else {
        format!("文字の値によります: {}成り立ち、{}成り立ちません", own(&yes), own(&no))
    };
    let mut told = Told::default();
    told.note("掃き出し法で、割る式が 0 になる場合とならない場合に分けました（厳密）");
    told.uses(crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((said(kind, String::new()), told))
}

pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    if line.contains("@ker") && line.contains('=') {
        return trivial(page, line);
    }
    let (want, inner) = asked(line)?;
    // 行列 1 つだけ（@ker A = … などの主張は、ほかの道）
    let one = crate::views::set_of_sets::name_of(inner).is_some() || inner.starts_with('⟦') && crate::views::set_of_sets::matching(inner) == Some(inner.len() - '⟧'.len_utf8());
    if !one {
        return None;
    }
    // 行列そのものを書いた行は、書いたまま読む（ほかの段が、行列の行として先に答えにしないように）
    let (names, leaves) = if inner.starts_with('⟦') { page.with("0", |_| Ok(cases(inner, page))) } else { page.with(inner, |t| Ok(cases(t, page))) }.ok()??;
    let shown: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let face = |l: &Leaf| match want {
        Want::Rank => l.rank.to_string(),
        Want::Nullity => l.kernel.len().to_string(),
        Want::Kernel if l.kernel.is_empty() => "{0}".into(),
        Want::Kernel if l.rank == 0 => "全体（A = 0）".into(),
        Want::Kernel => format!("span{{{}}}", l.kernel.iter().map(|v| format!("({})", v.iter().map(|p| text(p, &shown)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ")),
    };
    // 同じ答えの場合をまとめる
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for l in &leaves {
        let (f, c) = (face(l), conditions(&l.state, &shown));
        match groups.iter_mut().find(|g| g.0 == f) {
            Some(g) => g.1.push(c),
            None => groups.push((f, vec![c])),
        }
    }
    let label = crate::views::set_of_sets::name_of(inner).map_or("A".into(), |n| crate::expand::screen_name(&n));
    let head = match want { Want::Kernel => format!("ker {label}"), Want::Rank => format!("rank {label}"), Want::Nullity => format!("dim ker {label}") };
    let own = |c: &[String]| if c.len() == 1 { c[0].clone() } else { c.iter().map(|c| format!("「{c}」")).collect::<Vec<_>>().join("か") };
    let case = |c: &[String]| if c.len() == 1 { format!("{} なら", c[0]) } else { format!("{}なら", own(c)) };
    let kind = if let [(f, _)] = &groups[..] {
        format!("{head} = {f}（{} がどんな値でも）", shown.join(", "))
    } else {
        format!("{head}: {}", groups.iter().map(|(f, c)| format!("{} {f}", case(c))).collect::<Vec<_>>().join(" ／ "))
    };
    let latex = |f: &str| tex(f).replace("span{", "\\operatorname{span}\\{").replace("{0}", "\\{0\\}").replace(")}", ")\\}").replace("全体（A = 0）", "\\text{全体}");
    let right = if let [(f, _)] = &groups[..] {
        latex(f)
    } else {
        format!("\\begin{{cases}}{}\\end{{cases}}", groups.iter().map(|(f, c)| format!("{}&({})", latex(f), c.iter().map(|c| tex(c)).collect::<Vec<_>>().join("\\text{ か }"))).collect::<Vec<_>>().join("\\\\"))
    };
    let mut told = Told::default();
    told.note("掃き出し法で、割る式が 0 になる場合とならない場合に分けました（厳密）");
    if want == Want::Kernel {
        told.note(format!("階数は、{}", {
            let mut ranks: Vec<(usize, Vec<String>)> = Vec::new();
            for l in &leaves {
                let c = conditions(&l.state, &shown);
                match ranks.iter_mut().find(|r| r.0 == l.rank) { Some(r) => r.1.push(c), None => ranks.push((l.rank, vec![c])) }
            }
            if ranks.len() == 1 { format!("いつも {}", ranks[0].0) } else { ranks.iter().map(|(r, c)| format!("{} {r}", case(c))).collect::<Vec<_>>().join("、") }
        }));
    }
    told.uses(crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    Some((said(kind, right), told))
}

/// 行列の成分に文字があれば、文字の名前と、場合ごとの答え
fn cases(t: &str, page: &Page) -> Option<(Vec<String>, Vec<Leaf>)> {
    let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
    let (m, n, items) = match e {
        // 決めていない文字だけの成分は、値を求めずにそのまま
        crate::parser::Expr::Matrix { rows, cols, items } => (rows, cols, items.iter().map(|e| crate::expand::expand(e, page.params).unwrap_or_else(|_| e.clone())).collect()),
        e => crate::expand::matrix_value(&e, page.params).ok()??,
    };
    let mut names = Vec::new();
    items.iter().for_each(|e| e.collect_vars(&mut names));
    names.retain(|v| !page.params.contains_key(v));
    if names.is_empty() || m * n > 36 {
        return None;
    }
    let polys: Vec<Pc> = items.iter().map(|e| fraction(e, &names, page.params)?.poly()).collect::<Option<_>>()?;
    let rows = polys.chunks(n).map(<[Pc]>::to_vec).collect();
    let mut out = Vec::new();
    go(Work { rows, pivots: Vec::new() }, State::default(), &mut out)?;
    // 0 でない場合（一般の値）から順に
    out.sort_by_key(|l| (l.state.zero.len(), std::cmp::Reverse(l.rank)));
    Some((names, out))
}
