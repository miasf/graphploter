//! 同じ微分のいろいろな字を、1 つの書き方 $f'(t)$ にそろえる（引数を略した 1 変数の関数 $y(t)=\dots$）。
//!
//! | 書き方 | 直した形 |
//! |---|---|
//! | $\dot y$・$y'$・$\frac{dy}{dt}$・$\frac{\partial y}{\partial t}$・$D_ty$・$\partial_ty$・$y_t$ | $y'(t)$ |
//! | $\ddot y$・$y''$・$\frac{d^2y}{dt^2}$・$D_t^2y$・$\partial_{tt}y$・$y_{tt}$ | $y''(t)$ |
//! | $y_t(2)$・$D_ty(2)$・$\left.\frac{dy}{dt}\right\vert_{t=2}$・$\left.\dot y\right\vert_{t=2}$ | $y'(2)$ |
//! | 2 字以上の名前の $\frac{\partial\ell}{\partial m}$・$\frac{d\ell}{dm}$ | $\ell'(m)$ |
//! | $D_xf$・$\partial_{xy}f$（$f$ は多変数） | 引数を書いた偏微分 |
//!
//! どれも、一覧に $f$ を決める行があるときだけ。$y$ は図の座標でもあるので、$y'=-2y$・$y'=2x$ は今までどおり微分方程式と読み、
//! 両辺に導関数があるか、$y$ の行の引数（$t$ など）で書いた等式 $\dot y=3t^2-1$ だけを、関数 $y$ の主張と読む

use super::{function, taken};
use crate::equation::coord_index;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::{unwritten, written};

/// 導関数の書き方 1 つ
struct Hit {
    from: usize,
    to: usize,
    name: String,
    /// 関数の引数の名前
    args: Vec<String>,
    /// 微分する引数（書いた添字の順）
    by: Vec<String>,
    /// 点 $f'(2)$
    at: Option<String>,
    /// 今までの道が、もう同じ意味に読む書き方か
    read: bool,
}

impl Hit {
    fn text(&self, v: Option<&str>) -> String {
        let f = written(&self.name);
        if self.args.len() > 1 {
            let by: Vec<String> = self.by.iter().map(|b| if b.chars().count() > 1 { format!(" {} ", written(b)) } else { b.clone() }).collect();
            return format!(" {f}_({})({}) ", by.concat().trim(), self.at.clone().unwrap_or_else(|| self.args.iter().map(|a| written(a)).collect::<Vec<_>>().join(",")));
        }
        let at = self.at.clone().unwrap_or_else(|| written(v.unwrap_or(&self.args[0])));
        format!(" {f}{}({at}) ", "'".repeat(self.by.len()))
    }
}

/// 肩の回数 `^(2)`・`^2` と、その次の字句
fn times(s: &Scan, k: usize) -> Option<(usize, usize)> {
    let whole = |k: usize| if let Some(Tok::Num(v)) = s.tok(k) { (v.fract() == 0.0 && (1.0..=9.0).contains(v)).then_some(*v as usize) } else { None };
    if s.tok(k) != Some(&Tok::Caret) {
        return Some((1, k));
    }
    if s.tok(k + 1) == Some(&Tok::LParen) {
        return (s.close(k + 1) == Some(k + 3)).then(|| whole(k + 2)).flatten().map(|n| (n, k + 4));
    }
    whole(k + 1).map(|n| (n, k + 2))
}

/// 添字の文 `tt`・`xy`・`theta` を、引数の名前の並びに
fn letters(t: &str, args: &[String]) -> Option<Vec<String>> {
    let t = unwritten(t.trim());
    if args.contains(&t) {
        return Some(vec![t]);
    }
    let s = Scan::new(&t)?;
    let parts = (0..s.len_tokens()).map(|k| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }).collect::<Option<Vec<_>>>()?;
    let parts = if parts.iter().all(|p| args.contains(p)) { parts } else { t.chars().map(String::from).collect() };
    (!parts.is_empty() && parts.len() <= 9 && parts.iter().all(|p| args.contains(p))).then_some(parts)
}

/// $f$ を決める行の、引数と右辺。複素数の関数 $f(z)$（$\partial_z$ は [`super::wirtinger`]）と、多項式の環の元（[`super::formal`]）は除く。`y=x^2` の行は $y(x)$ と同じ
fn defined(sheet: &Sheet, f: &str) -> Option<(Vec<String>, String)> {
    if let Some(d) = function(sheet, f) {
        // 0・1 の関数（∧・∨・⊕）の D_x は、ブール微分
        return Some(d).filter(|d| !d.0.is_empty() && !matches!(d.0.as_slice(), [z] if z == "z" || z == "w") && !d.1.contains(|c| "∈∧∨⊕⊙¬⊼⊽⇒⇔⊤⊥".contains(c)));
    }
    if f != "y" {
        return None;
    }
    let mut rows = sheet.others.iter().filter_map(|l| l.strip_prefix("y=").map(str::trim));
    let right = rows.next().filter(|r| !r.contains(['=', '∈', '⦃', ',']) && rows.next().is_none())?;
    let names = Scan::new(right)?.names();
    let fine = names.iter().any(|n| n == "x") && names.iter().all(|n| n == "x" || n != "y" && n != "z" && (sheet.params.contains_key(n) || function(sheet, n).is_some()));
    fine.then(|| (vec!["x".into()], right.to_string()))
}

/// 字句 `k` から始まる導関数の書き方
fn hit(s: &Scan, k: usize, sheet: &Sheet, own: [bool; 2]) -> Option<Hit> {
    let var = |k: usize| if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None };
    let known = |k: usize| var(k).and_then(|f| defined(sheet, &f).map(|d| (f, d.0)));
    let call = |k: usize| (s.tok(k) == Some(&Tok::LParen)).then(|| s.close(k)).flatten().map(|e| (s.arguments(k, e), e));
    // 名前の後ろに、別の意味の印が無い
    let plain = |k: usize| !matches!(s.tok(k), Some(Tok::Sub | Tok::Prime | Tok::Caret | Tok::LBracket)) && !matches!(s.tok(k), Some(Tok::Op(o)) if o == "gauss" || o == "at");
    // f の後ろの点 (2)。引数の名前そのままなら、点を書かないのと同じ
    let placed = |f: String, args: Vec<String>, by: Vec<String>, last: usize, read: bool| -> Option<Hit> {
        if !plain(last + 1) {
            return None;
        }
        match call(last + 1) {
            None => Some(Hit { from: k, to: last, name: f, args, by, at: None, read }),
            Some((at, e)) => {
                let same = at.len() == args.len() && at.iter().zip(&args).all(|(a, b)| unwritten(a.trim()) == *b);
                (at.len() == args.len()).then(|| Hit { from: k, to: e, name: f, args, by, at: (!same).then(|| at.join(",")), read })
            }
        }
    };
    match s.tok(k)? {
        // 演算子 D を自分で決めた一覧では、D_t は読まない
        Tok::Var(d) if d == "D" && !own[0] => {
            // D_x・D_x^2・D_xD_y の並び
            let (mut j, mut list) = (k, Vec::new());
            while var(j).as_deref() == Some("D") {
                let (n, i) = times(s, j + 1)?;
                (s.tok(i) == Some(&Tok::Sub) && s.tok(i + 1) == Some(&Tok::LParen)).then_some(())?;
                let e = s.close(i + 1)?;
                let (m, next) = if n > 1 { (n, e + 1) } else { times(s, e + 1)? };
                list.push((s.chars(s.end(i + 1), s.start(e)), m));
                j = next;
            }
            let (f, args) = known(j)?;
            let mut by = Vec::new();
            for (t, m) in list.iter().rev() {
                by.extend(std::iter::repeat_n(letters(t, &args)?, *m).flatten());
            }
            placed(f, args, by, j, false)
        }
        Tok::Var(f) => {
            // df_X(H)・Df_X は、点 X での全微分
            let total = k > 0 && matches!(var(k - 1).as_deref(), Some("d" | "D"));
            let (f, args) = known(k).filter(|_| f != "D" && !total)?;
            let next = s.after_primes(k);
            if next > k + 1 {
                // f'(2) は、もう読める
                (args.len() == 1 && s.tok(next) != Some(&Tok::LParen) && plain(next)).then_some(())?;
                return Some(Hit { from: k, to: next - 1, name: f, by: vec![args[0].clone(); next - k - 1], args, at: None, read: false });
            }
            (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then_some(())?;
            let e = s.close(k + 2)?;
            // 多変数の u_t は、それだけの行のとき（等式 u_t=u_xx・S_u×S_v は、ほかの段が読む）。引数が座標だけの f_x と、引数を書いた u_t(x,t) は、もう読める
            if args.len() > 1 && (k > 0 || e + 1 < s.len_tokens() || args.iter().all(|a| coord_index(a).is_some()) || s.tok(e + 1) == Some(&Tok::LParen)) {
                return None;
            }
            let by = letters(&s.chars(s.end(k + 2), s.start(e)), &args)?;
            placed(f, args, by, e, false)
        }
        Tok::Op(o) if o == "diff" => {
            let (mut j, mut list) = (k, Vec::new());
            while matches!(s.tok(j), Some(Tok::Op(o)) if o == "diff") {
                let (by, e) = call(j + 1)?;
                list.push(by);
                j = e + 1;
            }
            let (f, args) = known(j)?;
            let (mut by, mut odd) = (Vec::new(), false);
            for l in list.iter().rev() {
                let own = letters(&l[0], &args)?;
                let n = l.get(1).map_or(Some(1), |n| n.trim().parse::<usize>().ok()).filter(|n| (1..=9).contains(n))?;
                odd |= own.len() > 1;
                by.extend(std::iter::repeat_n(own, n).flatten());
            }
            // 多変数の @diff(t) f は、ほかの段がもう読む
            if args.len() > 1 && !odd {
                return None;
            }
            // 引数を書いた @diff(t) y(t)・y(2) も、もう読める
            if !odd && s.tok(j + 1) == Some(&Tok::LParen) {
                return None;
            }
            let read = !odd && args[0] == "x" && coord_index(&f).is_none();
            placed(f, args, by, j, read)
        }
        // 点を後ろに書いた (dy/dt)|_{t=2}
        Tok::Op(o) if o == "at" => {
            let (args, e) = call(k + 1)?;
            let [_, v, a] = args.as_slice() else { return None };
            let inner = hit(s, k + 2, sheet, own).filter(|h| h.at.is_none() && h.args.len() == 1 && unwritten(v.trim()) == h.args[0] && s.tok(h.to + 1) == Some(&Tok::Comma))?;
            Some(Hit { from: k, to: e, at: Some(a.clone()), ..inner })
        }
        // 2 字以上の名前は、画面から ((∂ {ell})/(∂m)) の形で届く
        Tok::LParen if s.tok(k + 1) == Some(&Tok::LParen) && !own[1] => {
            let sign = |k: usize| matches!(s.tok(k), Some(Tok::Sym('∂'))) || var(k).as_deref() == Some("d");
            sign(k + 2).then_some(())?;
            let (n, j) = times(s, k + 3)?;
            let (f, args) = known(j).filter(|f| f.0.chars().count() > 1)?;
            let shape = s.tok(j + 1) == Some(&Tok::RParen) && s.tok(j + 2) == Some(&Tok::Slash) && s.tok(j + 3) == Some(&Tok::LParen);
            (shape && s.close(k + 1) == Some(j + 1)).then_some(())?;
            let end = s.close(j + 3)?;
            let (mut i, mut by) = (j + 4, Vec::new());
            while i < end {
                let v = var(i + 1).filter(|v| sign(i) && args.contains(v))?;
                let (m, next) = times(s, i + 2)?;
                by.extend(vec![v; m]);
                i = next;
            }
            (by.len() == n && s.close(k) == Some(end + 1)).then_some(())?;
            by.reverse();
            placed(f, args, by, end + 1, false)
        }
        _ => None,
    }
}

/// 別の意味で導関数の名前を使う文（写像の合成・集合・積分・超関数・ほとんど至る所の等式）
fn elsewhere(line: &str) -> bool {
    line.contains(|c| "∘∈⦃→↦⇔⇒∀∃⟦:;".contains(c)) || ["@dot(", "@int", "@stieltjes", "@lebint", "@lim", "@mlim", "dirac", "{delta}", "H(", "heaviside", "a.e", "@ae", "{ae}", "@ode", "@forall", "@exists"].iter().any(|w| line.contains(w))
}

fn maybe(line: &str) -> bool {
    line.contains(['\'', '∂']) || line.contains("_(") || line.contains("@diff(") || line.contains("((d")
}

fn hits(s: &Scan, sheet: &Sheet) -> Vec<Hit> {
    let own = [taken(sheet, "D"), taken(sheet, "d")];
    let mut out: Vec<Hit> = Vec::new();
    let mut k = 0;
    while k < s.len_tokens() {
        match hit(s, k, sheet, own) {
            Some(h) => {
                k = h.to + 1;
                out.push(h);
            }
            None => k += 1,
        }
    }
    out
}

/// 導関数をそろえた文。`v` は、引数の代わりに書く文字（$g(s)=f'$ の $s$）。名前だけの $f$ にも引数を付ける
fn spelled(s: &Scan, found: &[Hit], v: Option<&str>, all: bool) -> String {
    let (mut out, mut from) = (String::new(), 0);
    let bare = |k: usize| found.iter().find(|h| matches!(s.tok(k), Some(Tok::Var(f)) if *f == h.name) && h.args.len() == 1 && (all || coord_index(&h.name).is_none())).filter(|_| !matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime | Tok::Sub)));
    let mut k = 0;
    while k < s.len_tokens() {
        if let Some(h) = found.iter().find(|h| h.from == k) {
            out += &s.chars(from, s.start(k));
            out += &h.text(v);
            from = s.end(h.to);
            k = h.to + 1;
            continue;
        }
        if let Some(h) = bare(k) {
            out += &s.chars(from, s.start(k));
            out += &format!(" {}({}) ", written(&h.name), written(v.unwrap_or(&h.args[0])));
            from = s.end(k);
        }
        k += 1;
    }
    out + &s.chars(from, s.len())
}

/// 右辺に引数を略した導関数のある定義 $g(s)=f'$・$g=f'$ に、引数を書く。一覧が変わったら、その文
pub(super) fn definitions(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !src.lines().chain(rows.iter().map(String::as_str)).any(|l| l.contains('=') && maybe(l)) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &lines, rows);
    let turn = |l: &str| -> Option<String> {
        if !maybe(l) || elsewhere(l) {
            return None;
        }
        let (head, right) = l.split_once('=').filter(|(_, r)| !r.contains('='))?;
        let h = Scan::new(head)?;
        let Tok::Var(g) = h.tok(0)? else { return None };
        if coord_index(g).is_some() || sheet.params.contains_key(g) {
            return None;
        }
        let v = match h.len_tokens() {
            1 => None,
            4 if h.tok(1) == Some(&Tok::LParen) => if let Some(Tok::Var(v)) = h.tok(2) { Some(v.clone()) } else { return None },
            _ => return None,
        };
        let s = Scan::new(right)?;
        let found = hits(&s, &sheet);
        let single = found.iter().all(|x| x.args.len() == 1 && x.name != *g);
        // ' だけ（∂ や d/dx の付いた定義は、今までの道）。引数の名前がそろっているとき
        let primes = found.iter().any(|x| !x.read && x.at.is_none() && matches!(s.tok(x.from), Some(Tok::Var(_))));
        if !single || !primes || function(&sheet, g).is_some() && v.is_none() {
            return None;
        }
        match v {
            Some(v) => Some(format!("{}={}", head.trim_end(), spelled(&s, &found, Some(&v), false))),
            None => {
                let x = &found[0].args[0];
                let alone = found.iter().all(|f| f.args[0] == *x) && right.trim_start().starts_with(|c: char| c != '(');
                alone.then(|| format!("{}({})={}", head.trim(), written(x), spelled(&s, &found, None, false)))
            }
        }
    };
    for r in rows.iter_mut() {
        if let Some(t) = turn(r.trim()) {
            *r = t;
        }
    }
    let new: Vec<Option<String>> = lines.iter().map(|l| turn(l)).collect();
    new.iter().any(Option::is_some).then(|| lines.iter().zip(new).map(|(l, t)| t.unwrap_or_else(|| l.clone())).collect::<Vec<_>>().join("\n"))
}

/// これから読む行の、導関数の書き方をそろえる。画面は、読む行そのものも一覧 `src` に入れて渡すので、一覧の同じ行も替える
/// （$y'$ のまま残ると、ほかの段が $y$ を微分方程式の未知の関数と読む）。一覧が変わったら、その文
pub(super) fn open(src: &str, rows: &mut [String], params: &Params, told: &mut dyn FnMut(&str, Vec<String>)) -> Option<String> {
    let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let mut changed = false;
    for r in rows.iter_mut() {
        let old = r.trim().to_string();
        if !maybe(&old) || super::answered(&old).is_some() {
            continue;
        }
        super::USED.with(|u| u.borrow_mut().clear());
        let new = {
            let others: Vec<String> = lines.iter().filter(|l| **l != old).cloned().collect();
            let sheet = Sheet::new(params, &others, std::slice::from_ref(r));
            match read(&old, &sheet, &mut Vec::new()) {
                Ok(Some(t)) if t != old => {
                    told(&t, super::reached(super::USED.take(), &sheet));
                    t
                }
                _ => continue,
            }
        };
        for l in lines.iter_mut().filter(|l| **l == old) {
            *l = new.clone();
            changed = true;
        }
        *r = new;
    }
    changed.then(|| lines.join("\n"))
}

fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !maybe(line) || elsewhere(line) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let found = hits(&s, sheet);
    // 名前を決める行 $g=f'$ は、上の段。y_(t)=… の y が決めた関数なら、添字の微分の等式
    if found.iter().all(|h| h.read) && (found.is_empty() || line.contains('=')) || super::definition(line, sheet).is_some() && found[0].from != 0 {
        return Ok(None);
    }
    let sides: Vec<&str> = line.split('=').collect();
    let equation = sides.len() > 1;
    if s.outside(|t| *t == Tok::Comma) {
        return Ok(None);
    }
    // |γ′|(t)・(f′+g′)(2) は、括弧の後ろに点を書いた形（距離微分の段などが読む）
    let applied = |h: &Hit| s.around(h.from).into_iter().any(|o| s.close(o).is_some_and(|e| matches!(s.tok(e + 1), Some(Tok::LParen | Tok::Sub))));
    if found.iter().any(|h| h.at.is_none() && applied(h)) {
        return Ok(None);
    }
    // 図の座標の名前 y の等式: 微分方程式か、関数 y の主張か
    if equation {
        let place = |k: usize| (0..k).filter(|j| s.tok(*j) == Some(&Tok::Rel(Rel::Eq))).count();
        let every = (0..sides.len()).all(|i| found.iter().any(|h| place(h.from) == i));
        for h in found.iter().filter(|h| coord_index(&h.name).is_some()) {
            let own = &h.args[0];
            let inside = |k: usize| found.iter().any(|h| (h.from..=h.to).contains(&k));
            // x(t) の x' = 3t² は、t の微分方程式として読める（解かどうかも答える）
            let moves = own != "x" && h.name != "x" && s.uses(own).any(|k| !inside(k) && !(k > 1 && matches!(s.tok(k - 2), Some(Tok::Op(o)) if o == "diff")));
            let itself = s.uses(&h.name).any(|k| !inside(k) && s.tok(k + 1) != Some(&Tok::LParen));
            // f_t(t,x)+f_x(t,x)x' のように、ほかの関数の引数にも使う x は、連鎖律の段（super::chain）が読む
            let passed = s.uses(&h.name).any(|k| !inside(k) && s.around(k).into_iter().any(|o| o > 0 && matches!(s.tok(o - 1), Some(Tok::Var(_) | Tok::Prime | Tok::RParen))));
            if passed || !moves && (itself || !every && h.at.is_none()) {
                return Ok(None);
            }
        }
    }
    // y(x)=… の y'(x) は微分方程式の書き方なので、式を書く
    let body = |h: &Hit| {
        let f = defined(sheet, &h.name).filter(|_| coord_index(&h.name).is_some() && h.args.len() == 1 && h.args[0] == "x")?;
        let d = format!("@diff(x,{}) ({})", h.by.len(), f.1);
        Some(match &h.at {
            None => format!("({d})"),
            Some(a) => format!("@at({d},x,{a})"),
        })
    };
    if found.iter().any(|h| body(h).is_some()) {
        let (mut out, mut from) = (String::new(), 0);
        for h in &found {
            out += &s.chars(from, s.start(h.from));
            out += &body(h).unwrap_or_else(|| h.text(None));
            from = s.end(h.to);
        }
        super::remember(found.iter().map(|h| h.name.clone()).collect());
        return Ok(Some(out + &s.chars(from, s.len())));
    }
    super::remember(found.iter().map(|h| h.name.clone()).collect());
    Ok(Some(spelled(&s, &found, None, equation).trim().to_string()))
}
