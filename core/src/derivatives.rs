//! 「微分」と呼ばれるもの（文書 41 の CG2）: 片側・劣微分・方向・行列の写像・自分で決めた演算子・演算子の積・汎関数・超関数。
//!
//! 入口は [`read`]（[`crate::textbook::open`] の 1 段目）。新しい書き方を、**定義の式**か、今ある計算の命令に開く。
//! 開いた後は今までの道（極限・上限・行列・積分）が計算するので、教科書の定義のまま書いた行と同じ答えになる。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`spelled`] | 同じ微分のほかの書き方 $f''_+(a)$・$\frac{\partial^+f}{\partial x}$・$D_xf(p)$・$df(p)(v)$・$f'(p;v)$・$D_v^2f(p)$ |
//! | [`held`] | 止める文字を書いた偏微分 $\left(\frac{\partial f}{\partial x}\right)_u$ |
//! | [`squeeze`] | 多変数の極限の等式（全微分の定義の文）を、はさみうちで |
//! | [`chain`] | 引数を省いた $\frac d{dt}f(x,y)$（$x(t)$・$y(t)$ の行があるとき） |
//! | [`heads`] | 頭の書き方の別名 $D_tf$・$D^*f(a)(v)$・$S_f(x)$・$(f,x)$ |
//! | [`shape`] | 形状微分 $dJ(\Omega)[V]$・$\int_{\partial\Omega}V\cdot n\,ds$・$\nabla\cdot(fV)$・$T(D)$ の面積 |
//! | [`supports`] | 定義の条件で書いた、支える傾きの集合 $\{s\mid\forall y\ f(y)\ge f(a)+s(y-a)\}$ |
//! | [`rate`] | 距離微分 $\lvert\dot\gamma\rvert(t)$ と、その定義の極限 |
//! | [`moving`] | 時刻 $t$ だけの微分・積分・極限の等式、決まっていない関数の微分の規則の等式 |
//! | [`ahead`] | ほかの段より先に読む行（[`nilpotent`]・汎関数の定義の極限など） |
//! | [`formal`] | 多項式の環の元と宣言した $f\in\mathbb F_p[X]$ の形式微分 |
//! | [`strict`] | 2 つの点を動かす差の商 $\lim_{(u,v)\to(a,a),\,u\ne v}\frac{f(u)-f(v)}{u-v}$ |
//! | [`alike`] | 引数を略した 1 変数の導関数 $\dot y$・$\frac{dy}{dt}$・$D_ty$・$\partial_ty$・$y_t$・$y'$ |
//! | [`nilpotent`] | 何乗かで 0 になる文字 $\varepsilon$（二重数）の計算 $f(a+b\varepsilon)=f(a)+bf'(a)\varepsilon$ |
//! | [`kept`] | 決めていない文字を残した値 $\lim_{h\to0}\frac{\sin(a+h)-\sin a}h$ と、点の外の枝の式で計算する極限 |
//! | [`matrix_images`] | 行列の集合の像 $f(S)$・$\{XH+HX\mid X\in S\}$ |
//! | [`names`] | 途中の値の名前 $w_5$・$\dot v_5$（座標・導関数と同じ書き方の名前） |
//! | [`repeated`] | 階数が文字の $D^kf(a)[h,\dots,h]$ と、多重指数の和 $\sum_{\lvert\alpha\rvert\le N}$（[`crate::textbook::open`] が先に呼ぶ） |
//! | [`ratio`] | 文字でないもので微分する $\frac{df}{dg}$・$\frac{d\ln f}{d\ln x}$、シュワルツ微分 $\{f,x\}$、差分商 $f[a,b,c]$、$f_{xy}(1,2)$ |
//! | [`covariant`] | 計量から決まる $\Gamma^k_{ij}$・$\nabla_XY$・$\nabla_iV^j$・$\frac D{dt}\dot\gamma$、ベクトル場を関数に掛ける $X(f)$、流れの引き戻しの極限 |
//! | [`induced`] | 写像から決まる計量 $g=J^\top J$・$g_{ij}=\partial_iS\cdot\partial_jS$・$g=S^*h$ を、成分の行に |
//! | [`fields`] | 微分作用素で書いたベクトル場 $X=-y\,\partial_x+x\,\partial_y$ |
//! | [`spectral`] | 擬微分作用素 $|D|u$・$(-\Delta)^su$・$(1-\Delta)^{-1}u$・$[D,x]u$ と、$\int\dots\,d\xi$ の文字 |
//! | [`measures`] | 密度の比 $\frac{d\nu}{d\lambda}=\frac{d\nu}{d\mu}\frac{d\mu}{d\lambda}$・動く端の区間の測度 $\nu((x-r,x+r))$・$\nu'(x)$ |
//! | [`notations`] | 余微分の $d^*$・$(d\delta+\delta d)f$・$f'=g$ a.e. など、もう読める書き方への書き換え |
//! | [`flow`] | 物質微分 $\frac{DT}{Dt}$・$(\mathbf u\cdot\nabla)T$ |
//! | [`along`] | 近づき方に条件を付けた極限 $\lim_{h\to a,\,h\in E}$ |
//! | [`vector_step`] | ベクトルのまま書いた $\lim_{\mathbf h\to\mathbf0}$（写像の微分の定義） |
//! | [`named`] | $\frac{\partial f}{\partial x}(1,5)$ の $x$ は $f$ の行の引数の名前 |
//! | [`numbered`] | 番号で書いた偏微分 $\partial_1f(1,2)$・$D_1f$（$f$ の行の 1 番目の引数） |
//! | [`point`] | 場合分けの境目・折れ目の $f'(a)$・$f_{xy}(a,b)$（定義の極限） |
//! | [`subgradient`] | 劣微分 $\partial f(a)$・クラークの劣微分 $\partial_Cf(a)$ |
//! | [`sided`] | $D_+f(a)$・$D_-f(a)$・$f'_+(a)$・$f'(a+0)$・$D^+f(a)$（ディニ微分）・$D_{\mathrm{sym}}f(a)$（対称微分） |
//! | [`matrix`] | 行列の写像の $Df(X)[H]$・$D\det(A)[H]$（積の順を保つ） |
//! | [`direction`] | $D_vf(p)$・$Df(p)[v]$・$D^2f(p)[u,v]$ |
//! | [`products`] | 演算子の和と積 $(\partial_t+c\,\partial_x)f$・計量つきの勾配 $\nabla_gf$ |
//! | [`total`] | $y$ の入った式の $\frac d{dx}(y^2)$（$y$ が $x$ の関数か、関係しない文字か） |
//! | [`wirtinger`] | $\partial_zf$・$\partial_{\bar z}f$ |
//! | [`functional`] | 汎関数の $DJ(u)[h]$・$\frac{\delta J}{\delta u}$ |
//! | [`distribution`] | 超関数の微分 $\langle Du,\varphi\rangle$・$H'=\delta$ |
//! | [`whole`] | 点を決めない写像の微分 $DF$・$D(G\circ F)$ の行（点ごとに 1 次の写像） |
//! | [`slope`] | $f'(a)$ が無限大・左右で違う点 |
//! | [`letters`] | 決まっていない文字の残る $f_x(a,b)$・$\nabla f(1,1)\cdot(a,b)$ を、文字のまま |
//! | [`operators`] | 自分で決めた微分・積分 $L(J(p))(x)=p(x)$（計算は [`calc`]） |
//!
//! - 読む形が無ければ、字の並びだけ見てすぐ帰る。利用者が同じ名前（$D$ など）を決めていれば、今までの読みのまま
//! - どう読んだかは、行の注に書く（`notes`）

use std::cell::RefCell;

use crate::exact::term::Term;
use crate::exact::{evaluate_term, Stop};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

mod alone;
pub(crate) mod elsewhere;
mod bare;
pub(crate) mod numbered;
pub(crate) mod ahead;
pub(crate) mod variations;
mod alike;
mod any_field;
mod any_order;
mod any_function;
pub(crate) mod along;
mod calc;
mod chain;
mod covariant;
mod direction;
mod distribution;
pub(crate) mod fields;
mod flow;
mod formal;
mod formal_series;
mod formula;
mod functional;
mod held;
mod held_rows;
pub(crate) mod induced;
mod leibniz_chain;
mod letters;
mod matrix;
pub(crate) mod measures;
mod heads;
pub(crate) mod moving;
mod named;
pub(crate) mod notations;
mod kept;
mod matrix_images;
mod names;
mod nilpotent;
pub(crate) mod operators;
mod own_letters;
mod parametric;
mod planes;
mod point;
mod products;
mod rate;
mod ratio;
pub(crate) mod repeated;
mod shape;
pub(crate) mod show;
mod sided;
mod slope;
mod spelled;
mod squeeze;
mod step_times;
pub(crate) mod spectral;
pub(crate) mod strict;
pub(crate) mod subgradient;
mod supports;
mod function_slots;
mod index_families;
mod solutions;
mod total;
mod uncalled;
mod unknown;
mod vector_step;
pub(crate) mod whole;
pub(crate) mod wirtinger;
mod distributions;
mod pairings;
mod transforms;

/// 書き直しの段（上から順に掛ける）
type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
const STEPS: &[Step] = &[heads::read, shape::read, supports::read, rate::read, moving::identity, covariant::body, spectral::read, spelled::read, ratio::read, flow::read, matrix::whole, along::read, vector_step::read, point::read, ratio::subscripts, total::read, sided::read, subgradient::read, functional::read, distribution::read, matrix::read, direction::read, wirtinger::read, products::read, slope::read, whole::read, letters::read];

/// 定義の行 `S=…`・`g(x)=…` の、左辺と右辺の文（座標・スライダーの等式は定義でない）
fn definition<'a>(line: &'a str, sheet: &Sheet) -> Option<(&'a str, &'a str)> {
    let (head, body) = line.split_once('=')?;
    if body.contains('=') {
        return None;
    }
    let s = Scan::new(head)?;
    let Tok::Var(v) = s.tok(0)? else { return None };
    let name = s.len_tokens() == 1 && crate::equation::coord_index(v).is_none() && !sheet.params.contains_key(v);
    (name || crate::parser::definition_head(&format!("{head}=0")).is_some()).then_some((head, body))
}

/// 画面が `@argat(…)` と書いた、点での偏微分を、関数の行の引数の名前で開く。1 つも無ければ None
pub(crate) fn argument_names(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Read {
    let marked = src.contains(named::NAME) || rows.iter().any(|r| r.contains(named::NAME));
    if rows.iter().any(|r| r.contains("D_")) {
        let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
        let sheet = Sheet::new(params, &lines, rows);
        for r in rows.iter_mut() {
            if let Some(t) = spelled::numbered(r, &sheet)? {
                *r = t.trim().into();
            }
        }
    }
    if !marked && !rows.iter().any(|r| r.contains("@diff(") && r.contains(',')) {
        return Ok(None);
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &lines, rows);
    let mut found = marked;
    for k in 0..rows.len() {
        if let Some(t) = named::valued(&rows[k], &sheet) {
            rows[k] = t.trim().into();
            found = true;
        }
    }
    if !found {
        return Ok(None);
    }
    for r in rows.iter_mut() {
        if r.contains(named::NAME) {
            let t = named::read(r, &sheet, &mut Vec::new())?.filter(|t| !t.contains(named::NAME));
            *r = t.ok_or("点での偏微分の式を読めません")?.trim().into();
        }
    }
    // ほかの行の誤りは、その行を読むときに言う（印を残すと、ここへ戻り続ける）
    let line = |l: &String| named::read(l, &sheet, &mut Vec::new()).ok().flatten().or_else(|| (!l.contains(named::NAME)).then(|| l.clone())).unwrap_or_default();
    Ok(Some(lines.iter().map(line).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")))
}

/// 式の一覧のほかの行（定義の行だけを開く。値の行は、その行を読むときに）
pub(crate) fn read_line(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // K=1/a^2（計量の行から決まる曲率の主張）は、その行を読むときに
    if (maybe(line) || line.contains("_(")) && definition(line, sheet).is_some() && !covariant::asserts(line, sheet) { read(line, sheet, notes) } else { Ok(None) }
}

/// これから読む行の文の、微分の書き方を開く。定義の行は右辺だけ（真偽・式の答えにはしない）
pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = uncalled::read(line, sheet) {
        return Ok(Some(read(&t, sheet, notes)?.unwrap_or(t)));
    }
    if !maybe(line) {
        return Ok(None);
    }
    // Γ^r_(θθ)=-r・X(h)=-y は、名前を決める行と同じ形
    if let Some(t) = covariant::read(line, sheet, notes)? {
        return Ok(Some(t));
    }
    if definition(line, sheet).is_none() {
        if let Some(t) = formula::undecided(line, sheet) {
            return Ok(Some(t));
        }
        if let Some(t) = spectral::read(line, sheet, notes)? {
            return Ok(Some(t));
        }
    }
    // f_(xy)=f_(yx) は、名前を決める行と同じ形
    if let Some(t) = point::identity(line, sheet).or_else(|| shape::image(line, sheet)) {
        return Ok(Some(t));
    }
    let Some((head, body)) = definition(line, sheet) else { return settled(line, sheet, notes) };
    // 値にして消した名前は、行の全体の文で覚える
    let new = letters::quiet(|| opened(body.trim(), sheet, notes))?.filter(|t| answered(t).is_none());
    Ok(new.map(|t| {
        let line = format!("{head}={t}");
        crate::textbook::carry(&t, &line);
        line
    }))
}

/// 比で決めた微分・流れに乗った微分（[`ratio`]・[`flow`]）の行は、微分を済ませた式に。描けない文字（時刻 $t$ など）の残る式と、
/// ベクトルの等式は、式のまま計算した答えにする。ほかの行は [`opened`]
fn settled(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // x(t) の行があるときの x は座標なので、df/dg の比より先に
    if let Some(t) = chain::read(line, sheet, notes)? {
        return Ok(Some(t));
    }
    let head = heads::read(line, sheet, notes)?;
    let line = head.as_deref().unwrap_or(line);
    let first = ratio::read(line, sheet, notes)?;
    let second = flow::read(first.as_deref().unwrap_or(line), sheet, notes)?;
    let carried = second.is_some() && flow::in_time(line, sheet);
    let done = second.or(first);
    let field = flow::timed(done.as_deref().unwrap_or(line), sheet);
    let Some(text) = field.or(done).or(head.clone()) else { return opened(line, sheet, notes) };
    let done = with_definitions(sheet, || {
        let calc = calc::Calc::new(sheet.params, std::collections::BTreeSet::new());
        let sides = text.split('=').map(|t| formula::read(t.trim(), &calc).ok()).collect::<Option<Vec<_>>>()?;
        let mut letters: Vec<String> = sides.iter().flat_map(|t| calc.letters(t)).filter(|l| !sheet.params.contains_key(l)).collect();
        letters.sort();
        letters.dedup();
        // 図にできない: 座標でない文字か、ベクトルの等式
        let drawn = letters.iter().all(|l| ["x", "y", "z"].contains(&l.as_str()));
        if let [t] = sides.as_slice() {
            let t = calc.neat(t);
            if t.has_division_by_zero() {
                return None;
            }
            if drawn {
                return calc.engine(&t);
            }
            let latex = calc.latex(&t);
            return Some(answer(Answer { kind: format!("式のまま計算すると {}", show::words(&latex).unwrap_or_else(|| "右下の式".into())), latex }));
        }
        let vector = sides.iter().any(|t| calc::components(t).is_some() || matches!(t, Term::Matrix(..)));
        let numbers = letters.is_empty() && !vector;
        let names: Vec<String> = letters.iter().map(|l| crate::expand::screen_name(l)).collect();
        let said = if numbers { String::new() } else { formula::verdict(&calc, &sides, &names) };
        if said.starts_with("成り立つ（真）") || said.starts_with("成り立たない（偽）") && (vector || !drawn || carried) {
            return Some(answer(Answer { kind: said, latex: String::new() }));
        }
        let sides = sides.iter().map(|t| calc.engine(&calc.neat(t))).collect::<Option<Vec<_>>>()?;
        Some(sides.join("="))
    });
    let Some(new) = done else { return Ok(opened(&text, sheet, notes)?.or(Some(text))) };
    let used = reached(slope::names(line, sheet), sheet);
    if !used.is_empty() {
        crate::textbook::depends(&new, used);
    }
    Ok(Some(new))
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now: Option<String> = None;
    USED.with(|u| u.borrow_mut().clear());
    for step in STEPS {
        if let Some(t) = step(now.as_deref().unwrap_or(line), sheet, notes)? {
            now = Some(t);
        }
    }
    let used = reached(USED.take(), sheet);
    if let Some(t) = now.as_deref().filter(|_| !used.is_empty()) {
        crate::textbook::depends(t, used);
    }
    Ok(now)
}

/// 名前と、その定義の行からたどって行き着く名前（$f$ の中のスライダー $a$ を動かしても、計算し直すため）
fn reached(names: Vec<String>, sheet: &Sheet) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut next = names;
    while let Some(n) = next.pop() {
        if out.contains(&n) {
            continue;
        }
        for l in &sheet.lines {
            let Some((head, _)) = definition(l, sheet) else { continue };
            let Some(s) = Scan::new(l) else { continue };
            if matches!(Scan::new(head).as_ref().and_then(|s| s.tok(0)), Some(Tok::Var(v)) if *v == n) {
                next.extend(s.names().into_iter().filter(|m| *m != n && taken(sheet, m)));
            }
        }
        out.push(n);
    }
    out
}

/// 微分の書き方があるかもしれない文か（字の並びだけ見る。打つたび・コマごとに全部の行で呼ばれるため）
fn maybe(line: &str) -> bool {
    line.contains(['D', '∂', '\'']) || line.contains("@dot(") && (line.contains("dirac") || line.contains("@pointmass(")) || covariant::hinted(line) || covariant::hinted_by_metric(line) || ratio::maybe(line) || spelled::maybe(line) || line.contains("J_(") || line.contains("_(") && (line.contains(")(") || line.contains('=')) || ["@diff(", "@bdiff(", "@pdiff(", "@grad", "@lim(", "@mlim(", "{delta}", "dirac", "limon("].iter().any(|w| line.contains(w)) || heads::maybe(line) || shape::maybe(line) || line.contains("∣@forall(") || line.contains("/(d")
}

pub(crate) use ahead::{gradients, open as ahead, told};
pub use alone::{watch, without, StepAnswer};
pub use step_times::{timed, StepTime};
pub(crate) use names::open as names;
pub(crate) use covariant::places::told as places;
use subgradient::not_above;

thread_local! {
    /// 値にして文から消した名前（その行が変わったら計算し直すため）
    static USED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn remember(names: Vec<String>) {
    USED.with(|u| {
        let mut u = u.borrow_mut();
        for n in names {
            if !u.contains(&n) {
                u.push(n);
            }
        }
    });
}

/// 式の一覧の定義を入れて、式の値を計算する（この段は、定義の表ができる前に走る）
pub(crate) fn with_definitions<T>(sheet: &Sheet, f: impl FnOnce() -> T) -> T {
    crate::expand::isolated(|| {
        let _defs = crate::expand::install(crate::expand::Defs::parse(&sheet.lines.join("\n"), sheet.params));
        f()
    })
}

/// 決めた関数の微分 `@diff(p) H(q,p)` を済ませた式の文。スライダーの文字は文字のまま残す
pub(crate) fn worked(text: &str, sheet: &Sheet) -> Option<String> {
    with_definitions(sheet, || {
        let none = crate::eval::Params::default();
        let calc = calc::Calc::new(&none, std::collections::BTreeSet::new());
        let t = calc.neat(&formula::read(text, &calc).ok()?);
        if t.has_division_by_zero() { None } else { calc.engine(&t) }
    })
}

/// 片側の極限の様子
#[derive(Debug, Clone, PartialEq)]
enum Edge {
    At(Term),
    /// $+\infty$・$-\infty$
    Up,
    Down,
    /// 振動する（下極限と上極限）
    Swing(Term, Term),
    /// そちら側で実数の値が無い
    Missing,
    /// 決められない（理由）
    Open(String),
}

/// `text`（x の式）の、x → a の片側の極限（[`with_definitions`] の中で使う）
fn limit_of(text: &str, a: &str, side: i32, sheet: &Sheet) -> Edge {
    let ask = |op: &str| evaluate_term(&format!("@{op}(x,{a},{side}) ({text})"), sheet.params).map(|t| t.0);
    // そちら側で値が実数にならない（√x の 0 の左）なら、定義されていない
    let near = |d: &str| evaluate_term(&format!("@at({text},x,({a}){}{d})", if side > 0 { "+" } else { "-" }), sheet.params).ok().map(|t| t.0);
    if side != 0 && ["1/1000", "1/1000000"].iter().all(|d| near(d).is_some_and(|t| crate::exact::ball::eval(&t, 80).is_ok_and(|v| v.to_f64().1.abs() > 1e-12))) {
        return Edge::Missing;
    }
    match ask("lim") {
        Ok(t) if real(&t) => Edge::At(t),
        Ok(t) if t.is_number() => Edge::Missing,
        Ok(_) => Edge::Open("値の決まらない文字が残ります".into()),
        Err(Stop::NotExist(w)) if w.starts_with('+') => Edge::Up,
        Err(Stop::NotExist(w)) if w.starts_with('−') => Edge::Down,
        Err(Stop::TimeUp) => Edge::Open("時間切れ".into()),
        Err(Stop::NotExist(w) | Stop::NotFound(w)) => match (ask("liminf"), ask("limsup")) {
            (Ok(l), Ok(h)) if real(&l) && real(&h) => Edge::Swing(l, h),
            (_, Err(Stop::NotExist(w))) if w.starts_with('+') => Edge::Up,
            (Err(Stop::NotExist(w)), _) if w.starts_with('−') => Edge::Down,
            _ => Edge::Open(w),
        },
    }
}

/// 実数の数か
fn real(t: &Term) -> bool {
    t.is_number() && (crate::exact::term::re_im(t).is_some_and(|(_, im)| im.is_zero()) || crate::exact::ball::eval(t, 80).is_ok_and(|v| v.is_real()))
}

/// 数の式の、実数の厳密な値
fn number(text: &str, sheet: &Sheet) -> Option<Term> {
    let t = evaluate_term(text, sheet.params).ok()?.0;
    (!t.has_division_by_zero() && real(&t)).then_some(t)
}

/// 式のまま計算した答え: 式の下の文と、右下の式（LaTeX。無ければ空）
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Answer {
    pub kind: String,
    pub latex: String,
}

/// 行の全体を答えに替えた印の命令 `@derived(番号)`
const DERIVED: &str = "@derived(";

thread_local! {
    /// 印の番号ごとの答え
    static ANSWERS: RefCell<Vec<Answer>> = const { RefCell::new(Vec::new()) };
}

/// 答えを覚えて、行の文の代わりになる印を返す
pub(crate) fn answer(a: Answer) -> String {
    ANSWERS.with(|v| {
        let mut v = v.borrow_mut();
        let k = v.iter().position(|x| *x == a).unwrap_or_else(|| {
            v.push(a);
            v.len() - 1
        });
        format!("{DERIVED}{k})")
    })
}

/// 決めていない関数の公式を、条件の行 $f'=g$・$f''(x)=-f(x)$ の下で読む（[`any_function`]。条件の行が無いか、決められなければ None）
pub(crate) fn under_conditions(own: &str, others: &[&str], params: &crate::eval::Params) -> Option<String> {
    let lines: Vec<String> = others.iter().map(|l| l.trim().to_string()).collect();
    let rows = [own.to_string()];
    let sheet = Sheet::new(params, &lines, &rows);
    let found = any_function::conditional(own, &sheet);
    crate::textbook::function_conditions::firmer(own, &sheet, found)
}

/// 決めていない関数の微分・積分の公式の段（[`solutions`]・[`any_function`]）だけでの答え
pub(crate) fn plain_answer(line: &str, sheet: &Sheet) -> Option<String> {
    let steps = [solutions::read as fn(&str, &Sheet, &mut Vec<String>) -> Read, any_function::read];
    steps.iter().find_map(|s| s(line, sheet, &mut Vec::new()).ok().flatten())
}

/// $(\mathbf F\cdot\nabla)\mathbf G$ を `{along}(F,G)` に（無ければ None）
pub(crate) fn carried_text(text: &str) -> Option<String> {
    any_field::carried(text)
}

/// 先に読んだ行の注（[`ahead`]）
pub(crate) fn told_ahead(row: &str, notes: Vec<String>) {
    ahead::noted(row, notes);
}

/// 先に読んだ行の注を忘れる（[`ahead::forget`]）
pub(crate) fn forget_told() {
    ahead::forget();
}

/// 先に読んだ行の注と、その行が使った名前
pub(crate) fn told_with(row: &str, notes: Vec<String>, names: Vec<String>) {
    ahead::told_with(row, notes, names);
}

/// 段が使った名前を覚える（[`used`] が取り出す）
pub(crate) fn use_name(n: &str) {
    remember(vec![n.to_string()]);
}

/// 覚えた名前を取り出す
pub(crate) fn used() -> Vec<String> {
    USED.take()
}

/// 決めていない関数・場の公式を読む段の答え（[`any_function`]・[`any_field`]）
pub(crate) fn general_laws(line: &str, sheet: &Sheet) -> Option<String> {
    [any_function::read as fn(&str, &Sheet, &mut Vec<String>) -> Read, any_field::read].into_iter().find_map(|step| step(line, sheet, &mut Vec::new()).ok().flatten())
}

/// 行を答えに替える段（[`ahead`]）が残した、行 `row` の注（無ければ、段の答えではない）
pub(crate) fn told_ahead_of(row: &str) -> Vec<(String, Vec<String>, Vec<String>)> {
    ahead::told(std::slice::from_ref(&row.to_string()))
}

pub(crate) fn answered(source: &str) -> Option<Answer> {
    let k: usize = source.trim().strip_prefix(DERIVED)?.strip_suffix(')')?.parse().ok()?;
    ANSWERS.with(|v| v.borrow().get(k).cloned())
}

/// 式のまま計算した行（[`crate::views::SHAPES`]）
pub(crate) fn row(row: &crate::views::Row) -> Result<crate::views::Shaped, String> {
    use crate::views::Shaped;
    if let Some(a) = answered(row.source) {
        crate::textbook::explain(row.source);
        if let Some((name, scene)) = crate::textbook::short_rows::marked(row.source) {
            if let Some(n) = name {
                crate::expand::mark_def_line(&n, Some(a.kind.clone()));
            }
            crate::expand::set_kind(a.kind.clone());
            let mut out = scene.filter(|_| row.draw).unwrap_or_default();
            out.kind = a.kind;
            return Ok(Shaped::Scene(out));
        }
        if let Some(n) = crate::textbook::hypercomplex::defines(row.source) {
            crate::expand::mark_def_line(&n, None);
        }
        let mut scene = crate::scene::Scene::new(a.kind);
        if let Some(to) = crate::textbook::hypercomplex::arrow(row.source) {
            use crate::scene::{Arrow, Role};
            scene.arrows.push(Arrow { role: Role::Main, tone: 0, from: [0.0; 3], to, tag: String::new() });
        }
        return Ok(Shaped::Scene(scene));
    }
    Ok(match operators::row(row.source, row.params) {
        None => Shaped::No,
        Some(Err(e)) => return Err(e),
        Some(Ok(operators::Read::Answer(a))) => Shaped::Scene(crate::scene::Scene::new(a.kind)),
        Some(Ok(operators::Read::Instead(t))) => Shaped::Rewrite(t),
    })
}

/// 同じ行の、右下の式（厳密値の道の入口が呼ぶ）
pub(crate) fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<crate::exact::Report> {
    use crate::exact::{Outcome, Report};
    let shown = |a: Answer| {
        if a.latex.is_empty() {
            return Report::new(Outcome::NotFound("真偽は式の下に書きました".into()));
        }
        let mut rep = Report::new(Outcome::Found(Term::Sym(a.latex.clone())));
        rep.input_latex = a.latex.clone();
        rep.latex = a.latex;
        rep.rules = vec!["微分の規則で、式のまま計算"];
        rep
    };
    if let Some(a) = answered(source) {
        return Some(shown(a));
    }
    Some(match operators::row(source.trim(), params)? {
        Err(e) => Report::new(Outcome::NotFound(e)),
        Ok(operators::Read::Answer(a)) => shown(a),
        Ok(operators::Read::Instead(t)) => crate::exact::evaluate_with(&t, params, work),
    })
}

/// 式の文 `ax+b` の、地の文に書く形（読めなければ None）
pub(crate) fn shown_text(text: &str) -> Option<String> {
    let e = crate::parser::parse(text).ok()?;
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    show::term_text(&crate::exact::vanish::expr_with(&e, &Default::default(), &free).ok()?.0)
}

/// 点の文の、地の文に書く形（−π/2。スライダー 1 つなら、その名前）
fn point_text(a: &str, sheet: &Sheet) -> String {
    let name = Scan::new(a).is_some_and(|s| s.len_tokens() == 1);
    if name { a.trim().to_string() } else { number(a, sheet).and_then(|t| show::term_text(&t)).unwrap_or_else(|| a.trim().to_string()) }
}

/// 一覧の行 `名前(引数,…)=右辺` の、引数と右辺
pub(crate) fn function(sheet: &Sheet, name: &str) -> Option<(Vec<String>, String)> {
    sheet.functions().get(name).cloned()
}

/// 一覧の、関数の定義の行の全部（同じ名前なら、上の行）。[`Sheet::functions`] が 1 回だけ作る
pub(crate) fn functions(lines: &[String]) -> std::collections::HashMap<String, (Vec<String>, String)> {
    let mut out = std::collections::HashMap::new();
    for l in lines {
        let Some((head, right)) = l.split_once('=') else { continue };
        if let Some((n, args)) = crate::parser::definition_head(&format!("{head}=0")) {
            out.entry(n).or_insert_with(|| (args, right.trim().to_string()));
        }
    }
    out
}

/// 1 点での値の条件 $f(a)=0$（a は点の文字、右辺は数だけ）の、関数の名前。$f$ がいつも 0 という定義ではない
pub(crate) fn value_at_point(line: &str) -> Option<String> {
    let (_, r) = line.split_once('=')?;
    let (name, args) = crate::parser::definition_head(line)?;
    let point = matches!(args.as_slice(), [a] if held_rows::point_letter(a)) && name.starts_with(|c: char| c.is_ascii_lowercase());
    (point && !r.trim().is_empty() && r.chars().all(|c| c.is_ascii_digit() || " -().".contains(c))).then_some(name)
}

/// 名前 `name` を、どれかの行かスライダーが決めているか（$D$・$L$ などを自分で決めた人の行は、今までの読みのまま）
pub(crate) fn taken(sheet: &Sheet, name: &str) -> bool {
    sheet.params.contains_key(name) || sheet.lines.iter().any(|l| decides(l, name))
}

/// 行 `line` が、名前 `name` を決める行か。D=…・D(f,x)=…・D(f)(x)=…・D_(n)=…・D((a,b),(c,d))=…・D(f,a):⇔…。
/// D_+f(0)=2 や D(x|x|)=… の D は、決めた名前ではない
pub(crate) fn decides(line: &str, name: &str) -> bool {
    let Some(at) = line.find(['=', '⇔']).filter(|_| line.trim_start().starts_with(name) || line.trim_start().starts_with('{')) else { return false };
    let Some(s) = Scan::new(line[..at].trim_end().trim_end_matches(':')) else { return false };
    let head = match s.tok(1) {
        None => true,
        // 引数は、名前をカンマで区切ったもの（組も）だけ
        Some(Tok::LParen) => s.close(1).is_some_and(|e| {
            let plain = (2..e).all(|k| match s.tok(k) {
                // i・e は、定数の字句で届く
                Some(Tok::Var(_) | Tok::Const(_)) => !matches!(s.tok(k - 1), Some(Tok::Var(_) | Tok::Const(_) | Tok::RParen)),
                Some(Tok::Comma) => true,
                Some(Tok::LParen) => matches!(s.tok(k - 1), Some(Tok::LParen | Tok::Comma)),
                Some(Tok::RParen) => true,
                _ => false,
            });
            // D(H)=δ は超関数の等式
            let equation = e == 3 && matches!(s.tok(2), Some(Tok::Var(v)) if v == "H") && s.tok(e + 1).is_none() && line[at..].contains("{delta}");
            // S(f)(2)=… は、値の主張
            let second = (s.tok(e + 1) == Some(&Tok::LParen)).then(|| s.close(e + 1)).flatten();
            let named = second.is_none_or(|to| (e + 2..to).any(|k| matches!(s.tok(k), Some(Tok::Var(_)))));
            plain && !equation && named && matches!(s.tok(e + 1), None | Some(Tok::LParen))
        }),
        Some(Tok::Sub) => s.close(2).is_some_and(|e| e + 1 == s.len_tokens()),
        _ => false,
    };
    head && matches!(s.tok(0), Some(Tok::Var(v)) if v == name)
}

/// 近づける文字。文の中にも、式の一覧の名前にも出てこないもの
pub(crate) fn letter(sheet: &Sheet, busy: &[&str]) -> String {
    let used = |l: &str| sheet.params.contains_key(l) || busy.iter().any(|t| crate::generic::uses(t, l)) || taken(sheet, l);
    ["h", "k", "s", "q", "m"].into_iter().find(|l| !used(l)).map_or_else(|| "{step}".into(), String::from)
}
