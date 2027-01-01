//! テンソルを使う題材: 量子の状態の分割・応力・ひずみ・注意の重み。どれも、教科書の定義の式で書いた行がそのまま動くように、
//! 添字の読みと値の土台を足す（題材だけの電卓は作らない。図の命令は、同じ値に図を付けるだけ）。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`names`] | 番号でない添字: $i'$・$\sigma_n$（n はベクトル）・関数の $\sigma_x$ |
//! | [`dyads`] | 行列として使う $u\otimes v$（$(u\otimes v)w$・$I-2n\otimes n$） |
//! | [`shapes`] | 計算で作った行列の大きさ（$S=QK^{\mathsf T}$ の成分 $S_{ij}$。使うのは [`crate::textbook`] の成分の段） |
//! | [`strain`] | $\partial u_i/\partial x_j$・$\nabla u$（u は値がベクトルの関数） |
//! | [`weights`] | $\operatorname{softmax}$ と、溢れない指数の割り算 |
//! | [`entropy`] | 固有値の並びの $-\sum\lambda\log_2\lambda$ |
//! | [`states`]・[`components`] | `schmidt(ψ)`: 状態を 2 つに分けたときの係数・固有値・エントロピーの棒 |
//! | [`stress`] | `mohr(σ,θ)`: 面に働く力とモールの円 |
//! | [`attention`] | `attention(Q,K,V)`: 1 つの出力への寄与の棒 |
//!
//! - 成分の添字は 1 始まり。応力は引張が正
//! - テストは `core/tests/tensor_uses.rs`

use crate::eval::Params;
use crate::exact::term::Term;
use crate::expand::linalg::Mat;
use crate::expand::{Expander, Val};
use crate::views::Row;

pub mod attention;
mod components;
mod dyads;
pub(crate) mod entropy;
mod names;
pub(crate) mod shapes;
pub mod states;
pub(crate) mod strain;
pub mod stress;
pub(crate) mod weights;

/// 説明に出す数
pub(crate) fn short(v: f64) -> String {
    super::signal::num_short(v)
}

/// 式の数の文（√3/2・1/3）。地の文に書けない長い式は小数
pub(crate) fn number_text(t: &Term) -> String {
    let value = || entropy::number(t).map_or("?".into(), |v| short(v.0));
    if t.as_rat().is_some() {
        return crate::exact::plain::text(t).unwrap_or_else(value);
    }
    match crate::exact::plain::text(t) {
        Some(s) => format!("{s} ≈ {}", value()),
        None => value(),
    }
}

/// 図の命令の引数 1 つ（数・ベクトル・行列）
pub(crate) struct Read {
    pub rows: usize,
    pub cols: usize,
    pub values: Vec<(f64, f64)>,
    /// 式のままの成分。スライダーを使っていれば None（説明の数の形が、動かすたびに変わらないように）
    pub terms: Option<Vec<Term>>,
    /// 式のままの成分（スライダーは今の値）
    pub all: Option<Vec<Term>>,
    pub slides: bool,
}

impl Read {
    pub fn of(row: &Row, text: &str, what: &str) -> Result<Read, String> {
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, row.params);
        let Val::S(v) = x.val(&e)? else { return Err(format!("{what}は、数・ベクトル・行列で書いてください（関数です）")) };
        let m = Mat::of(&v).unwrap_or(Mat { rows: 1, cols: 1, items: vec![v] });
        let values = entropy::numbers(&x, &m.items).ok_or_else(|| crate::eval::only_numbers(&m.items, row.params, || format!("{what}は、数とスライダーだけで書いてください")))?;
        let mut used = Vec::new();
        m.items.iter().for_each(|e| e.collect_vars(&mut used));
        let slides = used.iter().any(|n| row.params.contains_key(n));
        let all = crate::exact::term_of(&e, row.params).map(|t| match t {
            Term::Tuple(a) | Term::Matrix(_, _, a) => a,
            t => vec![t],
        });
        let all = all.filter(|a| a.len() == values.len() && a.iter().all(Term::is_number));
        Ok(Read { rows: m.rows, cols: m.cols, values, terms: all.clone().filter(|_| !slides), all, slides })
    }

    /// k 番目の成分の文
    pub fn text(&self, k: usize) -> String {
        self.terms.as_ref().map_or_else(|| short(self.values[k].0), |t| number_text(&t[k]))
    }
}

/// [`open`] が読んだこと（行を読んだ後に [`told`] へ渡す。間に、ほかの段が中からもう一度一覧を読むことがある）
#[derive(Default)]
pub(crate) struct Told {
    notes: Vec<String>,
    /// 1 つにした名前と、もとの文字
    names: Vec<(String, Vec<String>)>,
    /// 状態の図が使う定義とスライダー（成分を文に入れるので、行の文からは消える）
    uses: Vec<String>,
}

/// 行 `line` で、文字 `v` が Σ・Π の番号か
pub(crate) fn summed(line: &str, v: char) -> bool {
    ["sum", "prod"].iter().any(|o| line.contains(&format!("@{o}({v},")) || line.contains(&format!("@{o}set({v};")))
}

/// 範囲の無い `@sumset(k; ⊤)`・`@prodset(k; ⊤)` に、番号ごとの個数で範囲を付ける
pub(crate) fn ranged(line: &str, sizes: &[(String, usize)]) -> String {
    sizes.iter().fold(line.to_string(), |s, (v, n)| s.replace(&format!("@sumset({v}; ⊤)"), &format!("@sum({v},1,{n})")).replace(&format!("@prodset({v}; ⊤)"), &format!("@prod({v},1,{n})")))
}

/// 式が、番号 `v` の固有値・特異値 $\lambda_k(M)$・$\sigma_k(M)$ を使うか（厳密値の道が、番号に数を入れてから 1 つずつ足す）
pub(crate) fn spectral(e: &crate::parser::Expr, v: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        if let crate::parser::Expr::Op { op, args } = e {
            let own = op == super::conditions::EIGEN || op == super::matrix_values::SINGULAR;
            found.set(found.get() || own && matches!(args.first(), Some(crate::parser::Expr::Var(k)) if k == v));
        }
        None
    });
    found.get()
}

/// 計量の行 `ds^(2)=…`・`g_(ij)=…`・`g=⟦…⟧`・`g=dx^(2)+…`・`g=J^(T)J` か（重力の g=9.8 は違う）
pub(crate) fn metric(line: &str) -> bool {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    t.starts_with("ds^(2)=") || t.starts_with("g_(") && t.contains(")=") || t.strip_prefix("g=").is_some_and(|r| ["⟦", "^(2)", "^(T)", "@bdiff("].iter().any(|w| r.contains(w)))
}

/// 式の一覧の行 `src` とこれから読む行 `rows` の、添字と偏微分の書き方をそろえる（`generic::install` の頭。変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<(String, Told)> {
    let all = |f: &dyn Fn(&str) -> bool| src.lines().chain(rows.iter().map(String::as_str)).any(f);
    if !all(&|l| l.contains('⊗') || l.contains("_(") || l.contains("_x") || l.contains("_y") || l.contains("_z") || l.contains("e_1") || l.contains("{softmax}") || l.contains("e_2") || l.starts_with("{schmidt}") || l.contains("@grad ") || l.contains('∂') || l.contains("@diff(")) {
        return None;
    }
    let mut told = Told::default();
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let mut own: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    let mut hit = false;
    // 番号をまとめて区切った ρ_{jk,j'k'}
    for l in lines.iter_mut().chain(own.iter_mut()) {
        if let Some(t) = names::joined(l) {
            *l = t;
            hit = true;
        }
    }
    // 番号のプライム
    {
        let heads: Vec<String> = lines.iter().chain(&own).filter_map(|l| crate::generic::left_name(l)).collect();
        let taken = |n: &str| params.contains_key(n) || heads.iter().any(|h| h == n);
        for l in lines.iter_mut().chain(own.iter_mut()) {
            if let Some(t) = names::primes(l, &taken) {
                *l = t;
                hit = true;
            }
        }
    }
    let vectors: Vec<String> = lines.iter().chain(&own).filter(|l| l.contains('=')).filter_map(|l| crate::generic::left_name(l).filter(|n| names::tuple(l, n))).collect();
    let conjugates = |l: &str| names::conjugates(l, &|n| vectors.iter().any(|v| v == n));
    for l in lines.iter_mut().chain(own.iter_mut()) {
        for change in [&names::gathered as &dyn Fn(&str) -> Option<String>, &names::unrolled, &conjugates, &names::plogp] {
            if let Some(t) = change(l) {
                *l = t;
                hit = true;
            }
        }
    }
    let mut named = Vec::new();
    for l in lines.iter_mut().chain(own.iter_mut()) {
        if let Some(t) = names::weights(l, &mut named) {
            *l = t;
            hit = true;
        }
    }
    lines.extend(named.into_iter().map(|(of, name)| format!("{name}= {{softmax}} ({of})")));
    // 番号を並べた単位ベクトルの積 e_{112}
    if !lines.iter().chain(&own).any(|l| names::owns_units(l)) {
        for l in lines.iter_mut().chain(own.iter_mut()) {
            if let Some(t) = names::units(l) {
                *l = t;
                hit = true;
            }
        }
    }
    // 関数 σ(x,y) の偏微分 σ_x
    {
        let functions: Vec<String> = lines.iter().chain(&own).filter_map(|l| l.split_once('=')).filter_map(|(h, _)| crate::parser::definition_head(&format!("{h}=0"))).map(|h| h.0).collect();
        for l in lines.iter_mut().chain(own.iter_mut()) {
            if let Some(t) = names::derivatives(l, &|n| functions.iter().any(|f| f == n)) {
                *l = t;
                hit = true;
            }
        }
    }
    // σ_n
    let found = names::aliases(&lines.iter().chain(&own).map(String::as_str).collect::<Vec<_>>(), params);
    if !found.is_empty() {
        for l in lines.iter_mut().chain(own.iter_mut()) {
            if let Some(t) = names::named(l, &found) {
                *l = t;
                hit = true;
            }
        }
        told.names = found.iter().map(|a| (a.to.trim().trim_matches(['{', '}']).to_string(), vec![a.base.clone()])).collect();
    }
    // ∂u_i/∂x_j・∇u
    let whole: Vec<String> = lines.iter().chain(own.iter().filter(|r| !lines.contains(r))).cloned().collect();
    // 計量の行がある一覧の ∂_iw_j・g_{ij}V^iV^j は、接続と曲率の側（derivatives/covariant）が読む
    let curved = whole.iter().any(|l| metric(l));
    let last = lines.len();
    let known = strain::Fields::default();
    for (k, l) in lines.iter_mut().chain(own.iter_mut()).enumerate().filter(|_| !curved) {
        if let Some(c) = strain::change(l, &whole, params, &known) {
            *l = c.text;
            hit = true;
            told.notes.extend(c.note.filter(|n| k >= last && !told.notes.contains(n)));
        }
    }
    // 番号 3 つ以上の成分の縮約 σ_{ij}=C_{ijkl}ε_{kl}・τ_{nm}=σ_{ij}n_im_j・∂u_k/∂x_i ∂u_k/∂x_j
    let last = lines.len();
    for (k, l) in lines.iter_mut().chain(own.iter_mut()).enumerate().filter(|_| !curved) {
        if let Some((t, v)) = crate::textbook::entries::open_sums(l, params) {
            *l = t;
            hit = true;
            let note = format!("2 回出る番号 {} について足しました", v.join("・"));
            if k >= last && !told.notes.contains(&note) {
                told.notes.push(note);
            }
        }
    }
    // ε_{ij}=½(∂u_i/∂x_j+…) と決めた行列の、点での値 ε(1,2)
    let whole: Vec<String> = lines.iter().chain(own.iter().filter(|r| !lines.contains(r))).cloned().collect();
    for (row, name) in whole.iter().filter_map(|l| strain::at_points(l, &whole, params)) {
        let count = row.split_once(")=").map_or(0, |(h, _)| h.matches(',').count() + 1);
        let mut used = false;
        for l in lines.iter_mut().chain(own.iter_mut()) {
            if let Some(t) = strain::called_at(l, &name, count) {
                *l = t;
                used = true;
            }
        }
        if used {
            lines.push(row);
            hit = true;
        }
    }
    // 行列として使う u⊗v
    let heads = |f: &dyn Fn(&str, &str) -> bool| -> Vec<String> { lines.iter().chain(&own).filter_map(|l| crate::generic::left_name(l).filter(|n| f(l, n))).collect() };
    let mut of = dyads::Names { vectors: heads(&names::tuple), matrices: heads(&|l, n| l.trim_start_matches(n).starts_with("=⟦")) };
    of.vectors.extend(own.iter().flat_map(|l| dyads::bound(l)));
    if let Some((all, rest)) = dyads::open(&lines, &own, &of) {
        (lines, own) = (all, rest);
        hit = true;
    }
    // 単位ベクトルの積の和で決めた A を行列として使う行 det A・AA^* があれば、A の行を行列に
    if let Some(changed) = components::as_matrices(&lines, &own) {
        lines = changed;
        hit = true;
    }
    // 状態の図に渡した、単位ベクトルの積の和
    for r in own.iter_mut() {
        if r.starts_with("{schmidt}") {
            told.uses = reached(r, &whole, params);
            hit = true;
        }
        if let Some(t) = components::open(r, &whole) {
            *r = t;
            hit = true;
        }
    }
    if !hit {
        return None;
    }
    rows.clone_from_slice(&own);
    Some((lines.join("\n"), told))
}

/// 行 `line` が、定義をたどって使う名前とスライダー
fn reached(line: &str, lines: &[String], params: &Params) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut open = vec![line.to_string()];
    while let Some(l) = open.pop() {
        for n in crate::generic::Scan::new(&l).map(|s| s.names()).unwrap_or_default() {
            if out.contains(&n) {
                continue;
            }
            let from: Vec<&String> = lines.iter().filter(|o| *o != line && crate::generic::Scan::new(o).is_some_and(|s| strain::letter(s.tok(0)).as_deref() == Some(&n))).collect();
            if !from.is_empty() || params.contains_key(&n) {
                out.push(n);
            }
            open.extend(from.into_iter().cloned());
        }
    }
    out
}

/// [`open`] の読み方の注と、使った名前（`generic::install` の終わり）
pub(crate) fn told(told: Told) {
    told.notes.iter().for_each(|n| crate::expand::add_note(n));
    crate::exterior::mark(&told.uses);
    if !told.names.is_empty() {
        crate::generic::also(told.names, Vec::new());
    }
}
