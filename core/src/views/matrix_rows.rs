//! 行列の文と書き方（文書 33 の「微分の点での値・連立・行列の直し」）。
//!
//! - [`row`]: 数の行列の主張。等式 $AB=BA$・$A^2-3A+2I=O$・$R^4=I$・$\ne$ と、正定値の順序 $A\succ0$・$A\succeq B$（対称行列のときだけ。
//!   $A-B$ が正定値・半正定値か）。成分が有理数なら分数で正確に調べ、ほかは小数で、境目に近ければ「決められません」
//! - [`norm`]・[`lp_norm`]・[`exact_norm`]: $\lVert A\rVert$・$\lVert A\rVert_2$ は作用素ノルム（最大の特異値）、$\lVert A\rVert_F$ はフロベニウス、
//!   $\lVert A\rVert_1$・$\lVert A\rVert_\infty$ は列・行の絶対値の和の最大
//! - [`opened`]: 厳密値の道に渡す前に、単位行列 $I$ と転置 $A^\top$ を、行列と転置の節にする
//! - [`split_rates`]: $\frac d{dt}(x,y)=(y,-x)$・$(x',y')^{\mathsf T}=A(x,y)^{\mathsf T}$ を、成分ごとの $x'=y,\ y'=-x$ に分ける（構文木を作る所から）

use crate::eval::Params;
use crate::expand::linalg::Mat;

use crate::functions::Func;
use crate::groebner::Rat;
use crate::linalg::Matrix;
use crate::parser::{BinOp, Chain, Expr, Rel};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn op(name: &str, args: Vec<Expr>) -> Expr {
    Expr::Op { op: name.into(), args }
}

/// 決めていない名前か（I・E・O を、単位行列・零行列と読むとき）
fn free(name: &str, params: &Params) -> bool {
    !params.contains_key(name) && !crate::expand::is_defined(name)
}

// ---------------------------------------------------------------------------
// 主張
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq)]
enum Claim {
    Equal,
    Different,
    /// 左 − 右が正定値（`strict`）・半正定値。`swap` は ≺・≼
    Above { strict: bool, swap: bool },
}

/// 行を、括弧の外の関係の記号 1 つで分ける
fn sides(source: &str) -> Option<(&str, Claim, &str)> {
    let mut depth = 0i32;
    let mut found = None;
    for (at, c) in source.char_indices() {
        let claim = match c {
            '(' | '[' | '⟦' | '{' | '⦃' => {
                depth += 1;
                continue;
            }
            ')' | ']' | '⟧' | '}' | '⦄' => {
                depth -= 1;
                continue;
            }
            '=' => Claim::Equal,
            '≠' => Claim::Different,
            '≻' => Claim::Above { strict: true, swap: false },
            '≽' => Claim::Above { strict: false, swap: false },
            '≺' => Claim::Above { strict: true, swap: true },
            '≼' => Claim::Above { strict: false, swap: true },
            // ほかの文・連立の行は、ここでは読まない
            '<' | '>' | ',' | '∧' | '∨' | '⇒' | '⇔' | '∈' | '⊆' | '∣' | '¬' | ':' if depth == 0 => return None,
            _ => continue,
        };
        if depth > 0 {
            continue;
        }
        if found.is_some() {
            return None;
        }
        found = Some((at, c.len_utf8(), claim));
    }
    let (at, len, claim) = found?;
    let (l, r) = (source[..at].trim(), source[at + len..].trim());
    (!l.is_empty() && !r.is_empty()).then_some((l, claim, r))
}

/// 小数の行列と、成分が全部有理数なら分数の並び
struct Numbers {
    rows: usize,
    cols: usize,
    a: Vec<f64>,
    q: Option<Vec<Rat>>,
}

fn numbers(e: &Expr, params: &Params) -> Result<Option<Numbers>, String> {
    numbers_of(crate::expand::expand(e, params)?, params)
}

/// 展開した式の、数の行列
fn numbers_of(e: Expr, params: &Params) -> Result<Option<Numbers>, String> {
    let (rows, cols, items) = match crate::expand::units::settled(e)? {
        Expr::Matrix { rows, cols, items } => (rows, cols, items),
        Expr::Tuple(items) => (items.len(), 1, items),
        _ => return Ok(None),
    };
    Ok(Matrix::from_items(rows, cols, &items, params).map(|m| {
        let a = (0..rows * cols).map(|k| m.at(k / cols, k % cols)).collect();
        Numbers { rows, cols, a, q: m.rationals() }
    }))
}

/// 主張の答え
enum Answer {
    Yes,
    No(String),
    /// 比べる順序が無い（真でも偽でもない）
    Nothing(String),
    Unsure,
}

/// 形だけで、値が数 1 つと分かる式か（数・スライダー・束縛した文字の四則・関数と、その積分・和・極限だけ）
pub(crate) fn single(e: &Expr, bound: &mut Vec<String>, params: &Params) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) => true,
        Expr::Var(v) => bound.contains(v) || params.contains_key(v),
        Expr::Neg(a) => single(a, bound, params),
        Expr::Bin(_, a, b) => single(a, bound, params) && single(b, bound, params),
        Expr::Call(_, v) => v.iter().all(|e| single(e, bound, params)),
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "int" | "pvint" | "sum" | "prod" | "lim" | "seqlim") && !args.is_empty() => {
            args.iter().all(|e| single(e, bound, params)) && {
                bound.push(var.clone());
                let ok = single(body, bound, params);
                bound.pop();
                ok
            }
        }
        _ => false,
    }
}

/// 数の行列の主張の行。行列・ベクトルの行でなければ None（今までの道）
pub(crate) fn row(source: &str, params: &Params) -> Option<Result<(), String>> {
    let one = |link: &str| row(link, params).map(|r| r.map(|()| crate::expand::kind_label().unwrap_or_default()));
    if let Some(done) = super::matrix_order::chain(source, &one) {
        return Some(done);
    }
    if let Some(done) = super::block_powers::row(source, params) {
        return Some(done);
    }
    let Some((left, claim, right)) = sides(source) else { return super::block_rows::alone(source, params) };
    let ordered = matches!(claim, Claim::Above { .. });
    if ordered && crate::expand::relation_names().iter().any(|n| matches!(n.as_str(), "≻" | "≽" | "≺" | "≼")) {
        return None;
    }
    let names = crate::expand::names();
    let (l, r) = (crate::parser::parse_with(left, &names).ok()?, crate::parser::parse_with(right, &names).ok()?);
    // 番号の式で決まる点の項 `m_0 = m_17` は、値についての等式
    let item = if claim == Claim::Equal { crate::expand::settled_term(&l, params) } else { None };
    let l = item.clone().unwrap_or(l);
    // `A = …`・`F(x, y) = …` は定義の行、`(x', y') = …` は微分方程式。決めた漸化式の項 `M_3 = …`・決めた関数の値 `q(A) = O` は等式（文書 37 の LN1）
    let head = match &l {
        Expr::Var(n) => !term_of_sequence(n),
        // p(A) = O・χ_A(A) = O は、多項式に行列を入れた等式（文書 37 の LN4）
        Expr::Apply { name, primes: 0, args } => {
            let given = crate::expand::is_defined(name) || super::matrix_functions::named(name).is_some();
            let matrices = given && args.iter().all(|a| matches!(a, Expr::Var(a) if crate::expand::is_matrix_name(a)));
            !crate::expand::is_factor_name(name) && args.iter().all(|a| matches!(a, Expr::Var(_))) && !matrices && !given_values(name, args)
        }
        _ => false,
    };
    if claim == Claim::Equal && head || rates(&l).is_some() {
        return if let (Claim::Equal, Expr::Var(n)) = (claim, &l) { super::block_rows::defined(n, &r, params) } else { None };
    }
    // ブロックの I・O の大きさを、両辺から
    let (l, r) = if ordered {
        (l, r)
    } else {
        match super::block_rows::statement(source, &l, &r, claim == Claim::Different, params) {
            super::block_rows::Step::Pass => (l, r),
            super::block_rows::Step::With(l, r) => (l, r),
            super::block_rows::Step::Done(done) => return Some(done),
        }
    };
    let cut = super::block_rows::cuts(&[&l, &r], params);
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0) || matches!(e, Expr::Var(n) if n == "O" && free("O", params));
    // 両辺とも、見ただけで数と分かる文（∫_0^1 x^x dx = 0.78…）は、行列の文ではない。計算して確かめると、重い積分を 1 回よけいに計算する
    if [&l, &r].iter().all(|e| single(e, &mut Vec::new(), params)) {
        return None;
    }
    // 展開した式と、その数の行列。積分・和のある辺の展開は重いので、下でも使い回す
    let vector = |e: &Expr| {
        crate::expand::isolated(|| {
            let wide = crate::expand::expand(e, params).ok()?;
            let of = numbers_of(wide.clone(), params).ok().flatten();
            Some((wide, of))
        })
        .map_or((None, None), |(wide, of)| (Some(wide), of))
    };
    // どちらかが数の行列（順序は行列だけ。等式は、両辺のどちらかが書いた組でないベクトルでもよい）
    let ((wide_l, vl), (wide_r, vr)) = (vector(&l), vector(&r));
    let Some(known) = vl.as_ref().or(vr.as_ref()) else {
        if let (Claim::Above { strict, swap }, true) = (claim, super::matrix_order::complex(&l, params) || super::matrix_order::complex(&r, params)) {
            let nothing = [zero(&l), zero(&r)];
            return Some(hermitian(source, [l, r], nothing, strict, swap, params));
        }
        // 両辺とも大きさの決まらない 1ᵀ1 = 3
        let left = |e: &Option<Expr>| e.as_ref().is_some_and(crate::expand::units::only_units);
        return if left(&wide_l) || left(&wide_r) { Some(numbers(&bin(BinOp::Sub, l, r), params).map(|_| ())) } else { None };
    };
    if known.cols == 1 && known.rows == 1 {
        return None;
    }
    // 書いた組どうし (x, y) = (1, 2) は点の図・連立の行。両辺とも数なら、図ではなく真偽
    if known.cols == 1 && (ordered || left.starts_with('(') && right.starts_with('(') && (vl.is_none() || vr.is_none())) {
        return None;
    }
    let size = vl.iter().chain(&vr).flat_map(|m| m.a.iter()).fold(1.0f64, |s, v| s.max(v.abs()));
    let difference = if zero(&r) {
        l
    } else if zero(&l) {
        Expr::Neg(Box::new(r))
    } else {
        // 数と行列は比べられない（単位行列の倍 3I は、引き算の中で読む）
        for (e, v, wide) in [(&l, &vl, wide_l), (&r, &vr, wide_r)] {
            if v.is_none() && !crate::expand::units::mentions(e) && wide.is_some_and(|e| crate::expand::numbers(&[e], params).is_some()) {
                // det AB = 6 は (det A)B = 6 と読む
                let loose = [left, right].iter().any(|t| t.contains("@det ") && !t.contains("@det ("));
                return Some(Err(if loose { "行列と数は比べられません（det AB は (det A)B と読みます。積の行列式は det(AB) と書いてください）" } else { "行列と数は比べられません（数の倍の単位行列なら 3I のように書いてください）" }.into()));
            }
        }
        bin(BinOp::Sub, l, r)
    };
    let gap = difference.clone();
    let certain = if ordered { None } else { exactly(source, &difference, params) };
    let d = match numbers(&difference, params) {
        Ok(Some(d)) => d,
        // 成分に座標のある等式・微分方程式は、今までの道
        Ok(None) => return None,
        // 区切りの違う積を PR + QS と書いた行
        Err(e) => return Some(Err(cut.map_or(e.clone(), |c| format!("{e}（{c}します。ブロックごとの積には分けられません）")))),
    };
    if let Some(c) = cut {
        crate::expand::add_note(&c);
    }
    Some({
        let (answer, sure) = match claim {
            Claim::Equal | Claim::Different => match certain {
                Some(None) => (Answer::Yes, true),
                // 小数でも違いが見えるときは、今までの文で
                Some(Some(k)) => match equal(&d, size) {
                    Answer::No(why) => (Answer::No(why), true),
                    _ => (Answer::No(format!("{}が違います", place(k, d.cols))), true),
                },
                None => (equal(&d, size), d.q.is_some()),
            },
            Claim::Above { strict, swap } => match definite(&d, strict, swap, size) {
                // 根号の成分で、固有値がちょうど 0 かもしれないとき
                Answer::Unsure => {
                    let turned = if swap { Expr::Neg(Box::new(difference.clone())) } else { difference.clone() };
                    match super::matrix_order::exact(&turned, strict, params) {
                        Some(super::matrix_order::Order::Yes) => (Answer::Yes, true),
                        Some(super::matrix_order::Order::No) => (Answer::No(if strict { "固有値 0 がある" } else { "負の固有値がある" }.into()), true),
                        _ => (Answer::Unsure, false),
                    }
                }
                answer => (answer, d.q.is_some()),
            },
        };
        // 小数では「ほとんど等しい」までなので、根号の式でちょうど等しいかを確かめる（文書 37 の LN6）
        let proven = !sure && matches!(claim, Claim::Equal | Claim::Different) && matches!(answer, Answer::Yes | Answer::Unsure);
        // 範囲の端での γ'(0) は、枝の導関数にほどいた式（数に丸めない）で
        let open = || crate::diff::exactly(|| crate::expand::isolated(|| crate::expand::expand(&gap, params))).ok().and_then(|e| super::decompose::vanishes(&e, params).filter(|zero| *zero || !rounded(&e)));
        let (answer, sure) = match proven.then(|| super::decompose::vanishes(&gap, params).or_else(open)).flatten() {
            Some(true) => (Answer::Yes, true),
            Some(false) => (Answer::No("差は 0 にとても近いが、0 ではない".into()), true),
            None => (answer, sure),
        };
        let negated = claim == Claim::Different;
        let how = if sure { "" } else { "（数値で確かめた）" };
        // 定義の中のスライダーも、答えの条件（γ(0) = (2, 0) の γ の a）
        let used = crate::expand::reached_in(&gap, params);
        crate::expand::note_params(&used);
        let when = crate::claim::when_text(&used, params);
        crate::expand::set_kind(match answer {
            Answer::Nothing(why) => why,
            Answer::Yes if negated => format!("成り立たない（偽）{when}（両辺は等しい）{how}"),
            Answer::Yes => format!("成り立つ（真）{when}{how}"),
            Answer::No(why) if negated => format!("成り立つ（真）{when}（{why}）{how}"),
            Answer::No(why) => format!("成り立たない（偽）{when}（{why}）{how}"),
            Answer::Unsure if matches!(claim, Claim::Above { .. }) => "数値では決められません（境目に近すぎます）".into(),
            Answer::Unsure => format!("真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません）{when}"),
        });
        Ok(())
    })
}

/// 成分が複素数の行列の順序。`zero` は、それぞれの辺が 0・O と書いてあるか
fn hermitian(source: &str, [l, r]: [Expr; 2], zero: [bool; 2], strict: bool, swap: bool, params: &Params) -> Result<(), String> {
    use super::matrix_order::{exact, least, Order, NOT_ORDERED};
    let d = match zero {
        [_, true] => l,
        [true, _] => Expr::Neg(Box::new(r)),
        _ => bin(BinOp::Sub, l, r),
    };
    let d = if swap { Expr::Neg(Box::new(d)) } else { d };
    let used = crate::expand::reached_in(&d, params);
    crate::expand::note_params(&used);
    super::note_sliders(source, params);
    let when = crate::claim::when_text(&used, params);
    crate::expand::set_kind(match exact(&d, strict, params) {
        Some(Order::Yes) => format!("成り立つ（真）{when}"),
        Some(Order::No) => {
            let v = least(&d, params).map(|v| short(if swap { -v } else { v }));
            format!("成り立たない（偽）{when}（{}）", v.map_or("負の固有値がある".into(), |v| format!("固有値 {v} がある")))
        }
        Some(Order::Lopsided) => NOT_ORDERED.replace("対称行列", "エルミート行列"),
        None => "数値では決められません（成分が複素数の行列の順序を、式のまま決められませんでした）".into(),
    });
    Ok(())
}

/// 新しく打った行 `A=LU`・`M_14=1` の左が、ほかの行で決めた行列（かベクトル）・その成分なら、定義と読まれない同じ意味の文 `1A=LU`・`@submat(M,1,4)=1`。
/// 前に保存した行（⚙ の値 `line` が無い）は、今までの読みのまま（文書 37 の LN9）
pub(crate) fn restated(source: &str, params: &Params) -> Option<String> {
    let (left, claim, right) = sides(source)?;
    if claim != Claim::Equal || !super::settings().on("line", false) {
        return None;
    }
    let name = super::unwritten(left);
    let plain = |t: &str| t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    if !plain(left) || params.contains_key(&name) || crate::expand::is_slider(&name) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let elsewhere = |n: &str| defs.views.lines().iter().any(|l| l.trim() != source.trim() && l.split_once('=').is_some_and(|(a, _)| plain(a.trim()) && super::unwritten(a.trim()) == n))
        // 分解の行 A=LU が決めた U
        || defs.views.iter().any(|c| c.line.trim() != source.trim() && c.names.iter().any(|m| m == n));
    // この行が L・U を決める分解の行なら、等式ではない
    if defs.views.iter().any(|c| c.line.trim() == source.trim() && !c.names.is_empty()) {
        return None;
    }
    let value = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, params)).ok().and_then(|v| crate::expand::linalg::Mat::of(&v));
    let known = |n: &String| {
        matches!(n.as_str(), "I" | "O" | "E" | "T" | "†" | "∗") || crate::expand::is_defined(n) || crate::expand::is_slider(n) || params.contains_key(n) || crate::expand::units::mentions(&Expr::Var(n.clone()))
            || super::matrix_words::sized(n).is_some() || crate::expand::split_subscript(n).is_some_and(|(h, _)| crate::expand::is_defined(h))
    };
    let e = crate::parser::parse_with(right, &crate::expand::names()).ok()?;
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    // まだ決めていない名前のある A = LU は、分解の行
    if !names.iter().all(known) {
        return None;
    }
    if elsewhere(&name) && crate::expand::is_factor_name(&name) {
        value(&Expr::Var(name.clone()))?;
        return Some(format!("1{} = {right}", super::written(&name)));
    }
    // 成分 M_14（行と列が 1 桁）
    let digits: Vec<usize> = left.rsplit_once('_')?.1.trim_matches(['(', ')']).chars().map(|c| c.to_digit(10).map(|d| d as usize)).collect::<Option<_>>()?;
    let base = super::unwritten(left.rsplit_once('_')?.0);
    let [i, j] = digits[..] else { return None };
    if crate::expand::is_defined(&name) && elsewhere(&name) || !elsewhere(&base) || !crate::expand::is_factor_name(&base) {
        return None;
    }
    let m = value(&Expr::Var(base.clone())).filter(|m| m.cols > 1)?;
    (1..=m.rows).contains(&i).then_some(())?;
    (1..=m.cols).contains(&j).then(|| format!("@submat({},{i},{j}) = {right}", super::written(&base)))
}

/// 決めた漸化式の項の名前 `M3`（$M_{k+1}=AM_k$ の行がある）か。初項を決める行は、画面がその行の定義として先に読む
fn term_of_sequence(name: &str) -> bool {
    let head = name.trim_end_matches(|c: char| c.is_ascii_digit());
    let defs = crate::expand::current_defs();
    head.len() < name.len() && !head.is_empty() && defs.seq(head).is_some() && defs.get(name).is_none() && !crate::expand::is_slider(name)
}

/// 仮引数の名前の違う定義がもうある関数に、決めた行列・数を渡したか
fn given_values(name: &str, args: &[Expr]) -> bool {
    let defs = crate::expand::current_defs();
    let Some(crate::expand::Def::Function { args: formal, .. }) = defs.get(name) else { return false };
    let same = formal.iter().zip(args).all(|(f, a)| matches!(a, Expr::Var(n) if n == f));
    !same && args.iter().all(|a| matches!(a, Expr::Var(n) if crate::expand::is_defined(n) || crate::expand::is_slider(n)))
}

/// 両辺の差の成分がすべて 0 か（None）、初めの 0 でない成分の番号を、厳密値の道で。決まらなければ外側の None。
/// 大きい整数（$F^{100}$）は、小数では丸められて、違う等式が真に見える
fn exactly(source: &str, difference: &Expr, params: &Params) -> Option<Option<usize>> {
    use crate::exact::term::Term;
    let written = crate::judge::literal::restored_expr(source, difference)?;
    let items = match crate::exact::term_of(&written, params)? {
        Term::Matrix(_, _, v) | Term::Tuple(v) => v,
        _ => return None,
    };
    let mut rules = Vec::new();
    let mut unsure = false;
    for (k, t) in items.iter().enumerate() {
        if t.is_zero() {
            continue;
        }
        match if t.is_number() { crate::exact::ball::is_zero(t, &mut rules) } else { None } {
            Some(true) => {}
            Some(false) => return Some(Some(k)),
            None => unsure = true,
        }
    }
    (!unsure).then_some(None)
}

/// 途中で小数に丸めた数が入っている式か（その差が 0 でなくても、違うとは言えない）
fn rounded(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if let Expr::Num(v) = e {
            let digits = format!("{:e}", v.abs()).split('e').next().map_or(0, |m| m.chars().filter(char::is_ascii_digit).count());
            found.set(found.get() || digits >= 13);
        }
        None
    });
    found.get()
}

/// 成分の場所の言い方
fn place(k: usize, cols: usize) -> String {
    if cols == 1 { format!("第 {} 成分", k + 1) } else { format!("({}, {}) 成分", k / cols + 1, k % cols + 1) }
}

/// 小数の計算で、違うと言える大きさ
const FAR: f64 = 1e-9;

pub(super) fn short(v: f64) -> String {
    let v = (v * 1e6).round() / 1e6;
    if v < 0.0 { format!("−{}", -v) } else { format!("{}", v + 0.0) }
}

/// 0 でない差の文。0 に丸まるほど小さければ、桁を付けて
fn gap(v: f64) -> String {
    if short(v) == "0" { crate::claim::gap_text(v) } else { short(v) }
}

fn equal(d: &Numbers, size: f64) -> Answer {
    let place = |k: usize| place(k, d.cols);
    if let Some(q) = &d.q {
        return match q.iter().position(|v| !v.is_zero()) {
            None => Answer::Yes,
            Some(k) => Answer::No(format!("{}の差が {}", place(k), gap(d.a[k]))),
        };
    }
    match d.a.iter().position(|v| !(v.abs() <= FAR * size)) {
        Some(k) => Answer::No(format!("{}の差が {}", place(k), short(d.a[k]))),
        // 差が小さいだけでは、等しいとは言えない
        None => Answer::Unsure,
    }
}

/// 対称行列 d（`swap` なら −d）が正定値（`strict`）・半正定値か
fn definite(d: &Numbers, strict: bool, swap: bool, size: f64) -> Answer {
    let n = d.rows;
    if n != d.cols {
        return Answer::Nothing(format!("真偽が決まりません（{}×{} の行列には、正定値の順序がありません）", d.rows, d.cols));
    }
    let pairs = || (0..n).flat_map(|i| (0..i).map(move |j| (i * n + j, j * n + i)));
    let lopsided = match &d.q {
        Some(q) => pairs().any(|(a, b)| q[a] != q[b]),
        None => pairs().any(|(a, b)| (d.a[a] - d.a[b]).abs() > FAR * size),
    };
    if lopsided {
        return Answer::Nothing(super::matrix_order::NOT_ORDERED.into());
    }
    let sign = if swap { -1.0 } else { 1.0 };
    let m = Matrix::new(n, n, d.a.iter().map(|v| v * sign).collect());
    let least = m.eigenvalues().iter().filter(|e| e.im == 0.0).map(|e| e.re).fold(f64::INFINITY, f64::min);
    let told = || {
        let v = if swap { -least } else { least };
        Answer::No(format!("固有値 {} がある", short(v)))
    };
    if let Some(ok) = d.q.as_ref().and_then(|q| pivots(q.iter().map(|v| if swap { v.neg() } else { v.clone() }).collect(), n, strict)) {
        return if ok { Answer::Yes } else { told() };
    }
    if least > FAR * size {
        Answer::Yes
    } else if least < -FAR * size {
        told()
    } else {
        Answer::Unsure
    }
}

/// 対称な掃き出しで、正定値・半正定値かを正確に調べる。数が大きくなりすぎれば None
fn pivots(mut a: Vec<Rat>, n: usize, strict: bool) -> Option<bool> {
    for k in 0..n {
        let p = a[k * n + k].clone();
        if p.is_zero() {
            // 対角が 0 の半正定値の行列は、その行がすべて 0
            if strict || (k + 1..n).any(|j| !a[k * n + j].is_zero()) {
                return Some(false);
            }
            continue;
        }
        if p.f() < 0.0 {
            return Some(false);
        }
        for i in k + 1..n {
            let f = a[i * n + k].div(&p)?;
            for j in k..n {
                a[i * n + j] = a[i * n + j].add(&f.mul(&a[k * n + j])?.neg())?;
            }
        }
    }
    Some(true)
}

// ---------------------------------------------------------------------------
// ノルム
// ---------------------------------------------------------------------------

/// ノルムの下付き
enum Kind {
    /// 作用素ノルム（書いていない・2）
    Operator,
    Frobenius,
    Columns,
    Rows,
}

fn kind(sub: Option<&Expr>) -> Result<Kind, String> {
    match sub {
        None => Ok(Kind::Operator),
        Some(Expr::Num(v)) if *v == 2.0 => Ok(Kind::Operator),
        Some(e) if super::matrix_values::is_op(e) => Ok(Kind::Operator),
        Some(Expr::Num(v)) if *v == 1.0 => Ok(Kind::Columns),
        Some(e) if e.infinity_sign() == Some(1) => Ok(Kind::Rows),
        Some(Expr::Var(f)) if f == "F" => Ok(Kind::Frobenius),
        Some(_) => Err("行列のノルムの下付きは、無し・2・op（作用素ノルム）・F・1・∞ のどれかにしてください".into()),
    }
}

/// 列（`rows` なら行）ごとの絶対値の和の最大。数の行列なら、最大の 1 つの式
fn greatest_sum(m: &Mat, rows: bool, params: &Params) -> Expr {
    let (outer, inner) = if rows { (m.rows, m.cols) } else { (m.cols, m.rows) };
    let size = |i: usize, j: usize| Expr::Call(Func::Abs, vec![if rows { m.at(i, j) } else { m.at(j, i) }.clone()]);
    let sums: Vec<Expr> = (0..outer).filter_map(|i| (0..inner).map(|j| size(i, j)).reduce(crate::diff::add)).collect();
    if let Some(v) = crate::expand::numbers(&sums, params) {
        if let Some(k) = (0..v.len()).max_by(|a, b| v[*a].total_cmp(&v[*b])) {
            return sums[k].clone();
        }
    }
    sums.into_iter().reduce(|a, b| Expr::Call(Func::Max, vec![a, b])).unwrap_or(Expr::Num(0.0))
}

/// 厳密値の道に渡す式。行列のノルムでなければ None
pub(crate) fn exact_norm(name: &str, args: &[Expr], params: &Params) -> Option<Result<Expr, String>> {
    let (a, sub) = match (name, args) {
        ("norm", [a]) => (a, None),
        ("lpnorm", [a, p]) => (a, Some(p)),
        _ => return None,
    };
    let (rows, cols, items) = crate::expand::matrix_value(a, params).ok()??;
    if cols == 1 {
        return None;
    }
    let m = Mat { rows, cols, items };
    Some(match kind(sub) {
        Err(e) => Err(e),
        Ok(Kind::Operator) => return super::subspaces::values::exact_form("sigmamax", std::slice::from_ref(a), params),
        // √tr(AᵀA)。成分の √ などを小数にしないよう、書いた式のまま渡す
        Ok(Kind::Frobenius) if m.items.iter().any(crate::parser::uses_i) => Ok(super::matrix_values::frobenius(a)),
        Ok(Kind::Frobenius) => Ok(Expr::Call(Func::Sqrt, vec![op("tr", vec![bin(BinOp::Mul, op("transpose", vec![a.clone()]), a.clone())])])),
        Ok(Kind::Columns) => Ok(greatest_sum(&m, false, params)),
        Ok(Kind::Rows) => Ok(greatest_sum(&m, true, params)),
    })
}

// ---------------------------------------------------------------------------
// 単位行列と転置
// ---------------------------------------------------------------------------

fn identity(n: usize) -> Expr {
    Expr::Matrix { rows: n, cols: n, items: (0..n * n).map(|k| Expr::Num(if k / n == k % n { 1.0 } else { 0.0 })).collect() }
}

/// 式の中の $A^\top$ を転置の節に、行列に足し引きした $cI$ を単位行列の c 倍にした式。直す所が無ければ None
pub(crate) fn opened(e: &Expr, params: &Params) -> Option<Expr> {
    // 大きさを書かない 1・E_{ij} と、逆の転置（文書 37 の LN1）
    if let Some(e) = crate::expand::units::opened(e, params) {
        return Some(opened(&e, params).unwrap_or(e));
    }
    if !["I", "E", "T"].iter().any(|n| e.uses_var(n) && (*n == "T" || free(n, params))) {
        return None;
    }
    let size = |e: &Expr| crate::expand::isolated(|| crate::expand::matrix_value(e, params)).ok().flatten().map(|(r, c, _)| (r, c));
    let out = e.rewrite(&|n| match n {
        Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Var(t) if t == "T") && size(a).is_some() => Some(op("transpose", vec![opened(a, params).unwrap_or_else(|| (**a).clone())])),
        Expr::Bin(BinOp::Pow, a, t) if matches!(&**t, Expr::Neg(t) if matches!(&**t, Expr::Var(t) if t == "T")) && size(a).is_some() => {
            Some(op("transpose", vec![op("inv", vec![opened(a, params).unwrap_or_else(|| (**a).clone())])]))
        }
        // AI・cI·A の I
        Expr::Bin(BinOp::Mul, a, b) if [a, b].iter().any(|e| crate::expand::linalg::identity_multiple(e).is_some()) => {
            let times = |e: &Expr| crate::expand::linalg::identity_multiple(e).filter(|_| ["I", "E"].iter().all(|n| !e.uses_var(n) || free(n, params)));
            let (m, c) = if let Some(c) = times(b) { (a, c) } else { (b, times(a)?) };
            size(m)?;
            let m = opened(m, params).unwrap_or_else(|| (**m).clone());
            Some(if c == Expr::Num(1.0) { m } else { bin(BinOp::Mul, c, m) })
        }
        Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => {
            let times = |e: &Expr| crate::expand::linalg::identity_multiple(e).filter(|_| ["I", "E"].iter().all(|n| !e.uses_var(n) || free(n, params)));
            let whole = |c: Expr, other: &Expr| size(other).filter(|(r, c)| r == c).map(|(n, _)| if c == Expr::Num(1.0) { identity(n) } else { bin(BinOp::Mul, c, identity(n)) });
            let open = |e: &Expr| opened(e, params).unwrap_or_else(|| e.clone());
            if let Some(m) = times(b).and_then(|c| whole(c, a)) {
                return Some(bin(*o, open(a), m));
            }
            times(a).and_then(|c| whole(c, b)).map(|m| bin(*o, m, open(b)))
        }
        _ => None,
    });
    (out != *e).then_some(out)
}

// ---------------------------------------------------------------------------
// ベクトルで書いた連立の微分方程式
// ---------------------------------------------------------------------------

/// 列ベクトルの成分（組・n × 1 の行列）
fn column(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::Tuple(items) | Expr::Matrix { cols: 1, items, .. } if items.len() > 1 => Some(items),
        _ => None,
    }
}

/// 左辺が座標の導関数を並べたベクトルなら、その並び: $(x',y')$・$\frac d{dt}(x,y)$
fn rates(e: &Expr) -> Option<Vec<Expr>> {
    let coordinate = |e: &Expr| matches!(e, Expr::Var(n) if crate::equation::coord_index(n).is_some());
    match e {
        Expr::Binder { op, var, args, body } if op == "diff" && var == "t" => {
            let items = column(body)?;
            let order = match args.as_slice() {
                [] => 1,
                [Expr::Num(k)] if (1.0..=8.0).contains(k) && k.fract() == 0.0 => *k as u8,
                _ => return None,
            };
            items.iter().all(coordinate).then(|| items.iter().filter_map(|c| if let Expr::Var(n) = c { Some(Expr::Prime { name: n.clone(), order }) } else { None }).collect())
        }
        _ => {
            let items = column(e)?;
            items.iter().all(|c| matches!(c, Expr::Prime { name, .. } if crate::equation::coord_index(name).is_some())).then(|| items.to_vec())
        }
    }
}

/// ベクトル e の k 番目の成分（n 個のうち）
fn component(e: &Expr, k: usize, n: usize) -> Expr {
    match (column(e), e) {
        (Some(items), _) if items.len() == n => items[k].clone(),
        // 書いた行列と書いたベクトルの積は、行ごとの和
        (_, Expr::Bin(BinOp::Mul, a, v)) => match (&**a, column(v)) {
            (Expr::Matrix { rows, cols, items }, Some(v)) if *rows == n && *cols == v.len() => {
                (0..*cols).map(|j| crate::diff::mul(items[k * cols + j].clone(), v[j].clone())).reduce(crate::diff::add).unwrap_or(Expr::Num(0.0))
            }
            _ => dotted(e, k, n),
        },
        // 行列の名前の後の括弧 M(x, y) は積
        (_, Expr::Apply { name, primes: 0, args }) if crate::expand::is_factor_name(name) => {
            let v = if args.len() == 1 { args[0].clone() } else { Expr::Tuple(args.clone()) };
            dotted(&bin(BinOp::Mul, Expr::Var(name.clone()), v), k, n)
        }
        _ => dotted(e, k, n),
    }
}

/// 単位ベクトルとの内積（名前の行列との積など。展開の段が成分にする）
fn dotted(e: &Expr, k: usize, n: usize) -> Expr {
    // 単位ベクトルが後ろ（複素数の成分は、後ろを共役にするので）
    op("dot", vec![e.clone(), Expr::Tuple((0..n).map(|j| Expr::Num(if j == k { 1.0 } else { 0.0 })).collect())])
}

/// ベクトルで書いた微分方程式の行を、成分ごとの行に分ける。ほかの行はそのまま
pub(crate) fn split_rates(chains: Vec<Chain>) -> Vec<Chain> {
    let mut out = Vec::with_capacity(chains.len());
    for c in chains {
        let left = if c.rels == [Rel::Eq] { rates(&c.exprs[0]) } else { None };
        // 右辺が数だけのベクトル・行列の式でないもの（スカラー）は、今までどおり誤りにする
        let Some(left) = left.filter(|l| column(&c.exprs[1]).is_none_or(|r| r.len() == l.len())) else {
            out.push(c);
            continue;
        };
        let n = left.len();
        out.extend(left.into_iter().enumerate().map(|(k, d)| Chain { exprs: vec![d, component(&c.exprs[1], k, n)], rels: vec![Rel::Eq], pos: c.pos.clone() }));
    }
    out
}
