//! 何乗かで 0 になる文字 $\varepsilon$ の計算（二重数による微分）: $\varepsilon^2=0$・$\varepsilon^3=0$・$\varepsilon_1^2=0,\ \varepsilon_2^2=0$ の行か、
//! 環の行 $D=\mathbb R[\varepsilon]/(\varepsilon^2)$・$D=\mathbb R[\varepsilon_1,\varepsilon_2]/(\varepsilon_1^2,\varepsilon_2^2)$ がある一覧の、$\varepsilon$ を使う行。
//!
//! 元は、単項式 $\varepsilon_1^{k_1}\varepsilon_2^{k_2}\cdots$ ごとの係数（実数の式）の表。関数の値は、テイラー展開
//! $g(a+N)=\sum_k\frac{g^{(k)}(a)}{k!}N^k$（$N$ は $\varepsilon$ の入った部分。何乗かで 0 になるので、有限の和で正確）。
//! $\varepsilon^2=0$ なら $f(a+b\varepsilon)=f(a)+bf'(a)\varepsilon$ で、$\varepsilon$ の係数が微分になる。
//!
//! 文字 1 つの環を行の終わりに書いた行（`… in D`）は、今までどおり [`crate::textbook::hypercomplex`] が読む。
//! $u=1+\varepsilon$ と決めた名前も、同じ計算に入れる。$\varepsilon$ をスライダーや式で決めている一覧は、ここでは読まない

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::{answer, with_definitions, Answer};
use crate::exact::convert::Converter;
use crate::exact::diff;
use crate::exact::latex::{to_latex, Style};
use crate::exact::num;
use crate::exact::term::{add, call, div, has_i, mul, neg, pow, sub, Term};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Rel, Tok};
use crate::textbook::hypercomplex::{coefficient, letters_text, parsed, placed, same, sides, tidy, zero};
use crate::textbook::{Read, Sheet};

const DEPTH: usize = 40;
/// テイラー展開の変数
const U: &str = "#u";

/// 文字ごとの、0 になる累乗
#[derive(Debug, Clone, PartialEq)]
struct Rules(Vec<(String, usize)>);

type Element = BTreeMap<Vec<usize>, Term>;
type Res<T> = Result<T, String>;

/// 極座標の $\theta,\varphi,\rho$ は、図形の式の文字なので入れない
const GREEK: [&str; 18] = ["alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "iota", "kappa", "lambda", "mu", "nu", "xi", "sigma", "tau", "chi", "omega"];

/// 何乗かで 0 と書けば、0 でない別の文字と読む名前か: ギリシャ文字（番号つきも）。ラテン文字は $d\ne0$ と書いてあるときだけ
/// （数の $a^2=0$ は $a=0$ のこと）
fn special(name: &str, sheet: &Sheet) -> bool {
    let base = name.trim_end_matches(|c: char| c.is_ascii_digit()).trim_end_matches('_');
    let stated = || {
        let one = name.chars().count() == 1 && !matches!(name, "x" | "y" | "z" | "w" | "t" | "i" | "e");
        one && sheet.lines.iter().any(|l| l.split_once('≠').is_some_and(|(a, b)| a.trim() == name && b.trim() == "0"))
    };
    GREEK.contains(&base) || stated()
}

/// `letter^(n)` の、文字と回数
fn power(s: &Scan, k: usize) -> Option<(String, usize, usize)> {
    let Tok::Var(v) = s.tok(k)? else { return None };
    (s.tok(k + 1) == Some(&Tok::Caret)).then_some(())?;
    let (n, end) = match (s.tok(k + 2)?, s.tok(k + 3), s.tok(k + 4)) {
        (Tok::LParen, Some(Tok::Num(n)), Some(Tok::RParen)) => (*n, k + 5),
        (Tok::Num(n), ..) => (*n, k + 3),
        _ => return None,
    };
    (n.fract() == 0.0 && (2.0..=64.0).contains(&n)).then(|| (v.clone(), n as usize, end))
}

/// 決まりの行 $\varepsilon^2=0$
fn rule(line: &str) -> Option<(String, usize)> {
    let s = Scan::new(line)?;
    let (v, n, end) = power(&s, 0)?;
    (s.tok(end) == Some(&Tok::Rel(Rel::Eq)) && s.tok(end + 1) == Some(&Tok::Num(0.0)) && s.len_tokens() == end + 2).then_some((v, n))
}

/// 環の文 $\mathbb R[\varepsilon_1,\varepsilon_2]/(\varepsilon_1^2,\varepsilon_2^2)$。割る式が文字の累乗だけのとき
fn ring(text: &str) -> Option<Rules> {
    let rest = text.trim().strip_prefix(['ℝ', 'ℚ'])?.trim_start();
    let (letters, rest) = match rest.strip_prefix("@gauss(") {
        Some(r) => r.split_once(')')?,
        None => rest.strip_prefix('[')?.split_once(']')?,
    };
    let letters: Vec<String> = letters.split(',').map(|t| crate::views::unwritten(t.trim())).collect();
    let by = rest.trim_start().strip_prefix('/')?.trim().strip_prefix('(')?.strip_suffix(')')?;
    let mut out = Vec::new();
    for t in by.split(',') {
        let s = Scan::new(t.trim())?;
        let (v, n, end) = power(&s, 0)?;
        (end == s.len_tokens() && !out.iter().any(|(w, _)| *w == v)).then_some(())?;
        out.push((v, n));
    }
    let all = letters.len() == out.len() && letters.iter().all(|l| out.iter().any(|(v, _)| v == l));
    all.then_some(Rules(out))
}

/// $\varepsilon_1\varepsilon_2=-\varepsilon_2\varepsilon_1$ のような、積の順で変わる決まりか（可換なこの計算では読まない）
fn anticommutes(line: &str) -> bool {
    line.split_once('=').is_some_and(|(a, b)| {
        let pair = |t: &str| Scan::new(t).filter(|s| s.len_tokens() == 2).map(|s| s.names()).filter(|n| n.len() == 2);
        pair(a).zip(b.trim().strip_prefix('-').and_then(pair)).is_some_and(|(p, q)| p[0] == q[1] && p[1] == q[0])
    })
}

struct Calc<'a, 'b> {
    rules: &'a Rules,
    sheet: &'a Sheet<'b>,
    /// 出てきた、決めていない文字（実数）
    free: RefCell<Vec<String>>,
}

fn unread(what: &str) -> String {
    format!("ε の入った{what}は、まだ計算しません（和・差・積・累乗・割り算と、sin・cos・tan・exp・ln・√ などの関数の値だけ）")
}

/// テイラー展開できる関数（折れ目・段が無い）
fn smooth(f: Func) -> bool {
    use Func::*;
    matches!(f, Sin | Cos | Tan | Sec | Csc | Cot | Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp | Ln | Log10 | Sqrt)
}

impl Calc<'_, '_> {
    fn scalar(&self, t: Term) -> Element {
        let mut out = Element::new();
        if !zero(&t) {
            out.insert(vec![0; self.rules.0.len()], t);
        }
        out
    }

    /// 数の部分
    fn head(&self, a: &Element) -> Term {
        a.get(&vec![0; self.rules.0.len()]).cloned().unwrap_or_else(Term::zero)
    }

    /// ε の入った部分
    fn tail(&self, a: &Element) -> Element {
        a.iter().filter(|(k, _)| k.iter().any(|n| *n > 0)).map(|(k, t)| (k.clone(), t.clone())).collect_tree()
    }

    fn plus(&self, a: Element, b: &Element) -> Element {
        let mut out = a;
        for (k, t) in b {
            let new = match out.get(k) {
                Some(s) => tidy(add(vec![s.clone(), t.clone()])),
                None => t.clone(),
            };
            if zero(&new) { out.remove(k) } else { out.insert(k.clone(), new) };
        }
        out
    }

    fn times(&self, a: &Element, b: &Element) -> Element {
        let mut out: BTreeMap<Vec<usize>, Vec<Term>> = BTreeMap::new();
        for (p, s) in a {
            for (q, t) in b {
                let k: Vec<usize> = p.iter().zip(q).map(|(m, n)| m + n).collect();
                if k.iter().zip(&self.rules.0).all(|(m, r)| *m < r.1) {
                    out.entry(k).or_default().push(mul(vec![s.clone(), t.clone()]));
                }
            }
        }
        out.into_iter().map(|(k, v)| (k, tidy(add(v)))).filter(|(_, t)| !zero(t)).collect_tree()
    }

    /// 1 変数の関数 `g`（[`U`] の式）の値
    fn apply(&self, g: &Term, a: &Element, what: &str) -> Res<Element> {
        let at = |g: &Term, v: &Term| diff::subst_checked(g, U, v).ok().filter(|t| !t.has_division_by_zero());
        let (head, tail) = (self.head(a), self.tail(a));
        let real = |t: Term| if has_i(&t) { Err(format!("{what} の値は実数になりません")) } else { Ok(t) };
        let first = at(g, &head).ok_or_else(|| self.none(what, &head))?;
        let (mut out, mut g, mut power, mut fact) = (self.scalar(real(tidy(first))?), g.clone(), self.scalar(Term::one()), Term::one());
        for k in 1.. {
            power = self.times(&power, &tail);
            if power.is_empty() {
                break;
            }
            g = diff::diff(&g, U).map_err(|_| "この関数は微分できません".to_string())?;
            fact = mul(vec![fact, Term::int(k)]);
            let c = at(&g, &head).ok_or_else(|| format!("{what} の値は存在しません（ε の無い部分 {} で微分できないので、ε について展開できません）", coefficient(&head)))?;
            out = self.plus(out, &self.times(&power, &self.scalar(real(tidy(div(c, fact.clone())))?)));
        }
        Ok(out)
    }

    fn none(&self, what: &str, head: &Term) -> String {
        format!("{what} の値は存在しません（ε の無い部分 {} で値がありません）", coefficient(head))
    }

    fn inverse(&self, a: &Element) -> Res<Element> {
        let head = self.head(a);
        if zero(&head) {
            return Err(if a.is_empty() { "0 で割る値は存在しません".into() } else {
                format!("1/({}) は存在しません（ε の無い部分が 0 の元は、何乗かすると 0 になるので、逆数がありません）", super::show::words(&self.latex(a)).unwrap_or_else(|| "…".into()))
            });
        }
        self.apply(&pow(Term::Sym(U.into()), Term::int(-1)), a, "逆数")
    }

    /// 単位の文字か、それを含む引数があるか
    fn moves(&self, e: &Expr, env: &[(String, Element)]) -> bool {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.iter().any(|n| env.iter().any(|v| v.0 == *n) || self.rules.0.iter().any(|r| r.0 == *n))
    }

    fn term(&self, e: &Expr) -> Res<Term> {
        if crate::parser::uses_i(e) {
            return Err("係数は実数です（虚数単位 i の入った式は、ε と一緒には計算しません）".into());
        }
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        for n in names {
            let mut free = self.free.borrow_mut();
            if !self.sheet.params.contains_key(&n) && !crate::expand::is_defined(&n) && !free.contains(&n) {
                free.push(n);
            }
        }
        let free = self.free.borrow().clone();
        let defs = crate::expand::current_defs();
        let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || Converter::new(&defs, self.sheet.params).with_letters(&free, &[], e).ok()).0;
        t.filter(|t| !t.has_division_by_zero()).ok_or_else(|| "係数の式を計算できません（0 で割っていないか・決めていない関数が無いか、確かめてください）".into())
    }

    fn eval(&self, e: &Expr, env: &[(String, Element)], depth: usize) -> Res<Element> {
        if depth == 0 {
            return Err("定義が深すぎます（自分を使う定義になっていないか、確かめてください）".into());
        }
        if !self.moves(e, env) {
            return Ok(self.scalar(tidy(self.term(e)?)));
        }
        let go = |e: &Expr| self.eval(e, env, depth - 1);
        Ok(match e {
            Expr::Var(v) => match (env.iter().find(|x| x.0 == *v), self.rules.0.iter().position(|r| r.0 == *v)) {
                (Some((_, x)), _) => x.clone(),
                (None, Some(k)) => Element::from([((0..self.rules.0.len()).map(|j| usize::from(j == k)).collect(), Term::one())]),
                _ => return Err(format!("{v} が決まっていません")),
            },
            Expr::Neg(a) => go(a)?.into_iter().map(|(k, t)| (k, neg(t))).collect_tree(),
            Expr::Bin(BinOp::Add, a, b) => self.plus(go(a)?, &go(b)?),
            Expr::Bin(BinOp::Sub, a, b) => self.plus(go(a)?, &go(b)?.into_iter().map(|(k, t)| (k, neg(t))).collect_tree()),
            Expr::Bin(BinOp::Mul, a, b) => self.times(&go(a)?, &go(b)?),
            Expr::Bin(BinOp::Div, a, b) => self.times(&go(a)?, &self.inverse(&go(b)?)?),
            Expr::Bin(BinOp::Pow, a, k) => self.power(a, &go(k)?, env, depth)?,
            Expr::Call(f, a) if a.len() == 1 && smooth(*f) => self.apply(&call(*f, vec![Term::Sym(U.into())]), &go(&a[0])?, f.names()[0])?,
            Expr::Call(f, _) => return Err(unread(&format!(" {} ", f.names()[0]))),
            Expr::Apply { name, primes, args } => {
                let mut body = crate::expand::function_body(name).ok_or_else(|| format!("関数 {} が決まっていません", crate::expand::screen_name(name)))?;
                let own: Vec<String> = (0..args.len()).map(crate::expand::arg_name).collect();
                for _ in 0..*primes {
                    let [v] = own.as_slice() else { return Err("導関数は、引数が 1 つの関数だけです".into()) };
                    body = crate::diff::diff(&body, v)?;
                }
                let env: Vec<(String, Element)> = own.into_iter().zip(args.iter().map(go).collect::<Res<Vec<_>>>()?).collect();
                self.eval(&body, &env, depth - 1)?
            }
            _ => return Err(unread("この書き方")),
        })
    }

    fn power(&self, a: &Expr, k: &Element, env: &[(String, Element)], depth: usize) -> Res<Element> {
        let exp = call(Func::Exp, vec![Term::Sym(U.into())]);
        if matches!(a, Expr::Const(Constant::E)) {
            return self.apply(&exp, k, "指数関数");
        }
        let x = self.eval(a, env, depth - 1)?;
        if !self.tail(k).is_empty() {
            // a^b = e^{b ln a}
            let ln = self.apply(&call(Func::Ln, vec![Term::Sym(U.into())]), &x, "累乗")?;
            return self.apply(&exp, &self.times(k, &ln), "累乗");
        }
        let k = self.head(k);
        match k.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok()) {
            Some(n) if n.abs() <= 1 << 20 => {
                // くり返し 2 乗
                let (mut base, mut n, mut out) = (if n < 0 { self.inverse(&x)? } else { x }, n.unsigned_abs(), self.scalar(Term::one()));
                while n > 0 {
                    if n & 1 == 1 {
                        out = self.times(&out, &base);
                    }
                    n >>= 1;
                    if n > 0 {
                        base = self.times(&base, &base);
                    }
                }
                Ok(out)
            }
            Some(_) => Err("累乗の指数が大きすぎます".into()),
            None => self.apply(&pow(Term::Sym(U.into()), k), &x, "累乗"),
        }
    }

    /// 次数の低い項から $8+12\,\varepsilon+6\,\varepsilon^{2}$
    fn latex(&self, a: &Element) -> String {
        let mut keys: Vec<&Vec<usize>> = a.keys().collect();
        keys.sort_by_key(|k| (k.iter().sum::<usize>(), std::cmp::Reverse((*k).clone())));
        let mut out = String::new();
        for k in keys {
            let unit: String = k.iter().zip(&self.rules.0).filter(|(n, _)| **n > 0).map(|(n, (v, _))| {
                let v = super::show::name_latex(v);
                if *n == 1 { v } else { format!("{v}^{{{n}}}") }
            }).collect::<Vec<_>>().join("\\,");
            let c = to_latex(&a[k], &Style { decimal: false, input: false });
            let whole = matches!(a[k], Term::Add(_)) && !unit.is_empty();
            let (minus, size) = match c.strip_prefix('-') {
                Some(r) if !whole => (true, r.to_string()),
                _ if whole => (false, format!("\\left({c}\\right)")),
                _ => (false, c),
            };
            out.push_str(if minus { "-" } else if out.is_empty() { "" } else { "+" });
            out.push_str(&match (size.as_str(), unit.is_empty()) {
                (s, true) => s.to_string(),
                ("1", _) => unit,
                (s, _) => format!("{s}\\,{unit}"),
            });
        }
        if out.is_empty() { "0".into() } else { out }
    }

    fn shown(&self, a: &Element) -> String {
        super::show::words(&self.latex(a)).unwrap_or_else(|| "右下の式".into())
    }
}

/// 行が、名前を決める行か（同じ名前の行がほかにあれば、等式）
fn defines(line: &str, sheet: &Sheet) -> bool {
    super::definition(line, sheet).is_some_and(|(head, _)| {
        let name = Scan::new(head).and_then(|s| if let Some(Tok::Var(v)) = s.tok(0) { Some(v.clone()) } else { None });
        !name.is_some_and(|n| sheet.lines.iter().any(|l| l.trim() != line && super::decides(l, &n)))
    })
}

/// 決まりの行・環の行そのもの。ほかの段が答える形（$\varepsilon^2=0$・文字 1 つの環）なら None
fn stated(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let power = |v: &str, n: usize| format!("{}{} = 0", crate::expand::screen_name(v), crate::rings::ring::raised(n));
    // ξ=e_1∧e_2 と決めた文字の ξ²=0 は、決まりでなく主張
    let decided = |v: &String| sheet.lines.iter().any(|l| rule(l).is_none() && super::decides(l, v));
    if let Some((v, n)) = rule(line).filter(|(v, n)| special(v, sheet) && !sheet.params.contains_key(v) && !decided(v) && !(*n == 2 && matches!(v.as_str(), "epsilon" | "varepsilon"))) {
        return Some(answer(Answer { kind: format!("何乗かで 0 になる文字の決まり {}（0 ではない、数とは別の文字）", power(&v, n)), latex: String::new() }));
    }
    let (name, right) = line.split_once('=').map_or((None, line), |(h, r)| (Some(crate::views::unwritten(h)), r));
    let r = ring(right).filter(|r| r.0.len() > 1)?;
    let list = |f: &dyn Fn(&(String, usize)) -> String| r.0.iter().map(f).collect::<Vec<_>>().join(", ");
    let ring = format!("ℝ[{}]/({})", list(&|(v, _)| crate::expand::screen_name(v)), list(&|(v, n)| format!("{}{}", crate::expand::screen_name(v), crate::rings::ring::raised(*n))));
    let kind = format!("{}剰余環 {ring}（{}）", name.as_ref().map_or(String::new(), |n| format!("{} = ", crate::expand::screen_name(n))), list(&|(v, n)| power(v, *n)));
    let mark = answer(Answer { kind: kind.clone(), latex: String::new() });
    if let Some(n) = name {
        notes.push(kind);
        crate::textbook::hypercomplex::define(&mark, &n);
    }
    Some(mark)
}

/// ε の入った式で決めた名前 $u=1+\varepsilon$ を、その式に開いた文
fn inlined(text: &str, line: &str, rules: &[(String, usize)], sheet: &Sheet) -> String {
    let named: Vec<(String, &str)> = sheet.lines.iter().filter(|l| l.trim() != line).filter_map(|l| {
        let (h, r) = l.split_once('=')?;
        let s = Scan::new(h).filter(|s| s.len_tokens() == 1)?;
        let Tok::Var(v) = s.tok(0)? else { return None };
        (!r.contains(['=', '⦃', '∈', '/']) || r.contains(")/(") && !r.contains(['=', '⦃', '∈'])).then(|| (v.clone(), r.trim()))
    }).filter(|(v, _)| !sheet.returns(v) && !sheet.params.contains_key(v) && !rules.iter().any(|r| r.0 == *v) && crate::equation::coord_index(v).is_none()).collect();
    // ε に行き着く名前だけ
    let mut moving: Vec<String> = rules.iter().map(|r| r.0.clone()).collect();
    for _ in 0..named.len() {
        for (v, r) in &named {
            if !moving.contains(v) && moving.iter().any(|m| crate::generic::uses(r, m)) {
                moving.push(v.clone());
            }
        }
    }
    let mut now = text.to_string();
    for _ in 0..8 {
        let new = named.iter().filter(|(v, _)| moving.contains(v)).fold(now.clone(), |t, (v, r)| if crate::generic::uses(&t, v) { super::direction::renamed(&t, v, &format!("({r})")) } else { t });
        if new == now {
            break;
        }
        now = new;
    }
    now
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if line.starts_with(super::DERIVED) || !sheet.lines.iter().any(|l| l.contains('^') && (l.contains("=0") || l.contains("= 0") || l.contains("]/") || l.contains(") /"))) {
        return Ok(None);
    }
    if let Some(t) = stated(line, sheet, notes) {
        return Ok(Some(t));
    }
    let (body, place) = match placed(line) {
        Some((b, p)) => (b, Some(p)),
        None => (line.to_string(), None),
    };
    let named = |p: &str| ring(p).or_else(|| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| h.trim() == p.trim()).and_then(|(_, r)| ring(r)));
    // 使える文字と決まり
    let rules = match &place {
        Some(p) => match named(p) {
            Some(r) if r.0.len() > 1 => r.0,
            _ => return Ok(None),
        },
        None => {
            let mut all: Vec<(String, usize)> = sheet.lines.iter().filter_map(|l| rule(l)).filter(|(v, _)| special(v, sheet)).collect();
            for r in sheet.lines.iter().filter_map(|l| ring(l.split_once('=')?.1)) {
                all.extend(r.0.into_iter().filter(|(v, _)| special(v, sheet)));
            }
            all
        }
    };
    if rules.is_empty() || rule(line).is_some() || sheet.lines.iter().any(|l| anticommutes(l)) {
        return Ok(None);
    }
    let Some(before) = Scan::new(&body).map(|s| s.names()) else { return Ok(None) };
    // 名前を決める行 u=√(4+ε) は、右辺の値。和・積だけの式は、今までの道（クリフォード代数の元）が答える
    let own = place.is_none() && defines(line, sheet) && !rules.iter().any(|r| line.split_once('=').is_some_and(|(h, b)| crate::views::unwritten(h) == r.0 && b.trim() == "0"));
    let head = if own {
        let Some((h, b)) = body.split_once('=') else { return Ok(None) };
        let plain = rules.iter().all(|r| r.1 == 2 && matches!(r.0.as_str(), "epsilon" | "varepsilon"));
        let simple = Scan::new(b).is_none_or(|s| (0..s.len_tokens()).all(|k| !matches!(s.tok(k), Some(Tok::Func(_) | Tok::Slash))));
        let name = Scan::new(h).filter(|s| s.len_tokens() == 1);
        if name.is_none() || plain && simple || crate::equation::coord_index(h.trim()).is_some() {
            return Ok(None);
        }
        Some((crate::views::unwritten(h), b.to_string()))
    } else {
        None
    };
    let body = inlined(head.as_ref().map_or(&body, |h| &h.1), line, &rules, sheet);
    let Some(s) = Scan::new(&body) else { return Ok(None) };
    let used = s.names();
    let mut rules: Vec<(String, usize)> = rules.into_iter().filter(|(v, _)| used.contains(v)).collect();
    rules.sort();
    rules.dedup();
    if rules.is_empty() {
        return Ok(None);
    }
    // 同じ文字に違う決まり・スライダーや式で決めた文字は、読まない。ε=0 は、名前を決める行でなく主張
    let decided = |v: &String| sheet.params.contains_key(v) || sheet.lines.iter().any(|l| l.trim() != line && super::decides(l, v) && rule(l).is_none());
    if rules.windows(2).any(|w| w[0].0 == w[1].0) || rules.iter().any(|(v, _)| decided(v)) {
        return Ok(None);
    }
    let Some((parts, signs)) = sides(&body) else { return Ok(None) };
    let rules = Rules(rules);
    let out = with_definitions(sheet, || row(&parts, &signs, &rules, head.as_ref().map(|h| h.0.as_str()), sheet, notes))?;
    let known = |n: &String| sheet.params.contains_key(n) || super::taken(sheet, n);
    super::remember(before.into_iter().filter(known).collect());
    Ok(Some(out))
}

fn row(parts: &[String], signs: &[char], rules: &Rules, name: Option<&str>, sheet: &Sheet, notes: &mut Vec<String>) -> Res<String> {
    let calc = Calc { rules, sheet, free: RefCell::default() };
    let values = parts.iter().map(|p| calc.eval(&parsed(p)?, &[], DEPTH)).collect::<Res<Vec<Element>>>()?;
    let free = calc.free.borrow().clone();
    let said: Vec<String> = rules.0.iter().map(|(v, n)| format!("{}{} = 0", crate::expand::screen_name(v), crate::rings::ring::raised(*n))).collect();
    let real = if free.is_empty() { String::new() } else { format!("。{} は実数", letters_text(&free)) };
    notes.push(format!("{} として計算しました{real}", said.join("、")));
    if signs.is_empty() {
        let v = &values[0];
        if let Some(n) = name {
            let kind = format!("{} = {}", crate::expand::screen_name(n), calc.shown(v));
            notes.insert(0, kind.clone());
            let mark = answer(Answer { kind, latex: calc.latex(v) });
            crate::textbook::hypercomplex::define(&mark, n);
            return Ok(mark);
        }
        // ε の消えた数は、ふつうの数の行
        if calc.tail(v).is_empty() && calc.head(v).is_number() {
            return Ok(format!("({})", crate::exact::latex::to_engine(&calc.head(v))));
        }
        let latex = calc.latex(v);
        return Ok(answer(Answer { kind: format!("値 {}", calc.shown(v)), latex }));
    }
    let mut open = false;
    for (k, sign) in signs.iter().enumerate() {
        let (a, b) = (&values[k], &values[k + 1]);
        let mut example = Vec::new();
        let mut all = Vec::new();
        for key in a.keys().chain(b.keys()) {
            let at = |e: &Element| e.get(key).cloned().unwrap_or_else(Term::zero);
            let one = same(&at(a), &at(b), &free, &mut example);
            // 決まらなかった係数も、差が 0 なら等しい
            all.push(one.or_else(|| zero(&tidy(sub(at(a), at(b)))).then_some(true)));
            if one == Some(false) {
                break;
            }
        }
        let equal = if all.contains(&Some(false)) { Some(false) } else if all.iter().all(|e| *e == Some(true)) { Some(true) } else { None };
        match (equal, *sign == '=') {
            (Some(true), true) => {}
            (Some(false), false) if free.is_empty() => {}
            (Some(e), equality) if e != equality => {
                let when = if example.is_empty() { String::new() } else { format!("。反例: {}", example.iter().map(|(n, v)| format!("{} = {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、")) };
                return Ok(answer(Answer { kind: format!("成り立たない（偽）{when}（左辺を計算すると {}、右辺は {}）", calc.shown(a), calc.shown(b)), latex: String::new() }));
            }
            _ => open = true,
        }
    }
    let kind = if open {
        "真か偽か、この方法では決められません".into()
    } else {
        let every = if free.is_empty() { String::new() } else { format!("。両辺が決まるどの実数 {} でも", letters_text(&free)) };
        format!("成り立つ（真）{every}（計算すると {}）", calc.shown(&values[0]))
    };
    Ok(answer(Answer { kind, latex: String::new() }))
}
