//! リーマン球面 $\widehat{\mathbb C}=\mathbb C\cup\{\infty\}$ の上の集合。画面は $\widehat{\mathbb C}$・$\hat{\mathbb C}$・$\mathbb C_\infty$ を `(ℂ∪⦃∞⦄)` と書く。
//!
//! 集合を、複素平面の部分と「∞ が入るか」に分ける。平面の部分は今までの道が描き・判定し、∞ は条件に $z=\infty$ を入れて決める:
//! $\lvert\infty\rvert=+\infty$、有理式は $z\to\infty$ の極限（$\frac1\infty=0$）。$\operatorname{Re}\infty$・$\arg\infty$ のように値の無い条件は、決められないと言う。
//!
//! 「$A$ の球の図」の行は、北極 $(0,0,1)$ からの立体射影 $z=\frac{x+iy}{1-z}$ で球面 $x^2+y^2+z^2=1$ に写した集合（3D の図）。
//!
//! 実数の $[0,\infty]$・$\mathbb N\cup\{\infty\}$ の ∞ は、ここでは読まない（複素平面と一緒に書いた ∞ だけ）

use super::*;
use crate::exact::limit::{limit, Lim, Point};
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::views::set_of_sets::{name_of, split};

/// 集合の名前と、右辺の文
fn set_line(line: &str) -> Option<(String, &str)> {
    let (l, r) = line.split_once('=')?;
    let name = name_of(l)?;
    (name.starts_with(|c: char| c.is_uppercase()) && !l.ends_with(['<', '>'])).then(|| (name, r.trim()))
}

/// 文の中に ∞ を元に持つ波括弧があるか
fn point_at_infinity(t: &str) -> bool {
    tight(t).split('⦃').skip(1).any(|p| {
        let inner = p.split(['⦄', '∣']).next().unwrap_or("");
        p.contains('⦄') && !p[..inner.len() + p[inner.len()..].chars().next().map_or(0, char::len_utf8)].ends_with('∣') && inner.split(',').any(|e| e == "∞")
    })
}

/// ∞ を元に持つ球面の集合を決めている名前
fn spherical(page: &Page) -> Vec<String> {
    let lines: Vec<(String, &str)> = page.lines.iter().filter_map(|l| set_line(l)).collect();
    let mut out: Vec<String> = Vec::new();
    loop {
        let before = out.len();
        for (n, r) in &lines {
            if !out.contains(n) && (here(r) || names(r).iter().any(|m| out.contains(m))) {
                out.push(n.clone());
            }
        }
        // 球面の集合を書いた行が使う {0,∞}
        for l in &page.lines {
            let right = set_line(l).map_or(l.as_str(), |s| s.1);
            if here(right) || names(right).iter().any(|m| out.contains(m)) {
                for (n, r) in &lines {
                    if !out.contains(n) && point_at_infinity(r) && names(right).contains(n) {
                        out.push(n.clone());
                    }
                }
            }
        }
        if out.len() == before {
            return out;
        }
    }
}

/// 文に、複素平面と一緒に ∞ が書いてあるか
fn here(t: &str) -> bool {
    t.contains('ℂ') && point_at_infinity(t)
}

/// 複素平面の部分の文
fn finite(t: &str) -> String {
    let mut out = tight_sets(t);
    for (a, b) in [("(ℂ∪⦃∞⦄)", "ℂ"), ("ℂ∪⦃∞⦄", "ℂ"), ("(⦃∞⦄∪ℂ)", "ℂ")] {
        out = out.replace(a, b);
    }
    // ⦃0,∞⦄ → ⦃0⦄、⦃∞⦄ → ∅
    let mut s = String::new();
    let mut rest = out.as_str();
    while let Some(k) = rest.find('⦃') {
        s.push_str(&rest[..k]);
        let end = crate::views::set_of_sets::matching(&rest[k..]).map_or(rest.len(), |e| k + e);
        let inner = &rest[k + '⦃'.len_utf8()..end.min(rest.len())];
        if inner.contains('∣') || end >= rest.len() {
            s.push('⦃');
            rest = &rest[k + '⦃'.len_utf8()..];
            continue;
        }
        let items: Vec<&str> = split(inner, |c| c == ',').into_iter().filter(|e| *e != "∞").collect();
        if items.is_empty() { s.push('∅') } else { s.push_str(&format!("⦃{}⦄", items.join(","))) }
        rest = &rest[end + '⦄'.len_utf8()..];
    }
    s.push_str(rest);
    // X ∪ ∅・∅ ∪ X
    for _ in 0..8 {
        let t = s.strip_suffix("∪∅").or_else(|| s.strip_prefix("∅∪")).map(String::from);
        match t {
            Some(t) if !t.is_empty() => s = t,
            _ => break,
        }
    }
    s.replace("∪∅)", ")").replace("∪∅∪", "∪")
}

/// 集合の記号のまわりの空白を詰める
fn tight_sets(t: &str) -> String {
    let cs: Vec<char> = t.chars().collect();
    let mark = |c: Option<&char>| c.is_some_and(|c| "⦃⦄∪∩∖△∞,∣()".contains(*c));
    let mut out = String::new();
    for (k, c) in cs.iter().enumerate() {
        if *c == ' ' && (mark(cs[k + 1..].iter().find(|c| **c != ' ')) || mark(cs[..k].iter().rev().find(|c| **c != ' '))) {
            continue;
        }
        out.push(*c);
    }
    out
}

struct Judge<'a, 'b> {
    page: &'a Page<'b>,
}

/// $z=\infty$ での値
enum At {
    Number(Term),
    /// 複素数の ∞
    Pole,
    /// $+\infty$（絶対値）
    Up,
}

impl Judge<'_, '_> {
    /// 集合の文 `t` に ∞ が入るか
    fn holds(&self, t: &str, depth: usize) -> Result<bool, String> {
        if depth > 16 {
            return Err("集合の定義が輪になっています".into());
        }
        let t = crate::views::set_of_sets::bare(t.trim());
        if let Some(n) = name_of(t).filter(|n| !matches!(n.as_str(), "ℂ" | "ℝ" | "ℤ" | "ℕ" | "ℚ")) {
            let right = self.page.value(&n).ok_or_else(|| format!("集合 {n} が決まっていません"))?;
            return self.holds(&right, depth + 1);
        }
        let s = match crate::views::complex_sets::written(|| crate::parser::parse_formula(&format!("q∈({t})"), &[])).map_err(|e| e.to_string())? {
            Formula::In(_, s) => s,
            _ => return Err("集合の書き方を読めません".into()),
        };
        self.set(&s, t, depth)
    }

    fn set(&self, s: &SetE, _: &str, depth: usize) -> Result<bool, String> {
        let go = |s: &SetE| self.set(s, "", depth);
        Ok(match s {
            SetE::Named(n) => {
                let right = self.page.value(n).ok_or_else(|| format!("集合 {n} が決まっていません"))?;
                self.holds(&right, depth + 1)?
            }
            SetE::Finite(v) => v.iter().any(|e| e.infinity_sign() == Some(1)),
            SetE::Numbers(_) | SetE::Empty | SetE::Interval { .. } | SetE::Product(_) => false,
            SetE::Union(a, b) => match (go(a), go(b)) {
                (Ok(true), _) | (_, Ok(true)) => true,
                (a, b) => a? || b?,
            },
            SetE::Inter(a, b) => match (go(a), go(b)) {
                (Ok(false), _) | (_, Ok(false)) => false,
                (a, b) => a? && b?,
            },
            SetE::Diff(a, b) => match (go(a), go(b)) {
                (Ok(false), _) | (_, Ok(true)) => false,
                (a, b) => a? && !b?,
            },
            SetE::SymDiff(a, b) => go(a)? != go(b)?,
            SetE::Builder { point: Expr::Var(z), cond } => self.condition(cond, z, depth)?,
            _ => return Err("∞ が入るかを決められない書き方の集合です".into()),
        })
    }

    fn condition(&self, f: &Formula, z: &str, depth: usize) -> Result<bool, String> {
        let go = |f: &Formula| self.condition(f, z, depth);
        Ok(match f {
            Formula::True => true,
            Formula::False => false,
            Formula::Not(a) => !go(a)?,
            Formula::And(v) => {
                let all: Vec<Result<bool, String>> = v.iter().map(go).collect();
                if all.iter().any(|r| *r == Ok(false)) {
                    return Ok(false);
                }
                all.into_iter().collect::<Result<Vec<_>, _>>()?;
                true
            }
            Formula::Or(v) => {
                let all: Vec<Result<bool, String>> = v.iter().map(go).collect();
                if all.iter().any(|r| *r == Ok(true)) {
                    return Ok(true);
                }
                all.into_iter().collect::<Result<Vec<_>, _>>()?;
                false
            }
            Formula::In(Expr::Var(n), s) if n == z => self.set(s, "", depth)?,
            Formula::Ne(a, b) => !self.compare(a, Rel::Eq, b, z)?,
            Formula::Chain(c) => {
                for (k, rel) in c.rels.iter().enumerate() {
                    if !self.compare(&c.exprs[k], *rel, &c.exprs[k + 1], z)? {
                        return Ok(false);
                    }
                }
                true
            }
            _ => return Err(format!("{z} = ∞ のときの条件の真偽を決められません")),
        })
    }

    fn compare(&self, a: &Expr, rel: Rel, b: &Expr, z: &str) -> Result<bool, String> {
        let (l, r) = (self.at(a, z)?, self.at(b, z)?);
        let unknown = || Err(format!("{z} = ∞ のときの条件の真偽を決められません"));
        let order = match (&l, &r) {
            (At::Number(p), At::Number(q)) => {
                let (Some(p), Some(q)) = (number(p), number(q)) else { return unknown() };
                if rel == Rel::Eq {
                    return Ok((p - q).norm() <= 1e-15 * (1.0 + p.norm()));
                }
                if p.im != 0.0 || q.im != 0.0 {
                    return unknown();
                }
                p.re.partial_cmp(&q.re)
            }
            (At::Up, At::Number(_)) => Some(std::cmp::Ordering::Greater),
            (At::Number(_), At::Up) => Some(std::cmp::Ordering::Less),
            (At::Up, At::Up) | (At::Pole, At::Pole) if rel == Rel::Eq => return Ok(true),
            (At::Pole, At::Number(_)) | (At::Number(_), At::Pole) if rel == Rel::Eq => return Ok(false),
            _ => return unknown(),
        };
        let Some(o) = order else { return unknown() };
        Ok(match rel {
            Rel::Eq => o.is_eq(),
            Rel::Lt => o.is_lt(),
            Rel::Le => o.is_le(),
            Rel::Gt => o.is_gt(),
            Rel::Ge => o.is_ge(),
        })
    }

    /// 式の、$z=\infty$ での値
    fn at(&self, e: &Expr, z: &str) -> Result<At, String> {
        if e.infinity_sign() == Some(1) {
            return Ok(At::Pole);
        }
        if let (Expr::Call(Func::Abs, a), true) = (e, e.uses_var(z)) {
            return Ok(match self.at(&a[0], z)? {
                At::Number(t) => At::Number(crate::exact::term::call(Func::Abs, vec![t])),
                _ => At::Up,
            });
        }
        let t = term_of(e, &[(z, sym(z), Props::NONE)], self.page.params)?;
        if !e.uses_var(z) {
            return Ok(At::Number(t));
        }
        let no = || format!("{z} = ∞ では、条件の式の値が決まりません（{z} の有理式と |{z}| だけを決められます）");
        if !rational(&t, z) {
            return Err(no());
        }
        // 有理式なら、実軸に沿った極限が、∞ での値
        match limit(&t, z, &Point::PlusInf, 0) {
            Ok(Lim::Value(v)) => Ok(At::Number(v)),
            Ok(_) | Err(Stop::NotExist(_)) => Ok(At::Pole),
            Err(_) => Err(no()),
        }
    }
}

/// $z$ の有理式か
fn rational(t: &Term, z: &str) -> bool {
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|a| rational(a, z)),
        Term::Pow(b, e) => !crate::exact::solve::contains(e, z) && (e.as_rat().is_some_and(|q| q.is_int()) && rational(b, z) || !crate::exact::solve::contains(b, z)),
        t => !crate::exact::solve::contains(t, z),
    }
}

/// 所属の文 `X∈S`・`X∉S`
fn member(line: &str) -> Option<(&str, bool, &str)> {
    for (sign, yes) in [('∈', true), ('∉', false)] {
        if let [x, s] = split(line, |c| c == sign)[..] {
            return Some((x, yes, s));
        }
    }
    None
}

/// 「A の球の図」の A
fn on_ball(line: &str) -> Option<&str> {
    ["の球の図", "の球面の図", "の球面上の図", "のリーマン球面の図"].iter().find_map(|w| line.trim().strip_suffix(w)).map(str::trim)
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let known = spherical(page);
    let judge = Judge { page };
    for (r, line) in rows.iter().enumerate() {
        let Some(set) = on_ball(line) else { continue };
        let mut told = Told { names: names(set).into_iter().filter(|n| page.taken(n)).collect(), ..Told::default() };
        let inside = judge.holds(set, 0)?;
        told.note(format!("立体射影 (x+iy)/(1−z) で球面に写した図です。∞ は北極 (0, 0, 1) で、この集合に{}", if inside { "入ります" } else { "入りません" }));
        edit.rows.push((r, format!("⦃(x,y,z)∣(x^(2)+y^(2)+z^(2)=1)∧(((x+iy)/(1-z))∈({}))⦄", finite(set)), told));
    }
    if edit.rows.is_empty() && !page.lines.iter().any(|l| l.contains('∞') && l.contains('ℂ')) {
        return Ok(edit);
    }
    let ours = |t: &str| here(t) || names(t).iter().any(|n| known.contains(n));
    let verdict = |yes: bool| if yes { "成り立つ（真）" } else { "成り立たない（偽）" };
    for (r, line) in rows.iter().enumerate() {
        let t = line.trim();
        if !ours(t) || t.starts_with("@arrow") || t.contains('→') || on_ball(t).is_some() {
            continue;
        }
        let used: Vec<String> = names(t).into_iter().filter(|n| page.taken(n)).collect();
        let mut told = Told { names: used, ..Told::default() };
        if t.contains(['⇒', '⇔', '∧', '∨', '¬']) && set_line(t).is_none() && !t.starts_with('⦃') || t.contains("@forall") || t.contains("@exists") {
            continue;
        }
        if let Some((x, yes, s)) = member(t) {
            if tight(x) == "∞" {
                let inside = judge.holds(s, 0)?;
                let why = if inside { "∞ はこの集合に入ります" } else { "∞ はこの集合に入りません" };
                edit.rows.push((r, said(format!("{}。{why}", verdict(inside == yes)), String::new()), told));
            } else {
                edit.rows.push((r, format!("{x}{}{}", if yes { '∈' } else { '∉' }, finite(s)), told));
            }
            continue;
        }
        // 集合の比べ
        let relation = ['⊆', '⊂', '⊊', '⊇', '⊃', '='].into_iter().find_map(|c| match split(t, |x| x == c)[..] {
            [a, b] if !(c == '=' && set_line(t).is_some_and(|(n, _)| !known.iter().any(|k| *k == n) || page.lines.iter().filter(|l| set_line(l).is_some_and(|s| s.0 == n)).count() < 2)) => Some((a, c, b)),
            _ => None,
        });
        if let Some((a, c, b)) = relation {
            let (p, q) = (judge.holds(a, 0)?, judge.holds(b, 0)?);
            let fine = match c {
                '=' => p == q,
                '⊇' | '⊃' => p || !q,
                _ => q || !p,
            };
            if !fine {
                let (with, without) = if p { (a, b) } else { (b, a) };
                edit.rows.push((r, said(format!("成り立たない（偽）。∞ は {} に入り、{} に入りません", with.trim(), without.trim()), String::new()), told));
            } else if c == '⊊' && p != q {
                // ∞ で違うので、平面の部分は等しくてもよい
                edit.rows.push((r, format!("{}⊆{}", finite(a), finite(b)), told));
            } else {
                told.note(if p && q { "∞ は、どちらの集合にも入ります。ほかの点は複素平面で比べました" } else { "∞ の入り方も合っています。ほかの点は複素平面で比べました" });
                edit.rows.push((r, format!("{}{c}{}", finite(a), finite(b)), told));
            }
            continue;
        }
        // 集合そのもの
        let set = set_line(t).map_or(t, |s| s.1);
        let inside = judge.holds(set, 0);
        let head = set_line(t).map_or_else(String::new, |s| format!("{}=", crate::views::written(&s.0)));
        told.note(match inside {
            Ok(true) => "リーマン球面の集合。∞（球の北極）も入ります。図は複素平面の部分です".to_string(),
            Ok(false) => "リーマン球面の集合。∞（球の北極）は入りません。図は複素平面の部分です".to_string(),
            Err(why) => format!("リーマン球面の集合。∞ が入るかは決められません（{why}）。図は複素平面の部分です"),
        });
        edit.rows.push((r, format!("{head}{}", finite(set)), told));
    }
    if edit.rows.is_empty() {
        return Ok(edit);
    }
    for (k, l) in page.lines.iter().enumerate() {
        if let Some((n, r)) = set_line(l).filter(|s| known.contains(&s.0)) {
            let new = finite(r);
            if new != r {
                edit.lines.push((k, format!("{}={new}", crate::views::written(&n))));
            }
        }
    }
    Ok(edit)
}
