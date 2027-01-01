//! 回数が文字の累乗 $A^n$ と、$A=\lambda I+N$（$N^m=0$）の、伸びとせん断への分け方。
//!
//! - 値の行 $A^n$: 固有値が 1 つだけなら $A^n=\sum_j\binom nj\lambda^{n-j}N^j$。$N^2=0$ なら $\lambda^n$ 倍の伸びとせん断 $I+\frac n\lambda N$ の積。
//!   固有値が 2 つ以上なら `matpow(A)` と同じ答え
//! - 等式の行 $A^n=F(n)$: $F(1)=A$ と $AF(n)=F(n+1)$ を文字のまま確かめれば、数学的帰納法ですべての $n\ge1$ で真。外れる $n$ が見つかれば偽
//! - $N$ を決めずに $N^2=0$ の行だけがあるとき: $N$ を、1 つ上へずらす $2\times2$ の行列で置き換える。$I,N,\dots,N^{m-1}$ はその行列でも 1 次独立なので、
//!   そこで成り立つ $N$ の式は、$N^m=0$ のどの $N$ でも成り立ち、外れればそれが反例

use super::{joined, now, tidy, Row, Shaped};
use crate::eval::Params;
use crate::exact::latex::{to_latex, Style};
use crate::exact::matrix::{add_m, mul_m, power, scale, EMat};
use crate::exact::term::{call, div, mul, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::scene::{Label, Layer, Role, Scene, P3};

/// 読んだ行
struct Read {
    base: String,
    letter: String,
    right: Option<String>,
    /// 仮の行列で置き換えた文字と、$N^m=0$ の $m$
    generic: Option<(String, usize)>,
}

fn known(v: &str, params: &Params) -> bool {
    params.contains_key(v) || crate::expand::is_defined(v)
}

/// $N^m=0$ だけの行から、決めていない行列の文字と $m$
fn nilpotent(params: &Params) -> Vec<(String, usize)> {
    let defs = crate::expand::current_defs();
    let one = |l: &str| {
        let t: String = l.chars().filter(|c| !c.is_whitespace()).collect();
        let (n, m) = t.strip_suffix("=0").or(t.strip_suffix("=O"))?.split_once("^(")?;
        let m: usize = m.strip_suffix(')')?.parse().ok()?;
        (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase() && c != 'I') && !known(n, params) && (2..=8).contains(&m)).then(|| (n.to_string(), m))
    };
    defs.views.lines().into_iter().filter_map(one).collect()
}

/// 1 つ上へずらす行列の文
fn shift(m: usize) -> String {
    let rows: Vec<String> = (0..m).map(|i| (0..m).map(|j| if j == i + 1 { "1" } else { "0" }).collect::<Vec<_>>().join(",")).collect();
    format!("⟦{}⟧", rows.join(";"))
}

/// 単位行列の文
fn unit(m: usize) -> String {
    let rows: Vec<String> = (0..m).map(|i| (0..m).map(|j| if j == i { "1" } else { "0" }).collect::<Vec<_>>().join(",")).collect();
    format!("⟦{}⟧", rows.join(";"))
}

/// 文の中の文字 `n` を、文 `with` に
fn replaced(text: &str, n: &str, with: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    for k in s.uses(n).collect::<Vec<_>>() {
        out += &s.chars(at, s.start(k));
        out += with;
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

fn read(source: &str, params: &Params) -> Option<Read> {
    // 頭の ∀n∈ℕ は、あってもなくても同じ
    let t = ["n", "k", "m"].iter().find_map(|n| source.trim().strip_prefix(&format!("@forall({n}∈ℕ)"))).unwrap_or(source).trim();
    if !t.starts_with(|c: char| c.is_ascii_uppercase() || matches!(c, '(' | '⟦')) || !t.contains("^(") || t.contains(['∈', '⦃', '⇔', '⇒', '<', '>', '≠', '→']) {
        return None;
    }
    let s = Scan::new(t)?;
    let end = match s.tok(0)? {
        Tok::Var(_) => 1,
        Tok::LParen | Tok::LMat => s.close(0)? + 1,
        _ => return None,
    };
    // 指数が、決めていない文字 1 つ
    let (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Var(n)), Some(Tok::RParen)) = (s.tok(end), s.tok(end + 1), s.tok(end + 2), s.tok(end + 3)) else { return None };
    if !matches!(n.as_str(), "n" | "k" | "m") || known(n, params) {
        return None;
    }
    let right = match s.tok(end + 4) {
        None => None,
        Some(Tok::Rel(crate::parser::Rel::Eq)) => Some(s.from(end + 5)),
        _ => return None,
    };
    let base = s.until(end).trim().to_string();
    let used = |v: &str| s.uses(v).next().is_some();
    let generic = nilpotent(params).into_iter().find(|(v, _)| used(v));
    let swap = |t: String| match &generic {
        Some((v, m)) => replaced(&t, v, &shift(*m)),
        None => Some(t),
    };
    // N の大きさは m なので、I も m 次
    let sized = |t: String| match &generic {
        Some((_, m)) if !known("I", params) => replaced(&t, "I", &unit(*m)),
        _ => Some(t),
    };
    Some(Read { base: sized(swap(base)?)?, letter: n.clone(), right: match right { Some(r) => Some(swap(r)?), None => None }, generic })
}

/// 決めていない 1 文字を、どの数でもよい文字として読んだ正方行列（数 $c$ は $cI$）
fn matrix(text: &str, params: &Params, size: Option<usize>) -> Option<EMat> {
    // 単位行列 I の大きさが、式からは決まらないことがある
    let named = size.and_then(|n| ["I", "E"].iter().filter(|v| !known(v, params)).try_fold(text.to_string(), |t, v| replaced(&t, v, &unit(n))));
    let text = named.as_deref().unwrap_or(text);
    let mut free: Vec<String> = Scan::new(text)?.names();
    // 名前を決めた行列 J の成分の、決めていない文字
    for k in 0.. {
        let Some(n) = free.get(k).cloned() else { break };
        if let Some(crate::expand::Def::Value(v)) = crate::expand::current_defs().get(&n) {
            let mut inner = Vec::new();
            v.collect_vars(&mut inner);
            inner.retain(|v| !free.contains(v));
            free.extend(inner);
        }
    }
    free.retain(|v| !known(v, params) && v != "I");
    let (t, _) = vanish::term_with(text, params, &free).ok()?;
    match &t {
        Term::Matrix(r, c, _) if r == c && size.is_none_or(|n| n == *r) => EMat::of_term(&t),
        Term::Matrix(..) | Term::Tuple(_) => None,
        // 行列と数の和のように、1 つの行列にまとまらなかった式を、数と読まない
        c if has_matrix(c) => None,
        c => size.map(|n| scale(c, &EMat::identity(n))),
    }
}

fn has_matrix(t: &Term) -> bool {
    match t {
        Term::Matrix(..) | Term::Tuple(_) | Term::List(_) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_matrix),
        Term::Pow(b, e) => has_matrix(b) || has_matrix(e),
        _ => false,
    }
}

/// $\cos$・$\sin$ の中の和を、加法定理で 1 つずつの文字の積に（$\cos((n+1)s)=\cos ns\cos s-\sin ns\sin s$）
fn spread(t: &Term) -> Term {
    match t {
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => {
            let Term::Add(list) = tidy(v[0].clone()) else { return t.clone() };
            let (a, b) = (list[0].clone(), crate::exact::term::add(list[1..].to_vec()));
            let of = |f: Func, x: &Term| spread(&call(f, vec![x.clone()]));
            let (sa, ca, sb, cb) = (of(Func::Sin, &a), of(Func::Cos, &a), of(Func::Sin, &b), of(Func::Cos, &b));
            if *f == Func::Sin { crate::exact::term::add(vec![mul(vec![sa, cb]), mul(vec![ca, sb])]) } else { sub(mul(vec![ca, cb]), mul(vec![sa, sb])) }
        }
        Term::Add(v) => crate::exact::term::add(v.iter().map(spread).collect()),
        Term::Mul(v) => mul(v.iter().map(spread).collect()),
        Term::Pow(b, e) => pow(spread(b), (**e).clone()),
        _ => t.clone(),
    }
}

fn zero(t: &Term) -> bool {
    vanish::vanishes(&tidy(t.clone())) || vanish::vanishes(&tidy(spread(t))) || matches!(vanish::decide(t, &Default::default(), &[], &Params::new()), Zero::Always(false))
}

/// $A=\lambda I+N$ の分け方: $\lambda$・$N$・$N^m=0$ の最小の $m$。固有値が 2 つ以上なら None
fn split(m: &EMat) -> Option<(Term, EMat, usize)> {
    let n = m.rows;
    let trace = crate::exact::term::add((0..n).map(|i| m.at(i, i).clone()).collect());
    let l = tidy(div(trace, Term::int(n as i64)));
    let rest = add_m(m, &scale(&mul(vec![Term::int(-1), l.clone()]), &EMat::identity(n))).ok()?;
    let rest = EMat { a: rest.a.into_iter().map(tidy).collect(), ..rest };
    let mut p = rest.clone();
    for k in 1..=n {
        if p.a.iter().all(zero) {
            return Some((l, rest, k));
        }
        p = mul_m(&p, &rest).ok()?;
        p.a = p.a.into_iter().map(tidy).collect();
    }
    None
}

fn sym(v: &str) -> Term {
    Term::Sym(v.into())
}

/// $\binom nj=\frac{n(n-1)\cdots(n-j+1)}{j!}$
fn binomial(n: &Term, j: usize) -> Term {
    let mut f = vec![Term::rat(1, (1..=j as u64).product())];
    f.extend((0..j).map(|i| sub(n.clone(), Term::int(i as i64))));
    mul(f)
}

fn text(t: &Term) -> String {
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(t, &mut names);
    names.iter().filter(|n| crate::parser::is_greek_letter(n)).fold(crate::textbook::hypercomplex::coefficient(t), |s, n| s.replace(n.as_str(), &crate::expand::screen_name(n)))
}

/// 分け方の注（$e^{tA}$ の行でも使う）
pub(crate) fn stretch_and_shear(m: &EMat) -> Option<String> {
    let (l, _, k) = split(m)?;
    let l = text(&l);
    let l = if l.chars().all(char::is_alphanumeric) { l } else { format!("({l})") };
    match k {
        1 => Some(format!("A = {l}·I（どの向きも同じ倍率）")),
        2 => Some(format!("A = {l}·I + N、N² = 0: e^(tA) は、e^({l}t) 倍の伸びと、せん断 I + tN の積")),
        _ => None,
    }
}

/// 図: 単位の正方形を A で何度も写したもの
fn picture(row: &Row, m: &EMat, out: &mut Scene) {
    let v: Option<Vec<f64>> = m.a.iter().map(|t| now(t, row.params)).collect();
    let Some(a) = v.filter(|_| m.rows == 2 && row.draw) else { return };
    let mut p: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for k in 0..=5 {
        if p.iter().flatten().any(|x| x.abs() > 1e4) {
            break;
        }
        let line: Vec<P3> = p.iter().chain([&p[0]]).map(|q| row.place(q)).collect();
        out.line(Layer::new(if k == 0 { Role::Faint } else { Role::Main }, &line));
        out.labels.push(Label { at: row.place(&p[2]), text: if k == 0 { "I".into() } else { format!("{k}") }, role: Role::Aux });
        p = p.map(|[x, y]| [a[0] * x + a[1] * y, a[2] * x + a[3] * y]);
    }
    out.note("図は、単位の正方形を A で 0〜5 回写したもの（角の数が回数）");
}

/// 答え: 種類の文・注・右下の式・行列
struct Answer {
    kind: String,
    notes: Vec<String>,
    latex: Option<String>,
    base: EMat,
}

/// 右辺 $F(v)$ の回数
pub(crate) enum At {
    Value(i64),
    Here,
    /// $v+1$
    Next,
}

/// 等式 $A^v=F(v)$ の答えの文と、注（$F(1)=A$ と $AF(v)=F(v+1)$ なら真。外れる $v$ が見つかれば偽）。`f` は、その回数の右辺
pub(crate) fn proved(m: &EMat, f: &dyn Fn(At) -> Option<EMat>, v: &str, params: &Params) -> (String, Vec<String>) {
    let size = m.rows;
    let mut notes = Vec::new();
    let same = |x: &EMat, y: &EMat| x.a.iter().zip(&y.a).all(|(p, q)| zero(&sub(p.clone(), q.clone())));
    let (first, next) = (f(At::Value(1)), f(At::Next));
    let step = f(At::Here).and_then(|x| mul_m(m, &x).ok());
    if first.as_ref().is_some_and(|x| same(x, m)) && next.zip(step).is_some_and(|(x, y)| same(&x, &y)) {
        notes.push(format!("{v} = 1 のとき右辺は A、右辺に A を掛けると {v} を 1 増やしたものになるので、数学的帰納法ですべての {v} について言えます"));
        return (format!("成り立つ（真）。どの整数 {v} ≥ 1 でも"), notes);
    }
    for k in 1..=8i64 {
        let (Some(x), Ok(y)) = (f(At::Value(k)), power(m, k)) else { continue };
        for (p, (a, b)) in x.a.iter().zip(&y.a).enumerate() {
            if let Zero::Never(place, _) = vanish::decide(&sub(a.clone(), b.clone()), &Default::default(), &[], params) {
                notes.push(format!("{v} = 1, 2, 3, … の順に、A を掛けたものと右辺を比べて、初めに外れた所です"));
                let place = if place.is_empty() { String::new() } else { format!("、{}", vanish::point_text(&place)) };
                return (format!("成り立たない（偽）。{v} = {k}{place} で、({}, {}) 成分が違う（左 {}、右 {}）", p / size + 1, p % size + 1, text(&tidy(b.clone())), text(a)), notes);
            }
        }
    }
    ("真か偽か、この方法では決められません".into(), notes)
}

fn answer(r: &Read, params: &Params) -> Option<Answer> {
    let m = matrix(&r.base, params, None)?;
    let (n, size) = (sym(&r.letter), m.rows);
    let v = &r.letter;
    let parts = split(&m);
    let mut notes = Vec::new();
    if let Some((w, k)) = &r.generic {
        notes.push(format!("{w} は、{w}{} = 0 の行だけで決まる行列。{k}×{k} の、1 つ上へずらす行列で確かめれば、どの {w} でも言えます", crate::rings::ring::raised(*k)));
    }
    if let Some((l, _, k)) = &parts {
        let l = match l {
            Term::Sym(s) => crate::expand::screen_name(s),
            l => text(l),
        };
        notes.push(match k {
            1 => format!("A = {l}·I"),
            2 => format!("A = λI + N（λ = {l}、N² = 0）。λ ≠ 0 なら A^{v} = λ^{v}(I + ({v}/λ)N): λ^{v} 倍の伸びと、せん断の積"),
            k => format!("A = λI + N（λ = {l}、N^{k} = 0）。二項定理が N^{} の項で止まる", k - 1),
        });
    }
    if let Some(right) = &r.right {
        let f = matrix(right, params, Some(size))?;
        let at = |t: &Term, w: &Term| crate::exact::diff::subst_checked(t, v, w).ok().map(tidy);
        let put = |w: &Term| -> Option<EMat> { Some(EMat { a: f.a.iter().map(|t| at(t, w)).collect::<Option<_>>()?, ..f.clone() }) };
        let (kind, more) = proved(&m, &|k| match k {
            At::Value(k) => put(&Term::int(k)),
            At::Here => Some(f.clone()),
            At::Next => put(&crate::exact::term::add(vec![n.clone(), Term::one()])),
        }, v, params);
        notes.extend(more);
        return Some(Answer { kind, notes, latex: None, base: m });
    }
    let (l, rest, k) = parts?;
    // Σ_j C(n,j) λ^{n−j} N^j
    let mut sum = EMat { rows: size, cols: size, a: vec![Term::zero(); size * size] };
    let zero_value = l.is_zero();
    for j in 0..k {
        if zero_value {
            break;
        }
        let c = mul(vec![binomial(&n, j), pow(l.clone(), sub(n.clone(), Term::int(j as i64)))]);
        sum = add_m(&sum, &scale(&c, &if j == 0 { EMat::identity(size) } else { power(&rest, j as i64).ok()? })).ok()?;
    }
    if zero_value {
        return Some(Answer { kind: format!("A^{v} は、{v} ≥ {k} なら零行列（A は冪零）"), notes, latex: None, base: m });
    }
    // ギリシャ文字の名前は、LaTeX の命令に（計算の中では `lambda`）
    let mut names = Vec::new();
    sum.a.iter().for_each(|t| crate::exact::solve::collect_syms(t, &mut names));
    let sum = EMat { a: sum.a.iter().map(|t| names.iter().filter(|n| crate::parser::is_greek_letter(n)).fold(t.clone(), |t, n| crate::exact::diff::subst_checked(&t, n, &sym(&format!("\\{n} "))).unwrap_or(t))).collect(), ..sum };
    let shown = to_latex(&Term::Matrix(size, size, sum.a), &Style { decimal: false, input: false });
    let list = vec![(Term::one(), format!("λ^{v}I")), (Term::one(), format!("{v}λ^({v}−1)N"))];
    let head = if k == 2 { format!(" = {}", joined(&list, false)) } else { String::new() };
    Some(Answer { kind: format!("A^{v}{head}（{size}×{size} の行列。{v} は 0 以上の整数）"), notes, latex: Some(shown), base: m })
}

/// 文字の回数の累乗の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(r) = read(row.source, row.params) else { return Ok(Shaped::No) };
    let Some(a) = answer(&r, row.params) else {
        // 固有値が 2 つ以上: 文字 k の式で
        if r.right.is_none() && r.generic.is_none() && matrix(&r.base, row.params, None).is_some() {
            let text = format!("{{matpow}}({})", r.base);
            return super::super::canonical::row(&Row { source: &text, ..*row });
        }
        return Ok(Shaped::No);
    };
    super::super::note_sliders(row.source, row.params);
    if let Some(s) = Scan::new(row.source) {
        s.names().iter().filter(|v| crate::expand::is_defined(v)).for_each(|v| crate::expand::note_used(v));
    }
    crate::expand::set_kind(a.kind.clone());
    let mut out = Scene::new(a.kind);
    a.notes.into_iter().for_each(|n| out.note(n));
    // 図は A^n だけの行に（等式の行にも描くと、同じ図が重なる）
    if r.right.is_none() {
        picture(row, &a.base, &mut out);
    }
    Ok(Shaped::Scene(out))
}

/// 右下の式。`matpow` に渡す行なら、その文
pub(super) fn report(source: &str, params: &Params) -> Option<Result<Option<String>, String>> {
    let r = read(source, params)?;
    match answer(&r, params) {
        Some(a) => Some(Ok(a.latex)),
        None if r.right.is_none() && r.generic.is_none() && matrix(&r.base, params, None).is_some() => Some(Err(format!("{{matpow}}({})", r.base))),
        None => None,
    }
}
