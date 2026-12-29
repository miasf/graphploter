//! 名前の自由な系と見張る量（文書 25 の 2.10・FV7）: `q' = p, p' = −sin q`・`S' = −βSI, I' = βSI − γI`。
//!
//! - 届く文: `q'=p,p'=- sin q`・`@diff(t) q =p,…`（$\frac{dq}{dt}$）・`q''=-q`・`S(0)=0.99`・`0<=t<=60`（計算する時間）。区切りは [`super::split_args`]
//! - [`claim`] と [`row`] は全部の行で呼ばれる。`'` も `@diff(t` も無い行は、文字の並びを見ただけで返す（[`maybe`]）
//! - 行の形を読むのは [`read`]（式の意味は見ない）。どの道で描くかは [`row`] が決める:
//!   座標だけの系（x' = y, y' = −x）は [`Shaped::No`] で今までの道。引数を省いた $\frac{\partial H}{\partial y}$ があれば、補った文を [`Shaped::Rewrite`]
//! - 式の中の状態の文字は、展開する前に書けない名前 `#s0, #s1, …` に替える（[`Names::expr`]）。同じ名前のスライダー・ほかの系の行と混ざらない
//! - 解くのは [`Run`]（`crate::ode::solve_with_tol` と、決まった刻みの 5 つ）。時間で区切り、途中を覚えて続きから進める
//! - ⚙ の鍵: `axes`（`q,p`・`x_1,y_1;x_2,y_2`）・`watch`（`p^(2)/2-cos q`。`,` で並べる。空の文なら見張らない）・`from`・`to`（時間）・`graph`・
//!   `euler`・`symplectic`・`rk4`・`leapfrog`・`midpoint`・`h`・`drift`（見張る量のずれのグラフ）・`init.q`（条件を書いていない状態の初めの値。導関数は `init.q.1`）。式は計算エンジンの文
//! - テストは `core/tests/view_states.rs`

use std::cell::RefCell;
use std::rc::Rc;

use super::{Arg, Claim, Known, Row, Shaped, Use};
use crate::diff::diff;
use crate::equation::coord_index;
use crate::eval::Program;
use crate::expand::{Def, Expander, Val};
use crate::ode::{solve_with_tol, Options, Step};
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, Follow, Frames, InputPoint, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing;

/// 番号の付いた連立 $\dot x_i = x_{i+1} - x_{i-1}$（行はいくつに分けてもよい）
pub(crate) mod momenta;
pub(crate) mod numbered;
/// ベクトルの微分方程式（[`crate::vector_ode`]）の図
mod vectors;

/// ふだんの解き方の 1 歩の誤差の許し（絶対, 相対）。見張る量のずれが 10⁻⁸ より小さくなるように、今までの道（10⁻⁹, 10⁻⁶）より厳しくする
const TOL: (f64, f64) = (1e-13, 1e-11);
/// 確かめの計算の許し（ふだんの 1000 倍）。2 つの解が離れたら、その先は当てにならない
const LOOSE: (f64, f64) = (1e-10, 1e-8);
/// 続けて進める歩数（この間は時間を見ない）
const CHUNK: usize = 128;
/// 何も書かないときに計算する時間の長さ
const SPAN: f64 = 30.0;
/// ▶ のコマの数
const FRAMES: usize = 240;
/// これより多い点は、歩の間を埋めない
const PLENTY: usize = 200_000;
/// 時間のグラフの点の数の目安
const GRAPH: usize = 4000;

// ---------------------------------------------------------------------------
// 行の形（式の意味は見ない）
// ---------------------------------------------------------------------------

/// `q'' = 式`
struct Equation {
    name: String,
    order: usize,
    rhs: String,
}

/// `q'(0) = 値`
struct Condition {
    name: String,
    order: usize,
    at: String,
    value: Arg,
}

/// カンマで区切った行の全体
#[derive(Default)]
struct Shape {
    equations: Vec<Equation>,
    conditions: Vec<Condition>,
    /// `0 ≤ t ≤ 60`・`t ∈ [0, 60]`
    range: Option<(String, String)>,
    /// どれでもない部分
    odd: Vec<String>,
    /// 条件を書いていないときの、仮の初めの値（空なら、状態は 1・導関数は 0）
    first: Vec<f64>,
}

/// 導関数の書き方がありそうな行か（全部の行で呼ばれるので、文字の並びだけを見る）
fn maybe(line: &str) -> bool {
    line.contains('=') && (line.contains('\'') || line.contains('′') || line.contains("@diff(t") || line.contains("^(("))
}

/// 終わりの括弧 `q'(0)` を外した頭と中身
fn called(text: &str) -> Option<(&str, &str)> {
    let t = text.trim();
    if !t.ends_with(')') {
        return None;
    }
    let mut depth = 0i32;
    for (k, c) in t.char_indices().rev() {
        match c {
            ')' => depth += 1,
            '(' => {
                depth -= 1;
                if depth == 0 {
                    return Some((t[..k].trim(), t[k + 1..t.len() - 1].trim()));
                }
            }
            _ => {}
        }
    }
    None
}

/// 名前と、導関数の階数（`q` → 0、`q''` → 2、`@diff(t,2) q` → 2）。文字 1 つ（と番号）の名前でなければ `None`
fn derivative(text: &str) -> Option<(String, usize)> {
    // 波括弧の無い psi は、字句ではディガンマ関数の名前
    let text = if text.contains("{psi}") { text.to_string() } else { text.replace("psi", "{psi}") };
    match crate::parser::parse_with(&text, &[]).ok()? {
        Expr::Var(name) => Some((name, 0)),
        Expr::Prime { name, order } => Some((name, order as usize)),
        Expr::Binder { op, var, args, body } if op == "diff" && var == "t" => derivative_of(&args, &body),
        _ => None,
    }
}

/// `@diff(t, k) q` の中身
fn derivative_of(args: &[Expr], body: &Expr) -> Option<(String, usize)> {
    let Expr::Var(name) = body else { return None };
    match args {
        [] => Some((name.clone(), 1)),
        [Expr::Num(k)] if *k >= 1.0 && k.fract() == 0.0 && *k <= 255.0 => Some((name.clone(), *k as usize)),
        _ => None,
    }
}

/// `0 ≤ t ≤ 60`・`t ∈ [0, 60]`
fn time_range(text: &str) -> Option<(String, String)> {
    if let Some((left, right)) = text.split_once('∈') {
        let inner = right.trim().strip_prefix('[')?.strip_suffix(']')?;
        let ends = super::split_args(inner)?;
        return match ends.as_slice() {
            [a, b] if left.trim() == "t" => Some((a.text.clone(), b.text.clone())),
            _ => None,
        };
    }
    let plain = text.replace("<=", "<").replace('≤', "<");
    match plain.split('<').map(str::trim).collect::<Vec<_>>()[..] {
        [a, "t", b] if !a.is_empty() && !b.is_empty() => Some((a.into(), b.into())),
        _ => None,
    }
}

/// 行を部分に分けて読む。導関数の式が 1 つも無ければ `None`
fn read(line: &str) -> Option<Shape> {
    if !maybe(line) {
        return None;
    }
    let mut out = Shape::default();
    for part in super::split_args(line)? {
        if let Some(r) = time_range(&part.text) {
            if out.range.replace(r).is_some() {
                out.odd.push(part.text);
            }
            continue;
        }
        let sides = super::split_outside(&part.text, '=')?;
        let ([left, right], false) = (sides.as_slice(), part.text.contains(['<', '>'])) else {
            out.odd.push(part.text);
            continue;
        };
        let head = called(&left.text);
        match (derivative(&left.text), head.and_then(|(h, at)| Some((derivative(h)?, at)))) {
            (Some((name, order)), _) if order > 0 => out.equations.push(Equation { name, order, rhs: right.text.clone() }),
            (_, Some(((name, order), "t"))) if order > 0 => out.equations.push(Equation { name, order, rhs: right.text.clone() }),
            (_, Some(((name, order), at))) => {
                out.conditions.push(Condition { name, order, at: at.into(), value: Arg { text: right.text.clone(), at: part.at + right.at } })
            }
            _ => out.odd.push(part.text),
        }
    }
    (!out.equations.is_empty()).then_some(out)
}

/// 今までの道にある座標（次元の中）か
fn is_coord(name: &str, dims: usize) -> bool {
    coord_index(name).is_some_and(|k| k < dims)
}

/// ほかの行が決めている名前か（関数・行列・集合）。数列 q_n は、状態 q と別のもの
fn defined(name: &str) -> bool {
    let defs = crate::expand::current_defs();
    defs.get(name).is_some() || crate::expand::is_set_name(name)
}

/// 座標だけの 1 階の系 `x'=…,y'=…（,z'=…）` の右の式の文（x, y, z の順。`views/transport.rs` が流れとして使う）。ほかの行は `None`
pub(super) fn coordinate_field(row: &Row) -> Option<Vec<String>> {
    let shape = read(row.source).filter(|s| s.odd.is_empty() && (2..=3).contains(&s.equations.len()))?;
    let one = |n: &&str| shape.equations.iter().find(|e| e.name == **n && e.order == 1).map(|e| e.rhs.clone());
    ["x", "y", "z"][..shape.equations.len()].iter().map(one).collect()
}

/// 系の行を引き受けるか: 状態の文字が、ほかの行で「決めていない名前」にならないように名前を集める。
/// 導関数の式 1 本だけの行（`f' = g`）は、関数の等式かもしれず、行だけでは決まらないので引き受けない（初めの条件があれば引き受ける）
pub fn claim(line: &str, _: &Known) -> Option<Claim> {
    if let Some(c) = numbered::claim(line) {
        return Some(c);
    }
    let shape = read(line)?;
    if !shape.odd.is_empty() || (shape.equations.len() == 1 && shape.conditions.is_empty()) {
        return None;
    }
    // 座標だけの系は今までの道のもの
    let names: Vec<&str> = shape.equations.iter().map(|e| e.name.as_str()).filter(|n| coord_index(n).is_none() && *n != "t").collect();
    if names.is_empty() {
        return None;
    }
    let mut c = Claim::new("系の状態", line, &names);
    c.value = Some(state_value);
    Some(c)
}

/// 決めていない文字の時間の微分だけを並べた行か（[`row`] が解く系）
pub(super) fn is_system(line: &str) -> bool {
    read(line).is_some_and(|s| s.odd.is_empty() && s.equations.len() + s.conditions.len() > 1 && s.equations.iter().all(|e| coord_index(&e.name).is_none() && !defined(&e.name)))
}

thread_local! {
    /// 系の行の式を展開している間（x_k の k が決まって x_1 が出てくるので、状態の文字をそのまま残す）
    static READING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// ほかの行の式の中の、状態の文字
fn state_value(x: &mut Expander, _: &Claim, u: &Use) -> Result<Option<Val>, String> {
    let name = u.name;
    // 数列 q_n・同じ名前の定義は、今までどおり
    if READING.with(|r| r.get()) || u.index.is_some() || x.defs.get(name).is_some() || x.defs.seq(name).is_some() {
        return Ok(None);
    }
    let n = pretty(name);
    Err(format!("{n} は、微分方程式の行の状態です（この行だけでは値が決まりません。H({n}, …) = … のように引数にするか、微分方程式の行の ⚙「見張る量」に書いてください）"))
}

// ---------------------------------------------------------------------------
// 名前
// ---------------------------------------------------------------------------

/// 画面に出す名前: `x1` → `x₁`、`alpha` → `α`
fn pretty(name: &str) -> String {
    const GREEK: [(&str, &str); 24] = [
        ("alpha", "α"), ("beta", "β"), ("gamma", "γ"), ("delta", "δ"), ("epsilon", "ε"), ("varepsilon", "ε"), ("zeta", "ζ"), ("eta", "η"),
        ("theta", "θ"), ("iota", "ι"), ("kappa", "κ"), ("lambda", "λ"), ("mu", "μ"), ("nu", "ν"), ("xi", "ξ"), ("rho", "ρ"), ("sigma", "σ"),
        ("tau", "τ"), ("phi", "φ"), ("varphi", "φ"), ("chi", "χ"), ("psi", "ψ"), ("omega", "ω"), ("Omega", "Ω"),
    ];
    let greek = |n: &str| GREEK.iter().find(|g| g.0 == n).map_or(n.to_string(), |g| g.1.to_string());
    // 運動量・速度の成分 p_theta（[`momenta`]）
    if let Some((head, sub)) = name.split_once('_').filter(|(h, s)| !h.is_empty() && !s.is_empty()) {
        return format!("{}_{}", greek(head), greek(sub));
    }
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    let head = greek(head);
    let sub: String = digits.chars().map(|c| c.to_digit(10).and_then(|d| char::from_u32(0x2080 + d)).unwrap_or(c)).collect();
    format!("{head}{sub}")
}

/// 導関数の印 `′`・`″`・`‴`・`‴′`
fn primes(order: usize) -> String {
    match order % 3 {
        _ if order == 0 => String::new(),
        0 => "‴".repeat(order / 3),
        1 => "‴".repeat(order / 3) + "′",
        _ => "‴".repeat(order / 3) + "″",
    }
}

/// LaTeX の名前（ボタンが行に足す文）
fn latex(name: &str) -> String {
    if let Some((head, sub)) = name.split_once('_').filter(|(h, s)| !h.is_empty() && !s.is_empty()) {
        return format!("{}_{{{}}}", latex(head).trim_end(), latex(sub).trim_end());
    }
    let (head, digits) = crate::expand::split_subscript(name).unwrap_or((name, ""));
    let head = if head.chars().count() > 1 { format!("\\{head} ") } else { head.to_string() };
    if digits.is_empty() { head } else { format!("{}_{{{digits}}}", head.trim_end()) }
}

/// 有効数字 5 桁の数
pub(super) fn num(v: f64) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    if v == 0.0 {
        return "0".into();
    }
    let a = v.abs();
    let trim = |s: String| if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    let s = if (1e-4..1e6).contains(&a) {
        let digits = (4.0 - a.log10().floor()).clamp(0.0, 9.0) as usize;
        trim(format!("{v:.digits$}"))
    } else {
        power(v, 3)
    };
    s.replace('-', "−")
}

/// ずれの大きさ（小さければ指数 `2.1×10⁻⁹`）
fn rough(v: f64, digits: usize) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if (1e-3..1e4).contains(&v) {
        return num(v);
    }
    power(v, digits)
}

/// 指数で書いた数
fn power(v: f64, digits: usize) -> String {
    let text = format!("{v:.digits$e}");
    let (m, e) = text.split_once('e').unwrap_or((&text, "0"));
    let m = if m.contains('.') { m.trim_end_matches('0').trim_end_matches('.') } else { m };
    let sup: String = e.chars().map(|c| if c == '-' { '⁻' } else { ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c.to_digit(10).unwrap_or(0) as usize] }).collect();
    format!("{m}×10{sup}")
}

/// 状態の表: 名前と階数（`q''` を決める式なら、状態は q と q′）
struct Names {
    /// 式の順の（名前, 階数）
    list: Vec<(String, usize)>,
    /// 成分ごとの（名前, 導関数の階）
    parts: Vec<(String, usize)>,
}

impl Names {
    fn new(equations: &[Equation]) -> Names {
        let list: Vec<(String, usize)> = equations.iter().map(|e| (e.name.clone(), e.order)).collect();
        let parts = list.iter().flat_map(|(n, k)| (0..*k).map(|j| (n.clone(), j))).collect();
        Names { list, parts }
    }

    fn part(&self, name: &str, order: usize) -> Option<usize> {
        self.parts.iter().position(|p| p.0 == name && p.1 == order)
    }

    fn label(&self, k: usize) -> String {
        format!("{}{}", pretty(&self.parts[k].0), primes(self.parts[k].1))
    }

    fn labels(&self) -> String {
        (0..self.parts.len()).map(|k| self.label(k)).collect::<Vec<_>>().join(", ")
    }

    /// 計算する命令の変数（成分と、最後に t）
    fn vars(&self) -> Vec<String> {
        (0..self.parts.len()).map(slot).chain(["t".into()]).collect()
    }

    /// 式の文を、状態を `#s0, …` にして展開した式（成分ごと）。偏微分した関数の名前を `energies` に集める
    fn exprs(&self, row: &Row, text: &str, energies: &mut Vec<String>) -> Result<Vec<Expr>, String> {
        let text = self.without_calls(text);
        let e = crate::parser::parse_with(&text, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = self.expr(row, &e, energies)?;
        let outer = READING.with(|r| r.replace(true));
        let out = row.expanded(&e);
        READING.with(|r| r.set(outer));
        self.note_hidden_sliders(row);
        // Σ の中の x_k は、展開してはじめて x_1, x_2, … になる
        Ok(out?.iter().map(|e| self.slots(e)).collect())
    }

    /// `p(t)` の `(t)` を外す（`p` と `t` の積と読まれると、黙って違う式になる）
    fn without_calls(&self, text: &str) -> String {
        use crate::parser::Tok;
        let Ok(toks) = crate::parser::tokenize(text) else { return text.into() };
        let mut chars: Vec<String> = text.chars().map(String::from).collect();
        for (k, t) in toks.iter().enumerate() {
            // ψ は、括弧が続かなければディガンマ関数でなく状態の文字
            if matches!(t.tok, Tok::Func(_)) && self.part("psi", 0).is_some() && chars[t.pos..].iter().take(3).map(String::as_str).collect::<String>() == "psi" {
                chars[t.pos] = "{psi".into();
                chars[t.pos + 1] = "}".into();
                chars[t.pos + 2] = String::new();
                continue;
            }
            if !matches!(&t.tok, Tok::Var(n) if self.list.iter().any(|l| l.0 == *n)) {
                continue;
            }
            let mut j = k + 1;
            while toks.get(j).is_some_and(|t| t.tok == Tok::Prime) {
                j += 1;
            }
            if let [a, b, c, ..] = &toks[j.min(toks.len())..] {
                if a.tok == Tok::LParen && matches!(&b.tok, Tok::Var(n) if n == "t") && c.tok == Tok::RParen {
                    chars[a.pos..=c.pos].fill(" ".into());
                }
            }
        }
        chars.concat()
    }

    /// 解析した式の、状態の文字・導関数・引数を省いた関数を書き換える
    fn expr(&self, row: &Row, e: &Expr, energies: &mut Vec<String>) -> Result<Expr, String> {
        let problem: RefCell<Option<String>> = RefCell::new(None);
        let found = RefCell::new(std::mem::take(energies));
        let fail = |m: String| {
            problem.borrow_mut().get_or_insert(m);
            Some(Expr::Num(0.0))
        };
        let prime = |name: &str, order: usize| match (self.part(name, order), self.list.iter().find(|l| l.0 == name)) {
            (Some(k), _) => Some(Expr::Var(slot(k))),
            (None, Some((_, top))) => {
                let usable = (0..*top).map(|j| format!("{}{}", pretty(name), primes(j))).collect::<Vec<_>>().join(", ");
                fail(format!("{0}{1} は、式の右には書けません（{0} の成分で使えるのは {usable}。{0}{1} の式を、そこに書き写してください）", pretty(name), primes(order)))
            }
            (None, None) if defined(name) => None,
            (None, None) => fail(format!("{0}′ の {0} は、この行の状態ではありません（{0}′ = … の式を足してください）", pretty(name))),
        };
        fn walk(e: &Expr, f: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
            e.rewrite(f)
        }
        // 引数を省いた関数 H → H(q, p)
        let full = |name: &str| -> Option<Expr> {
            if self.list.iter().any(|l| l.0 == name) {
                return None;
            }
            let defs = crate::expand::current_defs();
            let Some(Def::Function { args, .. }) = defs.get(name) else { return None };
            if let Some(a) = args.iter().find(|a| self.part(a, 0).is_none() && *a != "t") {
                let n = pretty(name);
                return fail(format!(
                    "{n} の引数 {} は、この行の状態 {} にありません（{n}(…) の括弧に、入れる式を書いてください）",
                    pretty(a),
                    self.labels()
                ));
            }
            Some(Expr::Apply { name: name.into(), primes: 0, args: args.iter().map(|a| Expr::Var(a.clone())).collect() })
        };
        let step = |n: &Expr| -> Option<Expr> {
            match n {
                Expr::Prime { name, order } => prime(name, *order as usize),
                Expr::Binder { op, var, args, body } if op == "diff" => {
                    if let (true, Some((name, order))) = (var == "t", derivative_of(args, body)) {
                        if self.list.iter().any(|l| l.0 == name) {
                            return prime(&name, order);
                        }
                    }
                    if let Expr::Var(h) | Expr::Apply { name: h, primes: 0, .. } = &**body {
                        if self.part(var, 0).is_some() && crate::expand::function_arity(h).is_some() && !found.borrow().contains(h) {
                            found.borrow_mut().push(h.clone());
                        }
                    }
                    None
                }
                // 名前のままの関数を受ける命令（合成 f ∘ g など）には、引数を補わない
                Expr::Op { args, .. } if args.iter().any(|a| matches!(a, Expr::Var(h) if crate::expand::function_arity(h).is_some())) => Some(n.clone()),
                Expr::Var(name) => full(name),
                _ => None,
            }
        };
        let e = walk(e, &step);
        *energies = found.into_inner();
        if let Some(m) = problem.into_inner() {
            return Err(m);
        }
        self.check_definitions(row, &e)?;
        Ok(self.slots(&e))
    }

    /// 状態の文字を、書けない名前に替える
    fn slots(&self, e: &Expr) -> Expr {
        e.substitute(&|v: &str| self.part(v, 0).map(|k| Expr::Var(slot(k))))
    }

    /// 使う定義の中に、引数でない状態の文字が無いか（あると、その文字は状態と別のものになり、微分も 0 になる）
    fn check_definitions(&self, row: &Row, e: &Expr) -> Result<(), String> {
        let defs = crate::expand::current_defs();
        let mut queue = called_names(e);
        let mut seen: Vec<String> = Vec::new();
        while let Some(name) = queue.pop() {
            if seen.contains(&name) || self.part(&name, 0).is_some() {
                continue;
            }
            let (args, body) = match defs.get(&name) {
                Some(Def::Function { args, body }) => (args.as_slice(), body),
                Some(Def::Value(body)) => (&[][..], body),
                _ => continue,
            };
            let inside = called_names(body);
            if let Some(v) = inside.iter().find(|v| self.part(v, 0).is_some() && !args.contains(v) && !row.params.contains_key(*v)) {
                let list = args.iter().chain([v]).map(|a| pretty(a)).collect::<Vec<_>>().join(", ");
                return Err(format!("{0} の式に、状態 {1} が引数でなく入っています（{0}({list}) = … のように、{1} を引数にしてください）", pretty(&name), pretty(v)));
            }
            queue.extend(inside);
            seen.push(name);
        }
        Ok(())
    }

    /// 展開で数にしてしまったスライダー（定義の中の n など）も「使った」に数える
    fn note_hidden_sliders(&self, row: &Row) {
        let defs = crate::expand::current_defs();
        for name in crate::expand::used() {
            if let Some(Def::Function { body, .. } | Def::Value(body)) = defs.get(&name) {
                let names: Vec<String> = called_names(body).into_iter().filter(|v| row.params.contains_key(v)).collect();
                crate::expand::note_params(&names);
            }
        }
    }

    /// 状態と t の計算する命令
    fn compile(&self, row: &Row, e: &Expr) -> Result<Program, String> {
        let vars = self.vars();
        row.compile(e, &vars.iter().map(String::as_str).collect::<Vec<_>>()).map_err(|m| match m.split_once("（使える変数: #s0") {
            // 「変数 'k' はここでは使えません」は、画面がスライダーを足すボタンに使うので変えない。前に「p′ の式: 」が付くので、
            // 行の全体の文字を集める道（equation.rs の note_row_names。状態の文字もスライダーに数えてしまう）は通らない
            Some((head, _)) => {
                let v = head.split('\'').nth(1).unwrap_or("k");
                format!("{head}（使えるのは、状態 {0}・時間 t・スライダーです。{1}′ = … の式を足すか、{1} をスライダーにしてください）", self.labels(), pretty(v))
            }
            None => m,
        })
    }

    /// 決めていない文字の誤りなら、ほかの式の決めていない文字も知らせる（画面が、まとめてスライダーを足すボタンを出す）
    fn note_missing(&self, row: &Row, shape: &Shape, error: &str) {
        let Some(first) = error.split_once("変数 '").and_then(|(_, r)| r.split_once('\'')).map(|r| r.0) else { return };
        let mut more = vec![first.to_string()];
        for e in &shape.equations {
            for e in self.exprs(row, &e.rhs, &mut Vec::new()).unwrap_or_default() {
                e.collect_vars(&mut more);
            }
        }
        more.retain(|v| v != "t" && !v.starts_with('#') && coord_index(v).is_none());
        crate::eval::note_more_unknown(first, more, row.params);
    }

    /// 数 1 つの式の文を読む。`what` は誤りの文の頭
    fn scalar(&self, row: &Row, text: &str, what: &str, energies: &mut Vec<String>) -> Result<(Expr, Program), String> {
        let es = self.exprs(row, text, energies).map_err(|m| format!("{what}: {m}"))?;
        let [e] = es.as_slice() else { return Err(format!("{what}は、数 1 つの式にしてください（ベクトルは成分ごとに分けて書いてください）")) };
        if matches!(e, Expr::List(..) | Expr::Matrix { .. } | Expr::Tuple(_)) {
            return Err(format!("{what}は、数 1 つの式にしてください（リスト・行列・ベクトルは使えません。成分ごとに分けて書いてください）"));
        }
        let p = self.compile(row, e).map_err(|m| format!("{what}: {m}"))?;
        Ok((e.clone(), p))
    }
}

/// 成分 k の、利用者が書けない名前
fn slot(k: usize) -> String {
    format!("#s{k}")
}

/// 式に出る変数・関数・数列の名前
fn called_names(e: &Expr) -> Vec<String> {
    let out = RefCell::new(Vec::new());
    e.collect_vars(&mut out.borrow_mut());
    e.rewrite(&|n| {
        if let Expr::Apply { name, .. } | Expr::Index { name, .. } | Expr::Prime { name, .. } = n {
            out.borrow_mut().push(name.clone());
        }
        None
    });
    out.into_inner()
}

// ---------------------------------------------------------------------------
// 解く
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq)]
enum Method {
    /// 刻みを自動で決める（1 歩の誤差の許し）
    Auto((f64, f64)),
    Euler,
    /// 半陰的オイラー（成分を順に、新しい値を使って進める）
    Symplectic,
    Rk4,
    /// 半分の刻みで成分を順に進め、残りの半分は逆の順に進める（位置と速さに分かれる系では、半歩ずつずらすリープフロッグ）
    Leapfrog,
    /// 陰的中点: 1 歩の真ん中の点での傾きで進める（真ん中の点は方程式を解いて決める）
    Midpoint,
}

impl Method {
    fn name(self) -> &'static str {
        match self {
            Method::Auto(_) => "ふだんの解き方",
            Method::Euler => "オイラー",
            Method::Symplectic => "半陰的オイラー",
            Method::Rk4 => "4 次のルンゲ・クッタ",
            Method::Leapfrog => "リープフロッグ",
            Method::Midpoint => "陰的中点",
        }
    }
}

/// 1 つの初めの値から、1 つの向きに解く途中の状態
#[derive(Clone)]
struct Run {
    method: Method,
    /// 刻み（向きの符号つき。自動なら使わない）
    h: f64,
    start: f64,
    end: f64,
    /// 進めた歩数
    k: usize,
    /// 点（t と状態。進めた順）
    ts: Vec<f64>,
    ys: Vec<Vec<f64>>,
    /// 今の所
    t: f64,
    y: Vec<f64>,
    /// 終わりまで行けなかった（発散・値なし）
    stopped: bool,
    done: bool,
    pace: Pace,
}

/// 続けて進める歩数と、歩の間の埋め方
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pace {
    /// この歩数の間は、時間を見ない
    chunk: usize,
    /// ふだんの解き方の 1 歩を、いつも 4 つに分ける（密な出力は 4 次の多項式なので、5 点からそのまま元に戻せる。[`Path::dense`]）
    even: bool,
}

impl Run {
    fn new(method: Method, h: f64, start: f64, end: f64, y: &[f64], pace: Pace) -> Run {
        let ys = y.iter().map(|v| vec![*v]).collect();
        Run { method, h: h * (end - start).signum(), start, end, k: 0, ts: vec![start], ys, t: start, y: y.to_vec(), stopped: false, done: start == end, pace }
    }

    fn push(&mut self, t: f64, y: &[f64]) -> Result<(), String> {
        let full = self.ts.len() == self.ts.capacity();
        if full && (self.ts.try_reserve(self.ts.len()).is_err() || self.ys.iter_mut().any(|c| c.try_reserve(c.len()).is_err())) {
            return Err(format!("解が長くて、覚えておく場所が足りません（t = {} まで計算しました。計算する時間を短くしてください）", num(self.t)));
        }
        self.ts.push(t);
        for (c, v) in self.ys.iter_mut().zip(y) {
            c.push(*v);
        }
        Ok(())
    }

    /// 終わりか、時間が来るまで進める
    fn advance(&mut self, f: &mut dyn FnMut(f64, &[f64], &mut [f64]), order: &[Vec<usize>], job: &timing::Job) -> Result<(), String> {
        while !self.done {
            match self.method {
                Method::Auto(tol) => self.auto(f, tol)?,
                _ => self.fixed(f, order)?,
            }
            if job.out_of_time() {
                break;
            }
        }
        Ok(())
    }

    /// `CHUNK` 歩ずつ解く（区切る所は歩数だけで決まるので、時間で中断しても同じ結果になる）
    fn auto(&mut self, f: &mut dyn FnMut(f64, &[f64], &mut [f64]), tol: (f64, f64)) -> Result<(), String> {
        let opt = Options { limit: 1e150, chord: 0.0, max_arc: f64::INFINITY, arc_dims: 0, max_steps: usize::MAX };
        let (t, y) = (self.t, self.y.clone());
        let mut steps = 0;
        let mut failed = None;
        // 成分ごとの、これまでの最小・最大（歩の間を何点で埋めるかの物差し）
        let mut span: Vec<(f64, f64)> = self.ys.iter().map(|c| c.iter().rev().take(1024).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)))).collect();
        let mut at = vec![0.0; y.len()];
        solve_with_tol(f, t, &y, self.end, opt, tol, &mut |s: &Step| {
            let mut big = 0.0f64;
            for (r, (a, b)) in span.iter_mut().zip(s.y0.iter().zip(s.y1)) {
                *r = (r.0.min(*b), r.1.max(*b));
                let size = (r.1 - r.0).max(1e-9 * r.0.abs().max(r.1.abs()));
                if size > 0.0 {
                    big = big.max((a - b).abs() / size);
                }
            }
            let m = if self.pace.even {
                4
            } else if self.ts.len() < PLENTY { ((50.0 * big).ceil() as usize).clamp(1, 16) } else { 1 };
            for j in 1..m {
                let q = j as f64 / m as f64;
                s.at(q, &mut at);
                failed = failed.take().or(self.push(s.t0 + q * s.h, &at).err());
            }
            failed = failed.take().or(self.push(s.t1, s.y1).err());
            self.t = s.t1;
            self.y.copy_from_slice(s.y1);
            steps += 1;
            steps < self.pace.chunk && failed.is_none()
        });
        if let Some(m) = failed {
            return Err(m);
        }
        self.k += steps;
        let far = self.y.iter().any(|v| v.abs() > 1e150);
        let there = (self.end - self.t) * (self.end - self.start).signum() <= 0.0;
        self.stopped = !there && (far || steps < self.pace.chunk);
        self.done = there || self.stopped;
        Ok(())
    }

    /// 決まった刻みで進める（`order` は半陰的オイラーの、成分を進める順。同じ組の成分はまとめて進める）
    fn fixed(&mut self, f: &mut dyn FnMut(f64, &[f64], &mut [f64]), order: &[Vec<usize>]) -> Result<(), String> {
        let n = self.y.len();
        let h = self.h;
        let total = ((self.end - self.start) / h * (1.0 + 1e-12) + 1e-9).floor() as usize;
        let stride = total.div_ceil(PLENTY).max(1);
        let (mut a, mut b, mut c, mut d, mut y) = (vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n], vec![0.0; n]);
        for _ in 0..self.pace.chunk {
            if self.k >= total {
                self.done = true;
                return Ok(());
            }
            let t = self.start + self.k as f64 * h;
            match self.method {
                Method::Symplectic => {
                    y.copy_from_slice(&self.y);
                    for group in order {
                        f(t, &y, &mut a);
                        group.iter().for_each(|&i| y[i] += h * a[i]);
                    }
                }
                Method::Leapfrog => {
                    y.copy_from_slice(&self.y);
                    for (group, t) in order.iter().map(|i| (i, t)).chain(order.iter().rev().map(|i| (i, t + h))) {
                        f(t, &y, &mut a);
                        group.iter().for_each(|&i| y[i] += h / 2.0 * a[i]);
                    }
                }
                Method::Midpoint => {
                    if middle(f, t + h / 2.0, &self.y, h / 2.0, &mut b) {
                        for i in 0..n {
                            y[i] = 2.0 * b[i] - self.y[i];
                        }
                    } else {
                        y.fill(f64::NAN);
                    }
                }
                Method::Rk4 => {
                    let mid = |k: &[f64], w: f64, y0: &[f64], out: &mut Vec<f64>| out.iter_mut().zip(y0.iter().zip(k)).for_each(|(o, (y, k))| *o = y + w * k);
                    f(t, &self.y, &mut a);
                    mid(&a, h / 2.0, &self.y, &mut y);
                    f(t + h / 2.0, &y, &mut b);
                    mid(&b, h / 2.0, &self.y, &mut y);
                    f(t + h / 2.0, &y, &mut c);
                    mid(&c, h, &self.y, &mut y);
                    f(t + h, &y, &mut d);
                    for i in 0..n {
                        y[i] = self.y[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]);
                    }
                }
                _ => {
                    f(t, &self.y, &mut a);
                    for i in 0..n {
                        y[i] = self.y[i] + h * a[i];
                    }
                }
            }
            if y.iter().any(|v| !v.is_finite() || v.abs() > 1e150) {
                (self.stopped, self.done) = (true, true);
                return Ok(());
            }
            self.k += 1;
            self.t = self.start + self.k as f64 * h;
            self.y.copy_from_slice(&y);
            if self.k % stride == 0 || self.k == total {
                let now = self.y.clone();
                self.push(self.t, &now)?;
            }
        }
        Ok(())
    }
}

/// 方程式 m = y + w·f(t, m) を解いて `m` に書く（陰的中点の、1 歩の真ん中の点）。くり返しの代入で決まらなければニュートン法。解けなければ偽
fn middle(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), t: f64, y: &[f64], w: f64, m: &mut [f64]) -> bool {
    let n = y.len();
    let size = y.iter().fold(f64::MIN_POSITIVE, |a, v| a.max(v.abs()));
    let mut k = vec![0.0; n];
    m.copy_from_slice(y);
    let mut before = f64::INFINITY;
    for _ in 0..60 {
        f(t, m, &mut k);
        let gap = (0..n).map(|i| (y[i] + w * k[i] - m[i]).abs()).fold(0.0f64, |a, v| if v.is_nan() { f64::INFINITY } else { a.max(v) });
        if !gap.is_finite() || (gap >= 0.7 * before && gap > 1e-13 * size) {
            break;
        }
        (0..n).for_each(|i| m[i] = y[i] + w * k[i]);
        if gap <= 1e-16 * size || gap >= 0.7 * before {
            return true;
        }
        before = gap;
    }
    // ニュートン法: (I − w·∂f/∂m) d = y + w·f(m) − m
    m.copy_from_slice(y);
    for _ in 0..50 {
        f(t, m, &mut k);
        let base = k.clone();
        let mut a: Vec<Vec<f64>> = (0..n).map(|i| [vec![0.0; n], vec![y[i] + w * base[i] - m[i]]].concat()).collect();
        for j in 0..n {
            let (old, d) = (m[j], 1e-7 * m[j].abs().max(1e-3 * size));
            m[j] = old + d;
            f(t, m, &mut k);
            m[j] = old;
            (0..n).for_each(|i| a[i][j] = f64::from(u8::from(i == j)) - w * (k[i] - base[i]) / d);
        }
        for c in 0..n {
            let Some(p) = (c..n).max_by(|p, q| a[*p][c].abs().total_cmp(&a[*q][c].abs())) else { return false };
            if !(a[p][c].abs() > 0.0) || !a[p][c].is_finite() {
                return false;
            }
            a.swap(c, p);
            for i in (0..n).filter(|i| *i != c) {
                let r = a[i][c] / a[c][c];
                (c..=n).for_each(|j| a[i][j] -= r * a[c][j]);
            }
        }
        let d: Vec<f64> = (0..n).map(|i| a[i][n] / a[i][i]).collect();
        (0..n).for_each(|i| m[i] += d[i]);
        let most = d.iter().fold(0.0f64, |a, v| if v.is_nan() { f64::INFINITY } else { a.max(v.abs()) });
        if !most.is_finite() {
            return false;
        }
        if most <= 1e-14 * m.iter().fold(size, |a, v| a.max(v.abs())) {
            return true;
        }
    }
    false
}

/// 半陰的オイラーの、成分を進める順。$q' = p,\ p' = -\sin q$ のように 2 つの組に分かれて、互いに相手だけで決まるなら、
/// 後の組（速さ）→ 前の組（位置）。分かれなければ書いた順（`false`）
fn sweep(rhs: &[Expr]) -> (Vec<usize>, bool) {
    let n = rhs.len();
    let linked = |i: usize, j: usize| i != j && (rhs[i].uses_var(&slot(j)) || rhs[j].uses_var(&slot(i)));
    let mut side: Vec<Option<bool>> = vec![None; n];
    for first in 0..n {
        if side[first].is_some() {
            continue;
        }
        side[first] = Some(false);
        let mut queue = vec![first];
        while let Some(i) = queue.pop() {
            for j in (0..n).filter(|j| linked(i, *j)) {
                match (side[i], side[j]) {
                    (Some(s), None) => {
                        side[j] = Some(!s);
                        queue.push(j);
                    }
                    (a, b) if a == b => return ((0..n).collect(), false),
                    _ => {}
                }
            }
        }
    }
    ((0..n).filter(|i| side[*i] == Some(true)).chain((0..n).filter(|i| side[*i] != Some(true))).collect(), true)
}

/// 解 1 本（時刻の小さい順。過去へ解いた分と未来へ解いた分をつないだもの）
#[derive(Clone)]
struct Path {
    method: Method,
    ts: Vec<f64>,
    ys: Vec<Vec<f64>>,
    /// 初めの点の番号
    origin: usize,
    /// 終わりまで行けずに止まった所（番号）
    stops: Vec<usize>,
}

impl Path {
    fn join(back: &Run, ahead: &Run) -> Path {
        let flip = |a: &[f64], b: &[f64]| a.iter().skip(1).rev().chain(b).copied().collect::<Vec<f64>>();
        let ts = flip(&back.ts, &ahead.ts);
        let ys = back.ys.iter().zip(&ahead.ys).map(|(a, b)| flip(a, b)).collect();
        let stops = [(back.stopped, 0), (ahead.stopped, ts.len() - 1)].iter().filter(|s| s.0).map(|s| s.1).collect();
        Path { method: ahead.method, origin: back.ts.len() - 1, ts, ys, stops }
    }

    /// すべての点での式の値
    fn values(&self, p: &Program) -> Vec<f64> {
        let mut out = vec![0.0; self.ts.len()];
        let cols: Vec<&[f64]> = self.ys.iter().chain([&self.ts]).map(Vec::as_slice).collect();
        p.eval_batch_real(&cols, &mut out);
        out
    }

    /// 時刻 t での成分 `c` の値を、1 歩の 5 点を通る 4 次の多項式で（[`Pace::even`] で解いた、ふだんの解き方だけ。外は `NaN`）
    fn dense(&self, c: usize, t: f64) -> f64 {
        let (n, ys) = (self.ts.len(), &self.ys[c]);
        if n == 0 || !(t >= self.ts[0] && t <= self.ts[n - 1]) {
            return f64::NAN;
        }
        let k = self.ts.partition_point(|s| *s < t);
        if self.ts[k] == t {
            return ys[k];
        }
        // 歩の境目は、初めの点から 4 つおき（過去の側も）
        let o = self.origin;
        let from = if k > o { o + (k - 1 - o) / 4 * 4 } else { o - (o - k).div_ceil(4).max(1) * 4 };
        let (ts, ys) = (&self.ts[from..=from + 4], &ys[from..=from + 4]);
        let q = (t - ts[0]) / (ts[4] - ts[0]) * 4.0;
        // 等間隔の 5 点のラグランジュの補間
        (0..5usize).map(|j| ys[j] * (0..5usize).filter(|i| *i != j).map(|i| (q - i as f64) / (j as f64 - i as f64)).product::<f64>()).sum()
    }

    /// 時刻 t での値（点の間は直線。外は `None`）
    fn at(&self, vs: &[f64], t: f64) -> Option<f64> {
        let k = self.ts.partition_point(|s| *s < t);
        if self.ts.get(k) == Some(&t) {
            return Some(vs[k]);
        }
        if k == 0 || k == self.ts.len() {
            return None;
        }
        let q = (t - self.ts[k - 1]) / (self.ts[k] - self.ts[k - 1]);
        Some(vs[k - 1] + q * (vs[k] - vs[k - 1]))
    }
}

/// 解く頼み
struct Task<'a> {
    order: &'a [Vec<usize>],
    inits: &'a [Vec<f64>],
    t0: f64,
    range: (f64, f64),
    methods: &'a [Method],
    h: f64,
    pace: Pace,
}

/// 右辺 `f` を、全部の解き方・初めの値で解く（前の頼みの続きがあれば、そこから）。答えは、解き方の順・初めの値の順
fn solve(f: &mut dyn FnMut(f64, &[f64], &mut [f64]), task: &Task, key: &str) -> Result<Vec<Path>, String> {
    let fresh = || -> Vec<Run> {
        let each = |m: Method, y: &Vec<f64>| [task.range.0, task.range.1].map(|end| Run::new(m, task.h, task.t0, end, y, task.pace));
        task.methods.iter().flat_map(|m| task.inits.iter().flat_map(move |y| each(*m, y))).collect()
    };
    let runs: Rc<Vec<Run>> = match timing::resume::<Rc<Vec<Run>>>(key) {
        timing::Resumed::Done(r) | timing::Resumed::Paused(r) => r,
        timing::Resumed::Continue(r) => {
            let mut runs = r.map_or_else(fresh, |r| Rc::try_unwrap(r).unwrap_or_else(|r| (*r).clone()));
            let job = timing::job();
            for r in runs.iter_mut().filter(|r| !r.done) {
                r.advance(f, task.order, &job)?;
                if job.out_of_time() {
                    break;
                }
            }
            Rc::new(runs)
        }
    };
    let waiting = runs.iter().find(|r| !r.done);
    timing::save(key, runs.clone(), waiting.is_none());
    if let Some(r) = waiting {
        let left = runs.iter().filter(|r| !r.done).count();
        let more = if left > 1 { format!("（あと {left} 本）") } else { String::new() };
        timing::note_unfinished(&format!("{} t = {} まで{more}", r.method.name(), num(r.t)));
    }
    Ok(runs.chunks(2).map(|p| Path::join(&p[0], &p[1])).collect())
}

// ---------------------------------------------------------------------------
// 行
// ---------------------------------------------------------------------------

/// 系の行を解いて描く
pub fn row(row: &Row) -> Result<Shaped, String> {
    if let Some(shaped) = vectors::row(row) {
        return shaped;
    }
    let numbered = numbered::row(row)?;
    if !matches!(numbered, Shaped::No) {
        return Ok(numbered);
    }
    let Some(shape) = read(row.source) else { return Ok(Shaped::No) };
    let names: Vec<&str> = shape.equations.iter().map(|e| e.name.as_str()).collect();
    if names.iter().all(|n| is_coord(n, row.space.dims)) {
        return Ok(complete(row, &shape));
    }
    // 関数の等式 f' = g（左の文字が全部、ほかの行で決めた名前）は今までの道
    if names.iter().all(|n| defined(n)) {
        return Ok(Shaped::No);
    }
    if let Some(n) = names.iter().find(|n| defined(n)) {
        return Err(format!("{0} は、ほかの行で決めた名前です。微分方程式の状態には、まだ使っていない文字を書いてください（{0} の行を消すか、名前を変えてください）", pretty(n)));
    }
    if names.contains(&"t") {
        return Err("t は時間なので、状態の名前には使えません（別の文字にしてください）".into());
    }
    if let Some(p) = shape.odd.first() {
        let head = p.split(['\'', '′']).next().unwrap_or("").trim();
        if matches!(head, "i" | "e" | "pi" | "π") && p.contains(['\'', '′']) {
            return Err(format!("{} は決まった数なので、状態の名前には使えません（別の文字にしてください）", if head == "pi" { "π" } else { head }));
        }
        return Err(format!("「{}」は、導関数の式（q' = …）でも、初めの条件（q(0) = …）でも、時間の範囲（0 ≤ t ≤ 30）でもありません", p.trim()));
    }
    system(row, &shape)
}

/// 座標だけの系: 引数を省いた $\frac{\partial H}{\partial y}$ に引数を補った文にして今までの道へ。補う所が無ければ `No`
fn complete(row: &Row, shape: &Shape) -> Shaped {
    if !row.source.contains("@diff(") || !shape.odd.is_empty() {
        return Shaped::No;
    }
    use crate::parser::Tok;
    let Ok(toks) = crate::parser::tokenize(row.source) else { return Shaped::No };
    let defs = crate::expand::current_defs();
    let mut out: Vec<String> = row.source.chars().map(String::from).collect();
    let mut changed = false;
    for (k, t) in toks.iter().enumerate() {
        let Tok::Var(name) = &t.tok else { continue };
        let Some(Def::Function { args, .. }) = defs.get(name) else { continue };
        // すぐ前が @diff(座標) の閉じ括弧で、後ろに引数が無い
        let before: String = row.source.chars().take(t.pos).collect();
        let var = before.trim_end().strip_suffix(')').and_then(|b| b.rsplit_once("@diff(")).map(|(_, v)| v.split(',').next().unwrap_or(v).trim());
        let open = toks.get(k + 1).is_some_and(|n| n.tok == Tok::LParen || n.tok == Tok::Prime);
        if args.len() < 2 || open || !var.is_some_and(|v| is_coord(v, row.space.dims)) || !args.iter().all(|a| is_coord(a, row.space.dims) || a == "t") {
            continue;
        }
        // 名前の終わり（`H_1`・`{alpha}` もあるので、次の字句の前の、空白でない字）
        let end = toks.get(k + 1).map_or(out.len(), |n| n.pos).min(out.len());
        let Some(last) = (t.pos..end).rev().find(|j| !out[*j].trim().is_empty()) else { continue };
        out[last] = format!("{}({})", out[last], args.join(","));
        changed = true;
    }
    if changed { Shaped::Rewrite(out.concat()) } else { Shaped::No }
}

/// 図の軸に出す式の組 1 つ
struct Plane {
    /// 出す名前
    names: Vec<String>,
    programs: Vec<Program>,
    /// 状態そのものなら、その番号
    states: Vec<Option<usize>>,
}

/// 見張る量 1 つ
struct Watch {
    name: String,
    program: Program,
    /// 式の、足し算の項ごと（ずれをくらべる大きさ）
    terms: Vec<Program>,
    /// 時間の変化率の項（∂W/∂q · q′, …, ∂W/∂t）。微分できなければ `None`
    rate: Option<Vec<Program>>,
}

fn system(row: &Row, shape: &Shape) -> Result<Shaped, String> {
    system_with(row, shape, &|_, _, _| {})
}

/// [`system`] に、解き終わった後の絵の書き足し `more`（絵・初めの解・状態ごとの変化率）を付けたもの
fn system_with(row: &Row, shape: &Shape, more: &dyn Fn(&mut Scene, &Path, &[Program])) -> Result<Shaped, String> {
    for (k, e) in shape.equations.iter().enumerate() {
        if shape.equations[..k].iter().any(|p| p.name == e.name) {
            return Err(format!("{} の式が 2 つあります（1 つにしてください）", pretty(&e.name)));
        }
    }
    let names = Names::new(&shape.equations);
    let n = names.parts.len();
    let mut energies = Vec::new();
    let mut rhs: Vec<Expr> = Vec::new();
    for e in &shape.equations {
        rhs.extend((1..e.order).map(|j| Expr::Var(slot(names.part(&e.name, j).unwrap_or(0)))));
        let what = format!("{}{} の式", pretty(&e.name), primes(e.order));
        rhs.push(names.scalar(row, &e.rhs, &what, &mut energies).inspect_err(|m| names.note_missing(row, shape, m))?.0);
    }
    let programs = rhs.iter().map(|e| names.compile(row, e)).collect::<Result<Vec<_>, _>>()?;

    // 初めの条件・時間
    let mut start = initial(row, shape, &names)?;
    let range = time(row, shape, &mut start)?;
    let kind = format!("微分方程式の系: 状態 {}", names.labels());
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }

    // 図の軸・見張る量・解き方
    let planes = planes(row, &names)?;
    let watches = watches(row, &names, &rhs, &energies)?;
    let on = |key: &str| row.settings.on(key, false);
    let h = match row.settings.text("h") {
        Some(t) => row.number(t, "解き方を比べる刻み h")?,
        None => 0.1,
    };
    let rivals: Vec<Method> =
        [("euler", Method::Euler), ("symplectic", Method::Symplectic), ("leapfrog", Method::Leapfrog), ("midpoint", Method::Midpoint), ("rk4", Method::Rk4)].into_iter().filter(|m| on(m.0)).map(|m| m.1).collect();
    if !rivals.is_empty() && h <= 0.0 {
        return Err("解き方を比べる刻み h は、正の数にしてください（例: 0.1）".into());
    }
    let methods: Vec<Method> = [Method::Auto(TOL)].into_iter().chain(rivals.iter().copied()).collect();
    let (order, split) = sweep(&rhs);
    let groups: Vec<Vec<usize>> = order.iter().map(|k| vec![*k]).collect();
    let task = Task { order: &groups, inits: &start.values, t0: start.t0, range, methods: &methods, h, pace: Pace { chunk: CHUNK, even: false } };
    // 鍵: 定義を展開した式・スライダーの値・数の全部（`Row::key` には定義の中身が入らない）
    let key = |what: &str, methods: &[Method]| timing::digest(&[&"states", &what, &rhs, &row.params, &start.values, &start.t0, &range, &methods, &h]);
    let paths = solve(&mut crate::ode_rhs(&programs), &task, &key("解", &methods))?;
    // 確かめの計算（許しを 1000 倍にしたもの）
    let check = if row.coarse {
        None
    } else {
        let task = Task { inits: &start.values[..1], methods: &[Method::Auto(LOOSE)], ..task };
        Some(solve(&mut crate::ode_rhs(&programs), &task, &key("確かめ", task.methods))?.remove(0))
    };

    let mut s = Scene::new(format!("{kind}（{} ≤ t ≤ {}）", num(range.0), num(range.1)));
    let axes = planes.iter().map(|p| ["横 ", "縦 ", "高さ "].iter().zip(&p.names).map(|(a, n)| format!("{a}{n}")).collect::<Vec<_>>().join("・"));
    s.note(axes.collect::<Vec<_>>().join(" ／ "));
    start.notes(&mut s, &names);
    let shared: Vec<String> = names.list.iter().filter(|l| row.params.contains_key(&l.0)).map(|l| pretty(&l.0)).collect();
    if !shared.is_empty() {
        s.note(format!("{} は、この行では状態です（同じ名前のスライダーは、右の式では使いません）", shared.join(", ")));
    }

    draw(row, &mut s, &planes, &paths, start.values.len());
    graphs(row, &mut s, &names, &watches, &paths, start.values.len());
    more(&mut s, &paths[0], &programs);
    if let [plane, ..] = planes.as_slice() {
        s.handles.extend(start.handle(row, &names, plane, &paths[0]));
    }

    // 分かったこと
    let main = &paths[0];
    let mut dy = vec![0.0; n];
    crate::ode_rhs(&programs)(start.t0, &start.values[0], &mut dy);
    let still = rhs.iter().all(|e| !e.uses_var("t")) && dy.iter().all(|v| *v == 0.0);
    if still {
        s.note("初めの点は、動かない点です（どの状態も変わりません。初めの値を変えてみてください）");
    }
    if let Some(k) = dy.iter().position(|v| !v.is_finite()) {
        s.note(format!("初めの点で {}′ の式の値がありません（0 での割り算・負の数の平方根など。初めの値を変えてください）", names.label(k)));
    } else {
        for &k in &main.stops {
            s.note(format!("t = {} で止まりました（値が発散したか、式の値がなくなりました）", num(main.ts[k])));
        }
    }
    for w in &watches {
        watched(&mut s, w, &paths, start.values.len(), still, h);
    }
    if !rivals.is_empty() {
        s.note(format!("解き方の比べ: 色の違う線は、刻み h = {} のわざと粗い計算です（ずれは解き方のもので、式の性質ではありません）", num(h)));
        if rivals.contains(&Method::Symplectic) {
            let list = order.iter().map(|k| names.label(*k)).collect::<Vec<_>>().join(" → ");
            s.note(if split {
                format!("半陰的オイラーは、{list} の順に、新しい値を使って進めます")
            } else {
                format!("半陰的オイラーは、{list} の順に進めます（状態が 2 つの組に分かれないので、保存量を保つ性質は期待できません）")
            });
        }
        if rivals.contains(&Method::Leapfrog) {
            let own = rhs.iter().enumerate().any(|(k, e)| e.uses_var(&slot(k)));
            s.note(if split && !own {
                "リープフロッグは、片方の組を半歩 → もう片方を 1 歩 → 初めの組を残りの半歩、と進めます".to_string()
            } else {
                "リープフロッグは、状態を順に半歩ずつ、逆の順に残りの半歩ずつ進めます（互いに相手だけで決まる 2 つの組に分かれないので、保存量を保つ性質は期待できません）".to_string()
            });
        }
        if rivals.contains(&Method::Midpoint) {
            s.note("陰的中点は、1 歩の真ん中の点を方程式を解いて決め、そこでの傾きで進めます（2 次式の保存量は、刻みが粗くても保たれます）");
        }
        if watches.is_empty() {
            for (m, p) in methods.iter().zip(paths.chunks(start.values.len())).skip(1) {
                if let Some((t, d)) = apart(main, &p[0]) {
                    s.note(format!("{}は、t = {} でふだんの解き方から {} ずれています", m.name(), num(t), num(d)));
                }
            }
        }
    }
    if let Some(t) = check.and_then(|c| unsure(main, &c)) {
        s.note(format!("t = {} あたりから先は、計算の誤差が大きく育って、値は当てになりません（許す誤差を 1000 倍にした計算と 1 % 以上違います）", num(t)));
    }
    if main.ts.len() > 100_000 {
        s.note("変化がとても速いので、線が重なって見えます（行の終わりに 0 ≤ t ≤ 1 のように書くと、計算する時間を短くできます）");
    }
    Ok(Shaped::Scene(s))
}

/// 初めの値
struct Start {
    t0: f64,
    /// 初めの点を決める条件があったか
    given: bool,
    /// 初めの値の組（リストの値は組み合わせ）
    values: Vec<Vec<f64>>,
    /// 成分ごとの、条件の値の文（書いていなければ `None`）
    texts: Vec<Option<Arg>>,
}

/// 書いていない成分の値を入れる設定の鍵
fn init_key((name, order): &(String, usize)) -> String {
    if *order == 0 { format!("init.{name}") } else { format!("init.{name}.{order}") }
}

fn initial(row: &Row, shape: &Shape, names: &Names) -> Result<Start, String> {
    let mut out = Start { t0: 0.0, given: false, values: vec![Vec::new()], texts: vec![None; names.parts.len()] };
    let mut lists: Vec<Vec<f64>> = Vec::new();
    for c in &shape.conditions {
        let label = format!("{}{}", pretty(&c.name), primes(c.order));
        let Some(k) = names.part(&c.name, c.order) else {
            return Err(if names.part(&c.name, 0).is_some() {
                format!("条件 {label}(…) は書けません（条件に書けるのは {} です）", names.labels())
            } else {
                format!("条件 {label}(…) の {0} は、この行の状態ではありません（{0}' = … の式を足すか、{1} の条件を書いてください）", pretty(&c.name), names.labels())
            });
        };
        let at = row.number(&c.at, &format!("条件 {label}(…) の時刻"))?;
        if out.given && at != out.t0 {
            return Err(format!("初めの条件の時刻をそろえてください（{} と {} があります。2 つの時刻の条件から解く形は、x, y, z の式だけで使えます）", num(out.t0), num(at)));
        }
        (out.given, out.t0) = (true, at);
        if out.texts[k].replace(c.value.clone()).is_some() {
            return Err(format!("条件 {label}({}) が 2 回書かれています", num(at)));
        }
    }
    for (k, part) in names.parts.iter().enumerate() {
        let what = format!("{} の初めの値", names.label(k));
        lists.push(match &out.texts[k] {
            Some(a) => {
                let only = || format!("{what}は、数とスライダーだけで書いてください（ほかの状態や x は使えません）");
                // 状態の文字（ほかの行での誤り）・座標は、初めの値には使えない
                let es = row.exprs(&a.text).map_err(|m| if m.contains("の行の状態です") { only() } else { format!("{what}: {m}") })?;
                let items: Vec<Expr> = es.into_iter().flat_map(|e| if let Expr::List(v, ..) = e { v } else { vec![e] }).collect();
                let mut vs = Vec::new();
                for e in &items {
                    let p = row.compile(e, &[]).map_err(|m| if m.starts_with("変数 '") { format!("{what}: {m}") } else { only() })?;
                    let mut v = [f64::NAN];
                    p.eval_batch_real(&[], &mut v);
                    if !v[0].is_finite() {
                        return Err(format!("{what}は、有限の実数にしてください"));
                    }
                    vs.push(v[0]);
                }
                if vs.is_empty() {
                    return Err(format!("{what}がありません"));
                }
                vs
            }
            // 今までの道と同じ既定: 状態は 1、その導関数は 0
            None => vec![row.settings.number(&init_key(part), shape.first.get(k).copied().unwrap_or(if part.1 == 0 { 1.0 } else { 0.0 }))],
        });
    }
    for vs in &lists {
        out.values = out.values.iter().flat_map(|p| vs.iter().map(move |v| [p.as_slice(), &[*v]].concat())).collect();
    }
    Ok(out)
}

/// 計算する時間の範囲（行に書いたもの → ⚙ → 初めの時刻から 30）。範囲は初めの時刻を必ず含む
fn time(row: &Row, shape: &Shape, start: &mut Start) -> Result<(f64, f64), String> {
    let (a, b) = match &shape.range {
        Some((a, b)) => (Some(row.number(a, "時間の範囲の始まり")?), Some(row.number(b, "時間の範囲の終わり")?)),
        None => {
            let end = |key: &str, what: &str| row.settings.text(key).filter(|t| !t.trim().is_empty()).map(|t| row.number(t, what)).transpose();
            (end("from", "時間の範囲の始まり")?, end("to", "時間の範囲の終わり")?)
        }
    };
    if !start.given {
        // 条件の無い行の初めの時刻は 0（範囲の外なら、範囲の始まり）
        let lo = a.unwrap_or(0.0);
        start.t0 = if lo > 0.0 || b.is_some_and(|b| b < 0.0) { lo } else { 0.0 };
    }
    let lo = a.unwrap_or(start.t0);
    let hi = b.unwrap_or(lo.max(start.t0) + SPAN);
    if hi <= lo {
        return Err(format!("時間の範囲は、始まりを終わりより小さくしてください（今は {} から {}）", num(lo), num(hi)));
    }
    Ok((lo.min(start.t0), hi.max(start.t0)))
}

impl Start {
    /// 決めていない初めの値の注と、条件を足すボタン
    fn notes(&self, s: &mut Scene, names: &Names) {
        let missing: Vec<usize> = (0..names.parts.len()).filter(|k| self.texts[*k].is_none()).collect();
        if missing.is_empty() {
            return;
        }
        let at = num(self.t0);
        let list = missing.iter().map(|k| format!("{}({at}) = {}", names.label(*k), num(self.values[0][*k]))).collect::<Vec<_>>().join(", ");
        s.note(format!("初めの条件が書いていないので、仮に {list} としました"));
        let add: String = missing
            .iter()
            .map(|&k| format!(",{}{}\\left({}\\right)={}", latex(&names.parts[k].0).trim_end(), "'".repeat(names.parts[k].1), self.t0, self.values[0][k]))
            .collect();
        s.actions.push(Action { label: "初めの条件を行に足す".into(), what: Act::Append(add) });
    }

    /// 初めの点をつかめるようにする（軸が状態そのもので、値が数かスライダー 1 つのとき）
    fn handle(&self, row: &Row, names: &Names, plane: &Plane, path: &Path) -> Option<InputPoint> {
        let mut write = [Write::None, Write::None, Write::None];
        for (w, state) in write.iter_mut().zip(&plane.states) {
            let Some(k) = state else { continue };
            *w = match &self.texts[*k] {
                Some(a) => row.handle(a, [0.0; 3]).map_or(Write::None, |h| h.write[0].clone()),
                None => Write::Setting(init_key(&names.parts[*k])),
            };
        }
        let at = plane.point(path, path.origin);
        write.iter().any(|w| *w != Write::None).then(|| InputPoint { at: row.place(&at), write, within: None })
    }
}

impl Plane {
    /// `k` 番目の点の、元の座標
    fn point(&self, path: &Path, k: usize) -> P3 {
        let cols: Vec<[f64; 1]> = path.ys.iter().map(|c| [c[k]]).chain([[path.ts[k]]]).collect();
        let cols: Vec<&[f64]> = cols.iter().map(|c| &c[..]).collect();
        let mut out = [0.0; 3];
        for (o, p) in out.iter_mut().zip(&self.programs) {
            p.eval_batch_real(&cols, std::slice::from_mut(o));
        }
        out
    }
}

/// 軸に出す量（⚙ の `axes`。`;` で組を並べると、組ごとに 1 つの動く点）
fn planes(row: &Row, names: &Names) -> Result<Vec<Plane>, String> {
    let dims = if row.flat { 2 } else { 3 };
    let text = row.settings.text("axes").map(str::trim).filter(|t| !t.is_empty());
    let build = |parts: Vec<(String, Expr, Program)>| Plane {
        states: parts.iter().map(|p| if let Expr::Var(v) = &p.1 { (0..names.parts.len()).find(|k| slot(*k) == *v) } else { None }).collect(),
        names: parts.iter().map(|p| p.0.clone()).collect(),
        programs: parts.into_iter().map(|p| p.2).collect(),
    };
    let Some(text) = text else {
        // 状態そのもの → 導関数の順。x, y（, z）がそろっていれば、その順
        let mut order: Vec<usize> = (0..names.parts.len()).collect();
        order.sort_by_key(|k| names.parts[*k].1);
        if let Some(own) = ["x", "y", "z"][..dims].iter().map(|c| names.part(c, 0)).collect::<Option<Vec<_>>>() {
            order = own;
        }
        order.truncate(dims);
        let mut parts = Vec::new();
        if names.parts.len() == 1 {
            let t = Expr::Var("t".into());
            parts.push(("t".to_string(), t.clone(), names.compile(row, &t)?));
        }
        for k in order {
            let e = Expr::Var(slot(k));
            parts.push((names.label(k), e.clone(), names.compile(row, &e)?));
        }
        return Ok(vec![build(parts)]);
    };
    let broken = || format!("軸に出す量「{text}」は、q, p のように {dims} つまでの式をカンマで並べてください");
    super::split_outside(text, ';')
        .ok_or_else(broken)?
        .iter()
        .filter(|g| !g.text.is_empty())
        .map(|g| {
            let mut items = super::split_args(&g.text).ok_or_else(broken)?;
            if items.len() > dims {
                return Err(broken());
            }
            // 1 つだけなら、時間を横に
            if items.len() == 1 {
                items.insert(0, Arg { text: "t".into(), at: 0 });
            }
            let parts = items.iter().map(|a| names.scalar(row, &a.text, "軸に出す量", &mut Vec::new()).map(|(e, p)| (shown(&a.text), e, p)));
            Ok(build(parts.collect::<Result<Vec<_>, String>>()?))
        })
        .collect()
}

/// 要らない括弧を外す: `((p²)/(2))-cos q` → `p²/2-cos q`、`((p²+q²)/2)` → `(p²+q²)/2`（`sin(q)` の括弧は残す）
fn unwrapped(text: String) -> String {
    let mut c: Vec<char> = text.chars().collect();
    'again: loop {
        for a in 0..c.len() {
            if c[a] != '(' {
                continue;
            }
            // 合う閉じ括弧と、この括弧のすぐ中の演算
            let (mut depth, mut b, mut sum, mut product) = (0i32, None, false, false);
            for (k, x) in c.iter().enumerate().skip(a) {
                match x {
                    '(' => depth += 1,
                    ')' => depth -= 1,
                    '+' | '-' | ',' | ' ' if depth == 1 => sum = true,
                    '/' | '*' if depth == 1 => product = true,
                    _ => {}
                }
                if depth == 0 {
                    b = Some(k);
                    break;
                }
            }
            let Some(b) = b else { return text };
            let whole = a == 0 && b == c.len() - 1;
            let (before, after) = (a.checked_sub(1).map(|k| c[k]), c.get(b + 1).copied());
            let left = !before.is_some_and(|x| x.is_alphanumeric() || "^})".contains(x) || (product && x == '/'));
            // `cos (q) p` を `cos q p` にすると、cos(qp) と読めてしまう
            let function = before == Some(' ') && a >= 2 && c[a - 2].is_alphanumeric() && after.is_some_and(|x| !"+-,/)".contains(x));
            let right = !function && !after.is_some_and(|x| x.is_alphanumeric() || "(^²³".contains(x));
            if b > a + 1 && (whole || (!sum && left && right)) {
                c.remove(b);
                c.remove(a);
                continue 'again;
            }
        }
        return c.into_iter().collect();
    }
}

/// 式の文を、注に出す書き方にする（`p^(2)/2- cos q` → `p²/2−cos q`、`{omega}` → `ω`、`x_1` → `x₁`）
fn shown(text: &str) -> String {
    let mut t = text.split_whitespace().collect::<Vec<_>>().join(" ").replace("- ", "-").replace("^(2)", "²").replace("^2", "²").replace("^(3)", "³");
    t = unwrapped(t);
    while let Some((a, rest)) = t.split_once('{') {
        let Some((name, b)) = rest.split_once('}') else { break };
        t = format!("{a}{}{b}", pretty(name));
    }
    let mut out = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '_' && chars.peek().is_some_and(char::is_ascii_digit) {
            while let Some(d) = chars.peek().and_then(|d| d.to_digit(10)) {
                out.extend(char::from_u32(0x2080 + d));
                chars.next();
            }
        } else {
            out.push(if c == '-' { '−' } else { c });
        }
    }
    out
}

/// 見張る量（⚙ の `watch`。無ければ、右辺で偏微分した関数 H）
fn watches(row: &Row, names: &Names, rhs: &[Expr], energies: &[String]) -> Result<Vec<Watch>, String> {
    let items: Vec<(String, String)> = match row.settings.text("watch") {
        Some(t) => super::split_args(t)
            .ok_or("見張る量の括弧が合っていません")?
            .into_iter()
            .filter(|a| !a.text.is_empty())
            .map(|a| (shown(&a.text), a.text))
            .collect(),
        None => {
            let defs = crate::expand::current_defs();
            let usable = |h: &&String| matches!(defs.get(h), Some(Def::Function { args, .. }) if args.iter().all(|a| names.part(a, 0).is_some() || a == "t"));
            energies.iter().filter(usable).map(|h| (pretty(h), super::written(h))).collect()
        }
    };
    items
        .into_iter()
        .map(|(name, text)| {
            let (e, program) = names.scalar(row, &text, "見張る量", &mut Vec::new())?;
            let mut terms = Vec::new();
            split_sum(&e, &mut terms);
            let terms = terms.iter().map(|e| names.compile(row, e)).collect::<Result<Vec<_>, _>>()?;
            let mut parts: Vec<Expr> = Vec::new();
            let rate = (|| {
                for (k, f) in rhs.iter().enumerate() {
                    let d = diff(&e, &slot(k)).ok()?;
                    parts.push(Expr::Bin(BinOp::Mul, Box::new(d), Box::new(f.clone())));
                }
                parts.push(diff(&e, "t").ok()?);
                parts.iter().map(|p| names.compile(row, p).ok()).collect::<Option<Vec<_>>>()
            })();
            Ok(Watch { name, program, terms, rate })
        })
        .collect()
}

/// 足し算の項に分ける
fn split_sum(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
            split_sum(a, out);
            split_sum(b, out);
        }
        Expr::Neg(a) => split_sum(a, out),
        e => out.push(e.clone()),
    }
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 解の線・動く点・▶
fn draw(row: &Row, s: &mut Scene, planes: &[Plane], paths: &[Path], solutions: usize) {
    let main = &paths[0];
    let lo = paths.iter().map(|p| p.ts[0]).fold(f64::INFINITY, f64::min);
    let hi = paths.iter().map(|p| p.ts[p.ts.len() - 1]).fold(f64::NEG_INFINITY, f64::max);
    let frames = if hi > lo { if row.coarse { FRAMES / 4 } else { FRAMES } } else { 0 };
    let times: Vec<f64> = (0..=frames).map(|k| if k == frames { hi } else { lo + (hi - lo) * k as f64 / frames as f64 }).collect();
    let mut tracks = Vec::new();
    let mut starts = Vec::new();
    for (j, path) in paths.iter().enumerate() {
        for (g, plane) in planes.iter().enumerate() {
            let cols: Vec<Vec<f64>> = plane.programs.iter().map(|p| path.values(p)).collect();
            let put = |v: [f64; 3]| if v.iter().all(|c| c.is_finite()) { row.place(&v) } else { BREAK };
            let spot = |k: usize| put([0, 1, 2].map(|c| cols.get(c).map_or(0.0, |c| c[k])));
            let points: Vec<P3> = (0..path.ts.len()).map(spot).collect();
            let tone = (j / solutions * planes.len() + g) as u8;
            let mut name = Vec::new();
            if paths.len() > solutions {
                name.push(path.method.name().to_string());
            }
            if planes.len() > 1 {
                name.push(plane.names.join(", "));
            }
            // 凡例は、色ごとに 1 つ
            let name = if j % solutions == 0 { name.join("・") } else { String::new() };
            let line = s.line(Layer::new(Role::Main, &points).tone(tone).named(&name));
            let count = |t: f64| path.ts.partition_point(|s| *s <= t).max(1);
            tracks.push(Track { target: Target::Lines(line), part: Part::Shown, data: times.iter().flat_map(|t| [0.0, count(*t) as f64]).collect() });
            // 動く点（解が止まった後は、止まった所）
            let last = path.ts.len() - 1;
            let spots: Vec<P3> = times
                .iter()
                .map(|t| {
                    let t = t.clamp(path.ts[0], path.ts[last]);
                    put([0, 1, 2].map(|c| cols.get(c).map_or(0.0, |c| path.at(c, t).unwrap_or(f64::NAN))))
                })
                .collect();
            let dot = s.point(Layer::new(Role::Main, &spots[frames..]).tone(tone));
            tracks.push(Track { target: Target::Points(dot), part: Part::All, data: spots.into_iter().flatten().collect() });
            if j < solutions {
                starts.push(points[path.origin]);
                for &k in &path.stops {
                    s.point(Layer::new(Role::Warn, &[points[k]]).named("ここで止まった点"));
                }
            }
        }
    }
    s.point(Layer::new(Role::Aux, &starts).named("初めの点"));
    // ▶ の文は、初めの組の、軸に出した量
    let first: Vec<(&String, Vec<f64>)> = planes[0].names.iter().zip(&planes[0].programs).filter(|(n, _)| *n != "t").map(|(n, p)| (n, main.values(p))).collect();
    s.frames = Some(Frames {
        name: "t".into(),
        at: frames,
        tracks,
        texts: times
            .iter()
            .map(|t| {
                let list = first.iter().map(|(n, vs)| format!("{n} = {}", main.at(vs, *t).map_or("値なし".into(), num)));
                format!("t = {}: {}", num(*t), list.collect::<Vec<_>>().join(", "))
            })
            .collect(),
        times,
    });
}

/// 時間のグラフに使う点の番号: 多すぎれば、区切りごとに、どの系列の山と谷も残す
fn thin(series: &[&[f64]], n: usize) -> Vec<usize> {
    if n <= GRAPH {
        return (0..n).collect();
    }
    let bins = (GRAPH / (2 * series.len().max(1))).max(100);
    let mut out = vec![0, n - 1];
    for b in 0..bins {
        let (from, to) = (b * n / bins, ((b + 1) * n / bins).max(b * n / bins + 1));
        for s in series {
            out.extend((from..to).min_by(|a, b| s[*a].total_cmp(&s[*b])));
            out.extend((from..to).max_by(|a, b| s[*a].total_cmp(&s[*b])));
        }
    }
    out.sort_unstable();
    out.dedup();
    out
}

/// 時間のグラフ（全部の状態）と、見張る量のグラフ（解き方ごと）。初めの値が 2 組以上なら、1 組目
fn graphs(row: &Row, s: &mut Scene, names: &Names, watches: &[Watch], paths: &[Path], solutions: usize) {
    let main = &paths[0];
    let watched: Vec<Vec<f64>> = watches.iter().map(|w| main.values(&w.program)).collect();
    let all: Vec<&[f64]> = main.ys.iter().chain(&watched).map(Vec::as_slice).collect();
    let keep = thin(&all, main.ts.len());
    let pick = |v: &[f64]| keep.iter().map(|k| v[*k]).collect::<Vec<f64>>();
    let xs = pick(&main.ts);
    if row.settings.on("graph", true) {
        let series = main.ys.iter().enumerate().map(|(k, y)| Series { name: names.label(k), ys: pick(y) }).collect();
        s.graphs.push(MiniSeries { title: "時間のグラフ".into(), xs: xs.clone(), series, log: [false, false], follow: Follow::Frames });
        if solutions > 1 {
            s.note("時間のグラフと見張る量は、初めの値の 1 組目のものです");
        }
    }
    for (w, own) in watches.iter().zip(&watched) {
        let mut series = vec![Series { name: if paths.len() > solutions { main.method.name().into() } else { w.name.clone() }, ys: pick(own) }];
        for p in paths.iter().step_by(solutions).skip(1) {
            let vs = p.values(&w.program);
            series.push(Series { name: p.method.name().into(), ys: xs.iter().map(|t| p.at(&vs, *t).unwrap_or(f64::NAN)).collect() });
        }
        // ずっと 0 の量（E = 0 の振り子など）に残る丸めの誤差は、0 として描く（縦の範囲が 10⁻¹⁶ になり、雑音が大きな波に見えていた）
        let size = w.terms.iter().flat_map(|p| main.values(p)).filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
        if series.iter().flat_map(|l| &l.ys).filter(|v| v.is_finite()).all(|v| v.abs() <= 1e-7 * size) {
            series.iter_mut().flat_map(|l| &mut l.ys).filter(|v| v.is_finite()).for_each(|v| *v = 0.0);
        }
        s.graphs.push(MiniSeries { title: format!("見張る量 {}", w.name), xs: xs.clone(), series, log: [false, false], follow: Follow::Frames });
        if row.settings.on("drift", false) {
            s.graphs.push(drifts(w, paths, solutions, &xs, size));
        }
    }
}

/// 見張る量の、初めの値からのずれの大きさ（解き方ごと。縦は対数）。項の大きさの丸め 10⁻¹⁶ より小さいずれは、その高さに置く
fn drifts(w: &Watch, paths: &[Path], solutions: usize, xs: &[f64], size: f64) -> MiniSeries {
    let floor = (1e-16 * size).max(f64::MIN_POSITIVE);
    let one = |p: &Path| {
        let vs = p.values(&w.program);
        let ys = xs.iter().map(|t| p.at(&vs, *t).map_or(f64::NAN, |v| (v - vs[p.origin]).abs().max(floor))).collect();
        Series { name: p.method.name().into(), ys }
    };
    MiniSeries { title: format!("{} の、初めからのずれ", w.name), xs: xs.to_vec(), series: paths.iter().step_by(solutions).map(one).collect(), log: [false, true], follow: Follow::Frames }
}

// ---------------------------------------------------------------------------
// 分かったこと
// ---------------------------------------------------------------------------

/// 初めの値からの最大のずれと、終わりのずれ
fn drift(vs: &[f64], origin: usize) -> (f64, f64) {
    let far = vs.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max((v - vs[origin]).abs()));
    (far, (vs[vs.len() - 1] - vs[origin]).abs())
}

/// 見張る量の注: 保存されるか（時間の変化率が、どの点でも打ち消し合って 0 か）と、解き方ごとのずれ
fn watched(s: &mut Scene, w: &Watch, paths: &[Path], solutions: usize, still: bool, h: f64) {
    let main = &paths[0];
    let vs = main.values(&w.program);
    let from = vs[main.origin];
    if !from.is_finite() {
        s.note(format!("見張る量 {} の値が、初めの点でありません", w.name));
        return;
    }
    let (far, _) = drift(&vs, main.origin);
    // 項の大きさ（和が 0 の量でも、ずれを何とくらべるかが決まる）
    let size = w.terms.iter().flat_map(|p| main.values(p)).filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    // 打ち消し合って残った丸めのごみ（−cos(π/2) の −6×10⁻¹⁷）は 0 と書く
    let num = |v: f64| num(if v.abs() <= 1e-14 * size { 0.0 } else { v });
    let kept = match &w.rate {
        Some(parts) => {
            let cols: Vec<Vec<f64>> = parts.iter().map(|p| main.values(p)).collect();
            (0..main.ts.len()).all(|k| {
                let (sum, all) = cols.iter().fold((0.0, 0.0f64), |(s, a), c| (s + c[k], a + c[k].abs()));
                // 大きな値の引き算の丸めは、項の大きさでくらべる
                sum.abs() <= 1e-10 * all || !sum.is_finite()
            }) && far <= 1e-3 * size.max(f64::MIN_POSITIVE)
        }
        None => far <= 1e-7 * size,
    };
    if still {
        s.note(format!("見張る量 {} = {}（動かない点なので変わりません）", w.name, num(from)));
    } else if kept {
        s.note(format!("見張る量 {} = {} は保存（ずれ {}）", w.name, num(from), rough(far, 0)));
    } else {
        let (lo, hi) = vs.iter().filter(|v| v.is_finite()).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
        s.note(format!("見張る量 {} は変わります（{} から始まり、{} 〜 {}）", w.name, num(from), num(lo), num(hi)));
    }
    if !kept {
        return;
    }
    // まだ進めていない解き方（計算の途中）は言わない
    for p in paths.iter().step_by(solutions).skip(1).filter(|p| p.ts.len() > 1) {
        let vs = p.values(&w.program);
        let (far, end) = drift(&vs, p.origin);
        let how = if far <= 1e-12 * size {
            "ずれません".to_string()
        } else if end >= 0.8 * far {
            format!("初めから離れていきます（ずれ {}）", rough(far, 1))
        } else {
            format!("行き来します（ずれは {} まで）", rough(far, 1))
        };
        let stop = if p.stops.is_empty() { String::new() } else { format!("。t = {} で{}", num(p.ts[p.ts.len() - 1]), if p.method == Method::Midpoint { "、次の 1 歩の方程式が解けなくなりました" } else { "発散" }) };
        s.note(format!("{}（h = {}）では、{} が{how}{stop}", p.method.name(), num(h), w.name));
    }
}

/// 2 つの解の、同じ時刻（両方にある最後の時刻）での離れ具合
fn apart(a: &Path, b: &Path) -> Option<(f64, f64)> {
    let t = a.ts.last()?.min(*b.ts.last()?);
    let gap = a.ys.iter().zip(&b.ys).map(|(x, y)| Some((a.at(x, t)? - b.at(y, t)?).powi(2))).sum::<Option<f64>>()?;
    Some((t, gap.sqrt()))
}

/// 確かめの計算と、動く幅の 1 % より離れる初めの時刻（初めの時刻から遠ざかる順に見る）
fn unsure(main: &Path, check: &Path) -> Option<f64> {
    let widths: Vec<f64> =
        main.ys.iter().map(|y| y.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)))).map(|(a, b)| (b - a).max(1e-6 * a.abs().max(b.abs()))).collect();
    let (lo, hi) = (main.ts[0].max(check.ts[0]), main.ts[main.ts.len() - 1].min(check.ts[check.ts.len() - 1]));
    let t0 = main.ts[main.origin];
    let differs = |t: f64| {
        main.ys.iter().zip(&check.ys).zip(&widths).any(|((a, b), w)| matches!((main.at(a, t), check.at(b, t)), (Some(a), Some(b)) if (a - b).abs() > 0.01 * w))
    };
    // 発散して止まった手前で離れるのは、止まったことの注で足りる
    let last = if main.stops.is_empty() { 400 } else { 390 };
    (1..=last).map(|k| k as f64 / 400.0).find_map(|q| [t0 + q * (hi - t0), t0 + q * (lo - t0)].into_iter().find(|t| *t != t0 && differs(*t)))
}
