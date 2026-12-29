//! 名前を付けた不定積分 $F(x)=\int f\,dx$ と、積分定数を決める行 $F(0)=1$。
//!
//! 1. $F(x)=P(x)+c$ と置く。$P$ は原始関数の 1 つ、$c$ は**文字**（定義域が分かれていれば、区間ごとに別の文字）
//! 2. 式の一覧を上から見て、$c$ が 1 つだけ残る等式があれば、それで $c$ を決める（条件の行）。もう決まっている等式は、確かめる主張のまま
//! 3. 決まった $c$ は数として、ほかの行に渡す。決まらない $c$ は、行の両辺を文字の式のまま計算して、消えるかを見る。消えなければ「$C$ による」
//!
//! $P$ の式が、$f$ の定義域の区間の途中で切れるとき（$\int\frac{dx}{2+\cos x}$ の $\arctan(\tan\frac x2)$ など）は、その式を値に使わず、
//! $\int_b^xf(t)\,dt$ を使う（式の差は、切れ目をまたぐと積分の値と違うため）

use super::domain::{self, Domain};
use super::read::{shape, Ctx, Shape, Side};
use crate::eval::Params;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::latex::{to_latex, Style};
use crate::exact::term::{self, Term};
use crate::exact::{integrate, vanish};
use crate::forms::engine_text;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel};

/// 積分定数の文字の頭（画面からは打てない字）
const MARK: &str = "cǀ";

/// 名前の付いた不定積分
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Family {
    pub name: String,
    /// 引数の名前（1 つ目でなくてもよいが、積む文字を含む）
    pub args: Vec<String>,
    pub side: Side,
    /// 定義の行の文
    pub line: String,
}

/// 原始関数の 1 つ $P$
#[derive(Debug, Clone)]
pub(super) struct Base {
    /// 計算エンジンの文
    pub text: String,
    /// 初等関数などの式で書けたか（書けなければ、定積分の形）
    pub term: Option<Term>,
    pub domain: Option<Domain>,
    /// 式はあるが使わなかったわけ（定義域の区間の途中で切れるなど）
    pub broken: Option<&'static str>,
}

/// 積分定数 1 つ
#[derive(Debug, Clone)]
pub(super) struct Constant {
    pub symbol: String,
    pub value: Option<Term>,
}

#[derive(Debug, Clone)]
pub(super) struct Solved {
    pub family: Family,
    pub base: Base,
    pub constants: Vec<Constant>,
}

/// 積む文字と中身
pub(super) fn functions(side: &Side) -> Option<(&str, &str)> {
    if let Side::Functions { var, body, .. } = side { Some((var, body)) } else { None }
}

/// 積分定数の文字 C・C_1・K・c を、スライダーで決めているか
pub(super) fn by_slider(side: &Side, params: &Params) -> bool {
    let Side::Functions { shift: Some(s), .. } = side else { return false };
    let none = Params::new();
    let ctx = Ctx { lines: Vec::new(), params: &none };
    Scan::new(s).is_some_and(|s| s.names().iter().any(|n| params.contains_key(n) && ctx.constant(n)))
}

/// 行の一覧の、名前の付いた不定積分（同じ名前は、上の 1 つ）。$F'(x)=f$ は、条件の行か値の行が F を使うときだけ
pub(super) fn families(lines: &[&str], own: &str, params: &Params) -> Vec<Family> {
    let mut out: Vec<Family> = Vec::new();
    for (k, line) in lines.iter().enumerate() {
        if !super::read::hinted(line) {
            continue;
        }
        let ctx = Ctx { lines: lines.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| *l).collect(), params };
        let Some(Shape::Named { name, args, side }) = shape(line, &ctx) else { continue };
        if out.iter().any(|f| f.name == name) || matches!(side, Side::Refused(_)) {
            continue;
        }
        // F'(x)=x だけの行は、微分方程式の図のまま（dF=x dx は、関数の集合）
        let calls = |l: &str| Scan::new(l).is_some_and(|s| s.uses(&name).any(|k| s.after_primes(k) == k + 1));
        if !super::read::has_indefinite(line) && !line.contains("@int(") && !line.contains('⦃') && !line.trim().starts_with(&format!("d{name}")) && !lines.iter().chain([&own]).any(|l| l.trim() != line.trim() && calls(l)) {
            continue;
        }
        // f(x)=x^2 と決めた f の f'(x)=2x は、f を決める行でなく、確かめる等式
        if !super::read::has_indefinite(line) && !line.contains("@int(") && !line.contains('⦃') && lines.iter().chain([&own]).any(|l| l.trim() != line.trim() && written_out(l, &name, params)) {
            continue;
        }
        // 複素数の時間や、経路に沿った値 w(i)・w(C(2π)) を聞く行では、微分方程式の行のまま（complex_rows/time.rs が経路に沿って続ける）
        if !super::read::has_indefinite(line) && !line.contains("@int(") && !line.contains('⦃') && imaginary(own, lines, &name, true, params) {
            continue;
        }
        // 未知の関数の残る q'(t)=p(t) は、連立の微分方程式
        if !super::read::has_indefinite(line) && !line.contains("@int(") && !line.contains('⦃') {
            let known = functions(&side).is_some_and(|(v, body)| Scan::new(body).is_some_and(|s| s.names().iter().all(|n| n == v || !ctx.open(n) || s.bound(&|_| false).contains(n))));
            if !known {
                continue;
            }
        }
        let var = functions(&side).map(|(v, _)| v.to_string());
        let args = match (&var, args.is_empty()) {
            (Some(v), true) => vec![v.clone()],
            // F(t)=∫x dx のように文字が食い違う行・1 変数でない形式の、引数を書かない行は、ここでは読まない
            (Some(v), false) if !args.contains(v) => continue,
            (None, true) => match &side {
                Side::Form { text, .. } => crate::forms::coordinates(text, &ctx.lines, params),
                _ => continue,
            },
            _ => args,
        };
        out.push(Family { name, args, side, line: line.trim().to_string() });
    }
    out
}

/// 値の式の文字は、f の文字と重ならないように
fn dummy(text: &str) -> &'static str {
    let used = Scan::new(text).map(|s| s.names()).unwrap_or_default();
    ["s", "t", "u", "v", "w"].into_iter().find(|v| !used.iter().any(|n| n == v)).unwrap_or("s")
}

/// 誤差関数などは、どこでも決まる関数の 1 つとして定義域を見る
fn tame(e: &Expr) -> Expr {
    use crate::functions::Func;
    e.rewrite(&|e| match e {
        // どの実数でも値のある関数
        Expr::Call(Func::Erf | Func::FresnelS | Func::FresnelC | Func::Sinc | Func::Cbrt, v) => Some(Expr::Call(Func::Sin, v.iter().map(tame).collect())),
        // 1/cos・1/sin・cos/sin
        Expr::Call(f @ (Func::Sec | Func::Csc | Func::Cot), v) => {
            let below = if *f == Func::Sec { Func::Cos } else { Func::Sin };
            Some(Expr::Bin(crate::parser::BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(Expr::Call(below, v.iter().map(tame).collect()))))
        }
        _ => None,
    })
}

pub(super) fn parsed(text: &str) -> Option<Expr> {
    crate::parser::parse_with(text, &crate::expand::names()).ok()
}

/// 中身 `body`（文字 `var`）の原始関数の 1 つ（定義の表を入れてから呼ぶ）
pub(super) fn base(var: &str, body: &str, params: &Params) -> Base {
    let e = parsed(body);
    let domain = e.as_ref().and_then(|e| domain::of(&tame(e), var, params));
    let mut letters = vec![var.to_string()];
    if let Some(e) = &e {
        e.collect_vars(&mut letters);
    }
    letters.retain(|n| !params.contains_key(n));
    let mut broken = None;
    let read = e.and_then(|e| vanish::expr_with(&e, params, &letters).ok());
    // スライダーの文字のままで見つからなければ（x^a の a = −1 など）、今の値を入れて
    let tries = read.into_iter().flat_map(|(f, asm)| [Some((f.clone(), asm.clone())), vanish::at_sliders(&f, params).filter(|n| *n != f).map(|n| (n, asm))]).flatten();
    let found = tries.into_iter().find_map(|(f, asm)| {
        let g = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK, || integrate::antiderivative_with(&f, var, &asm).ok().flatten()).0.or_else(|| error_function(&f, var, params))?;
        // 今のスライダーの値で割り算が 0 になる式は使わない
        vanish::at_sliders(&g, params).filter(|g| !g.has_division_by_zero())?;
        let text = engine_text(&g).filter(|_| !g.has_division_by_zero())?;
        // 途中で切れない式だけ
        broken = match domain.as_ref().map(|d| (d, parsed(&text).and_then(|p| domain::of(&tame(&p), var, params)))) {
            None => None,
            Some((d, Some(p))) if d.within(&p) => None,
            Some((_, Some(_))) => Some("求めた原始関数の式は、定義域の途中で切れます（切れ目をまたぐと使えません）。図は、数値で積分した、つながった曲線です（近似）"),
            Some((_, None)) if logarithmic(&g, var) => None,
            Some((_, None)) => Some("求めた原始関数の式が、定義域の途中で切れないかを確かめられません。図は、数値で積分した、つながった曲線です（近似）"),
        };
        broken.is_none().then_some((text, g))
    });
    if let Some((text, g)) = found {
        return Base { text, term: Some(g), domain, broken: None };
    }
    let s = dummy(body);
    let inner = super::read::renamed(body, var, s);
    let from = |lo: &str| format!("@int({s},{lo},{})({inner})", crate::views::written(var));
    let text = match &domain {
        Some(Domain::Spans(v)) if v.len() > 1 || v.first().is_some_and(|s| s.lo.is_some() || s.hi.is_some()) => {
            let parts: Vec<String> = v.iter().filter_map(|s| Some(format!("{}, {}", from(&start(s)?), domain::condition(s, &crate::views::written(var))?))).collect();
            format!("@cases({})", parts.join("; "))
        }
        _ => from("0"),
    };
    Base { text, term: None, domain, broken }
}

/// $R+\sum c_i\ln|u_i|$（$R$・$u_i$ は、極のほかでは滑らかな式、$c_i$ は定数）の形か。
///
/// この形の原始関数は、中身が有限な点の近くで微分が有限なので、極も対数の発散も持たず、そこで切れない（$\arctan$ のような跳びは、この形には出ない）
fn logarithmic(t: &Term, x: &str) -> bool {
    use crate::functions::Func;
    let still = |t: &Term| !crate::exact::solve::contains(t, x);
    let log = |t: &Term| matches!(t, Term::Fn(Func::Ln, v) if matches!(v.as_slice(), [Term::Fn(Func::Abs, u)] if u.iter().all(|u| meromorphic(u, x))));
    match t {
        Term::Add(v) => v.iter().all(|t| logarithmic(t, x)),
        Term::Mul(v) if v.iter().any(log) => v.iter().filter(|t| !still(t)).count() == 1,
        t => log(t) || meromorphic(t, x),
    }
}

/// 極のほかでは滑らかな式（多項式・sin・cos・tan・$e^{\text{多項式}}$ の、和・積・整数べき）か
fn meromorphic(t: &Term, x: &str) -> bool {
    use crate::functions::Func;
    let entire = |t: &Term| crate::exact::solve::poly_in(t, x).is_some();
    match t {
        t if !crate::exact::solve::contains(t, x) => true,
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| meromorphic(t, x)),
        Term::Pow(b, e) if **b == Term::Atom(term::Atom::E) => entire(e),
        Term::Pow(b, e) => meromorphic(b, x) && e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE),
        Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Exp, v) => v.iter().all(entire),
        _ => false,
    }
}

/// $k\,e^{ax^2+bx+c}$（$a<0$）の原始関数 $k\,e^{c-\frac{b^2}{4a}}\frac{\sqrt\pi}{2\sqrt{-a}}\operatorname{erf}\left(\sqrt{-a}\left(x+\frac b{2a}\right)\right)$
fn error_function(f: &Term, x: &str, params: &Params) -> Option<Term> {
    use crate::functions::Func;
    let factors = if let Term::Mul(v) = f { v.clone() } else { vec![f.clone()] };
    let (own, rest): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|t| crate::exact::solve::contains(t, x));
    // sin(ax²)・cos(ax²) はフレネル積分 S(x)=∫₀ˣ sin(πt²/2)dt・C(x) で
    if let [Term::Fn(f @ (Func::Sin | Func::Cos), v)] = own.as_slice() {
        let p = crate::exact::solve::poly_in(&crate::exact::commands::expand(v.first()?), x)?;
        let [c, b, a] = p.as_slice() else { return None };
        if !c.is_zero() || !b.is_zero() || crate::exact::values::real_sign(&vanish::at_sliders(a, params)?)? <= 0 {
            return None;
        }
        let half = Term::rat(1, 2);
        let scale = term::pow(term::div(term::mul(vec![Term::int(2), a.clone()]), Term::Atom(term::Atom::Pi)), half.clone());
        let front = term::pow(term::div(Term::Atom(term::Atom::Pi), term::mul(vec![Term::int(2), a.clone()])), half);
        let g = term::call(if *f == Func::Sin { Func::FresnelS } else { Func::FresnelC }, vec![term::mul(vec![scale, Term::Sym(x.into())])]);
        return Some(term::mul([rest, vec![front, g]].concat()));
    }
    let [Term::Pow(base, q)] = own.as_slice() else { return None };
    if **base != Term::Atom(term::Atom::E) {
        return None;
    }
    let p = crate::exact::solve::poly_in(&crate::exact::commands::expand(q), x)?;
    let [c, b, a] = p.as_slice() else { return None };
    let sign = crate::exact::values::real_sign(&vanish::at_sliders(a, params)?)?;
    if sign >= 0 {
        return None;
    }
    let int = Term::int;
    let root = term::pow(term::neg(a.clone()), Term::rat(1, 2));
    let shift = term::div(b.clone(), term::mul(vec![int(2), a.clone()]));
    let height = term::sub(c.clone(), term::div(term::pow(b.clone(), int(2)), term::mul(vec![int(4), a.clone()])));
    let front = [rest, vec![term::pow((**base).clone(), height), Term::rat(1, 2), term::pow(Term::Atom(term::Atom::Pi), Term::rat(1, 2)), term::pow(root.clone(), int(-1))]].concat();
    Some(term::mul([front, vec![term::call(Func::Erf, vec![crate::exact::commands::expand(&term::mul(vec![root, term::add(vec![Term::Sym(x.into()), shift])]))])]].concat()))
}

/// $\operatorname{erf}(0)=S(0)=C(0)=0$ を入れた式
fn at_origin(t: &Term) -> Term {
    use crate::functions::Func;
    match t {
        Term::Fn(Func::Erf | Func::FresnelS | Func::FresnelC, v) if v.iter().all(Term::is_zero) => Term::zero(),
        Term::Add(v) => term::add(v.iter().map(at_origin).collect()),
        Term::Mul(v) => term::mul(v.iter().map(at_origin).collect()),
        _ => t.clone(),
    }
}

/// 誤差関数・フレネル積分の入った式か（ふつうの不定積分の道は、まだ答えない）
pub(super) fn special(t: &Term) -> bool {
    use crate::functions::Func;
    match t {
        Term::Fn(Func::Erf | Func::FresnelS | Func::FresnelC, _) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(special),
        Term::Pow(b, e) => special(b) || special(e),
        _ => false,
    }
}

/// 区間の中の、きりのよい点（0 が入れば 0）
fn start(s: &crate::exact::spans::Span) -> Option<String> {
    let (lo, hi) = domain::ends(s)?;
    if lo < 0.0 && 0.0 < hi || lo == 0.0 && s.lo.as_ref().is_some_and(|e| e.1) {
        return Some("0".into());
    }
    let text = |e: &Option<(Term, bool)>| e.as_ref().and_then(|e| engine_text(&e.0));
    Some(match (text(&s.lo), text(&s.hi)) {
        (Some(a), Some(b)) => format!("(({a})+({b}))/2"),
        (Some(a), None) => format!("({a})+1"),
        (None, Some(b)) => format!("({b})-1"),
        (None, None) => "0".into(),
    })
}

/// 区間の数だけの積分定数。無限個に分かれるときは、番号の 1 次式 $c_0+c_1n$（どちらも消えなければ、区間をまたいでいる）。
/// ほかの座標のある $C(y)$ は、$c_0+c_1y+c_2y^2$ で見分ける
fn symbols(k: usize, base: &Base, others: usize) -> Vec<Constant> {
    let n = match &base.domain {
        Some(Domain::Spans(v)) => v.len().max(1),
        Some(Domain::Periodic(v)) => 1 + v.len(),
        None => 1,
    };
    let n = if others > 0 { n + 2 * others } else { n };
    let digits = |k: usize| k.to_string().chars().map(|c| (b'a' + (c as u8 - b'0')) as char).collect::<String>();
    (0..n).map(|j| Constant { symbol: format!("{MARK}{}ǀ{}", digits(k), digits(j)), value: None }).collect()
}

impl Solved {
    fn others(&self) -> Vec<String> {
        let own = functions(&self.family.side).map(|(v, _)| v.to_string());
        self.family.args.iter().filter(|a| own.is_some() && Some(*a) != own.as_ref()).cloned().collect()
    }

    /// 定義の行。決まっていない定数は `open` の文
    pub(super) fn definition(&self, open: &dyn Fn(&Constant) -> String) -> String {
        let var = functions(&self.family.side).map(|(v, _)| crate::views::written(v)).unwrap_or_default();
        let say = |c: &Constant| match &c.value {
            Some(t) => {
                let text = decimal(t).or_else(|| engine_text(t)).unwrap_or_else(|| "0".into());
                format!("({})", symbols_in(t).into_iter().fold(text, |s, n| s.replace(&crate::views::written(&n), &open(&Constant { symbol: n.clone(), value: None }))))
            }
            None => open(c),
        };
        let others = self.others();
        let (own, rest) = self.constants.split_at(self.constants.len() - 2 * others.len());
        let mut constant = match &self.base.domain {
            Some(Domain::Spans(v)) if v.len() > 1 => {
                let parts: Vec<String> = v.iter().zip(own).filter_map(|(s, c)| Some(format!("{}, {}", say(c), domain::condition(s, &var)?))).collect();
                format!("@cases({})", parts.join("; "))
            }
            Some(Domain::Periodic(v)) if own[1..].iter().any(|c| c.value.is_some() || say(c) != "0") => {
                let steps = v.iter().zip(&own[1..]).filter_map(|((b, p), c)| Some(format!("+{}*floor(({var}-({}))/({}))", say(c), engine_text(b)?, engine_text(p)?)));
                format!("{}{}", say(&own[0]), steps.collect::<String>())
            }
            _ => say(&own[0]),
        };
        for (y, c) in others.iter().zip(rest.chunks(2)) {
            let y = crate::views::written(y);
            constant.push_str(&format!("+{}*{y}+{}*{y}^2", say(&c[0]), say(&c[1])));
        }
        let args: Vec<String> = self.family.args.iter().map(|a| crate::views::written(a)).collect();
        let head = format!("{}({})", crate::views::written(&self.family.name), args.join(","));
        if constant == "0" { format!("{head}={}", self.base.text) } else { format!("{head}=({})+{constant}", self.base.text) }
    }

    pub(super) fn settled(&self) -> bool {
        self.constants.iter().all(|c| c.value.as_ref().is_some_and(|t| symbols_in(t).is_empty()))
    }

    /// 定数の式（決まっていなければ、その文字）
    pub(super) fn raw(&self) -> Vec<Term> {
        self.constants.iter().map(|c| c.value.clone().unwrap_or_else(|| Term::Sym(c.symbol.clone()))).collect()
    }
}

/// 名前の付いた不定積分の行を `replace` で書き直し、条件の行を外した一覧
pub(super) fn sheet(lines: &[&str], solved: &[Solved], params: &Params, open: &dyn Fn(&Constant) -> String) -> String {
    let names = names_of(solved);
    let mut out = Vec::new();
    let own = |l: &str| solved.iter().any(|s| s.family.line == l.trim());
    let kept = quiet(lines, &names, params);
    for l in lines.iter().filter(|l| own(l) || kept.contains(l)) {
        match solved.iter().find(|s| s.family.line == l.trim()) {
            Some(s) => out.push(s.definition(open)),
            None => out.push(l.to_string()),
        }
    }
    out.join("\n")
}

pub(super) fn letter_of(c: &Constant) -> String {
    crate::views::written(&c.symbol)
}

fn is_symbol(name: &str) -> bool {
    name.starts_with(MARK)
}

pub(super) fn symbols_in(t: &Term) -> Vec<String> {
    let mut v = Vec::new();
    crate::exact::solve::collect_syms(t, &mut v);
    v.retain(|n| is_symbol(n));
    v.sort();
    v.dedup();
    v
}

/// 名前の付いた不定積分（`names`）を、ほかの定義を通してでも使っている文か
pub(super) fn reaches(text: &str, lines: &[&str], names: &[String]) -> bool {
    let mut seen: Vec<String> = Vec::new();
    let mut todo = vec![text.to_string()];
    while let Some(t) = todo.pop() {
        let Some(s) = Scan::new(&t) else { continue };
        for n in s.names() {
            if names.contains(&n) {
                return true;
            }
            if !seen.contains(&n) {
                for l in lines.iter().filter(|l| crate::generic::left_name(l).as_deref() == Some(n.as_str())) {
                    todo.extend(l.split_once('=').map(|(_, r)| r.to_string()));
                }
                seen.push(n);
            }
        }
    }
    false
}

/// 行 `line` が、関数 `name` を式で決めているか（$f(x)=x^2$。スライダーの点での値 $f(a)=3$ は違う）
fn written_out(line: &str, name: &str, params: &Params) -> bool {
    crate::parser::definition_head(line).is_some_and(|h| crate::views::unwritten(h.0.trim()) == name && !h.1.iter().any(|a| params.contains_key(a)))
}

/// 行 `text` が、`name` を虚数の点（$i$ の入った式・虚部のあるスライダー）で呼んでいるか。`paths` なら、範囲のある曲線の点 $C(b)$ も数える
pub(super) fn imaginary(text: &str, lines: &[&str], name: &str, paths: bool, params: &Params) -> bool {
    use crate::parser::{Constant, Tok};
    let Some(s) = Scan::new(text) else { return false };
    if paths && text.contains("に沿") && s.uses(name).next().is_some() {
        return true;
    }
    let mut todo: Vec<String> = s
        .uses(name)
        .filter_map(|k| {
            let open = s.after_primes(k);
            let end = (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open)).flatten()?;
            Some(s.chars(s.end(open), s.start(end)))
        })
        .collect();
    let mut seen: Vec<String> = Vec::new();
    while let Some(t) = todo.pop() {
        let Some(s) = Scan::new(&t) else { continue };
        if (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(Constant::I)))) || paths && t.contains("@cases(") {
            return true;
        }
        for n in s.names().into_iter().filter(|n| n != name) {
            if params.get(&n).is_some_and(|v| v.im != 0.0) {
                return true;
            }
            if !seen.contains(&n) {
                let right = |l: &&str| l.split_once('=').filter(|(h, _)| h.split('(').next().is_some_and(|h| crate::views::unwritten(h.trim()) == n)).map(|(_, r)| r.to_string());
                todo.extend(lines.iter().filter_map(right));
                seen.push(n);
            }
        }
    }
    false
}

/// 等式の 左 − 右 と関係（連なった式は None）
pub(super) fn gap(line: &str, params: &Params, symbols: &[String]) -> Option<(Term, Rel)> {
    let chains = crate::parser::parse_system_with(line, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([a, b], [rel]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let e = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    Some((value(&e, params, symbols)?, *rel))
}

/// 積分定数の文字を、スライダーに加えたもの（厳密値の道は、スライダーの文字を式に残せる。関数の定義の中でも同じ文字に見える）
pub(super) fn with_symbols(params: &Params, symbols: &[String]) -> Params {
    let mut out = params.clone();
    out.extend(symbols.iter().enumerate().map(|(k, s)| (s.clone(), num_complex::Complex64::new(0.37 + 0.61 * k as f64, 0.0))));
    out
}

/// 積分定数の文字を残した値の式
pub(super) fn value(e: &Expr, params: &Params, symbols: &[String]) -> Option<Term> {
    let (t, a) = vanish::expr_with(e, &with_symbols(params, symbols), &[]).ok()?;
    if t.has_division_by_zero() || matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return None;
    }
    let t = at_origin(&t);
    let short = crate::exact::commands::expand(&t);
    let short = if short.size() < t.size() || symbols_in(&short).len() < symbols_in(&t).len() { short } else { t };
    Some(vanish::simple(&short, &a))
}

/// 1 次式 $\alpha s+\beta=0$ の解
pub(super) fn linear(t: &Term, s: &str) -> Option<(Term, Term)> {
    let slope = vanish::simple(&diff(t, s).ok()?, &Default::default());
    if slope.is_zero() || !symbols_in(&slope).is_empty() {
        return None;
    }
    let at = subst_checked(t, s, &Term::zero()).ok()?;
    let root = term::neg(term::div(at, slope.clone()));
    let short = crate::exact::commands::expand(&root);
    Some((slope, vanish::simple(&if short.size() < root.size() { short } else { root }, &Default::default())))
}

/// 決まる値が、数とスライダー（と、まだ決まっていない定数）だけの式か
pub(super) fn fixed(t: &Term, params: &Params) -> bool {
    let mut v = Vec::new();
    crate::exact::solve::collect_syms(t, &mut v);
    v.iter().all(|n| params.contains_key(n) || is_symbol(n))
}

/// 条件の行か（関数・名前を決める行、導関数を決める行は、条件でない）
pub(super) fn is_condition(line: &str, params: &Params) -> bool {
    line.matches('=').count() == 1 && !line.contains(['<', '>', '≤', '≥', '≠', '∈', '⇒', '⇔', '∧', '∨', '¬', '@', '∀', '∃', '⦃'])
        // F(a)=b の a がスライダーなら、F を決める行でなく、値の等式
        && crate::parser::definition_head(line).is_none_or(|h| h.1.iter().any(|a| params.contains_key(a)))
        && Scan::new(line).is_some_and(|s| !matches!(s.tok(1), Some(crate::parser::Tok::Rel(_))))
        || line.contains('@') && line.starts_with("@int(") && !super::read::has_indefinite(line) && line.matches('=').count() == 1
}

/// 中身の値が、点・行列（成分の並び）か。積分定数も成分ごとになるので、曲線の族にしない（定義の表を入れてから呼ぶ）
pub(super) fn listed_value(var: &str, body: &str, params: &Params) -> bool {
    let several = |t: &Term| matches!(t, Term::Matrix(..) | Term::Tuple(_) | Term::List(_));
    let Some(e) = parsed(body) else { return body.contains('⟦') };
    matches!(e, Expr::Tuple(_)) || vanish::expr_with(&e, params, &[var.to_string()]).is_ok_and(|(t, _)| several(&t))
}

/// 微分の記号の残る中身を、微分を計算した文に
pub(super) fn plainer(var: &str, body: &str, params: &Params) -> Option<String> {
    if !body.contains("@diff(") && !body.contains('\'') {
        return None;
    }
    let (t, _) = vanish::expr_with(&parsed(body)?, params, &[var.to_string()]).ok()?;
    engine_text(&t).filter(|t| !t.contains("@diff(") && !t.contains('\''))
}

/// 式の一覧から、積分定数を決める。中身が点・行列の不定積分の名前も返す（読まずに残したもの）
pub(super) fn solve(lines: &[&str], own: &str, params: &Params) -> (Vec<Solved>, Vec<String>) {
    let list = families(lines, own, params);
    if list.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let plain: Vec<&str> = lines.iter().filter(|l| !list.iter().any(|f| f.line == l.trim())).copied().collect();
    let mut solved: Vec<Solved> = Vec::new();
    let mut several: Vec<String> = Vec::new();
    {
        let Some(_defs) = install(&quiet(&plain, &list.iter().map(|f| f.name.clone()).collect::<Vec<_>>(), params).join("\n"), params) else { return (Vec::new(), Vec::new()) };
        for (k, f) in list.into_iter().enumerate() {
            let base = match &f.side {
                Side::Functions { var, body, .. } if listed_value(var, body, params) => {
                    several.push(f.name);
                    continue;
                }
                Side::Functions { var, body, shift, .. } => {
                    let mut b = base(var, body, params);
                    if let Some(s) = shift {
                        b.text = format!("({})+({s})", b.text);
                    }
                    b
                }
                Side::Form { text, .. } => match crate::forms::potential(text, &plain, params) {
                    Ok(p) => match p.found.as_ref().and_then(engine_text) {
                        Some(text) => Base { text, term: p.found, domain: None, broken: None },
                        None => continue,
                    },
                    Err(_) => continue,
                },
                Side::Refused(_) => continue,
            };
            let others = functions(&f.side).map_or(0, |(v, _)| f.args.iter().filter(|a| *a != v).count());
            let mut constants = symbols(k, &base, others);
            // ∫f dx + C の C がスライダーなら、定数はその値（P に足してある）
            if by_slider(&f.side, params) {
                constants.iter_mut().for_each(|c| c.value = Some(Term::zero()));
            }
            solved.push(Solved { family: f, base, constants });
        }
    }
    let names = names_of(&solved);
    let conditions: Vec<&str> = plain.iter().copied().filter(|l| is_condition(l.trim(), params) && reaches(l, &plain, &names)).collect();
    for line in conditions {
        if solved.iter().all(Solved::settled) {
            break;
        }
        if let Some((s, v)) = settles(line, &plain, &solved, params) {
            put(&mut solved, &s, &v);
        }
    }
    (solved, several)
}

/// 数値で求めた定数は、小数のまま（15 桁の分数 $\frac{46016298946769}{125000000000000}$ で書くと、丸めの見積もりが広くなって、真偽が決まらない）
fn decimal(t: &Term) -> Option<String> {
    let v = t.is_number().then(|| super::domain::near(t)).flatten()?;
    let text = format!("{v}");
    let digits = text.chars().filter(char::is_ascii_digit).count();
    (matches!(t, Term::Num(_)) && digits > 12 && !text.contains('e') && crate::exact::num::rat_of_literal(v).map(Term::Num).as_ref() == Some(t)).then_some(text)
}

/// 等式の行 `line` で決まる積分定数と、その値
pub(super) fn settles(line: &str, plain: &[&str], solved: &[Solved], params: &Params) -> Option<(String, Term)> {
    let symbols: Vec<String> = solved.iter().flat_map(|s| &s.constants).map(|c| c.symbol.clone()).collect();
    let _defs = install(&symbolic(plain, solved, params), &with_symbols(params, &symbols))?;
    let Some((t, rel)) = gap(line, params, &symbols) else { return roughly(line, solved, params) };
    let left = symbols_in(&t);
    let (s, (_, root)) = left.iter().filter(|_| rel == Rel::Eq).find_map(|s| Some((s.clone(), linear(&t, s)?)))?;
    fixed(&root, params).then_some((s, root))
}

/// 式で出せない積分の入った条件 $F(1)=2$（$F'=e^{\sin x}$）: 1 つの定数の 1 次式なら、数値で解く
fn roughly(line: &str, solved: &[Solved], params: &Params) -> Option<(String, Term)> {
    let chains = crate::parser::parse_system_with(line, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    let ([a, b], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let e = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let open: Vec<&Constant> = solved.iter().flat_map(|s| &s.constants).filter(|c| c.value.is_none()).collect();
    let at = |s: &str, v: f64| {
        let mut p = params.clone();
        p.extend(open.iter().map(|c| (c.symbol.clone(), num_complex::Complex64::new(if c.symbol == s { v } else { 0.0 }, 0.0))));
        crate::discrete::letters::number(&e, &p).map(|v| v.0)
    };
    let zero = at("", 0.0)?;
    let moves: Vec<(&str, f64)> = open.iter().map(|c| Some((c.symbol.as_str(), at(&c.symbol, 1.0)? - zero))).collect::<Option<_>>()?;
    let [(s, slope)] = moves.into_iter().filter(|m| m.1.abs() > 1e-9).collect::<Vec<_>>()[..] else { return None };
    if (at(s, 2.0)? - zero - 2.0 * slope).abs() > 1e-6 * (1.0 + slope.abs()) {
        return None;
    }
    Some((s.to_string(), Term::Num(crate::exact::num::rat_of_literal(-zero / slope)?)))
}

/// 決まった値 `s = v` を、ほかの定数の値の中にも入れる
pub(super) fn put(solved: &mut [Solved], s: &str, v: &Term) {
    for c in solved.iter_mut().flat_map(|x| &mut x.constants) {
        if c.symbol == s {
            c.value = Some(v.clone());
        } else if let Some(old) = &c.value {
            if symbols_in(old).iter().any(|n| n == s) {
                c.value = subst_checked(old, s, v).ok().map(|t| vanish::simple(&crate::exact::commands::expand(&t), &Default::default()));
            }
        }
    }
}

/// 一覧のうち、不定積分 `names` の値の条件・主張の行でないもの
pub(super) fn quiet<'a>(plain: &[&'a str], names: &[String], params: &Params) -> Vec<&'a str> {
    plain.iter().copied().filter(|l| !(is_condition(l.trim(), params) && reaches(l, plain, names))).collect()
}

pub(super) fn names_of(solved: &[Solved]) -> Vec<String> {
    solved.iter().map(|s| s.family.name.clone()).collect()
}

/// 積分定数を文字のままにした、定義の一覧
pub(super) fn symbolic(plain: &[&str], solved: &[Solved], params: &Params) -> String {
    solved.iter().map(|s| s.definition(&letter_of)).chain(quiet(plain, &names_of(solved), params).into_iter().map(|l| l.to_string())).collect::<Vec<_>>().join("\n")
}

pub(super) fn install(src: &str, params: &Params) -> Option<crate::expand::Installed> {
    crate::generic::install(src, &mut [], params).ok()
}

/// 積分定数が 1 つだけの式の（地の文, LaTeX）。定数を和の最後に置く
pub(super) fn spoken(t: &Term, all: &[String]) -> (String, String) {
    // C_1 の形の名前は、書き出しが和の最後に並べる
    let one = all.len() == 1;
    let t = symbols_in(t).iter().fold(t.clone(), |t, s| {
        let k = if one { 0 } else { all.iter().position(|a| a == s).unwrap_or(0) + 1 };
        subst_checked(&t, s, &Term::Sym(format!("C_{k}"))).unwrap_or(t)
    });
    let plain = |s: String| if one { s.replace("C_{0}", "C").replace("C_0", "C") } else { s };
    let latex = plain(tex(&t));
    (crate::views::closed_forms::spaced(&crate::views::forms::words(&latex)), latex)
}

pub(crate) fn tex(t: &Term) -> String {
    let mut names = Vec::new();
    crate::exact::solve::collect_syms(t, &mut names);
    // C_1 の形の名前は、書き出しが積分定数として並べる
    let t = names.into_iter().filter(|n| !n.starts_with("C_")).fold(t.clone(), |t, n| match crate::exact::boolean::name_latex(&n) {
        s if s != n => subst_checked(&t, &n, &Term::Sym(s)).unwrap_or(t),
        _ => t,
    });
    to_latex(&t, &Style::default())
}
