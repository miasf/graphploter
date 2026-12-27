//! ワイエルシュトラスの $\wp$ 関数と、格子の上の和。
//!
//! - 格子は $\Lambda=\mathbb Z+i\mathbb Z$ の行（$\omega_1\mathbb Z+\omega_2\mathbb Z$・$\{m+n\tau\}$ も。[`crate::views::numbers::plane_lattice`]）。
//!   $\wp_\Lambda(z)$ は下付きの格子、$\wp(z)$ は自分で書いた定義の行か、ただ 1 つの格子
//! - 値は、テータ関数の比で計算する特殊関数（[`crate::special::weierstrass_p`]。f64 の丸めまで）
//! - 格子の上の和 $\sum_{\omega\in\Lambda\setminus\{0\}}F(\omega)$: $F$ を $\frac c{(\omega-p)^k}$ に分け、$k\ge3$ は $\wp$ の微分、$k=2$ は係数の和が 0 のときだけ
//!   （絶対収束しない和には、値を付けない）。だから $\wp$ の定義の式・$g_2=60\sum\omega^{-4}$・$g_3=140\sum\omega^{-6}$ をそのまま書いた行も同じ答えになる
//! - 等式 $\wp(z+1)=\wp(z)$・$\wp'^2=4\wp^3-g_2\wp-g_3$: 引数を格子と符号でそろえ、$\wp'^2$ を $\wp$ の式に直して 0 になれば真。そうでなければ点で比べる

use super::*;
use crate::exact::term::{add, mul, neg, pow, sub};
use crate::exact::{commands, num, solve, vanish};
use crate::parser::Expr;
use crate::views::set_of_sets::{matching, name_of};
use num_complex::Complex64 as C;

/// 格子（取り直した基底）
#[derive(Clone)]
struct Lattice {
    /// 基底の文と値
    gens: [String; 2],
    values: [C; 2],
    terms: [Term; 2],
    /// 見せる名前
    shown: String,
    /// 使った名前
    used: Vec<String>,
}

/// 隠れた名前の区切り
const MARK: char = 'ǀ';

impl Lattice {
    fn read(body: &str, shown: &str, page: &Page) -> Option<Lattice> {
        let (mut p, mut q) = match written_out(body, page) {
            Some(g) => g,
            None => {
                let [a, b, c] = page.with("0", |_| Ok(crate::views::numbers::plane_lattice(body, page.params))).ok()??;
                if c.iter().any(|c| c != "0") {
                    return None;
                }
                let gen = |g: &[String; 2]| -> Option<Term> { page.term(&format!("({})+i*({})", g[0], g[1]), &[]).ok().map(|t| neat(&t)) };
                (gen(&a)?, gen(&b)?)
            }
        };
        let (mut v, mut w) = (number(&p)?, number(&q)?);
        if (w / v).im < 0.0 {
            q = neat(&neg(q));
            w = -w;
        }
        // 基底を取り直す: |Re τ| ≤ 1/2, |τ| ≥ 1
        for _ in 0..200 {
            let k = (w / v).re.round();
            if k != 0.0 {
                q = neat(&sub(q, mul(vec![Term::int(k as i64), p.clone()])));
                w -= k * v;
            }
            if (w / v).norm() >= 1.0 - 1e-12 {
                break;
            }
            (p, q) = (q, neat(&neg(p)));
            (v, w) = (w, -v);
        }
        let used = names(body).into_iter().filter(|n| page.params.contains_key(n)).collect();
        Some(Lattice { gens: [text(&p), text(&q)], values: [v, w], terms: [p, q], shown: if shown == "Lambda" { "Λ".into() } else { shown.to_string() }, used })
    }

    /// $\wp(z)$・$\wp'(z)$ の式（[`crate::special::weierstrass_p`]）
    fn formula(&self, prime: bool) -> String {
        let [a, b] = &self.gens;
        format!("{{wpǀ{}}}(z,{a},{b}/{a})", usize::from(prime))
    }

    /// $G_{k}=\sum_{\omega\ne0}\omega^{-k}$（$k=4,6$）の値の文。q 展開 $E_k$ から
    fn eisenstein(&self, k: u32) -> C {
        let [v, w] = self.values;
        let q = (C::new(0.0, std::f64::consts::TAU) * w / v).exp();
        let (c, zeta) = if k == 4 { (240.0, std::f64::consts::PI.powi(4) / 45.0) } else { (-504.0, 2.0 * std::f64::consts::PI.powi(6) / 945.0) };
        let mut s = C::new(1.0, 0.0);
        for n in 1..60i32 {
            let t = q.powi(n);
            s += c * f64::from(n).powi(k as i32 - 1) * t / (1.0 - t);
        }
        s * zeta / v.powi(k as i32)
    }

    /// $G_4$・$G_6$ の式（$g_2=60G_4$・$g_3=140G_6$）。0 になる格子（正方形の $G_6$・正三角形の $G_4$）は 0
    fn series(&self, k: u32) -> String {
        let g = self.eisenstein(k);
        let size = self.values[0].norm().powi(-(k as i32));
        if g.norm() <= 1e-12 * size {
            return "0".into();
        }
        let tidy = |v: f64| if v.abs() <= 1e-13 * g.norm() { 0.0 } else { v };
        let (re, im) = (tidy(g.re), tidy(g.im));
        if im == 0.0 { format!("({re})") } else { format!("({re}+({im})*i)") }
    }

    /// 格子を自分に写す複素数 $c$（$c\Lambda=\Lambda$）。$\pm1$ と、正方形の $\pm i$・正三角形の $e^{\pi ik/3}$。$\wp(cz)=c^{-2}\wp(z)$
    fn turns(&self) -> Vec<Term> {
        let third = add(vec![Term::rat(1, 2), mul(vec![Term::rat(1, 2), pow(Term::int(3), Term::rat(1, 2)), i()])]);
        let mut out = vec![Term::one(), Term::int(-1)];
        for (c, n) in [(i(), 4), (third, 6)] {
            if self.terms.iter().all(|g| self.holds(&neat(&commands::expand(&mul(vec![c.clone(), g.clone()]))))) {
                out = (0..n).scan(Term::one(), |t, _| {
                    let now = t.clone();
                    *t = neat(&commands::expand(&mul(vec![t.clone(), c.clone()])));
                    Some(now)
                }).collect();
            }
        }
        out
    }

    /// 格子の点か（数の値で見つけて、式で確かめる）
    fn holds(&self, t: &Term) -> bool {
        let Some(v) = number(t) else { return false };
        let [a, b] = self.values;
        // v = m a + n b（m, n は実数）
        let d = a.re * b.im - a.im * b.re;
        let (m, n) = ((v.re * b.im - v.im * b.re) / d, (a.re * v.im - a.im * v.re) / d);
        if (m - m.round()).abs() > 1e-6 || (n - n.round()).abs() > 1e-6 || m.abs().max(n.abs()) > 1e12 {
            return false;
        }
        let r = sub(t.clone(), add(vec![mul(vec![Term::int(m.round() as i64), self.terms[0].clone()]), mul(vec![Term::int(n.round() as i64), self.terms[1].clone()])]));
        vanish::vanishes(&neat(&commands::expand(&r)))
    }
}

/// 番号で書いた格子 $\{m\omega_1+n\omega_2\mid m,n\in\mathbb Z\}$ の、2 つの向き
fn written_out(body: &str, page: &Page) -> Option<(Term, Term)> {
    let inner = crate::views::set_of_sets::braced(crate::views::set_of_sets::bare(body))?;
    let [point, conds] = crate::views::set_of_sets::split(inner, |c| c == '∣')[..] else { return None };
    // m,n∈ℤ・(m∈ℤ)∧(n∈ℤ)・(m,n)∈ℤ^(2)
    let conds = tight(conds).replace(['(', ')'], "");
    let letters: Vec<String> = match conds.strip_suffix("∈ℤ^2") {
        Some(v) => v.split(',').map(String::from).collect(),
        None => conds.split(['∧', ',']).map(|c| c.strip_suffix("∈ℤ").unwrap_or(c).to_string()).collect(),
    };
    let whole = conds == format!("{}∈ℤ", letters.join(",")) || conds == format!("{}∈ℤ^2", letters.join(",")) || letters.iter().all(|l| conds.contains(&format!("{l}∈ℤ")));
    let [m, n] = letters.as_slice() else { return None };
    if !whole || !page.free(m) || !page.free(n) {
        return None;
    }
    let t = page.term(point, &[(m, sym("#m"), Props::INTEGER), (n, sym("#n"), Props::INTEGER)]).ok()?;
    let at = |a: i64, b: i64| neat(&crate::exact::diff::subst(&crate::exact::diff::subst(&t, "#m", &Term::int(a)), "#n", &Term::int(b)));
    let (o, p, q) = (at(0, 0), at(1, 0), at(0, 1));
    // 0 を通る 1 次式だけ
    let line = add(vec![mul(vec![sym("#m"), p.clone()]), mul(vec![sym("#n"), q.clone()])]);
    let real = matches!((number(&p), number(&q)), (Some(p), Some(q)) if (q / p).im.abs() > 1e-9);
    (o.is_zero() && real && vanish::vanishes(&neat(&commands::expand(&sub(t, line))))).then_some((p, q))
}

/// 格子の行の全部（名前と右辺）
fn lattices(page: &Page) -> Vec<(String, String)> {
    page.lines
        .iter()
        .filter_map(|l| {
            let (n, r) = l.split_once('=')?;
            let name = name_of(n)?;
            (r.contains('ℤ') && !r.contains(['∈', '∣']) || r.contains("∈ℤ")).then(|| (name, r.trim().to_string()))
        })
        .collect()
}

/// 名前 `lat` の格子
fn lattice(lat: &str, page: &Page) -> Option<Lattice> {
    let (n, body) = lattices(page).into_iter().find(|l| l.0 == lat)?;
    let mut l = Lattice::read(&body, &crate::expand::screen_name(&n), page)?;
    l.used.push(n);
    Some(l)
}

/// $\wp$ の書き方 1 つ: 名前の字句・微分の階数・引数の始まりと終わり・格子の名前
struct Use {
    from: usize,
    order: usize,
    open: usize,
    close: usize,
    lat: Option<String>,
}

/// 名前が $\wp$ か（$\wp$・$\wp_\Lambda$）。格子の名前つき
fn wp(v: &str) -> Option<Option<String>> {
    if v == "wp" {
        return Some(None);
    }
    v.strip_prefix("wp_").map(|l| Some(l.to_string()))
}

fn uses(s: &Scan) -> Vec<Use> {
    let mut out = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(mut lat) = wp(v) else { continue };
        // {wp}_(Λ)
        let mut next = k + 1;
        if s.tok(next) == Some(&Tok::Sub) && s.tok(next + 1) == Some(&Tok::LParen) {
            let Some(e) = s.close(next + 1) else { continue };
            lat = Some(s.chars(s.end(next + 1), s.start(e)).trim().trim_matches(['{', '}']).to_string());
            next = e + 1;
        }
        let first = next;
        while s.tok(next) == Some(&Tok::Prime) {
            next += 1;
        }
        let order = next - first;
        // ℘^((3))(z) のような書き方は読まない
        if s.tok(next) != Some(&Tok::LParen) {
            continue;
        }
        let Some(close) = s.close(next) else { continue };
        out.push(Use { from: k, order, open: next, close, lat });
    }
    out
}

/// 行 `line` が、$\wp$ の定義の行（右辺に $\wp(z)$ の無い 1 つ目の行）か
fn defines(line: &str, page: &Page) -> bool {
    let Some((_, right)) = line.split_once('=') else { return false };
    !Scan::new(right).is_some_and(|s| uses(&s).iter().any(|u| u.lat.is_none())) && page.function("wp").is_some()
}

/// 冪集合 ℘(A) として使っているか
fn power_set(s: &Scan, u: &Use, page: &Page) -> bool {
    let inner = s.chars(s.end(u.open), s.start(u.close));
    let name = name_of(&inner);
    inner.contains(['⦃', '∅', 'ℕ', 'ℝ', 'ℤ', '∪', '∩'])
        || name.is_some_and(|n| n.starts_with(|c: char| c.is_uppercase()) && !page.params.contains_key(&n) && !page.function(&n).is_some())
        || u.lat.is_none() && u.from > 0 && matches!(s.tok(u.from - 1), Some(Tok::Sym('∈' | '⊆' | '⊂')))
}

/// 隠れた定義の名前
fn hidden(l: &Lattice, prime: bool) -> String {
    let key: String = l.shown.chars().filter(|c| c.is_alphanumeric()).collect();
    format!("{{wp{MARK}{key}{MARK}{}}}", if prime { "d" } else { "" })
}

/// 格子の上の和 `@sumset(ω; ω∈Λ∖⦃0⦄)(F)` の始まり・終わり・文字・格子の名前・除く点が 0 か・中身
struct Total {
    from: usize,
    to: usize,
    letter: String,
    lat: String,
    without_zero: bool,
    body: String,
}

fn total(line: &str, page: &Page) -> Option<Total> {
    let mut at = 0;
    while let Some(k) = line[at..].find("@sumset(").map(|k| k + at) {
        at = k + 1;
        let open = k + "@sumset".len();
        let end = open + matching(&line[open..])?;
        let head = &line[open + 1..end];
        let Some((v, conds)) = head.split_once(';') else { continue };
        let v = v.trim();
        let conds = tight(conds);
        // ω∈Λ∖⦃0⦄・(ω∈Λ)∧(ω≠0)・ω∈Λ∧ω≠0・ω∈Λ
        let plain: String = conds.replace(['(', ')'], "");
        let letter = v.trim_matches(['(', ')']).to_string();
        let Some(rest) = plain.strip_prefix(&format!("{}∈", tight(&letter))) else { continue };
        let (lat, zero) = match rest {
            r if r.ends_with("∖⦃0⦄") => (&r[..r.len() - "∖⦃0⦄".len()], true),
            r => match r.split_once(['∧', ',']) {
                Some((l, c)) if c == format!("{}≠0", tight(&letter)) => (l, true),
                Some(_) => continue,
                None => (r, false),
            },
        };
        let Some(lat) = name_of(lat).filter(|l| lattices(page).iter().any(|p| p.0 == *l)) else { continue };
        let gap = line[end + 1..].len() - line[end + 1..].trim_start().len();
        let from = end + 1 + gap;
        if !line[from..].starts_with('(') {
            continue;
        }
        let to = from + matching(&line[from..])? + 1;
        return Some(Total { from: k, to, letter: name_of(&letter)?, lat, without_zero: zero, body: line[from..to].to_string() });
    }
    None
}

/// 和の値の式の文。中身を $\frac c{(\omega-p)^k}$ に分けて足す
fn summed(t: &Total, l: &Lattice, page: &Page) -> Result<String, String> {
    let w = "#w";
    let mut free: Vec<String> = names(&t.body).into_iter().filter(|n| *n != t.letter && !page.taken(n)).collect();
    free.dedup();
    let mut letters: Vec<(&str, Term, Props)> = vec![(&t.letter, sym(w), Props::NONE)];
    letters.extend(free.iter().map(|n| (n.as_str(), sym(n), Props::NONE)));
    let f = page.term(&t.body, &letters)?;
    let shape = || "格子の上の和は、中身が ω の分数 c/(ω − p)^k（k ≥ 2）の和のときだけ計算できます".to_string();
    // 項ごとに（係数, p, k）
    let mut parts: Vec<(Term, Term, i64)> = Vec::new();
    let split = |f: &Term| -> Option<Vec<(Term, Term, i64)>> {
        let mut out: Vec<(Term, Term, i64)> = Vec::new();
        for g in if let Term::Add(v) = f { v.clone() } else { vec![f.clone()] } {
            let (mut c, mut hit) = (Vec::new(), None);
            for h in if let Term::Mul(v) = &g { v.clone() } else { vec![g.clone()] } {
                if !solve::contains(&h, w) {
                    c.push(h);
                    continue;
                }
                let Term::Pow(b, e) = &h else { return None };
                let k = -i64::try_from(num::as_int(e.as_rat()?)?).ok()?;
                let line = solve::poly_in(b, w)?;
                let [c0, c1] = line.as_slice() else { return None };
                if hit.is_some() || k < 1 {
                    return None;
                }
                c.push(pow(c1.clone(), Term::int(-k)));
                hit = Some((neat(&neg(crate::exact::term::div(c0.clone(), c1.clone()))), k));
            }
            let (p, k) = hit?;
            let c = mul(c);
            match out.iter_mut().find(|q| q.2 == k && vanish::vanishes(&sub(q.1.clone(), p.clone()))) {
                Some(q) => q.0 = add(vec![q.0.clone(), c]),
                None => out.push((c, p, k)),
            }
        }
        Some(out)
    };
    parts.extend(split(&f).or_else(|| split(&commands::expand(&f))).ok_or_else(shape)?);
    parts.retain(|p| !vanish::vanishes(&neat(&p.0)));
    if parts.iter().any(|p| p.2 < 2) {
        return Err(shape());
    }
    let two = add(parts.iter().filter(|p| p.2 == 2).map(|p| p.0.clone()).collect());
    if !vanish::vanishes(&neat(&two)) {
        return Err("この格子の上の和は絶対収束しない（項が 1/ω² の大きさ）ので、足す順で値が変わります。1/ω² を引いた形にしてください".into());
    }
    let own = hidden(l, false);
    let own_prime = hidden(l, true);
    let mut out = Vec::new();
    for (c, p, k) in &parts {
        let c = text(&neat(c));
        let inside = l.holds(p);
        if inside && !(t.without_zero && vanish::vanishes(p)) {
            return Err("和の中に、分母が 0 になる項があります".into());
        }
        let at = text(p);
        let value = if inside {
            // Σ_{ω≠0} ω^{-k}
            match k {
                2 => "0".to_string(),
                4 => l.series(4),
                6 => l.series(6),
                8 => format!("(3/7*({})^(2))", l.series(4)),
                10 => format!("(5/11*({})*({}))", l.series(4), l.series(6)),
                k if k % 2 == 1 => "0".to_string(),
                _ => return Err("この次数の和は、まだ計算できません".into()),
            }
        } else {
            // Σ_ω (ω−p)^{-k} = ℘^{(k−2)}(p)/(k−1)!（k = 2 は、定数の分を係数の和 0 で消す）
            let whole = match k {
                2 => format!("{own}({at})"),
                3 => format!("(1/2*{own_prime}({at}))"),
                4 => format!("(({own}({at}))^(2)-5*({}))", l.series(4)),
                _ => return Err("この次数の和は、まだ計算できません".into()),
            };
            if t.without_zero { format!("({whole}-1/(-{at})^({k}))") } else { whole }
        };
        out.push(format!("{c}*{value}"));
    }
    Ok(format!("({})", out.join("+")))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let ours = |l: &String| l.contains("{wp") || l.contains("@sumset(") && l.contains('∈');
    let invariant = |r: &String| r.contains("g_2") || r.contains("g_3");
    if !page.lines.iter().any(ours) && !(rows.iter().any(invariant) && page.lines.iter().any(|l| l.contains('ℤ'))) {
        return Ok(edit);
    }
    // 自分の行が使っていなくても、使う定義 f(z)=℘(z) は開いておく
    if !rows.iter().any(|r| ours(r) || invariant(r) || r.contains('(')) {
        return Ok(edit);
    }
    let mut made: Vec<(String, Lattice)> = Vec::new();
    let mut texts: Vec<(usize, bool, String, Told)> = Vec::new();
    // 自分で書いた ℘ の定義 {wp}(z)=1/z^2+Σ… の、格子の名前
    let defined = page.lines.iter().find_map(|l| {
        let (h, _) = l.split_once('=')?;
        let s = Scan::new(h)?;
        let u = uses(&s).into_iter().next().filter(|u| u.from == 0 && u.order == 0 && u.close + 1 == s.len_tokens())?;
        let arg = s.chars(s.end(u.open), s.start(u.close));
        name_of(&arg).filter(|n| !page.taken(n))?;
        let t = total(l, page)?;
        Some((l.clone(), t.lat, u.lat))
    });
    // ℘(z)=… を、格子の上の和でない式で自分で決めていれば、℘(…) はその関数
    let custom = defined.is_none() && page.function("wp").is_some();
    let mut all: Vec<(usize, bool, String)> = page.lines.iter().enumerate().filter(|(_, l)| !rows.iter().any(|r| r.trim() == *l)).map(|(k, l)| (k, false, l.clone())).collect();
    all.extend(rows.iter().enumerate().map(|(k, r)| (k, true, r.trim().to_string())));
    for (k, row, line) in all {
        let bare = row && !ours(&line) && ["g2", "g3"].iter().any(|g| !page.taken(g) && names(&line).iter().any(|n| n == g));
        if !ours(&line) && !bare {
            continue;
        }
        if let (true, [(name, _)], true) = (bare, lattices(page).as_slice(), made.is_empty()) {
            made.extend(lattice(name, page).map(|l| (name.clone(), l)));
        }
        let done = (|| -> Result<Option<(String, Told)>, String> {
            let mut told = Told::default();
            let mut now = line.clone();
            let own = defined.as_ref().is_some_and(|d| d.0 == line);
            // 格子の上の和
            while let Some(t) = total(&now, page) {
                let l = lattice(&t.lat, page).ok_or_else(|| format!("格子 {0} を読めません。{0} = ℤ+iℤ のように、2 つの向きで書いてください", crate::expand::screen_name(&t.lat)))?;
                let v = summed(&t, &l, page)?;
                told.uses(l.used.clone());
                if !made.iter().any(|m| m.0 == t.lat) {
                    made.push((t.lat.clone(), l));
                }
                now = format!("{}{v}{}", &now[..t.from], &now[t.to..]);
            }
            let Some(s) = Scan::new(&now) else { return Ok(None) };
            let (mut out, mut from) = (String::new(), 0);
            for u in uses(&s) {
                // 定義の行 ℘(z)=… の左辺
                let head = u.from == 0 && s.tok(u.close + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)) && u.order == 0 && (own || name_of(&s.chars(s.end(u.open), s.start(u.close))).is_some_and(|n| page.free(&n)) && defines(&now, page));
                if head || custom && u.lat.is_none() || s.start(u.from) < from || power_set(&s, &u, page) {
                    continue;
                }
                let lat = match (&u.lat, &defined) {
                    (Some(l), _) => l.clone(),
                    (None, Some(d)) => d.1.clone(),
                    (None, None) => match lattices(page).as_slice() {
                        [one] => one.0.clone(),
                        [] => return Err("℘ の格子が決まっていません。Λ = ℤ+iℤ（周期 1 と i）のような行を足して、℘_Λ(z) と書いてください".into()),
                        _ => return Err("格子の行が 2 つ以上あります。℘_Λ(z) のように、どの格子かを下付きで書いてください".into()),
                    },
                };
                let l = match made.iter().find(|m| m.0 == lat) {
                    Some(m) => m.1.clone(),
                    None => lattice(&lat, page).ok_or_else(|| format!("格子 {0} が決まっていないか、2 つの向きの格子ではありません。{0} = ℤ+iℤ のような行を足してください", crate::expand::screen_name(&lat)))?,
                };
                told.uses(l.used.clone());
                let arg = s.chars(s.end(u.open), s.start(u.close));
                let (p, d) = (hidden(&l, false), hidden(&l, true));
                let value = match u.order {
                    0 => format!("{p}({arg})"),
                    1 => format!("{d}({arg})"),
                    2 => format!("(6*({p}({arg}))^(2)-30*({}))", l.series(4)),
                    3 => format!("(12*{p}({arg})*{d}({arg}))"),
                    _ => return Err("℘ の 4 階より高い微分は、まだ計算できません".into()),
                };
                if !made.iter().any(|m| m.0 == lat) {
                    made.push((lat, l));
                }
                out.push_str(&s.chars(from, s.start(u.from)));
                out.push_str(&value);
                from = s.end(u.close);
            }
            out.push_str(&s.chars(from, s.len()));
            // g_2・g_3 を決めていなければ、格子の不変量
            if let [(_, l)] = made.as_slice() {
                out = invariants(&out, l, page);
            }
            Ok((out != line).then_some((out, told)))
        })();
        match done {
            Ok(Some((t, told))) => texts.push((k, row, t, told)),
            Ok(None) => {}
            Err(e) if row => return Err(e),
            Err(_) => {}
        }
    }
    if made.is_empty() {
        return Ok(Edit::default());
    }
    for (_, l) in &made {
        edit.more.push(format!("{}(z)={}", hidden(l, false), l.formula(false)));
        edit.more.push(format!("{}(z)={}", hidden(l, true), l.formula(true)));
    }
    for (k, row, t, mut told) in texts {
        if !row {
            edit.lines.push((k, t));
            continue;
        }
        let (_, l) = &made[0];
        let used = t.contains("{wpǀ");
        told.note(if used { format!("℘ は格子 {} の関数。値は、f64 の丸めまでの近似です", l.shown) } else { format!("格子 {} の上の和の値は、q 展開の近似（f64 の丸めまで）です", l.shown) });
        // 自分で書いた定義の行は、右辺の関数の図
        let right = Scan::new(&t).filter(|s| uses(s).first().is_some_and(|u| u.from == 0 && s.tok(u.close + 1) == Some(&Tok::Rel(crate::parser::Rel::Eq)))).filter(|_| defined.as_ref().is_some_and(|d| d.0 == rows[k].trim())).and_then(|_| t.split_once('=')).map(|p| p.1.to_string());
        if let Some(r) = right {
            let picture = alone(&r, page);
            if picture.is_some() {
                told.note(HEIGHT);
            }
            edit.rows.push((k, picture.unwrap_or(t), told));
            continue;
        }
        let decimal = rows[k].contains('.');
        let new = match equation(&t, page, &made, &edit.more, decimal)? {
            Some(kind) => said(kind, String::new()),
            None => {
                let picture = alone(&t, page);
                if picture.is_some() {
                    told.note(HEIGHT);
                }
                picture.unwrap_or(t)
            }
        };
        edit.rows.push((k, new, told));
    }
    Ok(edit)
}

/// 決めていない $g_2$・$g_3$ を、格子の値に
fn invariants(t: &str, l: &Lattice, page: &Page) -> String {
    let Some(s) = Scan::new(t) else { return t.to_string() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let value = match v.as_str() {
            "g2" if !page.taken("g2") => format!("(60*{})", l.series(4)),
            "g3" if !page.taken("g3") => format!("(140*{})", l.series(6)),
            _ => continue,
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&value);
        from = s.end(k);
    }
    out + &s.chars(from, s.len())
}

/// 図が |f(z)| だと言う注
const HEIGHT: &str = "図は絶対値 |f(x+iy)| です（行の ℂ を押すと、偏角の色の図）";

/// 行が z の関数だけの式なら、複素関数の図の行に（値が複素数なので、高さは絶対値）
fn alone(t: &str, page: &Page) -> Option<String> {
    if t.contains(['=', '<', '>', '∈', '⦃']) || !names(t).iter().any(|n| n == "z") || page.taken("z") || names(t).iter().any(|n| matches!(n.as_str(), "x" | "y")) {
        return None;
    }
    let s = Scan::new(t)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses("z") {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str("(x+i*y)");
        from = s.end(k);
    }
    Some(format!("z=abs({}{})", out, s.chars(from, s.len())))
}

/// $\wp$ の等式の真偽。文字が z だけの等式のときだけ（座標 x, y のある行・方程式は、今までの道）
fn equation(t: &str, page: &Page, made: &[(String, Lattice)], more: &[String], decimal: bool) -> Result<Option<String>, String> {
    let Some((a, b)) = sides(t) else { return Ok(None) };
    let free: Vec<String> = names(t).into_iter().filter(|n| page.free(n) && !n.contains(MARK) && !matches!(n.as_str(), "g2" | "g3")).collect();
    // 定義の行 ℘(z)=…・f(z)=℘(z)
    if crate::parser::definition_head(&format!("{a}=0")).is_some_and(|h| !h.0.contains(MARK)) || free.iter().any(|n| n != "z" && n != "w") {
        return Ok(None);
    }
    // 名前を決める行 g_2=60Σ…
    if name_of(a).is_some_and(|n| !page.params.contains_key(&n)) {
        return Ok(None);
    }
    // 片側にだけ文字のある等式 ℘(z)=1 は、方程式（…=0 は恒等式のことが多いので、調べる）
    let has = |t: &str| names(t).iter().any(|n| free.contains(n));
    if !free.is_empty() && (!has(a) || !has(b)) && tight(b) != "0" {
        return Ok(None);
    }
    let mut lines = page.lines.clone();
    lines.extend(more.iter().cloned());
    let whole = Page { lines, params: page.params };
    let known = whole.with(&format!("({a})-({b})"), |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        // 1 つの格子の式なら、記号で
        let zero = !decimal && matches!(made, [_]) && symbolic(&e, &made[0].1, &free, page.params).unwrap_or(false);
        if zero {
            return Ok(Some("成り立つ（真）。{}（格子の周期・符号と ℘′² = 4℘³ − g₂℘ − g₃ から）".replace("{}", if free.is_empty() { "両辺は等しい" } else { "どの z でも等しい" })));
        }
        // 点で比べる
        let points = [C::new(0.31, 0.17), C::new(-0.42, 0.63), C::new(0.23, -0.38), C::new(1.37, 0.71)];
        let scale = made[0].1.values[0];
        let mut seen = 0;
        for p in points {
            let at = |v: &str| free.iter().position(|n| n == v).map(|k| p * scale * (1.0 + 0.37 * k as f64));
            let mut params = page.params.clone();
            for n in &free {
                params.insert(n.clone(), at(n).unwrap_or_default());
            }
            let value = |t: &str| crate::expand::isolated(|| crate::equation::eval_constant_complex(t, &params)).ok().filter(|v| v.re.is_finite() && v.im.is_finite());
            let (Some(l), Some(r)) = (value(a), value(b)) else { continue };
            seen += 1;
            if (l - r).norm() > 1e-6 * (1.0 + l.norm() + r.norm()) {
                let place = free.iter().map(|n| format!("{n} = {}", short(at(n).unwrap_or_default()))).collect::<Vec<_>>().join("、");
                let place = if place.is_empty() { String::new() } else { format!("{place} のとき、") };
                return Ok(Some(format!("成り立たない（偽）。{place}左 {}、右 {}", short(l), short(r))));
            }
        }
        Ok(Some(if seen == 0 { "真偽は決められません（両辺の値のある点が見つかりません）".into() } else { "真偽は決められません（調べた点では近似の値が合いますが、いつも等しいことは示せません）".to_string() }))
    })?;
    Ok(known)
}

/// 差の式が、$\wp$ の周期・偶奇と微分方程式で 0 になるか
fn symbolic(e: &Expr, l: &Lattice, free: &[String], params: &Params) -> Result<bool, String> {
    let (p, d) = (hidden(l, false), hidden(l, true));
    let (p, d) = (p.trim_matches(['{', '}']), d.trim_matches(['{', '}']));
    let letters: Vec<(&str, Term, Props)> = free.iter().map(|n| (n.as_str(), sym(n), Props::NONE)).collect();
    let mut args: Vec<Term> = Vec::new();
    let mut failed = false;
    // g2・g3 は、数の近似でなく文字のまま
    let found = RefCell::new(Vec::<(Expr, bool, Term)>::new());
    let swapped = e.rewrite(&|x| {
        let Expr::Apply { name, primes: 0, args } = x else { return None };
        let prime = if name == p { false } else if name == d { true } else { return None };
        let t = term_of(args.first()?, &letters, params).ok()?;
        let mut f = found.borrow_mut();
        f.push((x.clone(), prime, neat(&t)));
        Some(Expr::Var(format!("#q{}", f.len() - 1)))
    });
    let mut bind = letters.clone();
    let found = found.into_inner();
    let turns = l.turns();
    let names: Vec<String> = (0..found.len()).map(|k| format!("#q{k}")).collect();
    for (k, (_, prime, t)) in found.iter().enumerate() {
        // 代表: 格子の対称 c で c·a にうつる引数 a
        let mut hit = None;
        for (j, a) in args.iter().enumerate() {
            hit = hit.or_else(|| turns.iter().find(|c| l.holds(&neat(&commands::expand(&sub(t.clone(), mul(vec![(*c).clone(), a.clone()])))))).map(|c| (j, c.clone())));
        }
        let (j, c) = hit.unwrap_or_else(|| {
            args.push(t.clone());
            (args.len() - 1, Term::one())
        });
        // 自分にうつる点では、c² ≠ 1 なら ℘ = 0、c³ ≠ 1 なら ℘′ = 0
        let power = if *prime { -3 } else { -2 };
        let still = turns.iter().any(|c| l.holds(&neat(&commands::expand(&sub(t.clone(), mul(vec![c.clone(), t.clone()]))))) && !vanish::vanishes(&neat(&commands::expand(&sub(pow(c.clone(), Term::int(-power)), Term::one())))));
        failed |= l.holds(t);
        let v = if still { Term::zero() } else { mul(vec![neat(&commands::expand(&pow(c, Term::int(power)))), sym(&format!("#{}{j}", if *prime { "Q" } else { "P" }))]) };
        bind.push((names[k].as_str(), v, Props::NONE));
    }
    if failed || found.is_empty() {
        return Ok(false);
    }
    let mut t = commands::expand(&term_of(&swapped, &bind, params)?);
    // ℘′² → 4℘³ − g₂℘ − g₃（g は近似の数なので、残りの係数の大きさで見る）
    for j in 0..args.len() {
        let (q, p) = (format!("#Q{j}"), format!("#P{j}"));
        let Some(c) = solve::poly_in(&t, &q) else { return Ok(false) };
        let (g2, g3) = (term_of(&crate::parser::parse(&format!("60*{}", l.series(4))).map_err(|e| e.to_string())?, &[], params)?, term_of(&crate::parser::parse(&format!("140*{}", l.series(6))).map_err(|e| e.to_string())?, &[], params)?);
        let square = add(vec![mul(vec![Term::int(4), pow(sym(&p), Term::int(3))]), neg(mul(vec![g2, sym(&p)])), neg(g3)]);
        let parts = c.into_iter().enumerate().map(|(k, c)| mul(vec![c, pow(square.clone(), Term::int(k as i64 / 2)), if k % 2 == 1 { sym(&q) } else { Term::one() }])).collect();
        t = commands::expand(&add(parts));
    }
    if vanish::vanishes(&t) {
        return Ok(true);
    }
    // 近似の数の g₂・g₃ が打ち消し合った残りは、係数の丸めだけ
    let list = if let Term::Add(v) = &t { v.clone() } else { vec![t.clone()] };
    let size = 1.0 + 60.0 * l.eisenstein(4).norm() + 140.0 * l.eisenstein(6).norm();
    let exact_part = list.iter().all(|x| {
        let (c, _) = crate::exact::term::split_coeff(x);
        c.to_f64().value().abs() < 1e-12 * size
    });
    Ok(exact_part)
}
