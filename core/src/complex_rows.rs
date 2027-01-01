//! 複素解析の、式の一覧の行どうしで決まる書き方。[`crate::generic::open`] の頭で、今までの道が計算できる文（定義の式）か、答えの印に直す。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`laurent`] | $f(z)=\sum_nc_n(z-a)^n$ の行で決まる係数 $c_{-1}$（留数・円環の上の積分の定義で計算する） |
//! | [`analytic`] | 文字の残る周回積分・留数・極限・級数の等式の文 $\forall a\in\mathbb C\ \oint_{\lvert z-a\rvert=r}\cdots=f(a)$（[`crate::judge`] が呼ぶ） |
//! | [`analysis_words`] | 「$z=a$ は $f$ の $k$ 位の極」・「Σ が絶対収束・条件収束」・ベータ関数 $B(p,q)$ |
//! | [`radius`] | $\sum a_n(z-a)^n$ の収束半径 |
//! | [`conjugate`] | $u+iv$ が正則・コーシー・リーマンの方程式の行で決まる調和共役 $v$。「$f$ は正則」の真偽 |
//! | [`sphere`] | $\widehat{\mathbb C}=\mathbb C\cup\{\infty\}$ の上の集合と $\infty\in A$ |
//! | [`elliptic`] | 格子 $\Lambda$ の $\wp_\Lambda(z)$・$\wp'$・$g_2$・$g_3$ と、格子の上の和 $\sum_{\omega\in\Lambda\setminus\{0\}}$ |
//! | [`jacobian`] | 複素関数の $\det_{\mathbb R}Df=\lvert f_z\rvert^2-\lvert f_{\bar z}\rvert^2$ |
//! | [`circles`] | 半径が文字の円 $\lvert z\rvert=\varepsilon$ の上の積分（$0<\varepsilon<1$ などの行を使い、無ければ場合に分ける） |
//! | [`carried`] | 経路に沿って続けた $\sqrt z$・$\log z$ の終わりの値 |
//! | [`flow`] | 係数・初めの値が複素数の、線形の微分方程式の解の値 |
//! | [`cuts`] | 零点の集合を回した平面・複素の直線で切る行、閉路の置換、入力ごとの値の個数、引き戻した計量（[`crate::views::complex_cuts`]） |
//! | [`time`] | 複素の時間の微分方程式の解の値 $w(i)$・経路 $C$ に沿って続けた $w(C(2\pi))$ |
//! | [`deform`] | 下付きがスライダーの経路 $\gamma_s$・経路の和 $(1-s)\gamma_0+s\gamma_1$・範囲つきの組の曲線・動く経路の上の積分の等式 |
//! | [`coords`] | $\bar z$ を書いていない $\frac\partial{\partial z_1}(z_1z_2)$・$\partial_z\lvert z\rvert^2$ |
//! | [`plane_maps`] | 平面の写像の $F_{\bar z}$・戻る点の集合と個数・$\iint_D\lvert\det DF\rvert\,du\,dv$・像の面積と縁 |
//! | [`written_maps`] | 像・戻る点・微分の 2 つの成分の、定義の式のままの行 |
//! | [`letters`] | 決めていない文字の残る極限（[`crate::limits_state`] が呼ぶ） |
//!
//! - どれも、書いた形から**集合・式を計算して**直す。答えは [`crate::exact`] の値で、近似しか出せないものは近似と書く
//! - 使った行の名前は [`Told`] に入れ、[`crate::textbook::open`] が行の注・計算し直す決まりに足す
//! - 書き方の無い一覧では、字の並びを見ただけで帰る

use std::cell::{Cell, RefCell};

use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::convert::Converter;
use crate::exact::term::{Atom, Term};
use crate::exact::Stop;
use crate::generic::Scan;
use crate::parser::Tok;

mod algebraic_sets;
pub(crate) mod analytic;
mod analysis_words;
mod carried;
pub(crate) mod circles;
mod conjugate;
mod cuts;
mod coords;
mod deform;
mod elliptic;
mod flow;
mod jacobian;
mod known_terms;
mod laurent;
mod function_limits;
mod limit_words;
pub(crate) use limit_words::differentiable;
pub(crate) mod plane_maps;
pub(crate) mod written_maps;
pub(crate) mod letters;
mod radius;
mod sphere;
pub(crate) mod time;

/// 1 行の計算に使ってよい仕事の量
pub(crate) const WORK: u64 = 2_000_000;

/// 直した行の、注と使った名前
#[derive(Debug, Clone, Default)]
pub(crate) struct Told {
    pub notes: Vec<String>,
    pub names: Vec<String>,
}

impl Told {
    pub(crate) fn note(&mut self, t: impl Into<String>) {
        let t = t.into();
        if !self.notes.contains(&t) {
            self.notes.push(t);
        }
    }

    pub(crate) fn uses(&mut self, names: impl IntoIterator<Item = String>) {
        for n in names {
            if !self.names.contains(&n) {
                self.names.push(n);
            }
        }
    }
}

thread_local! {
    /// この段の中から、一覧の定義を開いている間（同じ段を重ねない）
    static BUSY: Cell<bool> = const { Cell::new(false) };
    /// 直した行の文と、その注
    static TOLD: RefCell<Vec<(String, Told)>> = const { RefCell::new(Vec::new()) };
}

/// 直した行の文 `row` の注と名前
pub(crate) fn told(row: &str) -> Option<Told> {
    TOLD.with(|t| t.borrow().iter().rev().find(|x| x.0 == row.trim()).map(|x| x.1.clone()))
}

/// 一覧の定義の中で計算している間か（その間は、行を直す段を重ねない）
pub(crate) fn busy() -> bool {
    BUSY.with(Cell::get)
}

/// 新しい一覧を読み始める（前の一覧の、同じ文の行の注を消す）
pub(crate) fn forget() {
    if !BUSY.with(Cell::get) {
        TOLD.with(|t| t.borrow_mut().clear());
    }
}

pub(crate) fn tell(row: &str, told: Told) {
    if told.notes.is_empty() && told.names.is_empty() {
        return;
    }
    TOLD.with(|t| {
        let mut t = t.borrow_mut();
        t.retain(|x| x.0 != row.trim());
        if t.len() >= 256 {
            t.remove(0);
        }
        t.push((row.trim().into(), told));
    });
}

/// 式の一覧
pub(crate) struct Page<'a> {
    /// 定義として渡された行と、これから読む行（重なりは 1 つ）
    pub lines: Vec<String>,
    pub params: &'a Params,
}

/// 直した一覧の行と、これから読む行
#[derive(Default)]
struct Edit {
    /// 一覧の行の替え（番号・新しい文。空なら消す）
    lines: Vec<(usize, String)>,
    /// 足す行
    more: Vec<String>,
    /// これから読む行の替え（番号・新しい文・注）
    rows: Vec<(usize, String, Told)>,
}

type Step = fn(&Page, &[String]) -> Result<Edit, String>;
const STEPS: &[Step] = &[cuts::read, algebraic_sets::read, analysis_words::read, limit_words::read, written_maps::read, deform::read_names, deform::read_paths, deform::read_parts, deform::read_values, deform::read_always, laurent::read, radius::read, conjugate::read, sphere::read, elliptic::read, jacobian::read, circles::read, time::read, carried::read, flow::read, coords::read, plane_maps::read];

/// 行 `src`（改行区切り）とこれから読む行 `rows` を直す。返すのは直した `src`（どこも変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Result<Option<String>, String> {
    if BUSY.with(Cell::get) {
        return Ok(None);
    }
    let mut now: Option<String> = None;
    for step in STEPS {
        let src = now.as_deref().unwrap_or(src);
        let listed: Vec<String> = src.lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
        let mut lines = listed.clone();
        for r in rows.iter() {
            if !r.trim().is_empty() && !lines.iter().any(|l| l == r.trim()) {
                lines.push(r.trim().into());
            }
        }
        let edit = step(&Page { lines, params }, rows)?;
        if edit.lines.is_empty() && edit.more.is_empty() && edit.rows.is_empty() {
            continue;
        }
        let mut out = listed;
        for (k, t) in edit.lines {
            // これから読む行だけにある行は、一覧には無い
            if let Some(l) = out.get_mut(k) {
                *l = t;
            }
        }
        out.extend(edit.more);
        for (k, t, mut note) in edit.rows {
            if let Some(before) = told(&rows[k]) {
                note.notes.splice(0..0, before.notes);
                note.uses(before.names);
            }
            rows[k] = t;
            tell(&rows[k], note);
        }
        now = Some(out.into_iter().filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n"));
    }
    Ok(now)
}

impl Page<'_> {
    /// 名前 `name` の、1 組の括弧の引数と右辺（引数が文字だけの定義の行）
    pub(crate) fn function(&self, name: &str) -> Option<(Vec<String>, String)> {
        self.lines.iter().find_map(|l| {
            let (head, right) = l.split_once('=')?;
            let (n, args) = crate::parser::definition_head(&format!("{head}=0"))?;
            (n == name && !args.iter().any(|a| self.params.contains_key(a))).then(|| (args, right.trim().to_string()))
        })
    }

    /// 名前 `name` だけの左辺の行の右辺
    pub(crate) fn value(&self, name: &str) -> Option<String> {
        self.lines.iter().find_map(|l| {
            let (left, right) = l.split_once('=')?;
            (crate::views::set_of_sets::name_of(left).as_deref() == Some(name)).then(|| right.trim().to_string())
        })
    }

    /// どこかの行かスライダーが決めている名前か
    pub(crate) fn taken(&self, name: &str) -> bool {
        self.params.contains_key(name)
            || self.lines.iter().any(|l| l.split_once('=').is_some_and(|(head, _)| head_name(head).as_deref() == Some(name)))
    }

    /// 一覧の定義の中で `f` を動かす。`text` は、一覧の定義で開いてから渡す
    pub(crate) fn with<T>(&self, text: &str, f: impl FnOnce(&str) -> Result<T, String>) -> Result<T, String> {
        struct Open;
        impl Drop for Open {
            fn drop(&mut self) {
                BUSY.with(|b| b.set(false));
            }
        }
        BUSY.with(|b| b.set(true));
        let _open = Open;
        let _kept = crate::views::singular::kept();
        crate::expand::isolated(|| {
            let (own, _defs) = self.opened(text)?;
            crate::exact::with_work_limit(WORK, || f(&own)).0
        })
    }

    /// [`Page::with`] の、値の型によらない所: 一覧の定義を入れ、開いた文を返す
    fn opened(&self, text: &str) -> Result<(String, impl Sized), String> {
        let mut own = [text.to_string()];
        // この段が読む行は、まだ文のままなので、定義の行だけ
        let lines: Vec<&str> = self.lines.iter().map(String::as_str).filter(|l| l.contains('=') && *l != text).collect();
        let defs = crate::generic::install(&lines.join("\n"), &mut own, self.params)?;
        let [own] = own;
        Ok((own, defs))
    }

    /// 式の文 `text` の値の式。`letters` の文字は、値を決めずに残す
    pub(crate) fn term(&self, text: &str, letters: &[(&str, Term, Props)]) -> Result<Term, String> {
        known_terms::term(self, text, letters, || self.with(text, |t| settled(t, letters, self.params)))
    }

    /// 決めていない文字か（1 文字か、番号つきの文字）
    pub(crate) fn free(&self, name: &str) -> bool {
        !self.taken(name) && !matches!(name, "d" | "D")
    }
}

/// 決めていない $c_n$ の案内: 複素関数 $f(z)$ の行があれば、展開の係数と読む行の書き方
pub(crate) fn guidance(name: &str, defs: &crate::expand::Defs) -> String {
    let f = defs.names().into_iter().find(|n| matches!(defs.get(n), Some(crate::expand::Def::Function { args, .. }) if args.len() == 1 && matches!(args[0].as_str(), "z" | "w" | "zeta")));
    f.map_or_else(String::new, |f| format!("。{0}(z) の展開の係数なら、{0}(z) = Σ_n {name}_n (z−a)^n の行を足すと決まります", crate::expand::screen_name(&f)))
}

/// [`Page::with`] の中で、式の文の値の式
fn settled(text: &str, letters: &[(&str, Term, Props)], params: &Params) -> Result<Term, String> {
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    term_of(&e, letters, params)
}

pub(crate) fn term_of(e: &crate::parser::Expr, letters: &[(&str, Term, Props)], params: &Params) -> Result<Term, String> {
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    for (n, t, p) in letters {
        c.assume.set(n, *p);
        if let Term::Sym(s) = t {
            c.assume.set(s, *p);
        }
    }
    c.term_with(letters.iter().map(|(n, t, _)| (n.to_string(), t.clone())).collect(), e).map_err(why)
}

pub(crate) fn why(s: Stop) -> String {
    match s {
        Stop::NotFound(s) | Stop::NotExist(s) => s,
        Stop::TimeUp => "計算が大きすぎます".into(),
    }
}

/// 左辺の名前（`f(x)`・`a_(n)`・`A`）
fn head_name(head: &str) -> Option<String> {
    let s = Scan::new(head.trim().strip_prefix("@arrow").unwrap_or(head))?;
    let Tok::Var(v) = s.tok(0)? else { return None };
    let own = match s.tok(1) {
        None => true,
        Some(Tok::LParen) => s.close(1) == Some(s.len_tokens() - 1),
        Some(Tok::Sub) => s.tok(2) == Some(&Tok::LParen) && matches!(s.tok(3), Some(Tok::Var(_))) && s.close(2).is_some_and(|e| e + 1 == s.len_tokens() || s.tok(e + 1) == Some(&Tok::LParen) && s.close(e + 1) == Some(s.len_tokens() - 1)),
        _ => false,
    };
    own.then(|| v.clone())
}

pub(crate) fn sym(n: &str) -> Term {
    Term::Sym(n.into())
}

fn i() -> Term {
    Term::Atom(Atom::I)
}

/// 計算エンジンの文
pub(crate) fn text(t: &Term) -> String {
    format!("({})", crate::exact::latex::to_engine(t))
}

pub(crate) fn latex(t: &Term) -> String {
    crate::exact::latex::to_latex(t, &crate::exact::latex::Style { decimal: false, input: false })
}

/// 地の文に書く形
pub(crate) fn words(t: &Term) -> String {
    crate::derivatives::show::words(&latex(t)).unwrap_or_else(|| "右下の式".into())
}

/// 説明の文と、右下の式だけの答えの行
pub(crate) fn said(kind: impl Into<String>, latex: impl Into<String>) -> String {
    answer(Answer { kind: kind.into(), latex: latex.into() })
}

/// 数を整えた式
pub(crate) fn neat(t: &Term) -> Term {
    crate::exact::vanish::simple(t, &Default::default())
}

/// 括弧の外の、1 つだけの `=` で分けた両辺
fn sides(line: &str) -> Option<(&str, &str)> {
    let parts = crate::views::set_of_sets::split(line, |c| c == '=');
    let [a, b] = parts[..] else { return None };
    (!a.is_empty() && !b.is_empty() && !a.ends_with(['<', '>']) && !line.contains(['⇔', '⇒'])).then_some((a, b))
}

/// 空白を除いた文
fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文の中の名前（重なりは 1 つ）
fn names(t: &str) -> Vec<String> {
    Scan::new(t).map(|s| s.names()).unwrap_or_default()
}

/// 決めていない名前 `n` を、関数として呼んでいるか（`f(z)`。文字の積 `a(x+1)` と同じ形なので、関数によく使う字だけ）
fn called(t: &str, n: &str) -> bool {
    let usual = matches!(n.trim_end_matches(|c: char| c.is_ascii_digit()), "f" | "g" | "h" | "F" | "G" | "H" | "u" | "v" | "phi" | "varphi" | "psi" | "Phi" | "Psi");
    usual && Scan::new(t).is_some_and(|s| s.uses(n).any(|k| s.tok(s.after_primes(k)) == Some(&Tok::LParen)))
}

/// 数の値
pub(crate) fn number(t: &Term) -> Option<num_complex::Complex64> {
    if !t.is_number() || t.has_division_by_zero() {
        return None;
    }
    let (re, im) = crate::exact::ball::value(t, 80).ok()?.to_f64();
    (re.is_finite() && im.is_finite()).then(|| num_complex::Complex64::new(re, im))
}

/// 近似の複素数の文（小数 6 桁まで）
pub(crate) fn short(v: num_complex::Complex64) -> String {
    let r = |x: f64| {
        let t = format!("{x:.6}");
        let t = t.trim_end_matches('0').trim_end_matches('.').to_string();
        if t == "-0" { "0".into() } else { t }
    };
    if v.im.abs() < 5e-7 { r(v.re) } else { format!("{}{}{}i", r(v.re), if v.im < 0.0 { "−" } else { "+" }, r(v.im.abs())) }.replace('-', "−")
}
