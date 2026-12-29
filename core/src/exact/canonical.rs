//! 行列の標準形の行の答え（文書 37 の LN4）。計算の芯は `fieldnum::canonical`、行の絵は `crate::views::canonical`。
//!
//! | 行 | 答え |
//! |---|---|
//! | `charpoly(A)`・`charpoly(A, 𝔽_p)` | $\det(tI-A)$ とその因数分解。逆行列を A の多項式で |
//! | `minpoly(A)`・`minpoly(A, v)`・`minpoly(A, 𝔽_p)` | 最小多項式。ℚ・ℝ・ℂ のどれで対角化できるか |
//! | `rcf(A)`・`rcf(A, 𝔽_p)` | 有理標準形 $AP=PC$ と不変因子 |
//! | `smith(M)`・`hermite(M)` | 整数の行列か、1 文字の多項式の行列の $UMV=D$・$UM=H$ |
//! | `diagonalize(A, K)`・`jordan(A, K)`・`triangularize(A, K)` | 係数の体 K = ℚ・ℝ・ℂ・𝔽_p で変わる答え |
//! | `simdiag(A, B)` | 1 つの P で A と B を同時に対角にする |
//! | `eig(A, B)` | 一般化固有値 $A\mathbf x=\lambda B\mathbf x$ |
//! | `schur(A)`・`realschur(A)` | シュア分解（小数。掛け戻しの差を書く） |
//! | `neumann(A)` | $\rho(A)<1$ なら、$\sum_{k\ge0}A^k=(I-A)^{-1}$ の成分 |
//! | `matpow(A)` | 文字 k の $A^k$ と、$A^k$ を低い次数の A の多項式で |
//!
//! 答えは、どれも掛け戻してちょうど確かめてから出す。

use super::commands::{poly_factors, poly_text};
use super::eigen::{self, Eigen, FMat, FVec, Field as Alg, Group};
use super::latex::{to_latex, Style};
use super::matrix::EMat;
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::Term;
use super::{matfun, solve, Budget, Outcome, Report, Stop};
use fieldnum::canonical::{self as canon, Euclid, Field, Fp, Mat, Polys, Ring};

/// 行の命令の名前（`eig`・`diagonalize`・`jordan` は、体か 2 つ目の行列を書いたとき）
pub const OPS: &[&str] = &["neumann", "charpoly", "minpoly", "rcf", "smith", "hermite", "triangularize", "simdiag", "schur", "realschur", "matpow"];

/// 有理数の体（掛け算で仕事の量を数える）
pub struct Ratios<'a>(pub &'a Budget);

impl Ring for Ratios<'_> {
    type E = Rat;
    fn zero(&self) -> Rat {
        Rat::ZERO
    }
    fn one(&self) -> Rat {
        Rat::ONE
    }
    fn add(&self, a: &Rat, b: &Rat) -> Rat {
        a.clone() + b
    }
    fn neg(&self, a: &Rat) -> Rat {
        -a.clone()
    }
    fn mul(&self, a: &Rat, b: &Rat) -> Rat {
        let _ = self.0.charge(1);
        a.clone() * b
    }
    fn is_zero(&self, a: &Rat) -> bool {
        a.is_zero()
    }
    fn stopped(&self) -> bool {
        self.0.remaining() == 0
    }
}
impl Field for Ratios<'_> {
    fn inv(&self, a: &Rat) -> Rat {
        Rat::ONE / a
    }
}

/// 整数の環
struct Integers<'a>(&'a Budget);

impl Ring for Integers<'_> {
    type E = Int;
    fn zero(&self) -> Int {
        Int::ZERO
    }
    fn one(&self) -> Int {
        Int::ONE
    }
    fn add(&self, a: &Int, b: &Int) -> Int {
        a.clone() + b
    }
    fn neg(&self, a: &Int) -> Int {
        -a.clone()
    }
    fn mul(&self, a: &Int, b: &Int) -> Int {
        let _ = self.0.charge(1);
        a.clone() * b
    }
    fn stopped(&self) -> bool {
        self.0.remaining() == 0
    }
}
impl Euclid for Integers<'_> {
    fn divrem(&self, a: &Int, b: &Int) -> (Int, Int) {
        let size = if *b < Int::ZERO { -b.clone() } else { b.clone() };
        let r = num::modulo(a, &size);
        ((a.clone() - &r) / b, r)
    }
    fn smaller(&self, a: &Int, b: &Int) -> bool {
        let abs = |x: &Int| if *x < Int::ZERO { -x.clone() } else { x.clone() };
        abs(a) < abs(b)
    }
    fn unit(&self, a: &Int) -> (Int, Int) {
        let u = if *a < Int::ZERO { -Int::ONE } else { Int::ONE };
        (u.clone(), u)
    }
}

/// 成分が文字の式の環（固有多項式だけに使う。割り算をしない）
struct Letters<'a>(&'a Budget);

impl Ring for Letters<'_> {
    type E = Term;
    fn zero(&self) -> Term {
        Term::zero()
    }
    fn one(&self) -> Term {
        Term::one()
    }
    fn add(&self, a: &Term, b: &Term) -> Term {
        super::commands::expand(&super::term::add(vec![a.clone(), b.clone()]))
    }
    fn neg(&self, a: &Term) -> Term {
        super::commands::expand(&super::term::neg(a.clone()))
    }
    fn mul(&self, a: &Term, b: &Term) -> Term {
        let _ = self.0.charge((a.size() * b.size()) as u64);
        super::commands::expand(&super::term::mul(vec![a.clone(), b.clone()]))
    }
}

/// 係数の体
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Over {
    Q,
    R,
    C,
    P(u64),
}

impl Over {
    /// 書いた体 `ℚ`・`ℝ`・`ℂ`・`𝔽_5`（画面からは `{vec_F}_5`）・`ℤ/5`
    pub fn read(text: &str) -> Option<Result<Over, String>> {
        let t: String = text.chars().filter(|c| !matches!(c, ' ' | '{' | '}' | '(' | ')' | '_')).collect();
        Some(Ok(match t.as_str() {
            "ℚ" => Over::Q,
            "ℝ" => Over::R,
            "ℂ" => Over::C,
            t => {
                let digits = ["vecF", "𝔽", "F", "GF", "ℤ/"].iter().find_map(|h| t.strip_prefix(h)).map(|d| d.trim_end_matches('ℤ'))?;
                if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
                    return None;
                }
                return Some(match digits.parse::<u64>() {
                    Ok(p) if p <= 10_000 && canon::is_prime(p) => Ok(Over::P(p)),
                    Ok(p) if p <= 10_000 => Err(format!("{p} は素数ではないので、{p} で割った余りは体になりません")),
                    _ => Err("𝔽_p の p は、10000 までの素数にしてください".into()),
                });
            }
        }))
    }

    pub fn latex(self) -> String {
        match self {
            Over::Q => "\\mathbb{Q}".into(),
            Over::R => "\\mathbb{R}".into(),
            Over::C => "\\mathbb{C}".into(),
            Over::P(p) => format!("\\mathbb{{F}}_{{{p}}}"),
        }
    }
}

/// 行 `名前(引数, …, 体)` を分けたもの
pub struct Command {
    pub op: String,
    pub args: Vec<String>,
    pub over: Option<Result<Over, String>>,
}

/// この章の命令の行か。`smith ⟦…⟧` のように、括弧の無い引数 1 つも読む
pub fn read(source: &str) -> Option<Command> {
    let source = source.trim();
    let (op, mut args) = match crate::views::head(source) {
        Some(h) => (h.name, h.args?.into_iter().map(|a| a.text).collect::<Vec<_>>()),
        None => {
            let body = source.strip_prefix('@').or_else(|| source.strip_prefix('{'))?;
            let end = body.find(|c: char| !c.is_ascii_alphanumeric())?;
            let rest = body[end..].trim_start_matches('}').trim();
            if !rest.starts_with('⟦') && !rest.chars().all(char::is_alphanumeric) || rest.is_empty() {
                return None;
            }
            (body[..end].to_string(), vec![rest.to_string()])
        }
    };
    let own = OPS.contains(&op.as_str());
    if !own && !matches!(op.as_str(), "eig" | "diagonalize" | "jordan") || crate::expand::is_defined(&op) || crate::expand::is_slider(&op) {
        return None;
    }
    let over = if args.len() > 1 { args.last().filter(|a| !crate::expand::is_defined(a)).and_then(|a| Over::read(a)) } else { None };
    if over.is_some() {
        args.pop();
    }
    (own || over.is_some() || op == "eig" && args.len() == 2).then_some(Command { op, args, over })
}

fn nf(s: impl Into<String>) -> Stop {
    Stop::NotFound(s.into())
}

/// 行列の呼び名（引数が名前 1 つか、名前の積のとき）
fn label(text: &str) -> Option<String> {
    let t: Vec<char> = text.chars().filter(|c| *c != ' ').collect();
    (!t.is_empty() && t.len() <= 3 && t.iter().all(char::is_ascii_uppercase)).then(|| t.into_iter().collect())
}

/// 有理数の多項式の実数の根の数（重なりは 1 つ。スツルムの列）。`negative` なら負のものだけ
pub fn real_roots(p: &Poly, negative: Option<bool>) -> usize {
    let g = poly::gcd(p, &p.deriv());
    let mut seq = vec![p.divrem(&g).0];
    seq.push(seq[0].deriv());
    while !seq[seq.len() - 1].is_zero() {
        let r = seq[seq.len() - 2].divrem(&seq[seq.len() - 1]).1;
        seq.push(r.scale(&-Rat::ONE));
    }
    seq.pop();
    let changes = |signs: Vec<i32>| {
        let s: Vec<i32> = signs.into_iter().filter(|s| *s != 0).collect();
        s.windows(2).filter(|w| w[0] != w[1]).count()
    };
    let at_end = |sign: i32| changes(seq.iter().map(|q| num::sign(&q.lc()) * if q.deg() % 2 == 1 { sign } else { 1 }).collect());
    if negative == Some(true) {
        let at_zero = changes(seq.iter().map(|q| q.0.first().map_or(0, num::sign)).collect());
        // (−∞, 0] の根の数から、0 の根を除く
        let zero = usize::from(seq[0].0.first().is_some_and(|c| c.is_zero()));
        return at_end(-1) - at_zero - zero;
    }
    at_end(-1) - at_end(1)
}

/// 分数の行列
fn ratios(m: &EMat) -> Result<Mat<Rat>, Stop> {
    let a = m.a.iter().map(|t| t.as_rat().cloned()).collect::<Option<Vec<_>>>().ok_or_else(|| nf("成分が有理数（整数・分数・有限小数）の行列だけ、厳密に計算します"))?;
    Ok(Mat::new(m.rows, m.cols, a))
}

fn square(m: &Mat<Rat>) -> Result<usize, Stop> {
    if m.rows != m.cols {
        return Err(nf(format!("正方行列で使います（{}×{} です）", m.rows, m.cols)));
    }
    if m.rows > eigen::MAX_EIG {
        return Err(nf(format!("{0}×{0} より大きい行列はまだ厳密に計算しません", eigen::MAX_EIG)));
    }
    Ok(m.rows)
}

fn mod_p(m: &Mat<Rat>, p: u64) -> Result<Mat<u64>, Stop> {
    let modulus = Int::from(p);
    let a = m
        .a
        .iter()
        .map(|q| {
            let inv = num::mod_inverse(&Int::from(q.denominator().clone()), &modulus)?;
            u64::try_from(&num::modulo(&(q.numerator().clone() * inv), &modulus)).ok()
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| nf(format!("分母が {p} で割り切れる成分があるので、𝔽_{p} の行列になりません")))?;
    Ok(Mat::new(m.rows, m.cols, a))
}

fn table<E: Clone>(m: &Mat<E>, text: impl Fn(&E) -> String) -> String {
    let rows: Vec<String> = (0..m.rows).map(|i| (0..m.cols).map(|j| text(m.at(i, j))).collect::<Vec<_>>().join(" & ")).collect();
    format!("\\begin{{pmatrix}}{}\\end{{pmatrix}}", rows.join("\\\\"))
}

fn rats_latex(m: &Mat<Rat>, st: &Style) -> String {
    table(m, |q| to_latex(&Term::Num(q.clone()), st))
}

fn terms(m: &Mat<Rat>) -> Term {
    Term::Matrix(m.rows, m.cols, m.a.iter().map(|q| Term::Num(q.clone())).collect())
}

/// 𝔽_p の多項式の LaTeX
fn mod_poly(p: &[u64], x: &str) -> String {
    poly_text(&Poly::new(p.iter().map(|c| Rat::from(Int::from(*c))).collect()), x, &Style::default()).0
}

/// 𝔽_p の 1 次の因数と、残り: $(t-2)^2(t^2+1)$（残りの因数分解はしない）
fn mod_factors(f: &Fp, p: &[u64]) -> (String, Vec<(u64, usize)>) {
    let roots = canon::roots_mod_p(f, p);
    let mut rest = p.to_vec();
    let mut out = String::new();
    for (x, k) in &roots {
        for _ in 0..*k {
            rest = canon::divrem(f, &rest, &[f.neg(x), 1]).0;
        }
        let one = if *x == 0 { "t".to_string() } else { format!("\\left(t-{x}\\right)") };
        out.push_str(&if *k > 1 { format!("{one}^{{{k}}}") } else { one });
    }
    if rest.len() > 1 {
        out.push_str(&format!("\\left({}\\right)", mod_poly(&rest, "t")));
    }
    (out, roots)
}

/// 𝔽_p の多項式と、1 次の因数があれば分けた形
fn mod_text(f: &Fp, p: &[u64]) -> String {
    let (split, roots) = mod_factors(f, p);
    if roots.is_empty() || p.len() == 2 { mod_poly(p, "t") } else { format!("{}={split}", mod_poly(p, "t")) }
}

/// 答えの組み立て
struct Out<'a> {
    rep: Report,
    st: Style,
    budget: &'a Budget,
}

impl Out<'_> {
    fn found(&mut self, latex: String, value: Term, rule: &'static str) {
        self.rep.latex = latex;
        self.rep.outcome = Outcome::Found(value);
        self.rep.rules.push(rule);
    }
    fn reject(&mut self, why: &str) {
        self.rep.outcome = Outcome::Rejected(why.into());
    }
}

/// 行の答え（この章の命令でなければ None）
pub fn report(source: &str, params: &crate::eval::Params, work: u64) -> Option<Report> {
    let cmd = read(source)?;
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let (r, used) = super::with_work_limit(work, || -> Result<Report, Stop> {
        let over = cmd.over.clone().transpose().map_err(nf)?;
        let mut c = super::convert::Converter::new(&defs, params);
        let mut vals = Vec::new();
        for a in &cmd.args {
            let e = crate::parser::parse_with(a, &names).map_err(|e| nf(e.to_string()))?;
            // I・Aᵀ・A − 3I などを、行列の節にしてから読む
            let e = crate::views::matrix_rows::opened(&e, params).unwrap_or(e);
            // まだ決めていない文字の成分は、文字のまま（固有多項式だけが使う）
            let mut letters = Vec::new();
            e.collect_vars(&mut letters);
            letters.retain(|n| cmd.op == "charpoly" && !params.contains_key(n) && defs.get(n).is_none() && n != "I" && n != "t");
            let t = c.term_with(letters.iter().map(|n| (n.clone(), Term::Sym(n.clone()))).collect(), &e)?;
            vals.push(EMat::of_term(&t).unwrap_or(EMat { rows: 1, cols: 1, a: vec![t] }));
        }
        let budget = Budget::new(work);
        let st = Style { decimal: c.decimal, input: false };
        let mut out = Out { rep: Report { decimal: c.decimal, equation: true, ..Report::new(Outcome::NotFound(String::new())) }, st, budget: &budget };
        if c.decimal {
            out.rep.notes.push("\\text{小数は、書いたとおりの分数として計算した（測った値なら、標準形は少しの誤差で変わる）}".into());
        }
        run(&cmd, over, &vals, &mut out)?;
        if budget.remaining() == 0 {
            return Err(Stop::TimeUp);
        }
        Ok(out.rep)
    });
    Some(match r {
        Ok(rep) => Report { work: used, ..rep },
        Err(stop) => {
            let outcome = match stop {
                Stop::NotFound(s) => Outcome::NotFound(s),
                Stop::NotExist(s) => Outcome::NotExist(s),
                Stop::TimeUp => Outcome::NotFound("計算が大きすぎます".into()),
            };
            Report { work: used, equation: true, ..Report::new(outcome) }
        }
    })
}

fn run(cmd: &Command, over: Option<Over>, vals: &[EMat], out: &mut Out) -> Result<(), Stop> {
    let name = cmd.args.first().and_then(|a| label(a));
    let one = || -> Result<&EMat, Stop> {
        match vals {
            [m] => Ok(m),
            _ => Err(nf(format!("{}(A) の引数は、行列 1 つです", cmd.op))),
        }
    };
    match (cmd.op.as_str(), vals) {
        ("neumann", _) => neumann(one()?, name, out),
        ("charpoly", _) => charpoly(one()?, name, over, out),
        ("minpoly", [m, v]) => vector_minpoly(m, v, name, over, out),
        ("minpoly", _) => minpoly(one()?, name, over, out),
        ("rcf", _) => rational_form(one()?, over, out),
        ("smith" | "hermite", _) => integral_form(&cmd.op, one()?, out),
        ("matpow", _) => power(one()?, name, out),
        ("simdiag", [a, b]) => together(a, b, out),
        ("simdiag", _) => Err(nf("simdiag(A, B) の引数は、行列 2 つです")),
        ("eig", [a, b]) => pencil(a, b, out),
        ("schur" | "realschur", _) => schur(one()?, cmd.op == "realschur", out),
        ("diagonalize" | "jordan" | "triangularize" | "eig", _) => similar(&cmd.op, one()?, over, out),
        _ => Err(nf("知らない命令")),
    }
}

// ---------------------------------------------------------------- 多項式

fn charpoly(m: &EMat, name: Option<String>, over: Option<Over>, out: &mut Out) -> Result<(), Stop> {
    let head = name.as_ref().map_or("\\det\\left(tI-A\\right)".into(), |n| format!("\\chi_{{{n}}}(t)"));
    if m.a.iter().any(|t| t.as_rat().is_none()) {
        if m.rows != m.cols || m.rows > 4 {
            return Err(nf("文字の入った行列の固有多項式は、4 次までの正方行列で計算します"));
        }
        let c = canon::charpoly(&Letters(out.budget), &Mat::new(m.rows, m.cols, m.a.clone()));
        let t = Term::Sym("t".into());
        let mut text = String::new();
        for (k, x) in c.iter().enumerate().rev().filter(|(_, x)| !x.is_zero()) {
            let power = match k {
                0 => String::new(),
                1 => "t".into(),
                _ => format!("t^{{{k}}}"),
            };
            let body = to_latex(x, &out.st);
            text.push_str(&if x.is_one() && k > 0 {
                format!("{}{power}", if text.is_empty() { "" } else { "+" })
            } else if text.is_empty() {
                format!("{body}{power}")
            } else {
                format!("+\\left({body}\\right){power}")
            });
        }
        let value = super::term::add(c.into_iter().enumerate().map(|(k, x)| super::term::mul(vec![x, super::term::pow(t.clone(), Term::int(k as i64))])).collect());
        out.found(format!("{head}={text}"), value, "固有多項式を、割り算をしない方法で計算した");
        return Ok(());
    }
    let q = ratios(m)?;
    let n = square(&q)?;
    let f = Ratios(out.budget);
    if let Some(Over::P(p)) = over {
        let fp = Fp(p);
        let a = mod_p(&q, p)?;
        let c = canon::charpoly(&fp, &a);
        if canon::at_matrix(&fp, &c, &a).a.iter().any(|x| *x != 0) {
            out.reject("固有多項式に A を入れても零行列になりません");
            return Ok(());
        }
        out.found(format!("{head}={}\\quad\\left({}\\right)", mod_text(&fp, &c), Over::P(p).latex()), Term::List(c.iter().map(|x| Term::int(*x as i64)).collect()), "𝔽_p の固有多項式");
        return Ok(());
    }
    let c = Poly::new(canon::charpoly(&f, &q));
    if canon::at_matrix(&f, &c.0, &q).a.iter().any(|x| !x.is_zero()) {
        out.reject("固有多項式に A を入れても零行列になりません");
        return Ok(());
    }
    let (plain, _) = poly_text(&c, "t", &out.st);
    let (split, _) = poly_factors(&c, "t", &out.st, out.budget)?;
    let latex = if split == plain { format!("{head}={plain}") } else { format!("{head}={plain}={split}") };
    let shown = name.unwrap_or("A".into());
    out.rep.notes.push(format!("{}=O\\ \\text{{（ケーリー・ハミルトン。行列を入れて確かめた）}}", matfun::in_matrix(&c.0, &shown)));
    match canon::inverse_polynomial(&f, &c.0) {
        Some(inv) => {
            let b = canon::at_matrix(&f, &inv, &q);
            if canon::mul(&f, &q, &b) != canon::identity(&f, n) {
                out.reject("A の多項式で書いた逆行列が合いません");
                return Ok(());
            }
            out.rep.notes.push(format!("{shown}^{{-1}}={}", matfun::in_matrix(&inv, &shown)));
        }
        None => out.rep.notes.push(format!("t=0\\text{{ が根なので、}}{shown}\\text{{ に逆行列は無い}}")),
    }
    out.found(latex, poly::from_poly(&c, "t"), "固有多項式を求め、行列を入れて零行列になることを確かめた");
    Ok(())
}

/// ℚ・ℝ・ℂ のどれで対角化できるか（最小多項式の因数から）
fn diagonal_over(m: &Poly, budget: &Budget) -> Result<String, Stop> {
    let fac = poly::factor(m, budget);
    if !fac.complete {
        return Err(Stop::TimeUp);
    }
    if fac.factors.iter().any(|(_, k)| *k > 1) {
        return Ok("\\text{重なった因数があるので、}\\mathbb{C}\\text{ の上でも対角化できない}".into());
    }
    let rational = fac.factors.iter().all(|(f, _)| f.deg() == 1);
    let real = fac.factors.iter().all(|(f, _)| real_roots(f, None) as i64 == f.deg());
    Ok(match (rational, real) {
        (true, _) => "\\text{違う 1 次式の積なので、}\\mathbb{Q}\\text{ の上で対角化できる}",
        (_, true) => "\\mathbb{R}\\text{ の上で対角化できる（}\\mathbb{Q}\\text{ の上ではできない）}",
        _ => "\\mathbb{C}\\text{ の上で対角化できる（}\\mathbb{R}\\text{ の上ではできない）}",
    }
    .into())
}

fn minpoly(m: &EMat, name: Option<String>, over: Option<Over>, out: &mut Out) -> Result<(), Stop> {
    let head = format!("m_{{{}}}(t)", name.clone().unwrap_or("A".into()));
    let q = ratios(m)?;
    square(&q)?;
    if let Some(Over::P(p)) = over {
        let f = Fp(p);
        let a = mod_p(&q, p)?;
        let c = canon::minpoly(&f, &a);
        let (_, roots) = mod_factors(&f, &c);
        let k = Over::P(p).latex();
        out.rep.notes.push(if roots.iter().map(|r| r.1).sum::<usize>() + 1 == c.len() && roots.iter().all(|r| r.1 == 1) {
            format!("\\text{{違う 1 次式の積なので、}}{k}\\text{{ の上で対角化できる}}")
        } else {
            format!("{k}\\text{{ の上では対角化できない}}")
        });
        out.found(format!("{head}={}\\quad\\left({k}\\right)", mod_text(&f, &c)), Term::List(c.iter().map(|x| Term::int(*x as i64)).collect()), "𝔽_p の最小多項式");
        return Ok(());
    }
    let f = Ratios(out.budget);
    let c = Poly(canon::minpoly(&f, &q));
    let chi = canon::charpoly(&f, &q);
    if canon::at_matrix(&f, &c.0, &q).a.iter().any(|x| !x.is_zero()) || !canon::divrem(&f, &chi, &c.0).1.is_empty() {
        out.reject("最小多項式が A で消えないか、固有多項式を割りません");
        return Ok(());
    }
    let (split, _) = poly_factors(&c, "t", &out.st, out.budget)?;
    let (plain, _) = poly_text(&c, "t", &out.st);
    out.rep.notes.push(diagonal_over(&c, out.budget)?);
    if chi.len() == c.0.len() {
        out.rep.notes.push("\\text{固有多項式と同じ}".into());
    } else {
        out.rep.notes.push(format!("\\text{{固有多項式は }}{}", poly_factors(&Poly(chi), "t", &out.st, out.budget)?.0));
    }
    out.found(if split == plain { format!("{head}={plain}") } else { format!("{head}={plain}={split}") }, poly::from_poly(&c, "t"), "座標のベクトルの最小多項式の最小公倍数。A で消え、固有多項式を割ることを確かめた");
    Ok(())
}

fn vector_minpoly(m: &EMat, v: &EMat, name: Option<String>, over: Option<Over>, out: &mut Out) -> Result<(), Stop> {
    let (q, w) = (ratios(m)?, ratios(v)?);
    let n = square(&q)?;
    if w.a.len() != n || w.rows != 1 && w.cols != 1 {
        return Err(nf(format!("minpoly(A, v) の v は、{n} 成分のベクトルにしてください")));
    }
    let shown = name.unwrap_or("A".into());
    let whole = |len: usize| if len == n + 1 { "\\text{巡回ベクトル: }\\mathbf v,A\\mathbf v,A^2\\mathbf v,\\ldots\\text{ が全体を張る}" } else { "\\mathbf v,A\\mathbf v,A^2\\mathbf v,\\ldots\\text{ の張る空間の次元は、この多項式の次数}" };
    if let Some(Over::P(p)) = over {
        let f = Fp(p);
        let c = canon::vector_minpoly(&f, &mod_p(&q, p)?, &mod_p(&w, p)?.a);
        out.rep.notes.push(whole(c.len()).replace('A', &shown));
        out.found(format!("m_{{{shown},\\mathbf v}}(t)={}\\quad\\left({}\\right)", mod_poly(&c, "t"), Over::P(p).latex()), Term::List(c.iter().map(|x| Term::int(*x as i64)).collect()), "ベクトルの最小多項式");
        return Ok(());
    }
    let f = Ratios(out.budget);
    let c = Poly(canon::vector_minpoly(&f, &q, &w.a));
    if canon::apply(&f, &canon::at_matrix(&f, &c.0, &q), &w.a).iter().any(|x| !x.is_zero()) {
        out.reject("p(A)v = 0 になりません");
        return Ok(());
    }
    let (plain, _) = poly_text(&c, "t", &out.st);
    let split = if c.deg() > 0 { poly_factors(&c, "t", &out.st, out.budget)?.0 } else { plain.clone() };
    out.rep.notes.push(whole(c.0.len()).replace('A', &shown));
    out.found(if split == plain { format!("m_{{{shown},\\mathbf v}}(t)={plain}") } else { format!("m_{{{shown},\\mathbf v}}(t)={plain}={split}") }, poly::from_poly(&c, "t"), "v, Av, A²v, … の初めての 1 次関係");
    Ok(())
}

// ---------------------------------------------------------------- 有理標準形・スミス・エルミート

fn rational_form(m: &EMat, over: Option<Over>, out: &mut Out) -> Result<(), Stop> {
    let q = ratios(m)?;
    let n = square(&q)?;
    let shape = |p: String, c: String, factors: Vec<String>, k: String| format!("P={p},\\ C={c}\\quad\\left(P^{{-1}}AP=C,\\ \\text{{不変因子 }}{}{k}\\right)", factors.join(",\\ "));
    if let Some(Over::P(p)) = over {
        let f = Fp(p);
        let a = mod_p(&q, p)?;
        let r = canon::rational(&f, &a).ok_or(Stop::TimeUp)?;
        if canon::mul(&f, &a, &r.p) != canon::mul(&f, &r.p, &r.c) || canon::rank(&f, &r.p) != n {
            out.reject("AP = PC になりません");
            return Ok(());
        }
        let text = |x: &u64| x.to_string();
        out.found(shape(table(&r.p, text), table(&r.c, text), r.factors.iter().map(|d| mod_poly(d, "t")).collect(), format!(",\\ {}", Over::P(p).latex())), Term::List(Vec::new()), "有理標準形: AP = PC と、P が正則なことを確かめた");
        return Ok(());
    }
    let f = Ratios(out.budget);
    let r = canon::rational(&f, &q).ok_or(Stop::TimeUp)?;
    if canon::mul(&f, &q, &r.p) != canon::mul(&f, &r.p, &r.c) || canon::rank(&f, &r.p) != n {
        out.reject("AP = PC になりません");
        return Ok(());
    }
    let factors = r.factors.iter().map(|d| poly_text(&Poly(d.clone()), "t", &out.st).0).collect();
    out.rep.notes.push("\\text{固有値を求めずに、}\\mathbb{Q}\\text{ の中だけで決まる形。最後の不変因子が最小多項式}".into());
    out.found(shape(rats_latex(&r.p, &out.st), rats_latex(&r.c, &out.st), factors, String::new()), Term::List(vec![terms(&r.p), terms(&r.c)]), "有理標準形: AP = PC と、P が正則なことを確かめた");
    Ok(())
}

fn integral_form(op: &str, m: &EMat, out: &mut Out) -> Result<(), Stop> {
    if m.rows > eigen::MAX_EIG || m.cols > eigen::MAX_EIG {
        return Err(nf(format!("{0}×{0} より大きい行列はまだ厳密に計算しません", eigen::MAX_EIG)));
    }
    let ints: Option<Vec<Int>> = m.a.iter().map(|t| t.as_rat().and_then(num::as_int)).collect();
    let st = out.st;
    if let Some(a) = ints {
        let text = |x: &Int| x.to_string();
        let value = |x: &Int| Term::Num(Rat::from(x.clone()));
        return forms(op, &Integers(out.budget), Mat::new(m.rows, m.cols, a), text, value, out);
    }
    if m.a.iter().all(|t| t.as_rat().is_some()) {
        return Err(nf("整数の行列か、1 文字の多項式の行列にしてください（分数の行列は、分母を払うと整数になります）"));
    }
    let mut names = Vec::new();
    m.a.iter().for_each(|t| solve::collect_syms(t, &mut names));
    let [x] = names.as_slice() else { return Err(nf("文字が 1 つの多項式の行列にしてください")) };
    let a = m.a.iter().map(|t| poly::to_poly(&super::commands::expand(t), x).map(|p| p.0)).collect::<Option<Vec<_>>>().ok_or_else(|| nf("成分が多項式ではありません"))?;
    let q = Ratios(out.budget);
    let text = |p: &Vec<Rat>| poly_text(&Poly(p.clone()), x, &st).0;
    let value = |p: &Vec<Rat>| poly::from_poly(&Poly(p.clone()), x);
    out.rep.notes.push(format!("\\mathbb{{Q}}[{x}]\\text{{ の上の標準形}}"));
    forms(op, &Polys(&q), Mat::new(m.rows, m.cols, a), text, value, out)
}

fn forms<R: Euclid>(op: &str, r: &R, m: Mat<R::E>, text: impl Fn(&R::E) -> String, value: impl Fn(&R::E) -> Term, out: &mut Out) -> Result<(), Stop> {
    let whole = |m: &Mat<R::E>| Term::Matrix(m.rows, m.cols, m.a.iter().map(&value).collect());
    if op == "hermite" {
        let (u, h) = canon::hermite(r, &m).ok_or(Stop::TimeUp)?;
        if canon::mul(r, &u, &m) != h {
            out.reject("UM = H になりません");
            return Ok(());
        }
        out.found(format!("U={},\\ H={}\\quad\\left(UM=H\\right)", table(&u, &text), table(&h, &text)), Term::List(vec![whole(&u), whole(&h)]), "行のエルミート標準形: UM = H を確かめた");
        return Ok(());
    }
    let s = canon::smith(r, &m).ok_or(Stop::TimeUp)?;
    if canon::mul(r, &canon::mul(r, &s.u, &m), &s.v) != s.d || canon::mul(r, &s.u, &s.u_inv) != canon::identity(r, m.rows) {
        out.reject("UMV = D になりません");
        return Ok(());
    }
    let d: Vec<String> = s.diagonal().iter().filter(|x| !r.is_zero(x)).map(&text).collect();
    out.rep.notes.push(if d.is_empty() { "\\text{零行列}".into() } else { format!("\\text{{単因子 }}{}\\text{{（前のものが次を割り切る）}}", d.join(",\\ ")) });
    out.found(format!("U={},\\ V={},\\ D={}\\quad\\left(UMV=D\\right)", table(&s.u, &text), table(&s.v, &text), table(&s.d, &text)), Term::List(vec![whole(&s.u), whole(&s.v), whole(&s.d)]), "スミス標準形: UMV = D と、U の逆行列を確かめた");
    Ok(())
}

// ---------------------------------------------------------------- 体で変わる対角化・ジョルダン標準形・三角化

/// 体 K の上の対角化・ジョルダン標準形・三角化
fn similar(op: &str, m: &EMat, written: Option<Over>, out: &mut Out) -> Result<(), Stop> {
    let over = written.unwrap_or(Over::C);
    let q = ratios(m)?;
    let n = square(&q)?;
    let k = over.latex();
    let shown = written.map_or(String::new(), |k| format!(",\\ {}", k.latex()));
    if let Over::P(p) = over {
        return similar_mod(op, &q, p, out);
    }
    let e = eigen::eigen(m, eigen::MAX_EIG, out.budget)?;
    let word = match op {
        "diagonalize" => "対角化",
        "triangularize" => "三角化",
        "eig" => "すべての固有値を取ること",
        _ => "ジョルダン標準形に",
    };
    let missing = e.groups.iter().find(|g| match over {
        Over::Q => g.factor.deg() > 1,
        Over::R => (real_roots(&g.factor, None) as i64) < g.factor.deg(),
        _ => false,
    });
    if let Some(g) = missing {
        let (f, _) = poly_text(&g.factor, "t", &out.st);
        out.found(format!("{k}\\text{{ の上では、{word}できません（固有多項式の因数 }}{f}\\text{{ が 1 次式に分かれない）}}"), Term::List(Vec::new()), "固有多項式が体の中で 1 次式に分かれるか");
        return Ok(());
    }
    if op == "eig" {
        eigen::check_vectors(&e, out.budget).map_err(nf)?;
        out.found(eigen::vectors_latex(&e, &out.st).join(",\\quad "), Term::List(eigen::ordered_roots(&e).into_iter().map(|r| r.0).collect()), "固有値と固有ベクトル");
        return Ok(());
    }
    if op == "diagonalize" {
        if let Some(g) = e.groups.iter().find(|g| g.vectors.len() < g.mult) {
            let (f, _) = poly_text(&g.factor, "t", &out.st);
            out.found(format!("{k}\\text{{ の上で対角化できません（因数 }}{f}\\text{{ の重複度は {}、固有ベクトルは {} 本）}}", g.mult, g.vectors.len()), Term::List(Vec::new()), "固有空間の次元が重複度より小さい");
            return Ok(());
        }
    }
    let chains = e.groups.iter().map(|g| eigen::jordan_chains(g, n, out.budget)).collect::<Result<Vec<_>, _>>()?;
    let (p, j, _) = eigen::assemble(&e, &chains)?;
    if let Err(why) = eigen::check_similar(&e.a, &p, &j) {
        out.reject(&why);
        return Ok(());
    }
    let letter = match op {
        "diagonalize" => "D",
        "triangularize" => "T",
        _ => "J",
    };
    if op == "triangularize" {
        out.rep.notes.push("P\\text{ の列を逆の順に並べると、下三角になる}".into());
    }
    out.found(format!("P={},\\ {letter}={}\\quad\\left(P^{{-1}}AP={letter}{shown}\\right)", eigen::mat_latex(&p, &out.st), eigen::mat_latex(&j, &out.st)), Term::List(vec![eigen::to_matrix(&p), eigen::to_matrix(&j)]), "AP = PJ と det P ≠ 0 を確かめた");
    Ok(())
}

fn similar_mod(op: &str, q: &Mat<Rat>, p: u64, out: &mut Out) -> Result<(), Stop> {
    let f = Fp(p);
    let a = mod_p(q, p)?;
    let n = a.rows;
    let k = Over::P(p).latex();
    let c = canon::charpoly(&f, &a);
    let (split, roots) = mod_factors(&f, &c);
    let text = |x: &u64| x.to_string();
    let col = |v: &Vec<u64>| table(&Mat::new(v.len(), 1, v.clone()), text);
    if op == "eig" {
        let items: Vec<String> = roots.iter().map(|(x, m)| format!("\\lambda={x}{}:\\ {}", eigen::mult_text(*m), canon::kernel(&f, &canon::shifted(&f, &a, x)).iter().map(col).collect::<Vec<_>>().join(",\\ "))).collect();
        out.found(format!("\\text{{固有多項式 }}{split}\\ \\left({k}\\right),\\quad {}", if items.is_empty() { "\\text{固有値は無い}".into() } else { items.join(",\\quad ") }), Term::List(roots.iter().map(|r| Term::int(r.0 as i64)).collect()), "𝔽_p の元をすべて試した");
        return Ok(());
    }
    if roots.iter().map(|r| r.1).sum::<usize>() < n {
        out.found(format!("{k}\\text{{ の上では、{}できません（固有多項式 }}{split}\\text{{ が 1 次式に分かれない）}}", if op == "diagonalize" { "対角化" } else if op == "triangularize" { "三角化" } else { "ジョルダン標準形に" }), Term::List(Vec::new()), "固有多項式が体の中で 1 次式に分かれるか");
        return Ok(());
    }
    let mut cols = Vec::new();
    let mut j = Mat::new(n, n, vec![0; n * n]);
    for (x, mult) in &roots {
        let nil = canon::shifted(&f, &a, x);
        let chains = canon::jordan_basis(&f, &nil);
        if op == "diagonalize" && chains.len() < *mult {
            out.found(format!("{k}\\text{{ の上で対角化できません（固有値 {x} の重複度は {mult}、固有ベクトルは {} 本）}}", chains.len()), Term::List(Vec::new()), "固有空間の次元が重複度より小さい");
            return Ok(());
        }
        for chain in chains {
            for (i, v) in chain.into_iter().enumerate() {
                let at = cols.len();
                j.a[at * n + at] = *x;
                if i > 0 {
                    j.a[(at - 1) * n + at] = 1;
                }
                cols.push(v);
            }
        }
    }
    let pm = Mat::of_cols(&cols);
    if canon::mul(&f, &a, &pm) != canon::mul(&f, &pm, &j) || canon::rank(&f, &pm) != n {
        out.reject("AP = PJ になりません");
        return Ok(());
    }
    out.found(format!("P={},\\ J={}\\quad\\left(AP=PJ,\\ {k}\\right)", table(&pm, text), table(&j, text)), Term::List(Vec::new()), "𝔽_p の上で AP = PJ と、P が正則なことを確かめた");
    Ok(())
}

// ---------------------------------------------------------------- 同時対角化・一般化固有値

/// $Bv=\mu v$ となる μ（体の元）。固有ベクトルでなければ None
fn ratio_of(fd: &Alg, b: &[Vec<Rat>], v: &FVec, budget: &Budget) -> Result<Option<Poly>, Stop> {
    let lifted: FMat = b.iter().map(|r| r.iter().map(|q| Poly::constant(q.clone())).collect()).collect();
    let w = eigen::fmat_vec(fd, &lifted, v, budget)?;
    let Some(k) = v.iter().position(|x| !x.is_zero()) else { return Ok(None) };
    let mu = fd.mul(&w[k], &fd.inv(&v[k]), budget)?;
    for (x, y) in v.iter().zip(&w) {
        if fd.mul(x, &mu, budget)? != *y {
            return Ok(None);
        }
    }
    Ok(Some(mu))
}

fn together(a: &EMat, b: &EMat, out: &mut Out) -> Result<(), Stop> {
    let (qa, qb) = (ratios(a)?, ratios(b)?);
    let n = square(&qa)?;
    if square(&qb)? != n {
        return Err(nf("A と B の大きさが違います"));
    }
    let f = Ratios(out.budget);
    let (ab, ba) = (canon::mul(&f, &qa, &qb), canon::mul(&f, &qb, &qa));
    if let Some(k) = (0..n * n).find(|&k| ab.a[k] != ba.a[k]) {
        out.found(format!("\\text{{同時に対角化できません（}}AB\\ne BA\\text{{。({}, {}) 成分が }}{}\\text{{ と }}{}\\text{{）}}", k / n + 1, k % n + 1, to_latex(&Term::Num(ab.a[k].clone()), &out.st), to_latex(&Term::Num(ba.a[k].clone()), &out.st)), Term::List(Vec::new()), "同時対角化できるなら AB = BA");
        return Ok(());
    }
    for (m, letter) in [(&qa, "A"), (&qb, "B")] {
        let p = Poly(canon::minpoly(&f, m));
        if !matfun::squarefree(&p) {
            out.found(format!("\\text{{同時に対角化できません（}}{letter}\\text{{ が対角化できない。最小多項式 }}{}\\text{{）}}", poly_factors(&p, "t", &out.st, out.budget)?.0), Term::List(Vec::new()), "どちらも対角化できることが要る");
            return Ok(());
        }
    }
    // C = A + cB の固有空間が、A と B の共通の固有空間に分かれる c を探す。合わない c は n(n − 1)/2 個までなので、必ず見つかる
    let rows = |m: &Mat<Rat>| -> Vec<Vec<Rat>> { m.a.chunks(n).map(<[Rat]>::to_vec).collect() };
    let (ra, rb) = (rows(&qa), rows(&qb));
    'search: for c in 0..=(n * (n - 1) / 2) as i64 {
        let c = Rat::from(Int::from(c));
        let sum = EMat { rows: n, cols: n, a: qa.a.iter().zip(&qb.a).map(|(x, y)| Term::Num(x.clone() + y.clone() * &c)).collect() };
        let e = eigen::eigen(&sum, eigen::MAX_EIG, out.budget)?;
        let mut values = Vec::new();
        for g in &e.groups {
            for v in &g.vectors {
                match (ratio_of(&g.field, &ra, v, out.budget)?, ratio_of(&g.field, &rb, v, out.budget)?) {
                    (Some(x), Some(y)) => values.push([x, y]),
                    _ => continue 'search,
                }
            }
        }
        let chains: Vec<Vec<Vec<FVec>>> = e.groups.iter().map(|g| g.vectors.iter().map(|v| vec![v.clone()]).collect()).collect();
        let (p, _, _) = eigen::assemble(&e, &chains)?;
        // 列の並びは assemble と同じ（根の順に、その因数の固有ベクトル）
        let starts: Vec<usize> = e.groups.iter().scan(0, |s, g| Some(std::mem::replace(s, *s + g.vectors.len()))).collect();
        let mut diagonals = [Vec::new(), Vec::new()];
        for (root, g) in eigen::ordered_roots(&e) {
            for v in &values[starts[g]..starts[g] + e.groups[g].vectors.len()] {
                for (d, x) in diagonals.iter_mut().zip(v) {
                    d.extend(eigen::at_root(&vec![x.clone()], &root));
                }
            }
        }
        let diagonal = |d: &[Term]| -> Vec<Vec<Term>> { (0..n).map(|i| (0..n).map(|j| if i == j { d[i].clone() } else { Term::zero() }).collect()).collect() };
        let (da, db) = (diagonal(&diagonals[0]), diagonal(&diagonals[1]));
        if let Err(why) = eigen::check_similar(&ra, &p, &da).and_then(|()| eigen::check_similar(&rb, &p, &db)) {
            out.reject(&why);
            return Ok(());
        }
        let [p_text, a_text, b_text] = [&p, &da, &db].map(|m| eigen::mat_latex(m, &out.st));
        out.found(format!("P={p_text},\\ P^{{-1}}AP={a_text},\\ P^{{-1}}BP={b_text}"), Term::List(vec![eigen::to_matrix(&p), eigen::to_matrix(&da), eigen::to_matrix(&db)]), "1 つの P で、A も B も対角になることを確かめた");
        return Ok(());
    }
    Err(nf("内部エラー: 共通の固有ベクトルが見つかりません"))
}

/// 一般化固有値 $A\mathbf x=\lambda B\mathbf x$
fn pencil(a: &EMat, b: &EMat, out: &mut Out) -> Result<(), Stop> {
    let (qa, qb) = (ratios(a)?, ratios(b)?);
    let n = square(&qa)?;
    if square(&qb)? != n {
        return Err(nf("A と B の大きさが違います"));
    }
    let f = Ratios(out.budget);
    let r = Polys(&f);
    // det(tB − A)。固有多項式 χ_M(0) = (−1)^n det M から
    let m = Mat::new(n, n, qa.a.iter().zip(&qb.a).map(|(x, y)| canon::trim(&f, vec![-x.clone(), y.clone()])).collect());
    let d = canon::charpoly(&r, &m).swap_remove(0);
    let d = Poly(if n % 2 == 1 { r.neg(&d) } else { d });
    if d.is_zero() {
        out.found("\\det\\left(\\lambda B-A\\right)=0\\text{ がいつも成り立つので、どの }\\lambda\\text{ も固有値になる}".into(), Term::List(Vec::new()), "行列の束が特異");
        return Ok(());
    }
    let fac = poly::factor(&d, out.budget);
    if !fac.complete {
        return Err(Stop::TimeUp);
    }
    let mut groups = Vec::new();
    for (g, k) in fac.factors {
        let field = Alg { f: g.monic() };
        let alpha = field.alpha();
        let shifted: FMat = (0..n).map(|i| (0..n).map(|j| Poly::constant(qa.at(i, j).clone()).sub(&field.red(alpha.scale(qb.at(i, j))))).collect()).collect();
        let mut vectors = eigen::null_basis(&field, &shifted, out.budget)?;
        vectors.iter_mut().for_each(|v| eigen::clear_denominators(std::slice::from_mut(v)));
        for v in &vectors {
            if eigen::fmat_vec(&field, &shifted, v, out.budget)?.iter().any(|x| !x.is_zero()) {
                out.reject("Ax = λBx になりません");
                return Ok(());
            }
        }
        let roots = solve::irreducible_roots(&field.f, out.budget)?;
        groups.push(Group { factor: field.f.clone(), mult: k as usize, roots, vectors, field, shifted });
    }
    let missing = n - d.deg() as usize;
    let e = Eigen { n, a: qa.a.chunks(n).map(<[Rat]>::to_vec).collect(), charpoly: d.clone(), groups };
    let mut items = vec![format!("\\det\\left(\\lambda B-A\\right)={}", if d.deg() > 0 { poly_factors(&d, "\\lambda", &out.st, out.budget)?.0 } else { to_latex(&Term::Num(d.lc()), &out.st) })];
    items.extend(eigen::vectors_latex(&e, &out.st));
    if missing > 0 {
        let st = out.st;
        let ker: Vec<String> = canon::kernel(&f, &qb).iter().map(|v| eigen::col_latex(&v.iter().map(|q| Term::Num(q.clone())).collect::<Vec<_>>(), &st)).collect();
        items.push(format!("\\lambda=\\infty{}:\\ {}", eigen::mult_text(missing), ker.join(",\\ ")));
        out.rep.notes.push("B\\text{ が正則でないので、固有値 }\\infty\\text{（}B\\mathbf x=0\\text{ となる }\\mathbf x\\text{）がある}".into());
    }
    out.found(items.join(",\\quad "), Term::List(eigen::ordered_roots(&e).into_iter().map(|r| r.0).collect()), "det(λB − A) を因数分解し、体の中で (A − λB)x = 0 を解いて確かめた");
    Ok(())
}

// ---------------------------------------------------------------- シュア分解・A^k

/// 小数のシュア分解（Q, T と、掛け戻した差の最大）。`exact` があれば、固有値はそこから取る
#[allow(clippy::type_complexity)]
pub fn schur_values(n: usize, a: &[f64], real: bool, exact: Option<&Eigen>) -> Option<(Vec<(f64, f64)>, Vec<(f64, f64)>, f64)> {
    let z: Vec<(f64, f64)> = a.iter().map(|x| (*x, 0.0)).collect();
    let known = exact.and_then(|e| matfun::eigenvalues(e).map(|v| v.into_iter().flat_map(|(g, z)| std::iter::repeat_n(z, e.groups[g].mult)).collect::<Vec<_>>()));
    let s = canon::schur::schur(n, &z, real, known.as_deref())?;
    // 列の向き: Q の各列の、いちばん大きい成分を正に（実の形だけ。T の符号も合わせる）
    let (mut q, mut t) = (s.q, s.t);
    if real {
        for j in 0..n {
            let top = (0..n).max_by(|&i, &k| (q[i * n + j].0.abs() * (1.0 - 1e-9 * i as f64)).total_cmp(&(q[k * n + j].0.abs() * (1.0 - 1e-9 * k as f64)))).unwrap_or(0);
            if q[top * n + j].0 < 0.0 {
                (0..n).for_each(|i| q[i * n + j].0 = -q[i * n + j].0);
                (0..n).for_each(|i| t[i * n + j].0 = -t[i * n + j].0);
                (0..n).for_each(|i| t[j * n + i].0 = -t[j * n + i].0);
            }
        }
    }
    let mut worst = 0.0f64;
    for i in 0..n {
        for j in 0..n {
            let mut s = (-z[i * n + j].0, 0.0);
            for k in 0..n {
                for l in 0..n {
                    let (x, y, w) = (q[i * n + k], t[k * n + l], (q[j * n + l].0, -q[j * n + l].1));
                    let p = (x.0 * y.0 - x.1 * y.1, x.0 * y.1 + x.1 * y.0);
                    s = (s.0 + p.0 * w.0 - p.1 * w.1, s.1 + p.0 * w.1 + p.1 * w.0);
                }
            }
            worst = worst.max(s.0.hypot(s.1));
        }
    }
    Some((q, t, worst))
}

fn schur(m: &EMat, real: bool, out: &mut Out) -> Result<(), Stop> {
    if m.rows != m.cols || m.rows > eigen::MAX_EIG {
        return Err(nf(format!("シュア分解は、{0}×{0} までの正方行列で使います（{1}×{2} です）", eigen::MAX_EIG, m.rows, m.cols)));
    }
    let n = m.rows;
    let a = m
        .a
        .iter()
        .map(|t| super::ball::value(t, 64).ok().filter(|b| b.is_real()).map(|b| b.to_f64().0))
        .collect::<Option<Vec<f64>>>()
        .ok_or_else(|| nf("シュア分解は、成分が実数の行列で計算します"))?;
    let exact = if m.a.iter().all(|t| t.as_rat().is_some()) { eigen::eigen(m, eigen::MAX_EIG, out.budget).ok() } else { None };
    let (q, t, worst) = schur_values(n, &a, real, exact.as_ref()).ok_or_else(|| nf("シュア分解を、掛け戻しが合う精度で求められませんでした"))?;
    let short = |x: f64| {
        let s = format!("{:.4}", x);
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        if s == "-0" { "0".to_string() } else { s }
    };
    let text = |z: &(f64, f64)| {
        let (re, im) = (short(z.0), short(z.1));
        match (re.as_str(), im.as_str()) {
            (_, "0") => re,
            (r, i) => {
                let size = if matches!(i, "1" | "-1") { i.trim_end_matches('1').to_string() } else { i.to_string() };
                if r == "0" { format!("{size}i") } else { format!("{r}{}{size}i", if i.starts_with('-') { "" } else { "+" }) }
            }
        }
    };
    let star = if real { "\\mathsf T" } else { "*" };
    out.rep.notes.push(format!("\\text{{小数で計算した。}}QTQ^{{{star}}}\\text{{ を掛け戻すと、差は }}{:.0e}\\text{{ 以下}}", worst.max(1e-16)));
    if real && (0..n - 1).any(|k| t[(k + 1) * n + k].0 != 0.0) {
        out.rep.notes.push("\\text{対角の }2\\times2\\text{ のブロックは、共役な複素数の固有値の組}".into());
    }
    out.found(
        format!("Q\\approx{},\\ T\\approx{}\\quad\\left(A=QTQ^{{{star}}}\\right)", table(&Mat::new(n, n, q), text), table(&Mat::new(n, n, t), text)),
        Term::List(Vec::new()),
        "固有ベクトルを 1 本ずつ外した（小数）",
    );
    Ok(())
}

/// $A^k$ を文字 k の式と、低い次数の A の多項式で
fn power(m: &EMat, name: Option<String>, out: &mut Out) -> Result<(), Stop> {
    let q = ratios(m)?;
    let n = square(&q)?;
    let e = eigen::eigen(m, eigen::MAX_EIG, out.budget)?;
    let k = Term::Sym("k".into());
    let f = Ratios(out.budget);
    let minimal = matfun::minimal(&e.a, out.budget);
    let shown = name.unwrap_or("A".into());
    let answer = matfun::exact(&matfun::MatFn::Power(k), &Term::one(), &e, out.budget);
    // どの k でも使える関係: 最小多項式から A^{k+m} を戻す漸化式
    let d = minimal.deg() as usize;
    let step: Vec<Rat> = minimal.0[..d].iter().map(|c| -c.clone()).collect();
    let mut rule = String::new();
    for (i, c) in step.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()) {
        let minus = num::sign(c) < 0;
        rule.push_str(if minus { "-" } else if rule.is_empty() { "" } else { "+" });
        let size = if minus { -c.clone() } else { c.clone() };
        if size != Rat::ONE {
            rule.push_str(&to_latex(&Term::Num(size), &out.st));
        }
        rule.push_str(&if i == 0 { format!("{shown}^{{k}}") } else { format!("{shown}^{{k+{i}}}") });
    }
    out.rep.notes.push(format!("{shown}^{{k+{d}}}={}", if rule.is_empty() { "O" } else { &rule }));
    match answer {
        Ok(a) => {
            // k = m, m + 1, …, m + n で、くり返し掛けた値と比べる
            let from = matfun::nilpotent_size(&e, out.budget);
            for x in from..from + n + 1 {
                let there = canon::at_matrix(&f, &canon::power_mod(&f, x as u64, &minimal.0), &q);
                for (t, v) in a.items.iter().zip(&there.a) {
                    let put = super::diff::subst_checked(t, "k", &Term::int(x as i64)).map_err(|()| nf("内部エラー: 0 で割りました"))?;
                    if !eigen::is_zero_number(&super::term::add(vec![put, Term::Num(-v.clone())]))? {
                        out.reject(&format!("k = {x} で、掛けた値と違います"));
                        return Ok(());
                    }
                }
            }
            let when = a.notes.first().map(|w| format!("\\quad\\left({w}\\right)")).unwrap_or_default();
            let table = eigen::mat_latex(&a.items.chunks(n).map(<[Term]>::to_vec).collect::<Vec<_>>(), &out.st);
            out.found(format!("{shown}^{{k}}={table}{when}"), Term::Matrix(n, n, a.items), "固有値ごとの射影から k の式を作り、くり返し掛けた値と比べた");
        }
        Err(Stop::NotFound(_)) => {
            let note = out.rep.notes.pop().unwrap_or_default();
            out.found(note, Term::List(Vec::new()), "最小多項式から");
        }
        Err(stop) => return Err(stop),
    }
    Ok(())
}

/// $\sum_{k\ge0}A^k=(I-A)^{-1}$（収束するとき）
fn neumann(m: &EMat, name: Option<String>, out: &mut Out) -> Result<(), Stop> {
    let q = ratios(m)?;
    let n = square(&q)?;
    let e = eigen::eigen(m, eigen::MAX_EIG, out.budget)?;
    let sizes = matfun::eigenvalues(&e).ok_or_else(|| nf("固有値の値を計算できません"))?;
    let rho = sizes.iter().map(|(_, z)| z.0.hypot(z.1)).fold(0.0, f64::max);
    if (rho - 1.0).abs() <= 1e-9 {
        return Err(nf("スペクトル半径が 1 で、収束の境目にあたるので、和の式は出しません"));
    }
    if rho > 1.0 {
        return Err(Stop::NotExist("スペクトル半径が 1 より大きいので、和は発散します".into()));
    }
    let f = Ratios(out.budget);
    let one = canon::identity(&f, n);
    let gap = Mat::new(n, n, one.a.iter().zip(&q.a).map(|(x, y)| x.clone() - y).collect());
    let sum = canon::inverse(&f, &gap).filter(|s| canon::mul(&f, &gap, s) == one).ok_or_else(|| nf("内部エラー: I − A の逆行列"))?;
    let shown = name.unwrap_or("A".into());
    out.found(format!("\\sum_{{k=0}}^{{\\infty}}{shown}^{{k}}=\\left(I-{shown}\\right)^{{-1}}={}", rats_latex(&sum, &out.st)), terms(&sum), "スペクトル半径が 1 より小さいことと、(I − A)S = I を確かめた");
    Ok(())
}
