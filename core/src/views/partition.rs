//! 分割 $\Delta$: $a = x_0 < x_1 < \dots < x_n = b$（文書 28 の 2.2・RL0）。
//!
//! - 届く文: `{Delta}=[0,0.3,0.5,1]`・`{Delta}_1=[…]`・`0=x_0<x_1<x_2<1`・`{Delta}:a=x_0<…<x_(n)=b`・`{Delta}=@nodes(x_(k),k,0,n)`・
//!   `P={partition}([0,1],n)`・`{Delta}_(n)={partition}([0,1],n)`（番号で変わる分割）
//! - 値: `{Delta}` は点の並び、`x_(k)`・`x_2` は点（**番号は 0 から**）、`@lap x_(k)` は幅 $x_k - x_{k-1}$（解析器が `nodewidth` にする）、
//!   `abs({Delta})`・`@norm({Delta})`・`d({Delta})`・`{mesh}({Delta})` は一番広い幅。決めていない $n$ は区間の数（[`bounds`]・行 `n`）
//! - 点は [`Nodes::at`] が番号から直に計算する（等分などは並びを作らないので、区間の数に上限が無い）。ほかの機能は [`nodes_of`] を使う
//! - ⚙: `split`（空: 書いたとおり・even: 等分・geometric: 等比・lean: 片寄せ・random: 乱数）・`n`・`ratio`・`power`・`seed`・`axis`（y なら縦の軸）
//! - テストは `core/tests/view_partition.rs`

use super::{split_args, split_outside, unwritten, Arg, Claim, Claims, Known, Row, Settings, Shaped, Use};
use crate::eval::{Params, Program};
use crate::expand::{split_subscript, Expander, Val};
use crate::parser::{BinOp, Expr, NODE, PARTITION};
use crate::scene::{Act, Action, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};
use fieldnum::rng::{name_id, unit};
use std::rc::Rc;

/// 分割の点の文字（鎖で別の文字を書いていないとき）
const LETTER: &str = "x";

// ---------------------------------------------------------------------------
// 行の形
// ---------------------------------------------------------------------------

/// 分割の行の中身（式は文のまま持ち、使うときに読む。引き受けるときには、まだほかの定義の名前が分からないため）
#[derive(Debug, Clone)]
enum Form {
    /// 点を書き並べたもの
    List(Vec<Arg>),
    /// 並びの中に … がある（全体の文）
    Dotted(String),
    /// 等分 `{partition}([a,b],n)`
    Even { a: Arg, b: Arg, n: Option<Arg> },
    /// 番号の式で書いた点 $\{x_k\}_{k=0}^{n}$: 中身・番号・始まり・終わり
    Terms { body: String, var: String, lo: String, hi: String },
    /// 鎖 `a=x_0<x_1<…<x_(n)=b`
    Chain { links: Vec<Link>, dots: bool },
}

/// 鎖の 1 つ: 番号の文（値だけなら `None`）と、値の文
#[derive(Debug, Clone, Default)]
struct Link {
    index: Option<String>,
    value: Option<Arg>,
}

#[derive(Debug, Clone)]
struct Spec {
    form: Form,
    /// 点の文字（書いてあるときだけ）
    letter: Option<String>,
    /// 番号で変わる分割 $\Delta_n$ の番号の文字
    family: Option<String>,
}

/// `[…]`・`(…)` の中身と、その始まりの位置（文の全体が括弧 1 組のとき）
fn bracketed(text: &str, open: char, close: char) -> Option<(String, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let from = chars.iter().position(|c| !c.is_whitespace())?;
    let to = chars.iter().rposition(|c| !c.is_whitespace())?;
    (chars[from] == open && chars[to] == close && super::matching(&chars, from) == Some(to)).then(|| (chars[from + 1..to].iter().collect(), from + 1))
}

/// 引数の位置を `by` だけずらす
fn moved(args: Vec<Arg>, by: usize) -> Vec<Arg> {
    args.into_iter().map(|a| Arg { at: a.at + by, ..a }).collect()
}

/// 右辺（`at` は行の中の始まり）を分割の形として読む。`listed` なら、点を書き並べた `[…]` も分割にする（名前が Δ のとき）
fn form(text: &str, at: usize, listed: bool) -> Option<Form> {
    if let Some((inner, from)) = bracketed(text, '[', ']').filter(|_| listed) {
        if inner.contains(['…', '⋯']) {
            return Some(Form::Dotted(text.trim().into()));
        }
        let items = moved(split_args(&inner)?, at + from);
        return Some(Form::List(items));
    }
    let head = text.trim_start();
    let lead = text.chars().count() - head.chars().count();
    if let Some(rest) = head.strip_prefix("@nodes") {
        let (inner, _) = bracketed(rest, '(', ')')?;
        let args = split_args(&inner)?;
        let [body, var, lo, hi] = args.as_slice() else { return None };
        return Some(Form::Terms { body: body.text.clone(), var: var.text.clone(), lo: lo.text.clone(), hi: hi.text.clone() });
    }
    let rest = head.strip_prefix("{partition}").or_else(|| head.strip_prefix("@partition"))?;
    let skip = head.chars().count() - rest.chars().count();
    let (inner, from) = bracketed(rest, '(', ')')?;
    let args = moved(split_args(&inner)?, at + lead + skip + from);
    call_form(args)
}

/// `partition(…)` の引数: `[a,b], n`・`[0, 0.3, 1]`・`0, 0.3, 1`
fn call_form(args: Vec<Arg>) -> Option<Form> {
    let first = args.first()?;
    if let Some((inner, from)) = bracketed(&first.text, '[', ']') {
        if inner.contains(['…', '⋯']) && args.len() == 1 {
            return Some(Form::Dotted(first.text.clone()));
        }
        let items = moved(split_args(&inner)?, first.at + from);
        return match (items.as_slice(), args.len()) {
            ([a, b], 1 | 2) => Some(Form::Even { a: a.clone(), b: b.clone(), n: args.get(1).cloned() }),
            (_, 1) => Some(Form::List(items)),
            _ => None,
        };
    }
    (args.len() >= 2).then_some(Form::List(args))
}

/// 点の書き方 `x_0`・`x_(n)`・`{alpha}_1`: 文字と番号の文
fn node_name(text: &str) -> Option<(String, String)> {
    let t = text.trim();
    let (base, sub) = t.rsplit_once('_')?;
    let base = base.trim();
    let name = base.trim_start_matches('{').trim_end_matches('}');
    if name.is_empty() || !name.chars().all(char::is_alphabetic) || (name.chars().count() > 1 && !base.starts_with('{') && !crate::parser::is_greek_letter(name)) {
        return None;
    }
    let index = match sub.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
        Some(i) => i.trim().to_string(),
        None if !sub.is_empty() && sub.bytes().all(|b| b.is_ascii_digit()) => sub.to_string(),
        None => return None,
    };
    Some((name.to_string(), index))
}

/// 鎖 `a=x_0<x_1<…<x_(n)=b`（`at` は行の中の始まり）。初めの点の番号が 0 のときだけ
fn chain(text: &str, at: usize) -> Option<(Form, String)> {
    if !text.contains("_0") || text.contains("<=") || text.contains(['>', '≤', '≥', ',', ';', '∣']) {
        return None;
    }
    let pieces = split_outside(text, '<')?;
    if pieces.len() < 2 {
        return None;
    }
    let mut letter: Option<String> = None;
    let mut links = Vec::new();
    let mut dots = false;
    for p in &pieces {
        if matches!(p.text.as_str(), "…" | "⋯" | "...") {
            if dots || links.is_empty() {
                return None;
            }
            dots = true;
            continue;
        }
        let mut link = Link::default();
        for side in moved(split_outside(&p.text, '=')?, at + p.at) {
            match node_name(&side.text) {
                Some((name, index)) if link.index.is_none() && letter.as_ref().is_none_or(|l| *l == name) => {
                    letter = Some(name);
                    link.index = Some(index);
                }
                _ if link.value.is_none() && !side.text.is_empty() => link.value = Some(side),
                _ => return None,
            }
        }
        links.push(link);
    }
    (links.first()?.index.as_deref() == Some("0") && links.len() >= 2).then_some((Form::Chain { links, dots }, letter?))
}

/// 左辺の名前: `{Delta}`・`{Delta}_1`・`{Delta}_(n)`・`P` → 名前と、番号で変わる分割の番号の文字
fn left_name(text: &str) -> Option<(String, Option<String>)> {
    let t = text.trim();
    if let Some((base, sub)) = t.split_once("_(") {
        let var = sub.strip_suffix(')')?.trim();
        let one = var.chars().count() == 1 && var.chars().all(|c| c.is_ascii_alphabetic());
        return (one && !base.is_empty()).then(|| (unwritten(base), Some(var.to_string())));
    }
    let name = unwritten(t);
    let word = !name.is_empty() && name.chars().all(char::is_alphanumeric) && !name.starts_with(|c: char| c.is_ascii_digit());
    let written = super::written(&name).replace(' ', "") == t.replace(' ', "");
    (word && written).then_some((name, None))
}

/// 名前が $\Delta$（$\Delta_1$・$\Delta_n$ も）か
fn is_delta(name: &str) -> bool {
    name == "Delta" || split_subscript(name).is_some_and(|(h, _)| h == "Delta")
}

/// 行を分割として読む（名前と形）
fn read(line: &str) -> Option<(String, Spec)> {
    let count = |s: &str| s.chars().count();
    // `{Delta}: a=x_0<…<x_(n)=b`
    if let Some((left, right)) = line.split_once(':') {
        let (name, family) = left_name(left).filter(|(n, _)| is_delta(n))?;
        let (form, letter) = chain(right, count(left) + 1)?;
        return Some((name, Spec { form, letter: Some(letter), family }));
    }
    if let Some((form, letter)) = chain(line, 0) {
        return Some(("Delta".into(), Spec { form, letter: Some(letter), family: None }));
    }
    let (left, right) = line.split_once('=')?;
    let (name, family) = left_name(left)?;
    if !crate::expand::definable(&name) {
        return None;
    }
    let form = form(right, count(left) + 1, is_delta(&name))?;
    let letter = match &form {
        Form::Terms { body, .. } => node_name(body).map(|(l, _)| l),
        _ => None,
    };
    Some((name, Spec { form, letter, family }))
}

/// 分割の行を引き受ける（全部の行で呼ばれるので、印の文字が無ければすぐ返す）
pub fn claim(line: &str, known: &Known) -> Option<Claim> {
    let marks = ["{Delta}", "partition", "@nodes", "_0"];
    if !marks.iter().any(|m| line.contains(m)) {
        return None;
    }
    let (name, spec) = read(line)?;
    if known.params.contains_key(&name) {
        return None;
    }
    let mut c = Claim::new("分割", line, &[&name]);
    c.value = Some(value);
    c.marks = vec![format!("{name}{PARTITION}")];
    match &spec.letter {
        Some(l) => c.marks.push(format!("{l}{NODE}")),
        None => {
            let own = aliases(&name).iter().filter(|l| **l != LETTER);
            c.marks.extend(std::iter::once(&LETTER).chain(own).map(|l| format!("{l}{NODE}")));
        }
    }
    c.data = Some(std::rc::Rc::new(spec));
    Some(c)
}

fn spec_of(c: &Claim) -> Option<&Spec> {
    c.data.as_ref().and_then(|d| d.downcast_ref::<Spec>())
}

// ---------------------------------------------------------------------------
// 点の並び
// ---------------------------------------------------------------------------

/// 点の決まり
#[derive(Debug, Clone)]
enum Make {
    /// 書いた点（値と、展開した式。数だけのときは式は空）
    Listed(Rc<[f64]>, Rc<[Expr]>),
    /// 等分（端の式）
    Even(Expr, Expr),
    /// 隣の幅の比が $q$（1 でない）
    Geometric(f64),
    /// $a + (b - a)(k/n)^p$
    Lean(f64),
}

/// 分割の点 $x_0 < x_1 < \dots < x_n$
#[derive(Debug, Clone)]
pub struct Nodes {
    make: Make,
    a: f64,
    b: f64,
    n: usize,
}

impl Nodes {
    /// 区間の数 $n$
    pub fn count(&self) -> usize {
        self.n
    }

    /// 等分なら、両端の式と区間の数（一般項 $a+\frac{k(b-a)}n$ を作るとき）
    pub fn even(&self) -> Option<(Expr, Expr, usize)> {
        if let Make::Even(a, b) = &self.make { Some((a.clone(), b.clone(), self.n)) } else { None }
    }

    /// 端 $(a, b)$
    pub fn ends(&self) -> (f64, f64) {
        (self.a, self.b)
    }

    /// 点 $x_k$（$0 \le k \le n$）
    pub fn at(&self, k: usize) -> f64 {
        let (a, b, n) = (self.a, self.b, self.n as f64);
        let along = |s: f64| a + (b - a) * s;
        match &self.make {
            Make::Listed(v, _) => v[k],
            _ if k == 0 => a,
            _ if k >= self.n => b,
            Make::Even(..) => along(k as f64 / n),
            // (q^k − 1)/(q^n − 1)。q^n があふれないように、q > 1 では逆から見る
            Make::Geometric(q) if *q > 1.0 => along((q.powf(k as f64 - n) - q.powf(-n)) / (1.0 - q.powf(-n))),
            Make::Geometric(q) => along((1.0 - q.powf(k as f64)) / (1.0 - q.powf(n))),
            Make::Lean(p) => along((k as f64 / n).powf(*p)),
        }
    }

    /// 点 $x_k$ の式（書いた形のまま。計算で決めた点は数）
    pub fn expr(&self, k: usize) -> Expr {
        match &self.make {
            Make::Listed(_, e) if k < e.len() => e[k].clone(),
            Make::Even(a, _) if k == 0 => a.clone(),
            Make::Even(_, b) if k >= self.n => b.clone(),
            // a + (b − a) k/n
            Make::Even(a, b) => {
                let part = Expr::Bin(BinOp::Div, Box::new(Expr::Num(k as f64)), Box::new(Expr::Num(self.n as f64)));
                let zero = matches!(a, Expr::Num(v) if *v == 0.0);
                let width = if zero { b.clone() } else { sub(b.clone(), a.clone()) };
                let step = if matches!(width, Expr::Num(v) if v == 1.0) { part } else { Expr::Bin(BinOp::Mul, Box::new(width), Box::new(part)) };
                if zero { step } else { Expr::Bin(BinOp::Add, Box::new(a.clone()), Box::new(step)) }
            }
            _ => Expr::Num(self.at(k)),
        }
    }

    /// 幅 $\Delta x_k = x_k - x_{k-1}$ の式（$1 \le k \le n$）
    pub fn width(&self, k: usize) -> Expr {
        match &self.make {
            Make::Even(a, b) => {
                let whole = if matches!(a, Expr::Num(v) if *v == 0.0) { b.clone() } else { sub(b.clone(), a.clone()) };
                Expr::Bin(BinOp::Div, Box::new(whole), Box::new(Expr::Num(self.n as f64)))
            }
            _ => sub(self.expr(k), self.expr(k - 1)),
        }
    }

    /// 一番広い区間の番号 $k$（$[x_{k-1}, x_k]$。同じ幅なら初めのもの）
    pub fn widest(&self) -> usize {
        let gap = |k: usize| self.at(k) - self.at(k - 1);
        match &self.make {
            Make::Even(..) => 1,
            Make::Geometric(q) => if *q > 1.0 { self.n } else { 1 },
            Make::Lean(p) => if *p > 1.0 { self.n } else { 1 },
            Make::Listed(v, _) => {
                let scale = v.iter().fold(self.b - self.a, |m, x| m.max(x.abs()));
                // 0.3 − 0.2 と 0.2 − 0.1 のような、丸めだけの差は同じ幅
                (2..=self.n).fold(1, |best, k| if gap(k) > gap(best) + 1e-13 * scale { k } else { best })
            }
        }
    }

    /// 一番広い幅 $|\Delta|$
    pub fn mesh(&self) -> f64 {
        let k = self.widest();
        match self.make {
            Make::Even(..) => (self.b - self.a) / self.n as f64,
            _ => self.at(k) - self.at(k - 1),
        }
    }
}

fn sub(a: Expr, b: Expr) -> Expr {
    Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b))
}

/// 数を短く書く（0.1 + 0.2 を 0.30000000000000004 と書かない）
pub(crate) fn plain(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    let digits = (11.0 - v.abs().log10().floor()).clamp(0.0, 300.0) as usize;
    let s = format!("{v:.digits$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').into() } else { s }
}

/// 説明の文に出す数（6 桁）
pub(crate) fn short(v: f64) -> String {
    if let Some(name) = crate::generic::atoms::name_of(v) {
        return name;
    }
    if v == 0.0 || !v.is_finite() {
        return plain(v);
    }
    let unit = 10f64.powf(v.abs().log10().floor() - 5.0);
    plain((v / unit).round() * unit)
}

/// 書いた点の並びを確かめる（並べ替えない）
fn listed(values: Vec<f64>, exprs: Vec<Expr>, letter: &str) -> Result<Nodes, String> {
    if values.len() < 2 {
        return Err("分割には、点が 2 つ以上いります（例: Δ=[0, 0.5, 1]）".into());
    }
    if let Some(k) = (1..values.len()).find(|&k| values[k] <= values[k - 1]) {
        let (p, q) = (plain(values[k - 1]), plain(values[k]));
        return Err(if p == q {
            format!("分割の点は増える順に書いてください（{letter}_{} と {letter}_{k} がどちらも {p} です）", k - 1)
        } else {
            format!("分割の点は増える順に書いてください（{letter}_{} = {p} の次が {q} で、増えていません）", k - 1)
        });
    }
    let (a, b, n) = (values[0], values[values.len() - 1], values.len() - 1);
    Ok(Nodes { make: Make::Listed(values.into(), exprs.into()), a, b, n })
}

// ---------------------------------------------------------------------------
// 名前の付いた分割を、別の分割に替えて計算する（$\lim_{|\Delta|\to0}$。文書 28 の RL6）
// ---------------------------------------------------------------------------

thread_local! {
    /// 替えている分割（名前, 点）
    static REPLACED: std::cell::RefCell<Vec<(String, Nodes)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 名前 `list` の分割を、その点に替えて `f` を計算する。式の中の Δ・x_k・Δx_k・区間の数・そこから選んだ元が、全部替わる
pub(crate) fn replaced<T>(list: &[(String, Nodes)], f: impl FnOnce() -> T) -> T {
    let before = REPLACED.with(|r| r.replace(list.to_vec()));
    let out = f();
    REPLACED.with(|r| r.replace(before));
    out
}

/// 点を並べた分割（増えない並びは誤り）
pub(crate) fn from_points(values: Vec<f64>, exprs: Vec<Expr>) -> Result<Nodes, String> {
    listed(values, exprs, LETTER)
}

/// 分割の行の名前: 分割の名前か、点の文字。番号で変わる分割 $\Delta_n$・分割でないものは `None`
pub(crate) fn name_of(x: &Expander, e: &Expr) -> Option<String> {
    let Expr::Var(name) = e else { return None };
    let own = |n: &str| x.defs.views.get(n).filter(|c| c.feature == "partition" && spec_of(c).is_some_and(|s| s.family.is_none())).map(|c| c.name().to_string());
    own(name).or_else(|| own(&by_letter(&x.defs.views, name).ok()??))
}

/// 展開する関数（行からも、式の途中からも使う）
type Eval<'e> = &'e mut dyn FnMut(&Expr) -> Result<Expr, String>;

/// 分割を計算する道具
struct Solver<'a, 'e> {
    name: &'a str,
    settings: &'a Settings,
    params: &'a Params,
    /// $\Delta_n$ の番号（文字と値の式）
    index: Option<(String, Expr)>,
    eval: Eval<'e>,
}

impl Solver<'_, '_> {
    /// 式の文を読んで展開する
    fn read(&mut self, text: &str) -> Result<Expr, String> {
        let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = match &self.index {
            Some((v, value)) => e.substitute(&|n| (n == v).then(|| value.clone())),
            None => e,
        };
        (self.eval)(&e)
    }

    /// 展開した式の値（数とスライダーだけ）
    fn value(&self, e: &Expr) -> Result<f64, String> {
        let p = Program::compile_with(e, &[], self.params)?;
        crate::expand::note_params(p.used_params());
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        let v = crate::eval::as_real(out[0]);
        if v.is_finite() { Ok(v) } else { Err("分割の点は、有限の実数にしてください".into()) }
    }

    fn number(&mut self, text: &str) -> Result<(f64, Expr), String> {
        let e = self.read(text)?;
        if matches!(e, Expr::Tuple(_) | Expr::List(..)) {
            return Err("分割の点は、数 1 つずつにしてください".into());
        }
        Ok((self.value(&e)?, e))
    }

    /// 区間の数（1 以上の整数）
    fn whole(&self, v: f64) -> Result<usize, String> {
        let r = v.round();
        if (v - r).abs() > 1e-9 || r < 1.0 {
            return Err(format!("分割の区間の数は、1 以上の整数にしてください（今は {}）", plain(v)));
        }
        // 数として 1 ずつ区別できる大きさまで（10^100 を、別の数に丸めて「… 個の区間」と書かない）
        if r >= 9_007_199_254_740_992.0 {
            return Err("分割の区間の数が大きすぎます（9007199254740991 まで）".into());
        }
        Ok(r as usize)
    }

    fn even(&self, (a, ea): (f64, Expr), (b, eb): (f64, Expr), n: usize) -> Result<Nodes, String> {
        self.ordered(a, b)?;
        Ok(Nodes { make: Make::Even(ea, eb), a, b, n })
    }

    fn ordered(&self, a: f64, b: f64) -> Result<(), String> {
        if a < b { Ok(()) } else { Err(format!("分割の左の端 {} は、右の端 {} より小さくしてください", plain(a), plain(b))) }
    }

    /// 書いたとおりの分割
    fn written(&mut self, spec: &Spec) -> Result<Nodes, String> {
        let letter = spec.letter.as_deref().unwrap_or(LETTER).to_string();
        match &spec.form {
            Form::List(items) => {
                let pairs = items.iter().map(|i| self.number(&i.text)).collect::<Result<Vec<_>, _>>()?;
                let (v, e) = pairs.into_iter().unzip();
                listed(v, e, &letter)
            }
            Form::Dotted(text) => {
                let Expr::List(items, ..) = self.read(text)? else { return Err("分割の点の並びを読めません".into()) };
                let v = items.iter().map(|e| self.value(e)).collect::<Result<Vec<_>, _>>()?;
                listed(v, items, &letter)
            }
            Form::Even { a, b, n } => {
                let ends = (self.number(&a.text)?, self.number(&b.text)?);
                let n = match n {
                    Some(n) => {
                        let v = self.number(&n.text)?.0;
                        self.whole(v)?
                    }
                    None => return Err("分割の区間の数を、partition([0,1],4) のように書いてください".into()),
                };
                self.even(ends.0, ends.1, n)
            }
            Form::Terms { body, var, lo, hi } => {
                let (lo, hi) = (self.number(lo)?.0, self.number(hi)?.0);
                if lo != 0.0 {
                    return Err(format!("分割の番号は 0 から始めてください（今は {var} = {}）", plain(lo)));
                }
                let n = self.whole(hi)?;
                let body = crate::parser::parse_with(body, &crate::expand::names()).map_err(|e| e.to_string())?;
                let v = self.terms(&body, var, n)?;
                listed(v, Vec::new(), &letter)
            }
            Form::Chain { links, dots } => self.chain(links, *dots, &letter),
        }
    }

    /// 番号の式 $x_k$ の、$k = 0, \dots, n$ の値。1 つの式にできれば まとめて、できなければ 1 つずつ（時間で区切って続きから）
    fn terms(&mut self, body: &Expr, var: &str, n: usize) -> Result<Vec<f64>, String> {
        let mut out: Vec<f64> = Vec::new();
        out.try_reserve_exact(n + 1).map_err(|_| "分割の点が多すぎて、記憶に入りません")?;
        if let Some(p) = (self.eval)(body).ok().and_then(|e| Program::compile_with(&e, &[var], self.params).ok()) {
            crate::expand::note_params(p.used_params());
            let ks: Vec<f64> = (0..=n).map(|k| k as f64).collect();
            out.resize(n + 1, 0.0);
            p.eval_batch_real(&[&ks], &mut out);
            if out.iter().all(|v| v.is_finite()) {
                return Ok(out);
            }
            return Err("分割の点は、有限の実数にしてください".into());
        }
        let key = crate::timing::digest(&[&"partition", body, &var, &n, self.params, &crate::expand::current_defs()]);
        match resume::<Vec<f64>>(&key) {
            Resumed::Done(v) => {
                save(&key, v.clone(), true);
                return Ok(v);
            }
            Resumed::Paused(v) | Resumed::Continue(Some(v)) => out = v,
            Resumed::Continue(None) => out.clear(),
        }
        let job = crate::timing::job();
        for k in out.len()..=n {
            let e = (self.eval)(&body.substitute(&|v| (v == var).then_some(Expr::Num(k as f64))))?;
            out.push(self.value(&e)?);
            // 点が 2 つ以上あれば、途中までの分割として返せる
            if k > 1 && k % 256 == 0 && job.out_of_time() {
                note_unfinished(&format!("分割の点 {k} 個目まで"));
                crate::expand::add_note(&format!("途中の分割（{k} 個目の点まで）"));
                save(&key, out.clone(), false);
                return Ok(out);
            }
        }
        save(&key, out.clone(), true);
        Ok(out)
    }

    /// 鎖。書いていない点は、番号の決まり（数列 $x_k$ の行）・同じ名前のスライダー・等分の順に決める
    fn chain(&mut self, links: &[Link], dots: bool, letter: &str) -> Result<Nodes, String> {
        let last = links.len() - 1;
        let n = match &links[last].index {
            Some(i) => {
                let v = self.number(i)?.0;
                self.whole(v)?
            }
            None if dots => return Err(format!("鎖の終わりは、{letter}_n = 1 のように番号を付けて書いてください")),
            None => last,
        };
        // 書いた番号の点（番号, 値の文）
        let mut fixed: Vec<(usize, Option<&Arg>)> = Vec::new();
        for (j, link) in links.iter().enumerate() {
            let k = match &link.index {
                Some(_) if j == last => n,
                Some(i) => self.number(i)?.0.round().max(0.0) as usize,
                None if j == last => n,
                None => j,
            };
            if fixed.last().is_some_and(|f| f.0 >= k) || (!dots && k != j) {
                return Err(format!("鎖の番号は {letter}_0 < {letter}_1 < … の順に書いてください"));
            }
            fixed.push((k, link.value.as_ref()));
        }
        let rule = crate::expand::current_defs().seq(letter).is_some();
        let ruled = |k: Expr| Expr::Index { name: letter.into(), index: Box::new(k) };
        let mut values = if rule { Some(self.terms(&ruled(Expr::Var("k".into())), "k", n)?) } else { None };
        let mut ends = Vec::new();
        for k in [0, n] {
            let text = fixed.iter().find(|f| f.0 == k).and_then(|f| f.1);
            let given = text.map(|t| self.number(&t.text)).transpose()?;
            let slider = self.params.contains_key(&format!("{letter}{k}")).then(|| Expr::Var(format!("{letter}{k}")));
            let end = match (given, slider, &values) {
                (Some(v), ..) => v,
                (None, Some(s), _) => (self.value(&s)?, s),
                (None, None, Some(v)) => (v[k], Expr::Num(v[k])),
                _ => return Err(format!("分割の端 {letter}_{k} の値がありません（0 = {letter}_0 < … < {letter}_n = 1 のように書いてください）")),
            };
            // 決まりの端と、鎖に書いた端が食い違えば、黙ってどちらかにしない
            if let Some(v) = &values {
                if (v[k] - end.0).abs() > 1e-9 * end.0.abs().max(1.0) {
                    return Err(format!("{letter}_{k} が、鎖では {}、{letter}_k の行では {} です", plain(end.0), plain(v[k])));
                }
            }
            ends.push(end);
        }
        let (b, a) = (ends.pop().unwrap_or((1.0, Expr::Num(1.0))), ends.pop().unwrap_or((0.0, Expr::Num(0.0))));
        let own = fixed.iter().any(|f| f.0 != 0 && f.0 != n && (f.1.is_some() || self.params.contains_key(&format!("{letter}{}", f.0))));
        if !own && values.is_none() {
            return self.even(a, b, n);
        }
        self.ordered(a.0, b.0)?;
        let mut v = values.take().unwrap_or_else(|| (0..=n).map(|k| a.0 + (b.0 - a.0) * k as f64 / n as f64).collect());
        (v[0], v[n]) = (a.0, b.0);
        for (k, text) in &fixed {
            let name = format!("{letter}{k}");
            if let Some(t) = text {
                v[*k] = self.number(&t.text)?.0;
            } else if self.params.contains_key(&name) {
                v[*k] = self.value(&Expr::Var(name))?;
            }
        }
        listed(v, Vec::new(), letter)
    }

    /// ⚙ の区間の数
    fn count_setting(&self) -> Option<usize> {
        let n = self.settings.number("n", 0.0).round();
        (n >= 1.0).then_some(n as usize)
    }

    /// 両端だけ（⚙ で刻み方を選んだとき。区間の数が決まっていなくてもよい）
    fn ends(&mut self, spec: &Spec) -> Result<((f64, Expr), (f64, Expr), Option<usize>), String> {
        if let Form::Even { a, b, n } = &spec.form {
            let written = n.as_ref().and_then(|n| self.number(&n.text).ok()).and_then(|v| self.whole(v.0).ok());
            return Ok((self.number(&a.text)?, self.number(&b.text)?, written));
        }
        let d = self.written(spec)?;
        Ok(((d.a, d.expr(0)), (d.b, d.expr(d.n)), Some(d.n)))
    }

    /// ⚙ の刻み方まで入れた分割
    fn nodes(&mut self, spec: &Spec) -> Result<Nodes, String> {
        let kind = self.settings.text("split").unwrap_or("").to_string();
        if kind.is_empty() {
            return self.written(spec);
        }
        let (a, b, written) = self.ends(spec)?;
        self.ordered(a.0, b.0)?;
        let n = self.count_setting().or(written).ok_or("⚙ で区間の数 n を決めてください")?;
        let make = match kind.as_str() {
            "geometric" => {
                // 決めていなければ、端が正なら x_k が等比数列になる比（隣の点の比 = 隣の幅の比）、ほかは 1.5
                let usual = if a.0 > 0.0 { (b.0 / a.0).powf(1.0 / n as f64) } else { 1.5 };
                let q = self.settings.number("ratio", usual);
                if q <= 0.0 {
                    return Err("等比の比は、正の数にしてください".into());
                }
                if (q - 1.0).abs() < 1e-12 { return self.even(a, b, n) } else { Make::Geometric(q) }
            }
            "lean" => {
                let p = self.settings.number("power", 2.0);
                if p <= 0.0 {
                    return Err("片寄せの強さは、正の数にしてください".into());
                }
                if p == 1.0 { return self.even(a, b, n) } else { Make::Lean(p) }
            }
            "random" => {
                let seed = self.settings.number("seed", 1.0).abs().floor().min(9e15) as u64;
                let mut v: Vec<f64> = Vec::new();
                v.try_reserve_exact(n + 1).map_err(|_| "分割の点が多すぎて、記憶に入りません")?;
                let id = name_id(self.name);
                v.push(a.0);
                v.extend((1..n).map(|k| a.0 + (b.0 - a.0) * unit(seed, id, k as i64, 0, 0)));
                v.push(b.0);
                v.sort_unstable_by(f64::total_cmp);
                Make::Listed(v.into(), Vec::new().into())
            }
            _ => return self.even(a, b, n),
        };
        Ok(Nodes { make, a: a.0, b: b.0, n })
    }
}

// ---------------------------------------------------------------------------
// 式の中での値
// ---------------------------------------------------------------------------

/// $\Delta_n$ の番号の文字と値。番号の付け方が、行の書き方と合わなければ誤り
fn family_index(claim: &Claim, spec: &Spec, index: Option<&Expr>, params: &Params) -> Result<Option<(String, Expr)>, String> {
    let shown = shown_name(claim.name());
    match (&spec.family, index) {
        (Some(v), Some(i)) => Ok(Some((v.clone(), i.clone()))),
        (Some(v), None) if !params.contains_key(v) => Err(format!("{shown} は番号 {v} で変わる分割です（{shown}_4 のように番号を付けてください）")),
        (None, Some(_)) => Err(format!("{shown} は番号の付いた分割ではありません（点は {}_k と書きます）", spec.letter.as_deref().unwrap_or(LETTER))),
        _ => Ok(None),
    }
}

/// 引き受けた分割の点（`index` は $\Delta_n$ の番号）
fn nodes_of_claim(x: &mut Expander, claim: &Claim, index: Option<&Expr>) -> Result<Nodes, String> {
    let Some(spec) = spec_of(claim) else { return Err("内部エラー: 分割の行の形".into()) };
    if index.is_none() {
        if let Some(n) = REPLACED.with(|r| r.borrow().iter().find(|r| r.0 == claim.name()).map(|r| r.1.clone())) {
            return Ok(n);
        }
    }
    let settings = super::settings().of(claim.name());
    let params = x.params;
    let index = family_index(claim, spec, index, params)?;
    let mut eval = |e: &Expr| x.scalar(e);
    Solver { name: claim.name(), settings: &settings, params, index, eval: &mut eval }.nodes(spec)
}

/// 式の中の分割（名前 `{Delta}`・`{Delta}_(n)`、`{partition}(…)`・`@nodes(…)`、点の並び、点の文字 `x`）の点。リーマン和などが使う入口
pub(crate) fn nodes_of(x: &mut Expander, e: &Expr) -> Result<Nodes, String> {
    let defs = x.defs;
    let params = x.params;
    match e {
        Expr::Var(name) => {
            if let Some(c) = defs.views.used(name, params).filter(|c| c.feature == "partition") {
                return nodes_of_claim(x, &c, None);
            }
            if let Some((head, digits)) = split_subscript(name) {
                if let Some(c) = defs.views.used(head, params).filter(|c| c.feature == "partition") {
                    return nodes_of_claim(x, &c, Some(&Expr::Num(digits.parse().unwrap_or(f64::NAN))));
                }
            }
            match by_letter(&defs.views, name)? {
                Some(c) => {
                    let c = defs.views.used(&c, params).ok_or("内部エラー: 分割の名前")?;
                    nodes_of_claim(x, &c, None)
                }
                None => Err(format!("分割 {} を決める行がありません（Δ=[0, 0.5, 1] のように書いてください）", shown_name(name))),
            }
        }
        Expr::Index { name, index } if defs.views.get(name).is_some_and(|c| c.feature == "partition") => {
            let c = defs.views.used(name, params).ok_or("内部エラー: 分割の名前")?;
            nodes_of_claim(x, &c, Some(index))
        }
        Expr::Op { op, args } if op == "partition" => {
            let mut plain = |e: &Expr| x.scalar(e);
            let none = Settings::default();
            let mut s = Solver { name: "partition", settings: &none, params, index: None, eval: &mut plain };
            match args.as_slice() {
                [Expr::List(ends, ..), rest @ ..] if ends.len() == 2 => {
                    let [n] = rest else { return Err("分割の区間の数を、partition([0,1],4) のように書いてください".into()) };
                    let ea = (s.eval)(&ends[0])?;
                    let eb = (s.eval)(&ends[1])?;
                    let en = (s.eval)(n)?;
                    let (a, b, n) = (s.value(&ea)?, s.value(&eb)?, s.value(&en)?);
                    let n = s.whole(n)?;
                    s.even((a, ea), (b, eb), n)
                }
                [Expr::List(items, ..)] => listed_exprs(&mut s, items),
                items => listed_exprs(&mut s, items),
            }
        }
        Expr::Op { op, .. } if op == "nodes" => {
            let Val::S(Expr::List(items, ..)) = x.val(e)? else { return Err("分割の点の並びを読めません".into()) };
            nodes_of(x, &Expr::list(items))
        }
        Expr::List(items, ..) => {
            let mut plain = |e: &Expr| x.scalar(e);
            let none = Settings::default();
            listed_exprs(&mut Solver { name: "", settings: &none, params, index: None, eval: &mut plain }, items)
        }
        _ => Err("分割は、Δ=[0, 0.5, 1] の行の名前か partition([0,1],4) の形で書いてください".into()),
    }
}

fn listed_exprs(s: &mut Solver, items: &[Expr]) -> Result<Nodes, String> {
    let exprs = items.iter().map(|i| (s.eval)(i)).collect::<Result<Vec<_>, _>>()?;
    let values = exprs.iter().map(|e| s.value(e)).collect::<Result<Vec<_>, _>>()?;
    listed(values, exprs, LETTER)
}

/// 文字を書いていない分割の点の文字: 1 つ目（Δ・Δ_1・ほかの名前）は x・t・u、Δ_2 は y・v、Δ_3 は z・w、Δ_4 は p、Δ_5 は q
fn aliases(name: &str) -> &'static [&'static str] {
    match split_subscript(name).filter(|(h, _)| *h == "Delta").map_or("1", |(_, d)| d) {
        "1" => &["x", "t", "u"],
        "2" => &["y", "v"],
        "3" => &["z", "w"],
        "4" => &["p"],
        "5" => &["q"],
        _ => &[],
    }
}

/// 文字 `letter` を番号つきで決める行（$t_k=k^2$・$y_0=1$）があるか
fn numbered_line(claims: &Claims, letter: &str) -> bool {
    let head = format!("{letter}_");
    claims.lines().iter().any(|l| l.trim_start().strip_prefix(&head).is_some_and(|r| r.contains(['=', '∈', '∼'])))
}

/// 点の文字 `letter` の分割の名前。文字を書いた分割（鎖）が勝ち、無ければ、文字を書いていない分割の `x` か、分割の番号で決まる文字（[`aliases`]）
fn by_letter(claims: &Claims, letter: &str) -> Result<Option<String>, String> {
    let all: Vec<&Claim> = claims.iter().filter(|c| c.feature == "partition").collect();
    let own = |c: &&&Claim| spec_of(c).is_some_and(|s| s.letter.as_deref() == Some(letter));
    let free = |c: &&&Claim| letter == LETTER && spec_of(c).is_some_and(|s| s.letter.is_none());
    let mut found: Vec<&&Claim> = all.iter().filter(own).collect();
    if found.is_empty() {
        found = all.iter().filter(free).collect();
    }
    if found.len() > 1 && !found.iter().any(|c| c.name() == "Delta") {
        // x がどの分割にもなれるときは、番号で決まるもの（Δ_1・Δ_2 の x は Δ_1）
        let first: Vec<&&Claim> = found.iter().filter(|c| is_delta(c.name()) && aliases(c.name()).contains(&letter)).copied().collect();
        if first.len() == 1 {
            found = first;
        }
    }
    if found.is_empty() && letter != LETTER && !numbered_line(claims, letter) {
        found = all.iter().filter(|c| spec_of(c).is_some_and(|s| s.letter.is_none()) && aliases(c.name()).contains(&letter)).collect();
        // ほかの名前の分割がいくつもあるときは、決めない
        if found.len() > 1 && !found.iter().any(|c| c.name() == "Delta") {
            found.retain(|c| is_delta(c.name()));
            if found.len() != 1 {
                return Ok(None);
            }
        }
    }
    match found.as_slice() {
        [] => Ok(None),
        [c] => Ok(Some(c.name().into())),
        // 名前がちょうど Δ のものがあれば、それ
        many => match many.iter().find(|c| c.name() == "Delta") {
            Some(c) => Ok(Some(c.name().into())),
            None => {
                let names: Vec<String> = many.iter().map(|c| shown_name(c.name())).collect();
                Err(format!("{letter}_k がどの分割の点か決まりません（{} があります）", names.join("・")))
            }
        },
    }
}

/// 式の中の分割 `e` の、区間の数の式（`partition([0,1],n)`・`…<x_(n)=1` の n。書いた式のまま）。書いていない・⚙ で刻み方を選んだときは `None`
pub(crate) fn count_expr(x: &Expander, e: &Expr) -> Option<Expr> {
    if let Expr::Op { op, args } = e {
        return if op == "partition" && args.len() == 2 && matches!(args[0], Expr::List(..)) { Some(args[1].clone()) } else { None };
    }
    let Expr::Var(name) = e else { return None };
    let c = x.defs.views.get(name).filter(|c| c.feature == "partition")?;
    if super::settings().of(name).text("split").is_some_and(|t| !t.is_empty()) {
        return None;
    }
    let text = match &spec_of(c)?.form {
        Form::Even { n, .. } => n.as_ref()?.text.clone(),
        Form::Chain { links, dots: true } => links.last()?.index.clone()?,
        _ => return None,
    };
    crate::parser::parse_with(&text, &crate::expand::names()).ok()
}

/// 点の文字: $x_k$ と書けば分割 `e` の点になる文字（ほかの分割の点になる・決まらないなら `None`）
pub(crate) fn letter(x: &Expander, e: &Expr) -> Option<String> {
    let Expr::Var(name) = e else { return None };
    let c = x.defs.views.get(name).filter(|c| c.feature == "partition")?;
    let l = spec_of(c)?.letter.clone().unwrap_or_else(|| LETTER.into());
    (x.defs.seq(&l).is_none() && by_letter(&x.defs.views, &l).ok().flatten().as_deref() == Some(name)).then_some(l)
}

/// 点の文字のうち、使いたい順 `prefer` で初めに使えるもの（分割に文字が書いてあれば、その文字だけ）
pub(crate) fn letter_for(x: &Expander, e: &Expr, prefer: &[&str]) -> Option<String> {
    let Expr::Var(name) = e else { return None };
    let c = x.defs.views.get(name).filter(|c| c.feature == "partition")?;
    if spec_of(c)?.letter.is_some() {
        return letter(x, e);
    }
    let free = |l: &str| x.defs.seq(l).is_none() && x.defs.get(l).is_none() && x.defs.views.get(l).is_none();
    prefer.iter().find(|l| free(l) && by_letter(&x.defs.views, l).ok().flatten().as_deref() == Some(name)).map(|l| l.to_string())
}

/// 点の文字 `letter` の分割の名前（決まらなければ `None`）
pub(crate) fn of_letter(x: &Expander, letter: &str) -> Option<String> {
    by_letter(&x.defs.views, letter).ok().flatten()
}

/// 文字が、分割の点の文字か（$x_k$ の x）
pub(crate) fn is_letter(x: &Expander, letter: &str) -> bool {
    x.defs.seq(letter).is_none() && x.defs.get(letter).is_none() && by_letter(&x.defs.views, letter).is_ok_and(|f| f.is_some())
}

/// 文字 `letter` の点と書いてある分割（$\Delta=\{x_k\}_{k=0}^n$・鎖）があるか。$x_k$ を式で決める行があってもよい
pub(super) fn has_letter(x: &Expander, letter: &str) -> bool {
    x.defs.views.iter().any(|c| c.feature == "partition" && spec_of(c).is_some_and(|s| s.family.is_none() && s.letter.as_deref() == Some(letter)))
}

/// 点の文字 `letter` の分割を、今 [`replaced`] で替えているか（$x_k$ を式で決める行があっても、替えた点を使う）
fn is_replaced(x: &Expander, letter: &str) -> bool {
    let any = REPLACED.with(|r| !r.borrow().is_empty());
    any && has_letter(x, letter) && by_letter(&x.defs.views, letter).ok().flatten().is_some_and(|n| REPLACED.with(|r| r.borrow().iter().any(|r| r.0 == n)))
}

/// 分割の名前の値: 点の並び
fn value(x: &mut Expander, claim: &Claim, of: &Use) -> Result<Option<Val>, String> {
    if !of.args.is_empty() {
        return Ok(None);
    }
    nodes_of_claim(x, claim, of.index).and_then(|n| list(&n)).map(|e| Some(Val::S(e)))
}

/// 点の並びの式
fn list(n: &Nodes) -> Result<Expr, String> {
    let mut out: Vec<Expr> = Vec::new();
    out.try_reserve_exact(n.n.saturating_add(1)).map_err(|_| "分割の点が多すぎて、並びにできません")?;
    out.extend((0..=n.n).map(|k| n.expr(k)));
    Ok(Expr::list(out))
}

thread_local! {
    /// [`node`] が今、点を求めている分割の名前
    static FOLLOWING: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 求めている間の印（捨てると外れる）
struct Following;

impl Following {
    /// もう求めている途中の名前なら None
    fn enter(name: &str) -> Option<Following> {
        FOLLOWING.with(|f| {
            let mut f = f.borrow_mut();
            if f.iter().any(|n| n == name) {
                return None;
            }
            f.push(name.to_string());
            Some(Following)
        })
    }
}

impl Drop for Following {
    fn drop(&mut self) {
        FOLLOWING.with(|f| f.borrow_mut().pop());
    }
}

/// 分割の点 `x_(k)`・`x_2`（[`super::claimed_value`] から。引き受けた名前でも、スライダー・数列・定義の名前でもないとき）
pub(crate) fn node(x: &mut Expander, e: &Expr) -> Result<Option<Val>, String> {
    let digits;
    let (letter, index): (&str, &Expr) = match e {
        Expr::Index { name, index } => (name, index),
        Expr::Var(v) if !x.params.contains_key(v) => match split_subscript(v) {
            Some((h, d)) => {
                digits = Expr::Num(d.parse().unwrap_or(f64::NAN));
                (h, &digits)
            }
            None => return Ok(None),
        },
        _ => return Ok(None),
    };
    if (x.defs.seq(letter).is_some() || x.defs.get(letter).is_some()) && !is_replaced(x, letter) || matches!(index, Expr::Tuple(_)) {
        return Ok(None);
    }
    let Some(name) = by_letter(&x.defs.views, letter)? else { return Ok(None) };
    // 分割の点の行 Δ={x_k} の中の x_k そのもの（x_k=… の行が無い・その行を読んでいる途中）は、Δ の点からは決まらない。
    // Δ を求めている間にもう一度 Δ を求めに来たら、点の文字として読まずに「x が定義されていません」にする（互いを読み続けない）
    let Some(_following) = Following::enter(&name) else { return Ok(None) };
    let nodes = nodes_of(x, &Expr::Var(name.clone()))?;
    let k = index_of(x, index, &nodes, letter)?;
    if k < 0 || k as usize > nodes.n {
        return Err(format!("分割 {} の点は {letter}_0 から {letter}_{} までです（{letter}_{k} はありません）", shown_name(&name), nodes.n));
    }
    Ok(Some(Val::S(nodes.expr(k as usize))))
}

/// 点の番号（決めていない n は区間の数）
fn index_of(x: &mut Expander, index: &Expr, nodes: &Nodes, letter: &str) -> Result<i64, String> {
    let index = with_count(x, index, nodes.n);
    x.integer(&index, &format!("{letter} の番号"))
}

/// 決めていない文字 n を、区間の数にする
fn with_count(x: &Expander, e: &Expr, n: usize) -> Expr {
    let free = !x.params.contains_key("n") && x.defs.get("n").is_none();
    if free { e.substitute(&|v| (v == "n").then_some(Expr::Num(n as f64))) } else { e.clone() }
}

/// 式が、分割の点・幅・名前か、番号つきの選んだ元を使うか（使っていれば、点の文字か分割の名前）。`by` があれば、その文字で番号を付けたものだけ
pub(crate) fn uses(x: &Expander, e: &Expr, by: Option<&str>) -> Option<Expr> {
    let found = std::cell::RefCell::new(None);
    let claims = &x.defs.views;
    let _ = e.rewrite(&|node| {
        let name = match node {
            Expr::Index { name, .. } => name.as_str(),
            Expr::Var(v) => split_subscript(v).map_or(v.as_str(), |(h, _)| h),
            _ => return None,
        };
        let feature = claims.get(name).map(|c| c.feature);
        let letter = matches!(node, Expr::Index { .. }) || matches!(node, Expr::Var(v) if v != name);
        if by.is_some_and(|v| !matches!(node, Expr::Index { index, .. } if index.uses_var(v))) {
            return None;
        }
        let of = match feature {
            Some("partition") => Some(name.to_string()),
            Some("choice") => claims.get(name).and_then(super::choice::letter_of).filter(|l| by_letter(claims, l).is_ok_and(|f| f.is_some())),
            _ if letter && x.defs.seq(name).is_none() => by_letter(claims, name).ok().flatten().map(|_| name.to_string()),
            _ => None,
        };
        if let Some(n) = of {
            found.borrow_mut().get_or_insert(Expr::Var(n));
        }
        None
    });
    found.into_inner()
}

/// Σ・Π の端の、決めていない n を区間の数にしたもの。端に n が無い・中身が分割を使わない・n で番号を付けた行（`S_n = Σ_{k=1}^n …`）なら None
pub(crate) fn bounds(x: &mut Expander, var: &str, args: &[Expr], body: &Expr) -> Result<Option<Vec<Expr>>, String> {
    if x.defs.views.is_empty() || !args.iter().any(|a| a.uses_var("n")) || x.params.contains_key("n") || x.defs.get("n").is_some() || super::indexed_by("n") {
        return Ok(None);
    }
    // 2 重の和では、動かす番号 `var` の付いた点の分割が先
    let Some(of) = uses(x, body, Some(var)).or_else(|| uses(x, body, None)) else { return Ok(None) };
    let n = nodes_of(x, &of)?.n;
    Ok(Some(args.iter().map(|a| with_count(x, a, n)).collect()))
}

/// `partition(…)`: 点の並び
pub(crate) fn partition(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let n = nodes_of(x, &Expr::Op { op: "partition".into(), args: args.to_vec() })?;
    list(&n).map(Val::S)
}

/// `@nodes(x_(k), k, 0, n)`: 番号で並べた $\{x_k\}_{k=0}^{n}$ の値の並び
pub(crate) fn nodes(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [body, Expr::Var(var), lo, hi] = args else { return Err("内部エラー: 番号で並べた波括弧の形".into()) };
    let (lo, hi) = (x.integer(lo, "番号の始まり")?, x.integer(hi, "番号の終わり")?);
    if hi < lo {
        return Err(format!("番号の終わり {hi} が、始まり {lo} より小さいです"));
    }
    let items = (lo..=hi).map(|k| x.scalar(&body.substitute(&|v| (v == var).then_some(Expr::Num(k as f64))))).collect::<Result<Vec<_>, _>>()?;
    Ok(Val::S(Expr::list(items)))
}

/// `mesh(Δ)`・`|Δ|`・`‖Δ‖`・`d(Δ)`・`max_k Δx_k`: 一番広い幅
pub(crate) fn mesh(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [d] = args else { return Err("一番広い幅 mesh(Δ) は、分割 1 つに使ってください".into()) };
    // 直積の幅は、どの分割の幅よりも小さくない
    let widths = super::riemann::pieces::factors(d).iter().map(|d| nodes_of(x, d).map(|n| (n.mesh(), n.width(n.widest())))).collect::<Result<Vec<_>, _>>()?;
    let widest = widths.into_iter().reduce(|a, b| if b.0 > a.0 { b } else { a });
    Ok(Val::S(widest.map_or(Expr::Num(f64::NAN), |w| w.1)))
}

/// `Δx_k`: 幅 $x_k - x_{k-1}$（$1 \le k \le n$）
pub(crate) fn nodewidth(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let lap = |x: &mut Expander, e: &Expr| x.val(&Expr::Op { op: "lap".into(), args: vec![e.clone()] });
    let [e] = args else { return Err("内部エラー: 分割の幅の形".into()) };
    let (letter, index) = match e {
        Expr::Index { name, index } => (name.clone(), (**index).clone()),
        Expr::Var(v) => match split_subscript(v) {
            // 同じ名前のスライダー x_1 があれば、今までどおりラプラシアン
            Some((h, d)) if !x.params.contains_key(v) => (h.to_string(), Expr::Num(d.parse().unwrap_or(f64::NAN))),
            _ => return lap(x, e),
        },
        _ => return lap(x, e),
    };
    let Some(name) = by_letter(&x.defs.views, &letter)? else { return lap(x, e) };
    let nodes = nodes_of(x, &Expr::Var(name.clone()))?;
    let k = index_of(x, &index, &nodes, &letter)?;
    if k < 1 || k as usize > nodes.n {
        return Err(format!("分割 {} の幅は Δ{letter}_1 から Δ{letter}_{} までです（Δ{letter}_{k} はありません）", shown_name(&name), nodes.n));
    }
    Ok(Val::S(nodes.width(k as usize)))
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 画面に出す名前（`Delta1` → `Δ_1`）
pub(crate) fn shown_name(name: &str) -> String {
    match split_subscript(name) {
        Some(("Delta", d)) => format!("Δ_{d}"),
        _ if name == "Delta" => "Δ".into(),
        Some((h, d)) => format!("{h}_{d}"),
        None => name.into(),
    }
}

pub(super) fn subscript(k: usize) -> String {
    k.to_string().chars().map(|c| char::from_u32('₀' as u32 + c as u32 - '0' as u32).unwrap_or(c)).collect()
}

/// 札を付ける区間の数の目安（これより細かい刻みは、端の札だけ。数の上限ではない）
const LABELS: usize = 10;
/// 点の丸を付ける区間の数の目安
const DOTS: usize = 60;
/// 表示範囲の幅の、これより細かい刻みは 1 本の線に見えるので、まとめて描く
const FINE: f64 = 4000.0;
/// ▶ の段（$\Delta_n$ の番号）
const STAGES: [usize; 7] = [1, 2, 4, 8, 16, 32, 64];

/// 軸の上の置き方
struct Axis<'a, 'r> {
    row: &'a Row<'r>,
    vertical: bool,
    /// 刻みの線の半分の長さ
    tick: f64,
}

impl<'a, 'r> Axis<'a, 'r> {
    fn new(row: &'a Row<'r>, vertical: bool) -> Self {
        let across = if vertical { 0 } else { 2 };
        Axis { row, vertical, tick: 0.02 * (row.view[across + 1] - row.view[across]) }
    }

    /// 軸の上の所 v から、軸と垂直に s（刻みの長さが 1）だけ離れた点
    fn at(&self, v: f64, s: f64) -> P3 {
        let off = s * self.tick;
        self.row.place(&if self.vertical { [off, v, 0.0] } else { [v, off, 0.0] })
    }

    /// 刻みの線（細かすぎる所はまとめる）
    fn ticks(&self, n: &Nodes) -> Vec<P3> {
        let along = if self.vertical { 2 } else { 0 };
        let step = (self.row.view[along + 1] - self.row.view[along]) / FINE;
        let mut out = vec![self.at(n.a, 0.0), self.at(n.b, 0.0), BREAK];
        let mut next = Some(0);
        let mut done = 0usize;
        while let Some(k) = next {
            done += 1;
            if done % 4096 == 0 && crate::timing::overtime() {
                crate::expand::add_note(&format!("分割の点は、{} 個のうち {} 個まで描きました", crate::timing::count_text(n.n as f64 + 1.0), crate::timing::count_text(k as f64)));
                break;
            }
            let last = n.at(k);
            out.extend([self.at(last, -1.0), self.at(last, 1.0), BREAK]);
            // 1 本の線に見える近さの点は、数えずに飛ばす（点は小さい順なので、幅を倍ずつ広げてから半分ずつ狭める。点が何億個あっても終わる）
            next = (k < n.n).then(|| {
                let near = |k: usize| k < n.n && n.at(k) - last < step;
                let (mut lo, mut wide) = (k, 1usize);
                while near(lo.saturating_add(wide).min(n.n)) {
                    lo = lo.saturating_add(wide);
                    wide = wide.saturating_mul(2);
                }
                let mut hi = lo.saturating_add(wide).min(n.n);
                while hi - lo > 1 {
                    let mid = lo + (hi - lo) / 2;
                    if near(mid) { lo = mid } else { hi = mid }
                }
                hi
            });
        }
        out
    }

    /// 一番広い区間の太い線
    fn widest(&self, s: &mut Scene, n: &Nodes) {
        let k = n.widest();
        s.line(Layer::new(Role::Result, &[self.at(n.at(k - 1), 0.0), self.at(n.at(k), 0.0)]).named("一番広い区間"));
    }
}

/// 行の分割の点（⚙ は、この行のもの）
fn row_nodes(row: &Row, claim: &Claim, own: bool, index: Option<Expr>) -> Result<Nodes, String> {
    let spec = spec_of(claim).ok_or("内部エラー: 分割の行の形")?;
    let settings = if own { row.settings.clone() } else { row.settings.of(claim.name()) };
    let index = family_index(claim, spec, index.as_ref(), row.params)?;
    let mut eval = |e: &Expr| crate::expand::expand(e, row.params);
    Solver { name: claim.name(), settings: &settings, params: row.params, index, eval: &mut eval }.nodes(spec)
}

/// 行に書いてある Δ・Δ_1 のうち、決める行もスライダーも無いもの（画面に出す名前）
fn undefined_delta(text: &str, claims: &Claims, params: &Params) -> Option<String> {
    let mut rest = text;
    while let Some(at) = rest.find("{Delta}") {
        // 肩の Δ は、時間尺度の微分 f^Δ(t)（文書 41 の CG4）
        let shoulder = rest[..at].ends_with("^(");
        rest = &rest[at + "{Delta}".len()..];
        if shoulder && rest.starts_with(')') {
            continue;
        }
        let digits: String = rest.strip_prefix('_').map_or(String::new(), |r| r.chars().take_while(char::is_ascii_digit).collect());
        let name = format!("Delta{digits}");
        let family = |c: &Claim| spec_of(c).is_some_and(|s| s.family.is_some());
        let known = claims.get(&name).is_some() || (!digits.is_empty() && claims.get("Delta").is_some_and(family));
        if !known && !params.contains_key(&name) {
            return Some(shown_name(&name));
        }
    }
    None
}

/// 分割の行・分割の名前だけの行・幅の行 `|Δ|`・区間の数の行 `n`
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if let Some(c) = claim(text, &Known { claims: &Claims::default(), params: row.params, lines: &[] }) {
        return draw(row, &c, true, None).map(Shaped::Scene);
    }
    let defs = crate::expand::current_defs();
    let any = defs.views.iter().any(|c| c.feature == "partition");
    if any && text == "n" && !row.params.contains_key("n") && defs.get("n").is_none() {
        // 分割が 1 つに決まるときだけ
        if let Ok(Some(name)) = by_letter(&defs.views, LETTER) {
            if let Some(c) = row.claim(&name).filter(|c| spec_of(c).is_some_and(|s| s.family.as_ref().is_none_or(|v| row.params.contains_key(v)))) {
                let n = row_nodes(row, &c, false, None)?.n;
                crate::expand::add_note(&format!("分割 {} の区間の数", shown_name(&name)));
                return Ok(Shaped::Rewrite(n.to_string()));
            }
        }
    }
    if let Some(name) = undefined_delta(text, &defs.views, row.params) {
        return Err(if text.trim_start().starts_with("{Delta}") && text.contains('=') {
            "Δ は分割の名前です。Δ=[0, 0.5, 1] のように、増える順の点の並びで書いてください".into()
        } else {
            format!("{name} を決める行がありません（{name}=[0, 0.5, 1] のような行を足してください）")
        });
    }
    if !any {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let named = |e: &Expr| -> Option<(Claim, Option<Expr>)> {
        match e {
            Expr::Var(v) => match row.claim(v) {
                Some(c) => Some((c, None)),
                None => split_subscript(v).and_then(|(h, d)| Some((row.claim(h)?, Some(Expr::Num(d.parse().ok()?))))),
            },
            Expr::Index { name, index } => Some((row.claim(name)?, Some((**index).clone()))),
            _ => None,
        }
        .filter(|(c, _)| c.feature == "partition")
    };
    if let Some((c, index)) = named(&e) {
        return draw(row, &c, false, index).map(Shaped::Scene);
    }
    // 幅の行: 値は今までの道、一番広い区間を太く重ねる
    if let Expr::Op { op, args } = &e {
        if let Some((c, index)) = args.first().filter(|_| op == "mesh").and_then(named) {
            let nodes = row_nodes(row, &c, false, index)?;
            let mut s = Scene::default();
            let axis = Axis::new(row, vertical(row, &c, false));
            axis.widest(&mut s, &nodes);
            let k = nodes.widest();
            s.note(format!("一番広いのは {} 番目の区間 [{}, {}]", k, short(nodes.at(k - 1)), short(nodes.at(k))));
            return Ok(Shaped::Over(s));
        }
    }
    Ok(Shaped::No)
}

/// 札に書く点の文字: 書いた文字。書いていなければ、x か、x がほかの分割の点なら番号で決まる文字（Δ_1 があるときの Δ_2 は y）
fn drawn_letter(claim: &Claim) -> String {
    if let Some(l) = spec_of(claim).and_then(|s| s.letter.clone()) {
        return l;
    }
    let defs = crate::expand::current_defs();
    let mine = |l: &str| by_letter(&defs.views, l).ok().flatten().is_some_and(|n| n == claim.name());
    match by_letter(&defs.views, LETTER) {
        Ok(Some(n)) if n != claim.name() => aliases(claim.name()).iter().find(|l| mine(l)).unwrap_or(&LETTER).to_string(),
        _ => LETTER.into(),
    }
}

/// 縦の軸に置くか（⚙ の `axis`。書いていなければ、点の文字が y のとき）
fn vertical(row: &Row, claim: &Claim, own: bool) -> bool {
    let settings = if own { row.settings.clone() } else { row.settings.of(claim.name()) };
    match settings.text("axis") {
        Some(a) if !a.is_empty() => a == "y",
        _ => drawn_letter(claim) == "y",
    }
}

fn draw(row: &Row, claim: &Claim, own: bool, index: Option<Expr>) -> Result<Scene, String> {
    let spec = spec_of(claim).ok_or("内部エラー: 分割の行の形")?;
    let axis = Axis::new(row, vertical(row, claim, own));
    // 番号で変わる分割で、番号が決まっていなければ、段ごとに ▶
    if let (Some(v), None) = (&spec.family, &index) {
        if !row.params.contains_key(v) {
            return stages(row, claim, own, &axis, v);
        }
    }
    let nodes = row_nodes(row, claim, own, index)?;
    let n = nodes.n;
    let letter = drawn_letter(claim);
    let mut s = Scene::new(format!("分割（{n} 個の区間、一番広い幅 {}）", short(nodes.mesh())));
    if !row.draw {
        return Ok(s);
    }
    s.line(Layer::new(Role::Main, &axis.ticks(&nodes)));
    if n <= DOTS {
        let dots: Vec<P3> = (0..=n).map(|k| axis.at(nodes.at(k), 0.0)).collect();
        s.point(Layer::new(Role::Main, &dots));
    }
    for k in (0..=n).step_by(if n <= LABELS { 1 } else { n.max(1) }) {
        s.labels.push(Label { at: axis.at(nodes.at(k), -2.4), text: format!("{letter}{}", subscript(k)), role: Role::Main });
    }
    let made = !settings_of(row, claim, own).text("split").unwrap_or("").is_empty();
    if own {
        s.handles = handles(row, spec, &nodes, &axis, made);
        s.actions = actions(row, spec, &nodes, made);
    }
    Ok(s)
}

fn settings_of(row: &Row, claim: &Claim, own: bool) -> Settings {
    if own { row.settings.clone() } else { row.settings.of(claim.name()) }
}

/// $\Delta_n$ を、番号 1, 2, 4, …, 64 の順に ▶ で見せる
fn stages(row: &Row, claim: &Claim, own: bool, axis: &Axis, v: &str) -> Result<Scene, String> {
    let mut points = Vec::new();
    let (mut shown, mut times, mut texts) = (Vec::new(), Vec::new(), Vec::new());
    for k in STAGES {
        // ある番号からしか決まらない分割もある
        let Ok(nodes) = row_nodes(row, claim, own, Some(Expr::Num(k as f64))) else { continue };
        let lines = axis.ticks(&nodes);
        shown.extend([points.len() as f64, lines.len() as f64]);
        points.extend(lines);
        times.push(k as f64);
        texts.push(format!("{v} = {k}: {} 個の区間、一番広い幅 {}", nodes.n, short(nodes.mesh())));
    }
    if times.is_empty() {
        // 誤りの文をそのまま出す
        row_nodes(row, claim, own, Some(Expr::Num(1.0)))?;
    }
    let mut s = Scene::new(format!("番号 {v} で変わる分割"));
    if !row.draw {
        return Ok(s);
    }
    let at = times.len().min(3) - 1;
    let line = s.line(Layer::new(Role::Main, &points));
    s.frames = Some(Frames { name: v.into(), times, at, tracks: vec![Track { target: Target::Lines(line), part: Part::Shown, data: shown }], texts });
    Ok(s)
}

/// つかめる点: 数・スライダーで書いた点（⚙ で刻み方を選んだら端だけ）。隣の点を越えない範囲を付ける
fn handles(row: &Row, spec: &Spec, nodes: &Nodes, axis: &Axis, made: bool) -> Vec<InputPoint> {
    let n = nodes.n;
    let written: Vec<(usize, Arg)> = match &spec.form {
        Form::List(items) => items.iter().cloned().enumerate().collect(),
        Form::Even { a, b, .. } => vec![(0, a.clone()), (n, b.clone())],
        Form::Chain { links, dots } => {
            let last = links.len() - 1;
            links.iter().enumerate().filter_map(|(j, l)| {
                let k = if j == last { n } else if *dots { l.index.as_ref()?.parse().ok()? } else { j };
                Some((k, l.value.clone()?))
            }).collect()
        }
        _ => Vec::new(),
    };
    // 書いた並びの点は、⚙ で刻み方を選ぶと番号が変わるので、終わりの点は n
    let count = match &spec.form { Form::List(items) => items.len() - 1, _ => n };
    let mut out = Vec::new();
    for (k, arg) in written {
        let k = if k == count { n } else { k };
        if made && k != 0 && k != n {
            continue;
        }
        let at = nodes.at(k);
        let Some(h) = row.handle(&arg, axis.at(at, 0.0)) else { continue };
        // row.handle は 1 つ目の成分に書き込む。縦の軸では 2 つ目へ移す
        let [w, ..] = h.write;
        let write = if axis.vertical { [Write::None, w, Write::None] } else { [w, Write::None, Write::None] };
        // 隣の点の手前まで。刻みは表示範囲から決める（つかんでいる間に、範囲が細かく変わらないように）
        let along = if axis.vertical { 2 } else { 0 };
        let view = 1e-3 * (row.view[along + 1] - row.view[along]).abs();
        let room = if k > 0 && k < n { 0.1 * (nodes.at(k + 1) - nodes.at(k - 1)) } else { f64::INFINITY };
        let step = 10f64.powf(view.min(room).log10().floor());
        let round = |v: f64| -> f64 { plain((v / step).round() * step).parse().unwrap_or(v) };
        // 丸めて隣に重なるなら、丸めない
        let beside = |next: f64, side: f64| -> f64 {
            let v = round(next + side * step);
            if (v - next) * side > 0.0 { v } else { next + side * step }
        };
        let below = if k > 0 { beside(nodes.at(k - 1), 1.0) } else { f64::NEG_INFINITY };
        let above = if k < n { beside(nodes.at(k + 1), -1.0) } else { f64::INFINITY };
        out.push(InputPoint { write, within: Some([below, above]), ..h });
    }
    out
}

/// 間の、切りのよい数
fn middle(a: f64, b: f64) -> f64 {
    let step = 10f64.powf((b - a).log10().floor() - 1.0);
    let v: f64 = plain((0.5 * (a + b) / step).round() * step).parse().unwrap_or(0.5 * (a + b));
    if a < v && v < b { v } else { 0.5 * (a + b) }
}

/// 点を足す・消すボタン。書き並べた行は点を、数で個数を書いた等分はその数を、⚙ で刻み方を選んだ行は ⚙ の n を変える
/// （個数がスライダー・式なら出さない。スライダーを動かせばよい）
fn actions(row: &Row, spec: &Spec, nodes: &Nodes, made: bool) -> Vec<Action> {
    let n = nodes.n;
    let act = |label: &str, what: Act| Action { label: label.into(), what };
    // 区間の数を 1 つ増やす・減らす
    let steps = |to: &dyn Fn(usize) -> Act| -> Vec<Action> {
        let mut out = vec![act("点を 1 つ足す", to(n + 1))];
        if n > 1 {
            out.push(act("点を 1 つ消す", to(n - 1)));
        }
        out
    };
    match &spec.form {
        Form::List(_) if !made => {
            let wide = nodes.widest();
            let mut out = vec![act("広い区間に点を足す", Act::PutItem(wide, plain(middle(nodes.at(wide - 1), nodes.at(wide)))))];
            // 消しても一番広い幅がなるべく増えない、内側の点
            let gap = |k: usize| nodes.at(k + 1) - nodes.at(k - 1);
            if let Some(k) = (1..n).min_by(|&a, &b| gap(a).total_cmp(&gap(b))) {
                out.push(act("点を 1 つ消す", Act::DropItem(k)));
            }
            out
        }
        Form::Even { n: Some(count), .. } if !made && count.text.parse::<f64>().is_ok() => {
            let at = count.at..count.at + count.text.chars().count();
            let Some(k) = row.numbers_in().iter().position(|(_, p)| at.contains(p)) else { return Vec::new() };
            steps(&|m| Act::Number(k, m as f64))
        }
        _ if made => steps(&|m| Act::Set("n".into(), m.to_string())),
        _ => Vec::new(),
    }
}
