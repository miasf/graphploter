//! $\mathbb H$ と書いていない四元数の値の行 $q=\frac{1+j}{\sqrt2}$・$q=\cos\theta+\mathbf n\sin\theta$ と、それを使う行。
//!
//! 計算は [`super::hypercomplex`] がする。ここは、書いてある形から四元数と分かる一覧に、印 `∈ ℍ`・`in ℍ` を付けるだけ:
//!
//! - **数とベクトルの和** $\cos\theta+\mathbf n\sin\theta$ で決めた名前（数とベクトルは足せないので、四元数のほかに読み方が無い）
//! - **指数がベクトルの** $e^{\theta\mathbf n}$（$=\cos\theta+\mathbf n\sin\theta$）
//! - **単位 j・k の入った式**で決めた名前のうち、名前が p・q（番号つきも）か、単位が 2 つ以上と数の項があるもの。j・k がスライダー・番号・引数・
//!   決めた名前の一覧では読まない（$a=1+k$ の k は、ふつう数の文字）
//! - 四元数の名前だけで作った $v=i$・$r=pq$ も。使う行に j・k があれば、行の終わりに `in ℍ` を付ける
//! - 決めていない矢印は、文字の成分のベクトルに。$\cos\theta+\mathbf n\sin\theta$ の $\mathbf n$ は長さ 1 の向き（どの向きも $(\sin\alpha\cos\beta,\sin\alpha\sin\beta,\cos\alpha)$ と書ける）
//!
//! $i,j,k$ の決まりだけで読めていた一覧（`exterior/clifford.rs`）は、今までどおり。
//!
//! [`rotation`]: 四元数が決める回転 $\mathbf v\mapsto q\mathbf vq^{-1}$ の軸と角。

use std::cell::RefCell;
use std::collections::BTreeSet;

use super::hypercomplex::{coefficient, tidy, zero};
use crate::eval::Params;
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, mul, pow, split_coeff, Atom, Term};
use crate::functions::Func;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;

const FIELD: &str = "{vec_H}";

thread_local! {
    static NOTES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
}

/// 印を付けたときの注（1 回だけ）
pub(crate) fn notes() -> Vec<String> {
    NOTES.take()
}

struct Page<'a> {
    lines: Vec<String>,
    params: &'a Params,
}

fn unit(t: Option<&Tok>) -> Option<&str> {
    match t {
        Some(Tok::Var(v)) if matches!(v.as_str(), "j" | "k") => Some(v),
        Some(Tok::Var(v)) if v == "i" => Some("i"),
        Some(Tok::Const(crate::parser::Constant::I)) => Some("i"),
        _ => None,
    }
}

/// 名前を決める行の、名前と右辺
fn definition(line: &str) -> Option<(String, String)> {
    let name = left_name(line)?;
    let (left, right) = line.split_once('=')?;
    (!left.contains('(') && !right.contains(['=', '⦃', '⟦', '∈', '∣', '<', '>', '≤', '≥', '⇒', '⇔', ';', '…', '×']) && crate::equation::coord_index(&name).is_none()).then(|| (name, right.trim().to_string()))
}

impl Page<'_> {
    fn right(&self, name: &str) -> Option<String> {
        self.lines.iter().filter_map(|l| definition(l)).find(|d| d.0 == name).map(|d| d.1)
    }

    /// 3 つの成分のベクトルか（太字の決めていない名前も）
    fn vector(&self, name: &str) -> bool {
        match self.right(name) {
            Some(r) => Scan::new(&r).is_some_and(|s| s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() == 3),
            None => name.starts_with("vec_") && name != "vec_H" && !self.params.contains_key(name),
        }
    }

    /// 右辺が、数の項とベクトルの項の和か。組 (1, 0, 0) の項・ベクトルの値の関数のある式は、読まない
    fn mixed(&self, right: &str) -> bool {
        let Some(s) = Scan::new(right) else { return false };
        let n = s.len_tokens();
        let vector = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if self.vector(v) || v.starts_with("vec_"));
        let tuple = |k: usize| s.tok(k) == Some(&Tok::LParen) && s.close(k).is_some_and(|e| s.arguments(k, e).len() > 1);
        if (0..n).any(|k| tuple(k) || vector(k) && s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| s.arguments(k + 1, e).len() > 1)) {
            return false;
        }
        let (mut scalar, mut arrow, mut has, mut some) = (false, false, false, false);
        for k in 0..=n {
            let cut = match s.tok(k) {
                None => true,
                Some(Tok::Plus | Tok::Minus) => s.around(k).is_empty(),
                _ => false,
            };
            if cut {
                if some {
                    if has { arrow = true } else { scalar = true }
                }
                (has, some) = (false, false);
                continue;
            }
            some = true;
            // 内積・大きさの中のベクトルと、成分 v_1 は数
            let dotted = s.tok(k + 1) == Some(&Tok::Star) && vector(k + 2) || k > 1 && s.tok(k - 1) == Some(&Tok::Star) && vector(k - 2);
            has |= vector(k) && !dotted && !s.in_norm(k) && s.tok(k + 1) != Some(&Tok::Sub);
        }
        scalar && arrow
    }

    /// $e^{\theta\mathbf n}$: 指数がベクトルなら、四元数
    fn exponential(&self, right: &str) -> bool {
        let Some(s) = Scan::new(right) else { return false };
        let n = s.len_tokens();
        s.tok(0) == Some(&Tok::Const(crate::parser::Constant::E)) && s.tok(1) == Some(&Tok::Caret) && s.close(2) == Some(n - 1) && {
            let inside = s.chars(s.end(2), s.start(n - 1));
            Scan::new(&inside).is_some_and(|t| {
                let vector = |k: usize| matches!(t.tok(k), Some(Tok::Var(v)) if self.vector(v));
                (0..t.len_tokens()).any(|k| vector(k) && !t.in_norm(k) && t.tok(k + 1) != Some(&Tok::Star) && t.tok(k + 1) != Some(&Tok::Sub) && (k == 0 || t.tok(k - 1) != Some(&Tok::Star)))
            })
        }
    }

    /// j・k が、数の文字として使われているか
    fn letters_are_numbers(&self) -> bool {
        ["j", "k"].iter().any(|u| {
            self.params.contains_key(*u)
                || self.lines.iter().any(|l| {
                    if left_name(l).as_deref() == Some(*u) {
                        return true;
                    }
                    let Some(s) = Scan::new(l) else { return l.contains(*u) };
                    let bound = s.bound(&|_| false).contains(*u);
                    let index = s.uses(u).any(|k| s.around(k).iter().any(|o| *o > 0 && s.tok(o - 1) == Some(&Tok::Sub)) || k > 0 && s.tok(k - 1) == Some(&Tok::Sub) || s.tok(k + 1) == Some(&Tok::Sub));
                    bound || index
                })
        })
    }

    /// ほかの行が、$q\dots q^{-1}$・$\bar q$・$\lvert q\rvert$ と使っているか
    fn conjugated(&self, name: &str) -> bool {
        let w = crate::views::written(name);
        self.lines.iter().any(|l| {
            let t: String = l.chars().filter(|c| !c.is_whitespace()).collect();
            t.contains(&format!("conj({w})")) || t.contains(&format!("abs({w})")) || t.contains(&format!("{w}^(-1)")) && t.matches(w.as_str()).count() > 1
        })
    }

    /// 四元数と読む名前
    fn quaternions(&self) -> BTreeSet<String> {
        let all: Vec<(String, String)> = self.lines.iter().filter_map(|l| definition(l)).collect();
        let units_ok = !self.letters_are_numbers();
        let mut out = BTreeSet::new();
        for (n, r) in &all {
            let Some(s) = Scan::new(r) else { continue };
            let found: BTreeSet<&str> = (0..s.len_tokens()).filter_map(|k| unit(s.tok(k))).collect();
            let usual = n.trim_end_matches(|c: char| c.is_ascii_digit());
            let beyond = found.contains("j") || found.contains("k");
            let scalar = s.tok(0).is_some_and(|t| matches!(t, Tok::LParen | Tok::Num(_)));
            // p = 2k + 1 の k は、ふつう整数。2i + 3j は、ベクトルの書き方でもある
            let exponential = s.tok(0) == Some(&Tok::Const(crate::parser::Constant::E));
            let sum = scalar && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Plus | Tok::Minus))) || exponential;
            let polar = s.outside(|t| *t == Tok::Func(Func::Sin)) && s.outside(|t| *t == Tok::Func(Func::Cos));
            // 足し算のどこかに、単位の無い項があるか（(i + j)/√2 は、ベクトルの書き方でもある）
            let mut terms = vec![(false, false)];
            for k in 0..s.len_tokens() {
                match s.tok(k) {
                    Some(Tok::Plus | Tok::Minus) => terms.push((false, false)),
                    t => {
                        let last = terms.len() - 1;
                        terms[last].0 |= unit(t).is_some();
                        terms[last].1 |= matches!(t, Some(Tok::Num(_) | Tok::Var(_) | Tok::Func(_)));
                    }
                }
            }
            let scalar_term = terms.iter().any(|t| !t.0 && t.1);
            let named = matches!(usual, "p" | "q") && (sum && (scalar_term || exponential) && (found.contains("j") || found.contains("i") || exponential) || polar || self.conjugated(n));
            if self.mixed(r) || self.exponential(r) || units_ok && beyond && (named || found.len() > 1 && scalar && scalar_term && !s.outside(|t| *t == Tok::Comma)) {
                out.insert(n.clone());
            }
        }
        if out.is_empty() {
            return out;
        }
        // 四元数と単位だけで作った名前
        while let Some((n, _)) = all.iter().find(|(n, r)| {
            !out.contains(n)
                && Scan::new(r).is_some_and(|s| {
                    let names = s.names();
                    let made = names.iter().any(|v| out.contains(v)) || units_ok && (0..s.len_tokens()).any(|k| unit(s.tok(k)).is_some());
                    made && !names.iter().any(|v| self.vector(v)) && !s.outside(|t| *t == Tok::Comma) && !(0..s.len_tokens()).any(|k| s.in_norm(k))
                })
        }) {
            out.insert(n.clone());
        }
        out
    }
}

/// 一覧の行 `src` と、これから読む行に印を付ける。四元数の行が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    NOTES.take();
    let all: Vec<String> = src.lines().chain(rows.iter().map(String::as_str)).map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    // 字の並びだけで早く返す
    if !all.iter().any(|l| l.contains('=') && (l.contains(['j', 'k', '+', '-']) && l.contains(['p', 'q', '+']) || l.contains("e^") && l.contains("vec_"))) || all.iter().any(|l| l.contains("@gauss(") || l.trim_start().starts_with("{vec_H}") || l.contains('∂') || ["@grad", "@div", "@rot", "@lap"].iter().any(|w| l.contains(w))) {
        return None;
    }
    let page = Page { lines: all, params };
    let mut names = page.quaternions();
    if names.is_empty() || crate::exterior::reads_units(&page.lines) {
        return None;
    }
    // 決めていない p・q は、数か四元数か分からない（実数と読むと pq = qp が真になる）。一般の p, q ∈ ℍ の宣言があれば、今までの道
    let row = rows.first()?.trim().to_string();
    let own = Scan::new(&row).map(|s| s.names()).unwrap_or_default();
    // p,q∈ℍ と宣言した文字は、一般の四元数（hypercomplex/any.rs）
    let general = |v: &str| page.lines.iter().filter_map(|l| l.split_once('∈')).any(|(h, r)| r.trim().starts_with(FIELD) && h.split(',').any(|n| crate::views::unwritten(n.trim()) == v));
    let unknown = own.iter().find(|v| !general(v) && matches!(v.trim_end_matches(|c: char| c.is_ascii_digit()), "p" | "q") && !names.contains(*v) && !params.contains_key(*v) && page.right(v).is_none());
    if let Some(v) = unknown.filter(|_| own.iter().any(|v| names.contains(v)) && definition(&row).is_none()) {
        if page.lines.iter().any(|l| l.contains(FIELD)) {
            return None;
        }
        let face = crate::expand::screen_name(v);
        let kind = format!("真か偽か、この方法では決められません（{face} が数か四元数か、決まっていません。{face} = … の行を足してください）");
        let mark = crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() });
        rows[0] = mark.clone();
        return Some(src.lines().map(|l| if l.trim() == row { mark.as_str() } else { l }).collect::<Vec<_>>().join("\n"));
    }
    // p i p^{-1} は、文では円周率の pi と p に見える（\pi は、後ろに空白が付く）
    let apart = |l: &str| if names.contains("p") { l.replace("pip", "p i p") } else { l.to_string() };
    let written = src.lines().map(apart).collect::<Vec<_>>().join("\n");
    let src = written.as_str();
    for r in rows.iter_mut() {
        *r = apart(r);
    }
    // もう ℍ と書いてある名前とも一緒に使える
    for l in &page.lines {
        if let Some(h) = l.trim().strip_suffix(FIELD).and_then(|t| t.trim_end().strip_suffix('∈')).and_then(|t| definition(t.trim())) {
            names.insert(h.0);
        }
    }
    let mut extra: Vec<String> = Vec::new();
    let units_ok = !page.letters_are_numbers();
    let used: BTreeSet<String> = page.lines.iter().filter_map(|l| Scan::new(l)).flat_map(|s| s.names()).collect();
    let mut pool = ["alpha", "beta", "delta", "lambda", "omega", "psi", "chi", "eta", "xi", "kappa"].into_iter().filter(|v| !used.contains(*v) && !params.contains_key(*v));
    // 決めていない矢印
    for n in page.lines.iter().filter_map(|l| definition(l)).filter(|(n, r)| names.contains(n) && (page.mixed(r) || page.exponential(r))).flat_map(|(_, r)| Scan::new(&r).map(|s| s.names()).unwrap_or_default()) {
        let written = crate::views::written(&n);
        if n.starts_with("vec_") && page.right(&n).is_none() && !extra.iter().any(|e| e.starts_with(&written)) {
            // 向きを表す文字は、ベクトルごとに違うもの
            let (Some(a), Some(b)) = (pool.next(), pool.next()) else { return None };
            extra.push(format!("{written}=(sin({{{a}}})cos({{{b}}}),sin({{{a}}})sin({{{b}}}),cos({{{a}}}))"));
            let face = crate::expand::screen_name(&n);
            let (a, b) = (crate::expand::screen_name(a), crate::expand::screen_name(b));
            NOTES.with(|t| t.borrow_mut().push(format!("{face} は長さ 1 のベクトル（どの向きも (sin {a} cos {b}, sin {a} sin {b}, cos {a}) と書けます）")));
        }
    }
    let mark = |line: &str, own: bool| -> String {
        let t = line.trim();
        if t.contains(FIELD) || t.is_empty() {
            return line.to_string();
        }
        if let Some((n, _)) = definition(t).filter(|d| names.contains(&d.0) && (!own || page.right(&d.0).as_deref() == Some(d.1.as_str()))) {
            let _ = n;
            return format!("{t}∈ {FIELD}");
        }
        let Some(s) = Scan::new(t) else { return line.to_string() };
        let mentions = s.names().iter().any(|v| names.contains(v));
        let units = units_ok && ["j", "k"].iter().any(|u| s.uses(u).next().is_some());
        let plain = !t.contains(['∈', '⦃', '∣', '<', '>', '⇒', '⇔', '∧', '∨', ',', ';', '@']);
        if mentions && units && plain { format!("{t} in {FIELD}") } else { line.to_string() }
    };
    // q v q^{-1} の、決めていない v
    for r in rows.iter() {
        let Some(s) = Scan::new(r) else { continue };
        for k in 1..s.len_tokens() {
            let (Some(Tok::Var(a)), Some(Tok::Var(v)), Some(Tok::Var(b))) = (s.tok(k - 1), s.tok(k), s.tok(k + 1)) else { continue };
            let open = a == b && names.contains(a) && !names.contains(v) && page.right(v).is_none() && !params.contains_key(v) && unit(s.tok(k)).is_none() && s.tok(k + 2) == Some(&Tok::Caret);
            let written = crate::views::written(v);
            if open && !extra.iter().any(|e| e.starts_with(&format!("{written}="))) {
                extra.push(format!("{written}=({{a_v}},{{b_v}},{{c_v}})").replace("{a_v}", "v_1").replace("{b_v}", "v_2").replace("{c_v}", "v_3"));
                NOTES.with(|t| t.borrow_mut().push(format!("{0} は、文字の成分のベクトル (v₁, v₂, v₃) としました", crate::expand::screen_name(v))));
            }
        }
    }
    let mut out: Vec<String> = src.lines().map(|l| mark(l, false)).collect();
    out.extend(extra);
    for r in rows.iter_mut() {
        *r = mark(r, true);
    }
    Some(out.join("\n"))
}

/// 四元数 $s+\mathbf v$ の回転 $\mathbf x\mapsto q\mathbf xq^{-1}$ の、軸と角の文。回さない（ベクトル部が 0）なら、そう書く
pub(crate) fn rotation(v: &[Term]) -> Option<String> {
    let [s, x, y, z] = v else { return None };
    let square = tidy(add([x, y, z].iter().map(|c| pow((*c).clone(), Term::int(2))).collect()));
    if zero(&square) {
        return (!zero(s)).then(|| "x ↦ q x q⁻¹ は、何も動かしません（実数なので）".into());
    }
    let axis = |size: Term| {
        let one = |c: &Term| {
            if zero(c) {
                return "0".to_string();
            }
            let t = tidy(mul(vec![c.clone(), pow(size.clone(), Term::int(-1))]));
            let text = coefficient(&t);
            match crate::exact::ball::value(&t, 64).ok().filter(|_| t.is_number() && text.chars().count() > 12) {
                Some(v) => crate::equation::format_number((v.to_f64().0 * 1e4).round() / 1e4),
                None => text,
            }
        };
        format!("({}, {}, {})", one(x), one(y), one(z))
    };
    let told = |axis: String, angle: String| Some(format!("x ↦ q x q⁻¹ は、軸 {axis} のまわりの回転。角は {angle}、軸の先から見て反時計回り"));
    if v.iter().all(Term::is_number) {
        let length = pow(square.clone(), Term::rat(1, 2));
        let value = |t: &Term| crate::exact::ball::value(t, 64).ok().map(|b| b.to_f64().0);
        let half = value(&length)?.atan2(value(s)?);
        // π の分数か: cos(half) = s/|q| を式で確かめる
        let whole = tidy(add(vec![pow(s.clone(), Term::int(2)), square]));
        let cosine = mul(vec![s.clone(), pow(whole, Term::rat(-1, 2))]);
        for q in 1..=60i64 {
            let p = (half / std::f64::consts::PI * q as f64).round() as i64;
            if (half - p as f64 * std::f64::consts::PI / q as f64).abs() > 1e-9 {
                continue;
            }
            let t = call(Func::Cos, vec![mul(vec![Term::rat(p, q as u64), Term::Atom(Atom::Pi)])]);
            if crate::limits_state::same_value(&t, &cosine) == Some(true) {
                let (n, d) = if q % 2 == 0 { (p, q / 2) } else { (2 * p, q) };
                let degrees = 360.0 * p as f64 / q as f64;
                let text = match (n, d) { (1, 1) => "π".to_string(), (n, 1) => format!("{n}π"), (1, d) => format!("π/{d}"), (n, d) => format!("{n}π/{d}") };
                return told(axis(length), format!("{text}（{}°）", crate::equation::format_number(degrees)));
            }
        }
        return told(axis(length), format!("約 {:.4}（{:.2}°）", 2.0 * half, 2.0 * half.to_degrees()));
    }
    // cos T と、大きさ |sin T| のベクトル部: 角 2T
    let Term::Fn(Func::Cos, a) = s else { return None };
    let sine = call(Func::Sin, vec![a.first()?.clone()]);
    if !squares_joined(&add(vec![square, mul(vec![Term::int(-1), pow(sine.clone(), Term::int(2))])])).is_zero() {
        return None;
    }
    told(axis(sine), coefficient(&tidy(mul(vec![Term::int(2), a[0].clone()]))))
}

/// 三角関数の多項式の決まった形: 角の足し算と倍角を開き、$\cos^2u=1-\sin^2u$ で cos の 2 乗から上を無くす。
/// いつも等しい 2 つの式の差は、0 になる
pub(crate) fn squares_joined(t: &Term) -> Term {
    let mut angles = Vec::new();
    angles_in(t, &mut angles);
    if angles.is_empty() {
        return tidy(t.clone());
    }
    // 角ごとの、いちばん細かい倍数（θ と θ/2 なら θ/2）
    let mut units: Vec<(Term, Rat)> = Vec::new();
    for a in &angles {
        for part in parts_of(a) {
            let (c, rest) = split_coeff(&part);
            match units.iter_mut().find(|u| u.0 == rest) {
                Some(u) => u.1 = common(&u.1, &c),
                None => units.push((rest, c)),
            }
        }
    }
    let mut now = tidy(opened(t, &units));
    for _ in 0..8 {
        let next = tidy(reduced(&now));
        if next == now {
            break;
        }
        now = next;
    }
    now
}

fn parts_of(a: &Term) -> Vec<Term> {
    match tidy(a.clone()) {
        Term::Add(v) => v,
        t => vec![t],
    }
}

/// 2 つの分数を、どちらも整数倍で書ける、いちばん大きい分数
fn common(a: &Rat, b: &Rat) -> Rat {
    let (mut x, mut y) = (if num::sign(a) < 0 { -a.clone() } else { a.clone() }, if num::sign(b) < 0 { -b.clone() } else { b.clone() });
    for _ in 0..200 {
        if y.is_zero() {
            break;
        }
        let q = Rat::from((x.clone() / y.clone()).floor());
        (x, y) = (y.clone(), x - q * y);
    }
    x
}

/// sin・cos の、数でない中身
fn angles_in(t: &Term, out: &mut Vec<Term>) {
    match t {
        Term::Fn(Func::Sin | Func::Cos, a) if a.len() == 1 && !a[0].is_number() => out.push(a[0].clone()),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().for_each(|t| angles_in(t, out)),
        Term::Pow(a, b) => {
            angles_in(a, out);
            angles_in(b, out);
        }
        _ => {}
    }
}

/// 角の sin と cos
fn sine_cosine(a: &Term, units: &[(Term, Rat)]) -> Option<(Term, Term)> {
    let (mut s, mut c) = (Term::zero(), Term::one());
    let turn = |(s, c): (Term, Term), (p, q): (&Term, &Term)| (tidy(add(vec![mul(vec![s.clone(), q.clone()]), mul(vec![c.clone(), p.clone()])])), tidy(add(vec![mul(vec![c, q.clone()]), mul(vec![Term::int(-1), s, p.clone()])])));
    for part in parts_of(a) {
        let (k, rest) = split_coeff(&part);
        let unit = &units.iter().find(|u| u.0 == rest)?.1;
        let n = num::as_int(&(k / unit.clone())).and_then(|n| i64::try_from(&n).ok()).filter(|n| n.abs() <= 16)?;
        let angle = mul(vec![Term::Num(unit.clone()), rest]);
        let one = (call(Func::Sin, vec![angle.clone()]), call(Func::Cos, vec![angle]));
        let one = if n < 0 { (mul(vec![Term::int(-1), one.0]), one.1) } else { one };
        for _ in 0..n.abs() {
            (s, c) = turn((s, c), (&one.0, &one.1));
        }
    }
    Some((s, c))
}

fn opened(t: &Term, units: &[(Term, Rat)]) -> Term {
    match t {
        Term::Fn(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 && !a[0].is_number() => match sine_cosine(&a[0], units) {
            Some((s, c)) => if *f == Func::Sin { s } else { c },
            None => t.clone(),
        },
        Term::Add(v) => add(v.iter().map(|t| opened(t, units)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| opened(t, units)).collect()),
        Term::Pow(a, b) => pow(opened(a, units), (**b).clone()),
        t => t.clone(),
    }
}

fn reduced(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(reduced).collect()),
        Term::Mul(v) => mul(v.iter().map(reduced).collect()),
        Term::Pow(b, e) => {
            let n = e.as_rat().and_then(num::as_int).and_then(|n| i64::try_from(&n).ok()).filter(|n| (2..=64).contains(n));
            match (&**b, n) {
                (Term::Fn(Func::Cos, a), Some(n)) => {
                    let square = add(vec![Term::one(), mul(vec![Term::int(-1), pow(call(Func::Sin, a.clone()), Term::int(2))])]);
                    mul(vec![pow(square, Term::int(n / 2)), pow((**b).clone(), Term::int(n % 2))])
                }
                _ => pow(reduced(b), (**e).clone()),
            }
        }
        t => t.clone(),
    }
}

/// ベクトルの長さ（か、その符号を変えたもの）。$\theta\mathbf n$（$\lvert\mathbf n\rvert=1$）なら $\theta$。
/// $\cos r$・$\frac{\sin r}r$ は r の符号で変わらないので、$e^{\mathbf v}$ にはどちらでもよい
pub(crate) fn length(v: &[Term]) -> Term {
    let square = tidy(add(v.iter().map(|t| pow(t.clone(), Term::int(2))).collect()));
    let short = squares_joined(&square);
    let factors = if let Term::Mul(f) = &short { f.clone() } else { vec![short.clone()] };
    let roots: Option<Vec<Term>> = factors
        .iter()
        .map(|t| match t {
            Term::Pow(b, e) if e.as_rat().is_some_and(|q| *q == Rat::from(num::Int::from(2))) => Some((**b).clone()),
            _ => None,
        })
        .collect();
    roots.map_or_else(|| pow(square, Term::rat(1, 2)), mul)
}

/// いつも同じ数になる三角関数の式 $\sin^2\theta+\cos^2\theta$ は、その数に
pub(crate) fn settled(t: Term) -> Term {
    let mut angles = Vec::new();
    if t.is_number() || matches!(t, Term::Sym(_) | Term::Fn(..)) {
        return t;
    }
    angles_in(&t, &mut angles);
    if angles.is_empty() {
        return t;
    }
    let short = squares_joined(&t);
    if short.is_number() { short } else { t }
}
