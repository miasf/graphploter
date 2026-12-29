//! 写像から決まる計量の行を、成分の行列の行 `g(u,v)=⟦…⟧` に直す（計量の読みは [`crate::forms`]）。
//!
//! | 行 | 意味 |
//! |---|---|
//! | $g=J^\top J$・$g=DS^\top DS$・$g=J^\top hJ$（$J=DS$・$J=\begin{pmatrix}\partial_uS&\partial_vS\end{pmatrix}$・成分で書いた $J$） | 引き戻し |
//! | $g_{ij}=\partial_iS\cdot\partial_jS$・$\langle\partial_iS,\partial_jS\rangle$・$\frac{\partial S}{\partial u^i}\cdot\frac{\partial S}{\partial u^j}$ | 番号で書いた定義 |
//! | $g=\begin{pmatrix}S_u\cdot S_u&S_u\cdot S_v\\\cdots\end{pmatrix}$・$g=E\,du^2+2F\,du\,dv+G\,dv^2$（$E=S_u\cdot S_u$ の行） | 第 1 基本形式 |
//! | $g=S^*(dx^2+dy^2+dz^2)$・$g=S^*h$ | 計量の引き戻し |
//!
//! ほかの行 $J^\top gJ=\begin{pmatrix}1&0\\0&r^2\end{pmatrix}$・$\tilde g=J^\top gJ$（$\tilde g$ の行があるとき）・$J^\top J$ は、真偽と値を答える（[`claim`]。
//! $J$ はヤコビ行列、$g$ は古い座標の計量で、写像の点での値を使う）。
//!
//! どれも、行列と列ベクトルの式として 1 つの計算（[`Eval::sum`]）で値を出す。写像の行 `S(u,v)=(…)` を使わない行は、今までの読みのまま

use super::calc::{components, Calc, Verdict};
use super::covariant::tidy;
use super::{formula, function, with_definitions};
use crate::exact::term::{add, div, mul, neg, Term};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::textbook::Sheet;
use crate::views::{unwritten, written};

type R<T> = Option<T>;

/// 計量に使う名前
const HEADS: [&str; 5] = ["g", "h", "tilde_g", "bar_g", "hat_g"];
const DEEP: usize = 8;

/// 行列（列ベクトルは 1 列）。1×1 は数
#[derive(Clone, Debug)]
struct Mat {
    rows: usize,
    cols: usize,
    c: Vec<Term>,
}

impl Mat {
    fn number(t: Term) -> Mat {
        Mat { rows: 1, cols: 1, c: vec![t] }
    }

    fn is_number(&self) -> bool {
        self.rows == 1 && self.cols == 1
    }

    fn turned(&self) -> Mat {
        Mat { rows: self.cols, cols: self.rows, c: (0..self.cols).flat_map(|j| (0..self.rows).map(move |i| (i, j))).map(|(i, j)| self.c[i * self.cols + j].clone()).collect() }
    }
}

struct Eval<'a> {
    sheet: &'a Sheet<'a>,
    calc: Calc<'a>,
    /// 写像の引数（新しい座標）
    args: Vec<String>,
    /// 番号の文字の値
    index: Vec<(String, usize)>,
    /// 座標の変換の写像（古い座標の計量に、写像の点を入れる）
    map: Option<String>,
}

fn var(s: &Scan, k: usize) -> Option<&str> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v) } else { None }
}

/// 値が組の写像の行 `S(u,v)=(…)`
fn mapping(sheet: &Sheet, name: &str) -> Option<Vec<String>> {
    let (args, right) = function(sheet, name)?;
    let s = Scan::new(&right)?;
    let last = s.len_tokens().checked_sub(1)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(last) && s.arguments(0, last).len() >= args.len().max(2)).then(|| args.iter().map(|a| unwritten(a)).collect())
}

/// 名前 1 つの行 `J=…` の右辺（引数つき `J(u,v)=…` も）
fn right(sheet: &Sheet, name: &str) -> Option<String> {
    function(sheet, name).map(|f| f.1).or_else(|| sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, r)| unwritten(h.trim()) == name && !r.contains('=')).map(|(_, r)| r.trim().to_string())))
}

/// 文の中（名前の行の右辺もたどる）で微分する写像
fn differentiated(text: &str, sheet: &Sheet, depth: usize) -> Option<String> {
    let s = Scan::new(text).filter(|_| depth < DEEP)?;
    (0..s.len_tokens()).find_map(|k| {
        let v = var(&s, k)?;
        if mapping(sheet, v).is_some() {
            let before = k.checked_sub(1).and_then(|j| s.tok(j));
            let own = var(&s, k.wrapping_sub(1)) == Some("D") || matches!(s.tok(k + 1), Some(Tok::Sub)) || before == Some(&Tok::Sym('∂')) || before == Some(&Tok::RParen) || s.tok(k + 1) == Some(&Tok::Caret);
            return own.then(|| v.to_string());
        }
        if let Some(f) = v.strip_prefix("J_").filter(|f| mapping(sheet, f).is_some() && !super::taken(sheet, v)) {
            return Some(f.to_string());
        }
        let r = right(sheet, v).filter(|r| r != text)?;
        differentiated(&r, sheet, depth + 1)
    })
}

thread_local! {
    /// 書き直した計量の行が使った名前（その行が変わったら、計算し直すため）
    static USED: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 写像から決まる計量の行が使った名前
pub(crate) fn used() -> Vec<String> {
    USED.with(|u| u.borrow().clone())
}

/// 式の一覧の、写像から決まる計量の行を書き直し、計量のある一覧の書き方のゆれをそろえる（直す所が無ければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Option<String> {
    let out = pulled(src, rows, params);
    let mut lines: Vec<String> = out.as_deref().unwrap_or(src).lines().map(|l| l.trim().to_string()).collect();
    let Some(names) = super::covariant::spelling::open(&mut lines, rows, params) else { return out };
    let names = super::reached(names, &Sheet::new(params, &lines, rows));
    USED.with(|u| u.borrow_mut().extend(names));
    Some(lines.join("\n"))
}

fn pulled(src: &str, rows: &mut [String], params: &crate::eval::Params) -> Option<String> {
    USED.with(|u| u.borrow_mut().clear());
    let maybe = |l: &str| l.trim_start().starts_with(['g', 'h', '{']) && l.split_once('=').is_some_and(|(h, b)| {
        let name = h.trim().split(['(', '_']).next().unwrap_or_default();
        let name = if let Some(n) = h.trim().strip_prefix('{') { n.split('}').next().unwrap_or_default() } else { name };
        HEADS.contains(&name) && b.contains(['D', '_', '@', '∂', '^']) && !b.contains(['=', '<', '>', '≤', '≥', '∈', '⇔', '⇒'])
    });
    let turned = |l: &str| l.contains("^(T)") && !l.contains(['<', '>', '≤', '≥', '∈', '∀', '∃', '⇔', '⇒', '∫']);
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    if rows.iter().any(|r| r.contains("((d")) {
        let sheet = Sheet::new(params, &lines, rows);
        let new: Vec<Option<String>> = rows.iter().map(|r| super::covariant::curves::primed(r, &sheet)).collect();
        rows.iter_mut().zip(new).filter_map(|(r, t)| Some((r, t?))).for_each(|(r, t)| *r = t);
    }
    if !src.lines().chain(rows.iter().map(String::as_str)).any(maybe) && !rows.iter().any(|r| turned(r)) {
        return None;
    }
    let before = rows.to_vec();
    let sheet = Sheet::new(params, &lines, rows);
    let read = |l: &str| maybe(l).then(|| l.split_once('=')).flatten().and_then(|(h, b)| metric(h, b.trim(), &sheet));
    // もう決めた計量の名前を左に書いた等式は、決める行でなく主張
    let again = |r: &str| r.split_once('=').is_some_and(|(h, _)| lines.iter().any(|l| l.trim() != r.trim() && l.split_once('=').is_some_and(|(k, _)| k.trim() == h.trim())));
    let new: Vec<Option<String>> = rows.iter().map(|r| if again(r) { None } else { read(r) }.or_else(|| turned(r).then(|| claim(r, &sheet)).flatten())).collect();
    let out: Vec<Option<String>> = lines.iter().enumerate().map(|(k, l)| if again(l) && lines[..k].iter().any(|x| x.split_once('=').map(|p| p.0.trim()) == l.split_once('=').map(|p| p.0.trim())) { None } else { read(l) }).collect();
    let mut names: Vec<String> = Vec::new();
    for l in lines.iter().zip(&out).chain(before.iter().zip(&new)).filter(|p| p.1.is_some()).map(|p| p.0) {
        names.extend(Scan::new(l).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| super::taken(&sheet, n)));
    }
    let names = super::reached(names, &sheet);
    USED.with(|u| *u.borrow_mut() = names);
    for (r, t) in rows.iter_mut().zip(new) {
        if let Some(t) = t {
            *r = t;
        }
    }
    out.iter().any(Option::is_some).then(|| lines.iter().zip(out).map(|(l, t)| t.unwrap_or_else(|| l.clone())).collect::<Vec<_>>().join("\n"))
}

/// 転置のある行列の式の行: 等式なら真偽、式だけなら値の行列
fn claim(line: &str, sheet: &Sheet) -> Option<String> {
    let sides: Vec<&str> = line.split('=').map(str::trim).collect();
    let map = sides.iter().find_map(|t| differentiated(t, sheet, 0))?;
    // 名前を決めるだけの行 P=J^⊤J は、今までの読み
    if let [head, _] = &sides[..] {
        let alone = Scan::new(head).is_some_and(|s| s.len_tokens() == 1);
        if alone && !sheet.lines.iter().any(|l| l.trim() != line.trim() && l.split_once('=').is_some_and(|(h, _)| h.trim() == *head)) {
            return None;
        }
    }
    let args = mapping(sheet, &map).filter(|a| !a.is_empty())?;
    with_definitions(sheet, || {
        let e = Eval { sheet, calc: Calc::new(sheet.params, Default::default()), args, index: Vec::new(), map: Some(map.clone()) };
        let read = |t: &&str| {
            let s = Scan::new(t)?;
            e.sum(&s, 0, s.len_tokens(), 0).filter(|m| !m.is_number())
        };
        let values = sides.iter().map(read).collect::<Option<Vec<_>>>()?;
        let shown = |t: &Term| {
            let mut names = Vec::new();
            crate::exact::solve::collect_syms(t, &mut names);
            let best = tidy::shown(t).into_iter().filter(|x| tidy::agrees(t, x, &names)).min_by_key(|x| e.calc.latex(x).len());
            super::show::greek(&best.unwrap_or_else(|| e.calc.neat(t)))
        };
        let table = |m: &Mat| format!(r"\begin{{pmatrix}}{}\end{{pmatrix}}", m.c.chunks(m.cols).map(|r| r.iter().map(|t| e.calc.latex(&shown(t))).collect::<Vec<_>>().join("&")).collect::<Vec<_>>().join(r"\\"));
        let words = |t: &Term| super::show::words(&e.calc.latex(&shown(t))).unwrap_or_else(|| "…".into());
        if let [m] = &values[..] {
            let rows: Vec<String> = m.c.chunks(m.cols).map(|r| r.iter().map(words).collect::<Vec<_>>().join(", ")).collect();
            return Some(super::answer(super::Answer { kind: format!("行列の値: ({})（{} の引数 ({}) の式）", rows.join("; "), crate::expand::screen_name(&map), e.args.iter().map(|a| crate::expand::screen_name(a)).collect::<Vec<_>>().join(", ")), latex: table(m) }));
        }
        let mut open = false;
        for p in values.windows(2) {
            if (p[0].rows, p[0].cols) != (p[1].rows, p[1].cols) {
                return Some(super::answer(super::Answer { kind: format!("成り立たない（偽）。行列の大きさが違います（{}×{} と {}×{}）", p[0].rows, p[0].cols, p[1].rows, p[1].cols), latex: String::new() }));
            }
            for (k, (a, b)) in p[0].c.iter().zip(&p[1].c).enumerate() {
                let d = crate::exact::term::sub(a.clone(), b.clone());
                if tidy::normal(&d).is_some_and(|t| t.is_zero()) {
                    continue;
                }
                match e.calc.decide(&d) {
                    Verdict::True => {}
                    Verdict::Unknown => open = true,
                    Verdict::False(why) => return Some(super::answer(super::Answer { kind: format!("成り立たない（偽）。({}, {}) 成分で、{why}", k / p[0].cols + 1, k % p[0].cols + 1), latex: String::new() })),
                }
            }
        }
        let kind = if open { "真か偽か、この方法では決められません".to_string() } else { format!("成り立つ（真）。両辺とも ({})", values[0].c.chunks(values[0].cols).map(|r| r.iter().map(words).collect::<Vec<_>>().join(", ")).collect::<Vec<_>>().join("; ")) };
        Some(super::answer(super::Answer { kind, latex: String::new() }))
    })
}

fn metric(head: &str, body: &str, sheet: &Sheet) -> Option<String> {
    let h = Scan::new(head)?;
    let name = var(&h, 0).filter(|n| HEADS.contains(n))?.to_string();
    // g・g(u,v)・g_(ij)
    let indexed: Option<[String; 2]> = (h.tok(1) == Some(&Tok::Sub)).then(|| {
        let e = h.close(2)?;
        let v: Vec<String> = (3..e).filter(|k| h.tok(*k) != Some(&Tok::Comma)).map(|k| letter(&h, k)).collect::<Option<_>>()?;
        (e + 1 == h.len_tokens()).then_some(())?;
        <[String; 2]>::try_from(v).ok()
    }).flatten();
    let given: Option<Vec<String>> = (h.tok(1) == Some(&Tok::LParen)).then(|| h.close(1).filter(|e| e + 1 == h.len_tokens()).map(|e| h.arguments(1, e).iter().map(|a| unwritten(a)).collect())).flatten();
    if h.len_tokens() > 1 && indexed.is_none() && given.is_none() {
        return None;
    }
    let map = differentiated(body, sheet, 0)?;
    let args = mapping(sheet, &map).filter(|a| !a.is_empty() && given.as_ref().is_none_or(|g| g == a))?;
    let n = args.len();
    let rows = with_definitions(sheet, || {
        let s = Scan::new(body)?;
        let mut e = Eval { sheet, calc: Calc::new(sheet.params, Default::default()), args: args.clone(), index: Vec::new(), map: Some(map.clone()) };
        let quadratic = (0..s.len_tokens()).any(|k| var(&s, k) == Some("d"));
        let m = if let Some([i, j]) = &indexed {
            let mut c = Vec::new();
            for a in 0..n * n {
                e.index = vec![(i.clone(), a / n), (j.clone(), a % n)];
                c.push(e.sum(&s, 0, s.len_tokens(), 0).filter(Mat::is_number)?.c.remove(0));
            }
            Mat { rows: n, cols: n, c }
        } else if quadratic {
            e.pulled(&s)?
        } else {
            e.sum(&s, 0, s.len_tokens(), 0)?
        };
        ((m.rows, m.cols) == (n, n)).then_some(())?;
        let cells = m.c.iter().map(|t| e.calc.engine(&e.calc.neat(t)).map(|t| format!("({t})"))).collect::<Option<Vec<_>>>()?;
        Some(cells.chunks(n).map(|r| r.join(",")).collect::<Vec<_>>().join(";"))
    })?;
    let text = format!("{}({})=⟦{rows}⟧", written(&name), args.iter().map(|a| written(a)).collect::<Vec<_>>().join(","));
    Some(text)
}

fn letter(s: &Scan, k: usize) -> Option<String> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v.clone()),
        Tok::Const(crate::parser::Constant::I) => Some("i".into()),
        _ => None,
    }
}

impl Eval<'_> {
    /// 写像の成分の、引数の文字での式
    fn image(&self, f: &str) -> R<Vec<Term>> {
        let own = mapping(self.sheet, f)?;
        // 引数の名前の違う写像は、並びの順に同じ座標
        let args = if own.iter().all(|a| self.args.contains(a)) { own } else if own.len() == self.args.len() { self.args.clone() } else { return None };
        let t = self.calc.term(&Expr::Apply { name: f.into(), primes: 0, args: args.iter().map(|a| Expr::Var(a.clone())).collect() }, &[]).ok()?;
        components(&t)
    }

    fn jacobian(&self, f: &str) -> R<Mat> {
        let y = self.image(f)?;
        let own = mapping(self.sheet, f)?;
        let args = if own.iter().all(|a| self.args.contains(a)) { own } else { self.args.clone() };
        let c = y.iter().flat_map(|t| args.iter().map(move |a| (t, a))).map(|(t, a)| self.calc.diff(t, a).ok()).collect::<Option<Vec<_>>>()?;
        Some(Mat { rows: y.len(), cols: args.len(), c })
    }

    /// $\partial_uS$: 列ベクトル
    fn column(&self, f: &str, by: &str) -> R<Mat> {
        let own = mapping(self.sheet, f)?;
        let a = self.index.iter().find(|x| x.0 == by).and_then(|x| self.args.get(x.1).cloned()).or_else(|| own.contains(&by.to_string()).then(|| by.to_string()))?;
        let c = self.image(f)?.iter().map(|t| self.calc.diff(t, &a).ok()).collect::<Option<Vec<_>>>()?;
        Some(Mat { rows: c.len(), cols: 1, c })
    }

    fn sum(&self, s: &Scan, a: usize, b: usize, depth: usize) -> R<Mat> {
        let mut out: Option<Mat> = None;
        for (minus, p, q) in super::covariant::terms(s, a, b) {
            let mut v = self.product(s, p, q, depth)?;
            if minus {
                v.c.iter_mut().for_each(|t| *t = neg(t.clone()));
            }
            out = Some(match out {
                None => v,
                Some(o) if (o.rows, o.cols) == (v.rows, v.cols) => Mat { c: o.c.into_iter().zip(v.c).map(|(x, y)| add(vec![x, y])).collect(), ..o },
                _ => return None,
            });
        }
        out
    }

    fn times(&self, a: &Mat, b: &Mat, dot: bool) -> R<Mat> {
        if a.is_number() || b.is_number() {
            let (k, m) = if a.is_number() { (&a.c[0], b) } else { (&b.c[0], a) };
            return Some(Mat { c: m.c.iter().map(|t| mul(vec![k.clone(), t.clone()])).collect(), ..m.clone() });
        }
        // 列どうしの · は内積
        if dot && a.cols == 1 && b.cols == 1 && a.rows == b.rows {
            return self.times(&a.turned(), b, false);
        }
        (a.cols == b.rows).then(|| Mat { rows: a.rows, cols: b.cols, c: (0..a.rows * b.cols).map(|m| {
            let (i, j) = (m / b.cols, m % b.cols);
            add((0..a.cols).map(|k| mul(vec![a.c[i * a.cols + k].clone(), b.c[k * b.cols + j].clone()])).collect())
        }).collect() })
    }

    fn product(&self, s: &Scan, a: usize, b: usize, depth: usize) -> R<Mat> {
        let mut acc: Option<Mat> = None;
        let mut k = a;
        let (mut dot, mut under) = (false, false);
        while k < b {
            match s.tok(k)? {
                Tok::Star => {
                    dot = true;
                    k += 1;
                    continue;
                }
                Tok::Slash => {
                    under = true;
                    k += 1;
                    continue;
                }
                _ => {}
            }
            let (mut v, mut next) = self.factor(s, k, b, depth)?;
            if next <= k {
                return None;
            }
            // 転置
            while s.tok(next) == Some(&Tok::Caret) && next + 3 < b + 1 && s.close(next + 1) == Some(next + 3) {
                match s.tok(next + 2) {
                    Some(Tok::Var(t)) if t == "T" => v = v.turned(),
                    Some(Tok::Num(n)) if v.is_number() && n.fract() == 0.0 && *n > 0.0 => v = Mat::number(crate::exact::term::pow(v.c[0].clone(), Term::int(*n as i64))),
                    _ => return None,
                }
                next += 4;
            }
            acc = Some(match acc {
                None if under => return None,
                None => v,
                Some(o) if under && v.is_number() => Mat { c: o.c.iter().map(|t| div(t.clone(), v.c[0].clone())).collect(), ..o },
                Some(_) if under => return None,
                Some(o) => self.times(&o, &v, dot)?,
            });
            (dot, under) = (false, false);
            k = next;
        }
        acc
    }

    fn factor(&self, s: &Scan, k: usize, b: usize, depth: usize) -> R<(Mat, usize)> {
        if depth > DEEP {
            return None;
        }
        let close = |k: usize| s.close(k).filter(|e| *e < b);
        // 後ろの引数 (u,v) は、同じ座標のときだけ飛ばす
        let after = |k: usize| -> Option<usize> {
            if s.tok(k) != Some(&Tok::LParen) || k >= b {
                return Some(k);
            }
            let e = close(k)?;
            let args: Vec<String> = s.arguments(k, e).iter().map(|a| unwritten(a.trim())).collect();
            if args == self.args { Some(e + 1) } else if args.len() == self.args.len() && args.len() > 1 { None } else { Some(k) }
        };
        match s.tok(k)? {
            Tok::Var(v) => {
                if v == "D" && var(s, k + 1).is_some_and(|f| mapping(self.sheet, f).is_some()) {
                    return Some((self.jacobian(var(s, k + 1)?)?, after(k + 2)?));
                }
                if let Some(f) = v.strip_prefix("J_").filter(|f| mapping(self.sheet, f).is_some() && !super::taken(self.sheet, v)) {
                    return Some((self.jacobian(f)?, after(k + 1)?));
                }
                if mapping(self.sheet, v).is_some() {
                    // S_(u)
                    let e = (s.tok(k + 1) == Some(&Tok::Sub)).then(|| close(k + 2)).flatten().filter(|e| *e == k + 4)?;
                    return Some((self.column(v, &letter(s, k + 3)?)?, after(e + 1)?));
                }
                if let Some(m) = self.old_metric(v) {
                    return Some((m, k + 1));
                }
                if let Some(r) = right(self.sheet, v).filter(|r| differentiated(r, self.sheet, 0).is_some() || r.starts_with('⟦')) {
                    let t = Scan::new(&r)?;
                    return Some((self.sum(&t, 0, t.len_tokens(), depth + 1)?, after(k + 1)?));
                }
                self.chunk(s, k, b)
            }
            Tok::Op(o) if o == "diff" || o == "pdiff" => {
                let e = close(k + 1).filter(|e| *e == k + 3)?;
                let f = var(s, e + 1).filter(|f| mapping(self.sheet, f).is_some())?;
                Some((self.column(f, &letter(s, k + 2)?)?, after(e + 2)?))
            }
            Tok::Op(o) if o == "dot" => {
                let e = close(k + 1)?;
                let v = s.arguments(k + 1, e).iter().map(|t| {
                    let t = Scan::new(t)?;
                    self.sum(&t, 0, t.len_tokens(), depth + 1)
                }).collect::<Option<Vec<_>>>()?;
                let [x, y] = &v[..] else { return None };
                Some((self.times(x, y, true).filter(Mat::is_number)?, e + 1))
            }
            Tok::LMat => {
                let e = close(k)?;
                let text = s.chars(s.end(k), s.start(e));
                let rows = cells(&text)?;
                // 列ベクトルを並べた行列も
                let mut parts: Vec<Vec<Mat>> = Vec::new();
                for r in &rows {
                    parts.push(r.iter().map(|t| {
                        let t = Scan::new(t)?;
                        self.sum(&t, 0, t.len_tokens(), depth + 1)
                    }).collect::<Option<Vec<_>>>()?);
                }
                let cols: usize = parts.first()?.iter().map(|m| m.cols).sum();
                let mut c = Vec::new();
                let mut height = 0;
                for r in &parts {
                    let h = r.first()?.rows;
                    if r.iter().any(|m| m.rows != h) || r.iter().map(|m| m.cols).sum::<usize>() != cols {
                        return None;
                    }
                    height += h;
                    for i in 0..h {
                        r.iter().for_each(|m| c.extend_from_slice(&m.c[i * m.cols..(i + 1) * m.cols]));
                    }
                }
                Some((Mat { rows: height, cols, c }, e + 1))
            }
            Tok::LParen => {
                let e = close(k)?;
                // ((∂S)/(∂u^(i)))
                if s.tok(k + 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::Sym('∂')) && s.tok(k + 4) == Some(&Tok::RParen) && s.tok(k + 5) == Some(&Tok::Slash) && s.tok(k + 7) == Some(&Tok::Sym('∂')) {
                    let f = var(s, k + 3)?;
                    let by = if s.tok(k + 9) == Some(&Tok::Caret) { letter(s, k + 11)? } else { letter(s, k + 8)? };
                    return Some((self.column(f, &by)?, e + 1));
                }
                let text = s.chars(s.start(k), s.end(e));
                if differentiated(&text, self.sheet, 0).is_some() || text.contains('⟦') {
                    return Some((self.sum(s, k + 1, e, depth + 1)?, e + 1));
                }
                self.chunk(s, k, b)
            }
            _ => self.chunk(s, k, b),
        }
    }

    /// 計量の行 g=dx²+… の名前なら、その行列（座標が違えば、写像の点での値）
    fn old_metric(&self, v: &str) -> R<Mat> {
        let line = self.sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, r)| unwritten(h.split('(').next().unwrap_or_default().trim()) == v && !r.contains("^(T)"))?.1;
        let quadratic = Scan::new(line).is_some_and(|s| (0..s.len_tokens()).any(|k| var(&s, k) == Some("d")));
        (HEADS.contains(&v) && (quadratic || line.contains('⟦'))).then_some(())?;
        let lines: Vec<&str> = self.sheet.lines.iter().map(String::as_str).collect();
        let m = crate::forms::Book::new(lines, self.sheet.params).named_metric(v)?;
        let names: Vec<String> = m.names.iter().map(|c| c.name()).collect();
        let n = names.len();
        if let Some(at) = self.args.iter().map(|a| names.iter().position(|n| n == a)).collect::<Option<Vec<_>>>().filter(|v| v.len() == n) {
            return Some(Mat { rows: n, cols: n, c: at.iter().flat_map(|i| at.iter().map(|j| m.rows[*i][*j].clone())).collect() });
        }
        let y = self.image(self.map.as_deref()?).filter(|y| y.len() == n)?;
        Some(Mat { rows: n, cols: n, c: m.rows.iter().flatten().map(|t| self.placed(t, &names, &y)).collect::<Option<Vec<_>>>()? })
    }

    /// 文字 `names` に式 `y` を、同時に入れる
    fn placed(&self, t: &Term, names: &[String], y: &[Term]) -> R<Term> {
        let t = names.iter().enumerate().try_fold(t.clone(), |t, (k, n)| self.calc.put(&t, n, &Term::Sym(format!("#p{k}"))).ok())?;
        y.iter().enumerate().try_fold(t, |t, (k, v)| self.calc.put(&t, &format!("#p{k}"), v).ok())
    }

    /// 数の式のひと続き
    fn chunk(&self, s: &Scan, k: usize, b: usize) -> R<(Mat, usize)> {
        let stops = |j: usize| match s.tok(j) {
            Some(Tok::Var(v)) => v == "D" || self.old_metric(v).is_some() || mapping(self.sheet, v).is_some() || right(self.sheet, v).is_some_and(|r| r.starts_with('⟦') || differentiated(&r, self.sheet, 0).is_some()),
            Some(Tok::LMat | Tok::Op(_) | Tok::Rel(Rel::Eq)) => true,
            _ => false,
        };
        let mut e = k;
        while e < b && !stops(e) {
            e = match s.tok(e) {
                Some(Tok::LParen) => {
                    let c = s.close(e).filter(|c| *c < b)?;
                    if (e..c).any(stops) {
                        break;
                    }
                    c + 1
                }
                _ => e + 1,
            };
        }
        while e > k && matches!(s.tok(e - 1), Some(Tok::Star | Tok::Slash)) {
            e -= 1;
        }
        (e > k).then_some(())?;
        let t = formula::read(&s.chars(s.start(k), s.end(e - 1)), &self.calc).ok()?;
        (components(&t).is_none() && !matches!(t, Term::Matrix(..))).then(|| (Mat::number(t), e))
    }

    /// `S^(∗)(dx^(2)+…)`・`S^(∗) h`・`E du^(2)+2F du dv+G dv^(2)`
    fn pulled(&self, s: &Scan) -> R<Mat> {
        let n = s.len_tokens();
        let f = var(s, 0).filter(|f| mapping(self.sheet, f).is_some() && s.tok(1) == Some(&Tok::Caret) && matches!(s.tok(3), Some(Tok::Var(v)) if v == "∗"));
        let (text, map) = if f.is_some() { (s.chars(s.end(4), s.end(n - 1)), f) } else { (s.chars(0, s.end(n - 1)), None) };
        // 第 1 基本形式の係数の名前を、その値に
        let t = Scan::new(&text)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..t.len_tokens() {
            let Some(r) = var(&t, k).filter(|v| *v != "d").and_then(|v| right(self.sheet, v)).filter(|r| differentiated(r, self.sheet, 0).is_some()) else { continue };
            let r = Scan::new(&r)?;
            let v = self.sum(&r, 0, r.len_tokens(), 1).filter(Mat::is_number)?;
            out.push_str(&t.chars(from, t.start(k)));
            out.push_str(&format!("({})", self.calc.engine(&self.calc.neat(&v.c[0]))?));
            from = t.end(k);
        }
        out.push_str(&t.chars(from, t.len()));
        let own = format!("{{pulled}}={out}");
        let lines: Vec<&str> = self.sheet.lines.iter().map(String::as_str).chain([own.as_str()]).collect();
        let m = crate::forms::Book::new(lines, self.sheet.params).named_metric("pulled")?;
        let names: Vec<String> = m.names.iter().map(|c| c.name()).collect();
        let Some(f) = map else {
            let at = self.args.iter().map(|a| names.iter().position(|n| n == a)).collect::<Option<Vec<_>>>()?;
            return (at.len() == names.len()).then(|| Mat { rows: at.len(), cols: at.len(), c: at.iter().flat_map(|i| at.iter().map(|j| m.rows[*i][*j].clone())).collect() });
        };
        let (y, j) = (self.image(f)?, self.jacobian(f)?);
        (y.len() == names.len()).then_some(())?;
        let h = Mat { rows: y.len(), cols: y.len(), c: m.rows.iter().flatten().map(|t| self.placed(t, &names, &y)).collect::<Option<Vec<_>>>()? };
        self.times(&self.times(&j.turned(), &h, false)?, &j, false)
    }
}

/// `a,b;c,d` の成分の文
fn cells(text: &str) -> Option<Vec<Vec<String>>> {
    let s = Scan::new(text)?;
    let mut rows = vec![Vec::new()];
    let (mut from, mut depth) = (0, 0i32);
    for k in 0..=s.len_tokens() {
        let end = k == s.len_tokens();
        match s.tok(k) {
            Some(Tok::LParen | Tok::LBracket | Tok::LMat) => depth += 1,
            Some(Tok::RParen | Tok::RBracket | Tok::RMat) => depth -= 1,
            _ => {}
        }
        if end || depth == 0 && matches!(s.tok(k), Some(Tok::Comma | Tok::Semi)) {
            (k > from).then_some(())?;
            rows.last_mut()?.push(s.chars(s.start(from), s.end(k - 1)));
            if s.tok(k) == Some(&Tok::Semi) {
                rows.push(Vec::new());
            }
            from = k + 1;
        }
    }
    Some(rows)
}
