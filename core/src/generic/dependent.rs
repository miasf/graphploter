//! ほかの行 $y=x^3$ の $y$ の導関数 $\dfrac{dy}{dx}$・$y'(2)$・$\dfrac{\partial z}{\partial x}$（前は、微分方程式の書きかけの誤りか、y を座標と読んで 0）。
//!
//! - $y=g(x)$・$x=g(y)$・$z=g(x,y)$ の行があれば、導関数の中の左辺の文字を右辺に
//! - $x=\cos t$・$y=\sin t$ の 2 行なら $\dfrac{dy}{dx}=\dfrac{dy/dt}{dx/dt}$
//! - $x^2+y^2=1$ のような、解いていない行なら $\dfrac{dy}{dx}=-\dfrac{F_x}{F_y}$
//! - $x^2+y^2+z^2=9$ のような、解いていない曲面の行なら $\dfrac{\partial z}{\partial x}=-\dfrac{F_x}{F_z}$（$z$ を $x,y$ の関数と見る。2 階・混ざった微分も）
//!
//! `y'=3x^2` のように導関数の式を書いた行は、今までどおり微分方程式。値を入れた $y'(2)=12$・$\left.\frac{dy}{dx}\right|_{x=2}=12$ は、微分方程式の行が
//! ほかに無ければ、この行の y についての文。どの行を渡すかは画面が決める（いちばん近い上の行。web の `views/curveRows.ts`）

use crate::eval::Params;
use crate::parser::Tok;
use std::cell::RefCell;

/// 導関数を求める y の決め方
enum Curve {
    /// `y=g(x)`: (y, x, g)。`z=g(x,y)` は x の所が空
    Explicit(char, Option<char>, String),
    /// `x=u(t)`・`y=v(t)`: (t, u, v)
    Moving(String, String, String),
    /// `F(x,y)=0` の F
    Implicit(String),
    /// `F(x,y,z)=0` の F
    Surface(String),
}

/// 字 k が独りの文字か（`xy'` のように x・y・z・t だけを並べた積の中も）
pub(crate) fn letter(chars: &[char], k: usize) -> bool {
    let from = (0..k).rev().take_while(|j| chars[*j].is_alphabetic()).last().unwrap_or(k);
    let to = (k + 1..chars.len()).find(|j| !chars[*j].is_alphabetic()).unwrap_or(chars.len());
    let marked = from > 0 && matches!(chars[from - 1], '_' | '{' | '@') || matches!(chars.get(to), Some('_' | '}'));
    !marked && (to - from == 1 || chars[from..to].iter().all(|c| matches!(c, 'x' | 'y' | 'z' | 't')))
}

/// 文字 c が `s` にあるか
fn has(s: &str, c: char) -> bool {
    crate::parser::tokenize(s).is_ok_and(|toks| toks.iter().any(|t| matches!(&t.tok, Tok::Var(n) if n.contains(c) && (n.len() <= 2 || n.chars().all(|c| matches!(c, 'x' | 'y' | 'z' | 't'))))))
}

/// 等号 1 つの行の両辺（ほかの関係・集合・導関数・コンマのある行は None）
fn sides(line: &str) -> Option<(&str, &str)> {
    let (l, r) = line.split_once('=')?;
    let plain = |s: &str| !s.trim().is_empty() && !s.contains(['=', '<', '>', '≠', '≤', '≥', '∈', '⦃', '[', ';', ',', '\'', '∼', '⇔', '⇒', '∧', '∨', '¬', '∣']) && !s.contains("@diff");
    (plain(l) && plain(r)).then_some((l.trim(), r.trim()))
}

/// 動く点の行 `x=cos t`・`x(t)=cos t`: (文字, t, 右辺)。t は座標でもスライダーでもない文字
fn moving(line: &str, params: &Params) -> Option<(char, String, String)> {
    let (l, r) = sides(line)?;
    let c = l.chars().next().filter(|c| matches!(c, 'x' | 'y'))?;
    let t = match l[1..].trim() {
        "" => "t",
        rest => rest.strip_prefix('(')?.strip_suffix(')')?.trim(),
    };
    (t.chars().count() == 1 && !matches!(t, "x" | "y" | "z" | "e" | "i") && !params.contains_key(t)).then_some(())?;
    (has(r, t.chars().next()?) && !has(r, 'x') && !has(r, 'y')).then(|| (c, t.to_string(), r.to_string()))
}

fn curve(src: &str, params: &Params) -> Option<Curve> {
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    let paths: Vec<_> = lines.iter().filter_map(|l| moving(l, params)).collect();
    if let (Some(x), Some(y)) = (paths.iter().find(|p| p.0 == 'x'), paths.iter().find(|p| p.0 == 'y')) {
        if x.1 == y.1 {
            return Some(Curve::Moving(x.1.clone(), x.2.clone(), y.2.clone()));
        }
    }
    lines.iter().rev().find_map(|l| {
        let (l, r) = sides(l)?;
        match l {
            "y" if !has(r, 'y') && !has(r, 'z') => Some(Curve::Explicit('y', Some('x'), r.to_string())),
            "x" if !has(r, 'x') && !has(r, 'z') => Some(Curve::Explicit('x', Some('y'), r.to_string())),
            "z" if !has(r, 'z') => Some(Curve::Explicit('z', None, r.to_string())),
            // 解いていない曲線は、左辺が名前だけの定義の行でなく、x と y の両方がある行
            _ if !l.ends_with(')') || l.contains(['+', '-', '*', '/', '^']) => {
                let f = format!("({l})-({r})");
                (has(&f, 'x') && has(&f, 'y')).then(|| if has(&f, 'z') { Curve::Surface(f) } else { Curve::Implicit(f) })
            }
            _ => None,
        }
    })
}

/// 導関数の書き方 1 つ: 文字・求める変数（プライムは None）・階数・値を入れる点・後ろの位置
struct Slot {
    of: char,
    by: Option<char>,
    order: usize,
    at: Option<String>,
    end: usize,
}

fn skip(chars: &[char], mut k: usize) -> usize {
    while chars.get(k) == Some(&' ') {
        k += 1;
    }
    k
}

/// k から始まる `@diff(x,n) y`・`y''`・`y'(2)`
fn slot(chars: &[char], k: usize) -> Option<Slot> {
    if chars[k..].starts_with(&['@', 'd', 'i', 'f', 'f', '(']) {
        let close = crate::views::matching(chars, k + 5)?;
        let inner: String = chars[k + 6..close].iter().collect();
        let mut parts = inner.split(',').map(str::trim);
        let by = parts.next().filter(|b| b.len() == 1)?.chars().next()?;
        let order = parts.next().map_or(Some(1), |n| n.parse().ok())?;
        let mut j = skip(chars, close + 1);
        let wrapped = chars.get(j) == Some(&'(');
        if wrapped {
            j = skip(chars, j + 1);
        }
        let of = *chars.get(j).filter(|c| matches!(c, 'x' | 'y' | 'z'))?;
        let mut end = j + 1;
        if wrapped {
            end = skip(chars, end);
            (chars.get(end) == Some(&')')).then_some(())?;
            end += 1;
        }
        return (letter(chars, j) && !matches!(chars.get(end), Some('\'' | '^' | '('))).then_some(Slot { of, by: Some(by), order, at: None, end });
    }
    let of = *chars.get(k).filter(|c| matches!(c, 'x' | 'y'))?;
    let order = chars[k + 1..].iter().take_while(|c| **c == '\'').count();
    if order == 0 || !letter(chars, k) {
        return None;
    }
    let end = k + 1 + order;
    let open = skip(chars, end);
    if chars.get(open) != Some(&'(') {
        return Some(Slot { of, by: None, order, at: None, end });
    }
    let close = crate::views::matching(chars, open)?;
    let at: String = chars[open + 1..close].iter().collect();
    Some(Slot { of, by: None, order, at: Some(at.trim().to_string()), end: close + 1 })
}

impl Curve {
    /// 導関数の式（この決め方で求められないときは None）
    fn derivative(&self, s: &Slot) -> Option<String> {
        if s.order == 0 || s.order > 9 {
            return None;
        }
        let (var, f) = match self {
            Curve::Explicit(c, by, g) => {
                let var = s.by.or(*by)?;
                (s.of == *c && var != *c && by.is_none_or(|b| b == var)).then_some(())?;
                (var, format!("@diff({var},{}) ({g})", s.order))
            }
            Curve::Moving(t, u, v) => {
                let t0 = t.chars().next()?;
                let (own, other, by) = if s.of == 'y' { (v, u, 'x') } else { (u, v, 'y') };
                match s.by {
                    Some(b) if b == by && s.of != 'z' => {
                        let mut f = own.clone();
                        for _ in 0..s.order {
                            f = format!("(@diff({t}) ({f}))/(@diff({t}) ({other}))");
                        }
                        (t0, f)
                    }
                    b if b.is_none_or(|b| b == t0) && s.of != 'z' => (t0, format!("@diff({t},{}) ({own})", s.order)),
                    _ => return None,
                }
            }
            Curve::Implicit(f) => {
                let (of, by) = (s.of, s.by.unwrap_or(if s.of == 'y' { 'x' } else { 'y' }));
                (of != by && matches!(of, 'x' | 'y') && matches!(by, 'x' | 'y') && s.at.is_none() && s.order <= 3).then_some(())?;
                let first = format!("-(@diff({by}) ({f}))/(@diff({of}) ({f}))");
                let mut g = first.clone();
                for _ in 1..s.order {
                    g = format!("(@diff({by}) ({g}))+(@diff({of}) ({g}))*({first})");
                }
                (by, g)
            }
            Curve::Surface(_) => return None,
        };
        Some(match &s.at {
            Some(p) if *p != var.to_string() => format!("(@at({f},{var},{p}))"),
            _ => format!("({f})"),
        })
    }
}

/// `@at(` の中の位置か（k の左に、閉じていない `@at(` がある）
fn evaluated(chars: &[char], k: usize) -> bool {
    (0..k).any(|j| chars[j..].starts_with(&['@', 'a', 't', '(']) && crate::views::matching(chars, j + 3).is_some_and(|end| end > k))
}

/// 解いていない曲線の導関数に入れる点が、曲線の上にあるか
fn on_curve(chars: &[char], k: usize, f: &str, params: &Params, letters: &str) -> Result<(), String> {
    let Some(j) = (0..k).rev().find(|j| chars[*j..].starts_with(&['@', 'a', 't', '(']) && crate::views::matching(chars, j + 3).is_some_and(|end| end > k)) else { return Ok(()) };
    let Some(end) = crate::views::matching(chars, j + 3) else { return Ok(()) };
    let inner: String = chars[j + 4..end].iter().collect();
    let Some(args) = crate::views::split_args(&inner) else { return Ok(()) };
    let at: Vec<&str> = args[1..].iter().map(|a| a.text.trim()).collect();
    let names: String = at.iter().step_by(2).copied().collect();
    let shape = if letters.len() == 3 { "曲面" } else { "曲線" };
    if !letters.chars().all(|c| names.contains(c)) {
        if letters.len() == 3 {
            return Err("この曲面では、点 (x, y, z) = (a, b, c) の 3 つの成分を下に書いてください".into());
        }
        return Err("この曲線では、x か y の片方だけでは点が決まりません。点 (x, y) = (a, b) を下に書いてください".into());
    }
    let value = || {
        let e = crate::parser::parse(&format!("@at({f},{})", at.join(","))).ok()?;
        let e = crate::expand::expand(&e, params).ok()?;
        let mut out = [num_complex::Complex64::default()];
        crate::eval::Program::compile_with(&e, &[], params).ok()?.eval_batch(&[], &mut out);
        crate::eval::as_real(out[0]).is_finite().then(|| crate::eval::as_real(out[0]))
    };
    match value() {
        Some(v) if v.abs() > 1e-6 => Err(format!("この点は{shape}の上にありません（{shape}の式に入れると、両辺が等しくなりません）")),
        _ => Ok(()),
    }
}

/// k から始まる `@diff(x) @diff(y,2) z`（曲面の上の偏微分）: 微分する文字（内側から）・求める文字・後ろの位置
fn partials(chars: &[char], k: usize) -> Option<(Vec<char>, char, usize)> {
    let (mut by, mut j) = (Vec::new(), k);
    while chars[j..].starts_with(&['@', 'd', 'i', 'f', 'f', '(']) {
        let close = crate::views::matching(chars, j + 5)?;
        let inside: String = chars[j + 6..close].iter().collect();
        let (v, n) = inside.split_once(',').unwrap_or((&inside, "1"));
        let v = v.trim().chars().next().filter(|c| matches!(c, 'x' | 'y' | 'z') && v.trim().len() == 1)?;
        by.extend(std::iter::repeat_n(v, n.trim().parse::<usize>().ok().filter(|n| (1..=3).contains(n))?));
        j = skip(chars, close + 1);
    }
    let of = *chars.get(j).filter(|c| matches!(c, 'x' | 'y' | 'z'))?;
    let end = j + 1;
    let alone = letter(chars, j) && !chars.get(end).is_some_and(|c| matches!(c, '\'' | '^' | '(') || c.is_alphabetic());
    by.reverse();
    (!by.is_empty() && by.len() <= 4 && alone && !by.contains(&of)).then_some((by, of, end))
}

/// 曲面 F(x,y,z)=0 の上で、`of` をほかの 2 文字の関数と見た偏微分の式。1 回ごとに $\partial_bg+g_{of}\cdot\bigl(-\frac{F_b}{F_{of}}\bigr)$
fn on_surface(f: &str, by: &[char], of: char) -> String {
    let slope = |b: char| format!("-(@diff({b}) ({f}))/(@diff({of}) ({f}))");
    let mut g = slope(by[0]);
    for &b in &by[1..] {
        g = format!("(@diff({b}) ({g}))+(@diff({of}) ({g}))*({})", slope(b));
    }
    format!("({g})")
}

/// 行の中の導関数を、ほかの行の y の式に（無ければ None）
fn read(row: &str, curve: &Curve, params: &Params) -> Result<Option<String>, String> {
    let chars: Vec<char> = row.chars().collect();
    let claim = row.contains(['=', '<', '>', '≠', '≤', '≥']);
    let mut out = String::new();
    let mut seen = false;
    let mut k = 0;
    while k < chars.len() {
        if let Curve::Surface(f) = curve {
            match partials(&chars, k) {
                // 点を入れていない ∂z/∂x のある等式は、偏微分方程式
                Some(_) if claim && !evaluated(&chars, k) => return Ok(None),
                Some((by, of, end)) => {
                    on_curve(&chars, k, f, params, "xyz")?;
                    out.push_str(&on_surface(f, &by, of));
                    seen = true;
                    k = end;
                }
                None => {
                    out.push(chars[k]);
                    k += 1;
                }
            }
            continue;
        }
        // ∂²z/∂x∂y の外側の微分は、そのまま（中を直す）
        let Some(s) = slot(&chars, k) else {
            out.push(chars[k]);
            k += 1;
            continue;
        };
        // 値を入れていない導関数のある等式は、微分方程式
        if claim && !evaluated(&chars, k) && s.at.as_deref().is_none_or(|a| matches!(a, "x" | "y" | "t")) {
            return Ok(None);
        }
        let Some(d) = curve.derivative(&s) else { return Ok(None) };
        if let Curve::Implicit(f) = curve {
            on_curve(&chars, k, f, params, "xy")?;
        }
        out.push_str(&d);
        seen = true;
        k = s.end;
    }
    Ok(seen.then_some(out))
}

/// 値を入れていない導関数のある等式（微分方程式）か
fn equation_of_motion(line: &str) -> bool {
    let chars: Vec<char> = line.chars().collect();
    line.contains('=') && (0..chars.len()).any(|k| slot(&chars, k).is_some_and(|s| s.at.is_none() && !evaluated(&chars, k)))
}

/// $\left.\frac{\partial f}{\partial x}\right|_{(3,4)}$（`@restrict(@diff(x) f,(3,4))`）の下は、2 変数の関数の導関数なら開区間でなく点
fn at_points(row: &str, src: &str, curve: Option<&Curve>) -> Option<String> {
    let chars: Vec<char> = row.chars().collect();
    let k = row.find("@restrict(@diff(").map(|b| row[..b].chars().count())?;
    let close = crate::views::matching(&chars, k + 9)?;
    let inner: String = chars[k + 10..close].iter().collect();
    let args = crate::views::split_args(&inner)?;
    let [f, p] = args.as_slice() else { return None };
    let p = p.text.trim();
    let count = crate::views::split_args(p.strip_prefix('(')?.strip_suffix(')')?)?.len();
    // 微分する関数の名前（`@diff(x) @diff(y) f` の最後）
    let mut of = f.text.trim();
    while let Some(rest) = of.strip_prefix("@diff") {
        of = rest[rest.find(')')? + 1..].trim();
    }
    let plane = match of {
        "x" | "y" => matches!(curve, Some(Curve::Implicit(_))),
        "z" => matches!(curve, Some(Curve::Explicit('z', ..))),
        _ => src.lines().filter_map(super::edges::head).any(|(n, args, _)| n == of && args.len() == 2),
    };
    let names = match count {
        2 if plane => "(x,y)",
        3 => "(x,y,z)",
        _ => return None,
    };
    let (left, right): (String, String) = (chars[..k].iter().collect(), chars[close + 1..].iter().collect());
    Some(format!("{left}@at({},{names},{p}){right}", f.text.trim()))
}

/// これから読む行の導関数を書き直す
pub(super) fn rewrite(src: &str, rows: &mut [String], params: &Params) -> Result<(), String> {
    let marked = |r: &String| r.contains('\'') || r.contains("@diff(");
    CANDIDATE.with(|c| *c.borrow_mut() = None);
    if !rows.iter().any(marked) {
        return Ok(());
    }
    if let [row] = &*rows {
        CANDIDATE.with(|c| *c.borrow_mut() = candidate(src, row, params));
    }
    let curve = curve(src, params);
    for r in rows.iter_mut() {
        if let Some(new) = at_points(r, src, curve.as_ref()) {
            *r = new;
        }
    }
    if src.lines().any(equation_of_motion) {
        return Ok(());
    }
    let curve = curve.filter(|c| !matches!(c, Curve::Surface(_)) || rows.iter().any(|r| r.contains("@diff(") && !r.contains('\'')));
    let Some(curve) = curve else {
        // どの行の y か分からない文 dy/dx|_{x=2}=12 は、y を座標と読んだ 0 と比べない
        let unknown = |r: &String| {
            let chars: Vec<char> = r.chars().collect();
            let lone = |k: usize| slot(&chars, k).is_some_and(|s| matches!((s.of, s.by), ('y', Some('x')) | ('x', Some('y')))) && evaluated(&chars, k);
            r.contains('=') && (0..chars.len()).any(lone)
        };
        return if rows.iter().any(unknown) { Err("どの y の導関数か決まりません。上の行に y = x^3 のような曲線の式を書くか、f(x) を定義して f'(2) と書いてください".into()) } else { Ok(()) };
    };
    for r in rows.iter_mut().filter(|r| marked(r)) {
        if let Some(new) = read(r, &curve, params)? {
            *r = new;
        }
    }
    Ok(())
}

/// 微分方程式の行に、ほかの行の関数を代入した等式
#[derive(Clone, PartialEq)]
struct Candidate {
    /// 代入した関数の名前（`y`・`x(t)`）
    name: String,
    /// 独立変数
    by: char,
    /// 方程式ごとの両辺
    equations: Vec<(String, String)>,
    /// 条件 $y(0)=1$ ごとの、書いた文と両辺
    conditions: Vec<(String, String, String)>,
    /// 違うときも言うか（$x(t)=\dots$ の行の関数だけ。曲線 $y=x^2$ は、方程式と関係の無い絵かもしれない）
    strict: bool,
}

thread_local! {
    static CANDIDATE: RefCell<Option<Candidate>> = const { RefCell::new(None) };
    /// 最後の答え（代入した式とスライダーの値 → 文）。拡大・移動で計算し直さない
    static ANSWER: RefCell<Option<(Candidate, String, Option<String>)>> = const { RefCell::new(None) };
}

/// 微分方程式の行 `row` の未知関数が、全部ほかの行 $x(t)=\cos t$・$y=e^{2x}$ で決まっていれば、代入した等式
fn candidate(src: &str, row: &str, params: &Params) -> Option<Candidate> {
    if !equation_of_motion(row) || row.contains(['⦃', '∈', '⇔', '⇒', '[', ';']) {
        return None;
    }
    let chars: Vec<char> = row.chars().collect();
    let mut unknown: Vec<char> = Vec::new();
    for s in (0..chars.len()).filter_map(|k| slot(&chars, k)) {
        if !unknown.contains(&s.of) {
            unknown.push(s.of);
        }
    }
    let lines: Vec<&str> = src.lines().map(str::trim).collect();
    let moving = |c: char| {
        lines.iter().find_map(|l| {
            let name = super::edges::signal(l, params)?;
            let l = super::edges::without_range(l).unwrap_or(l);
            let (_, args, from) = super::edges::head(l)?;
            (name.starts_with(c) && args == ["t"]).then(|| l[from..].trim().to_string())
        })
    };
    let paths: Vec<(char, String)> = unknown.iter().filter_map(|c| moving(*c).map(|b| (*c, b))).collect();
    let (by, bodies, strict) = if paths.len() == unknown.len() {
        ('t', paths, true)
    } else {
        let g = lines.iter().rev().find_map(|l| sides(l).filter(|(l, r)| *l == "y" && !has(r, 'y') && !has(r, 'z')))?.1;
        // y(x)=… と名前を付けて決めた関数なら、違うときも言う（y=… の行は、別の曲線かもしれない）
        let named = lines.iter().any(|l| l.split_once('=').is_some_and(|(h, b)| h.trim() == "y(x)" && b.trim() == g.trim()));
        (unknown == ['y']).then(|| ('x', vec![('y', g.to_string())], named))?
    };
    let put = |text: &str| -> Option<String> {
        let chars: Vec<char> = text.chars().collect();
        let (mut out, mut k) = (String::new(), 0);
        while k < chars.len() {
            if let Some(s) = slot(&chars, k) {
                let body = &bodies.iter().find(|b| b.0 == s.of)?.1;
                if s.by.is_some_and(|b| b != by) {
                    return None;
                }
                out.push_str(&format!("(@diff({by},{}) ({body}))", s.order));
                // y'(x+1) は、方程式の中では積
                k = if s.by.is_none() { k + 1 + s.order } else { s.end };
                continue;
            }
            match bodies.iter().find(|b| b.0 == chars[k] && letter(&chars, k)) {
                Some((_, body)) => out.push_str(&format!("({body})")),
                None => out.push(chars[k]),
            }
            k += 1;
        }
        Some(out)
    };
    let (mut equations, mut conditions) = (Vec::new(), Vec::new());
    for part in crate::views::split_args(row)? {
        let text = part.text.trim();
        // 独立変数の範囲 0 ≤ x ≤ 3
        if text.contains(['<', '>', '≤', '≥']) {
            continue;
        }
        let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
        let start = l.trim().strip_suffix(')').and_then(|l| l.split_once('(')).and_then(|(f, a)| {
            let order = f.trim().chars().skip(1).filter(|c| *c == '\'').count();
            (f.trim().chars().count() == 1 + order).then_some((f.trim().chars().next()?, order, a))
        });
        match start.and_then(|(c, order, a)| Some((&bodies.iter().find(|b| b.0 == c)?.1, order, a))) {
            Some((body, order, a)) if !a.contains(by) => {
                let f = if order == 0 { format!("({body})") } else { format!("(@diff({by},{order}) ({body}))") };
                conditions.push((text.to_string(), format!("@at({f},{by},{a})"), r.to_string()));
            }
            _ => equations.push((put(l)?, put(r)?)),
        }
    }
    let name = bodies.iter().map(|b| if by == 't' { format!("{}(t)", b.0) } else { b.0.to_string() }).collect::<Vec<_>>().join("・");
    (!equations.is_empty()).then_some(Candidate { name, by, equations, conditions, strict })
}

/// ほかの行の関数が、いま読んだ微分方程式の解かを言う文。代入して両辺が式の計算で同じになったときだけ「解です」
pub(crate) fn solution_note(params: &Params) -> Option<String> {
    let c = CANDIDATE.with(|c| c.borrow().clone())?;
    let mut key: Vec<String> = params.iter().map(|(n, v)| format!("{n}={v}")).collect();
    key.sort();
    let key = key.join(",");
    if let Some(out) = ANSWER.with(|a| a.borrow().as_ref().filter(|a| a.0 == c && a.1 == key).map(|a| a.2.clone())) {
        return out;
    }
    let out = judged(&c, params);
    ANSWER.with(|a| *a.borrow_mut() = Some((c, key, out.clone())));
    out
}

fn judged(c: &Candidate, params: &Params) -> Option<String> {
    use crate::discrete::{letters::{number, proved}, shown};
    let read = |s: &str| crate::parser::parse_with(s, &crate::expand::names()).ok();
    let by = c.by.to_string();
    let at = |v: f64| {
        let mut p = params.clone();
        p.insert(by.clone(), num_complex::Complex64::new(v, 0.0));
        p
    };
    let differs = |a: &(f64, bool), b: &(f64, bool)| (a.0 - b.0).abs() > if a.1 || b.1 { 1e-4 } else { 1e-8 } * a.0.abs().max(b.0.abs()).max(1.0);
    let mut sure = true;
    for (l, r) in &c.equations {
        let (l, r) = (read(l)?, read(r)?);
        for v in [0.7, 1.3, 0.2, 2.1, -0.6] {
            let (Some(a), Some(b)) = (number(&l, &at(v)), number(&r, &at(v))) else { continue };
            if differs(&a, &b) {
                return c.strict.then(|| format!("ほかの行の {} は、この方程式の解ではありません（{by} = {} のとき、左辺 {}・右辺 {}）", c.name, shown(v), shown(a.0), shown(b.0)));
            }
        }
        sure &= proved(&l, &r, std::slice::from_ref(&by), &[], params);
    }
    if !sure {
        return None;
    }
    for (text, l, r) in &c.conditions {
        let (a, b) = (number(&read(l)?, params)?, number(&read(r)?, params)?);
        if differs(&a, &b) {
            return Some(format!("ほかの行の {} は、この方程式を満たしますが、条件 {text} は満たしません（値は {}）", c.name, shown(a.0)));
        }
    }
    let with = if c.conditions.is_empty() { "" } else { "条件も満たす" };
    Some(format!("ほかの行の {} は、この方程式の{with}解です（代入すると、両辺がどの {by} でも同じ）", c.name))
}
