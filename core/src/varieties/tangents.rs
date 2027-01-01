//! 点 $p$ で値を 1 次まで変えない向き $\{v\in\mathbb C^n\mid dF_p(v)=0\}$・$\ker dF_p$ と、像が最も動く向き $\max_{|v|=1}\lvert D\varphi(p)v\rvert$。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\{v\in\mathbb C^2\mid dF_p(v)=0\}$・$\ker dF_p$（文字が複素数）だけの行 | 今までの図に、基底・次元・$dF_p=0$ かの注を足す |
//! | それと $\operatorname{span}\{\dots\}$・$\mathbb C^n$・$\{0\}$・もう 1 つの核の $=$・$\ne$・$\subseteq$・$\supseteq$ | 複素数の連立 1 次方程式で |
//! | $V=\dots$ の後の $\forall v\in V\ (iv\in V)$・「$V$ は $\mathbb C^2$ の部分空間」 | 基底の倍と和で |
//! | $\max_{\lvert v\rvert=1}\lvert Av\rvert$・$\min$・$\operatorname{argmax}$ | $A^*A$ の最大・最小の固有値と固有ベクトル |
//!
//! 計算は平方根の数の複素数で、丸めない。微分の値がその形で書けなければ None（今までの道のまま）

use super::field::Poly;
use super::pieces::{flat_of, fraction, spanned, Pc, Piece};
use crate::complex_rows::{latex, neat, said, text, Page, Told};
use crate::exact::algebraic::QRad;
use crate::exact::eigen;
use crate::exact::matrix::EMat;
use crate::exact::num::Rat;
use crate::exact::term::{add, mul, pow, Atom, Term};
use crate::exact::Budget;
use crate::generic::Scan;
use crate::parser::{BinOp, Constant, Expr, Tok};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};
use crate::views::singular::numbers::{self, Cx};

fn zero() -> QRad {
    QRad::rational(Rat::ZERO)
}

fn unit() -> Cx {
    Cx { re: zero(), im: QRad::rational(Rat::ONE) }
}

fn cx(e: &Expr, page: &Page) -> Option<Cx> {
    if let Some(c) = fraction(e, &[], page.params).and_then(|f| f.poly()?.as_constant()) {
        return Some(c);
    }
    // e^0・cos π など
    let t = neat(&crate::complex_rows::term_of(e, &[], page.params).ok()?);
    let (re, im) = crate::exact::term::re_im(&t)?;
    let q = |t: &Term| neat(t).as_rat().map(|q| QRad::rational(q.clone()));
    Some(Cx { re: q(&re)?, im: q(&im)? })
}

/// 行列の文（$dF_p$・$DF(p)$・$A$）の成分
fn matrix(page: &Page, t: &str) -> Option<(usize, usize, Vec<Cx>)> {
    page.with(t, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        Ok(crate::expand::matrix_value(&e, page.params).ok().flatten().and_then(|(r, c, v)| Some((r, c, v.iter().map(|x| cx(x, page)).collect::<Option<Vec<_>>>()?))))
    }).ok()?
}

/// 文の頭が、決めた関数 $F$ の微分 $dF_p$・$DF(p)$ か。文字が複素数かも
fn differential(page: &Page, t: &str) -> Option<bool> {
    let s = Scan::new(t)?;
    let (Tok::Var(d), Tok::Var(f)) = (s.tok(0)?, s.tok(1)?) else { return None };
    let right = d == "d" && s.tok(2) == Some(&Tok::Sub) || d == "D" && s.tok(2) == Some(&Tok::LParen);
    let (args, _) = page.function(f).filter(|_| right)?;
    let last = s.close(if d == "d" { 3 } else { 2 })?;
    (last + 1 == s.len_tokens() && args.len() > 1).then(|| super::normals::complex(page, &args))
}

/// $M v$・$M(v)$ の $M$ の文（`v` は向きの文字）
fn applied(t: &str, v: &str) -> Option<String> {
    let t = bare(t.trim()).trim();
    let s = Scan::new(t)?;
    let n = s.len_tokens();
    let last = matches!(s.tok(n.checked_sub(1)?), Some(Tok::Var(x)) if x == v);
    let boxed = n > 3 && s.tok(n - 1) == Some(&Tok::RParen) && matches!(s.tok(n - 2), Some(Tok::Var(x)) if x == v) && s.tok(n - 3) == Some(&Tok::LParen);
    let head = if last { s.until(n - 1) } else if boxed { s.until(n - 3) } else { return None };
    let head = head.trim().trim_end_matches(['*', '·']).trim();
    // ∇F(p)·v は DF(p)v
    let head = match head.strip_prefix("@grad") { Some(f) => format!("D{}", f.trim_start()), None => head.to_string() };
    let bodied = Scan::new(&head).is_some_and(|h| !h.names().contains(&v.to_string()));
    (!head.is_empty() && bodied).then_some(head)
}

/// 読んだ向きの集合
struct Space {
    piece: Piece,
    /// 微分から作ったか（ほかは、今までの道のある書き方）
    own: bool,
    /// $dF_p=0$ か
    flat: bool,
    used: Vec<String>,
}

fn kernel(m: &[(usize, usize, Vec<Cx>)], n: usize) -> Option<Piece> {
    let sys: Vec<Pc> = m.iter().flat_map(|(rows, cols, v)| (0..*rows).map(move |r| (0..*cols).fold(Poly::zero(*cols), |p, c| p.add(&Poly::var(*cols, c).scale(&v[r * cols + c]))))).collect();
    m.iter().all(|x| x.1 == n).then(|| flat_of(&sys, n)).flatten()
}

fn names_in(page: &Page, t: &str) -> Vec<String> {
    Scan::new(t).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)).collect()
}

/// $\mathbb C^n$ の n
fn whole(t: &str) -> Option<usize> {
    let t: String = bare(t.trim()).chars().filter(|c| !c.is_whitespace()).collect();
    let k = t.strip_prefix("ℂ^")?;
    k.trim_matches(['(', ')']).parse().ok().filter(|n| (1..=64).contains(n))
}

/// 集合の文。`deep` は名前をたどる回数
fn space(page: &Page, t: &str, deep: usize) -> Option<Space> {
    let t = bare(t.trim()).trim();
    if let Some(name) = name_of(t).filter(|_| deep < 4) {
        let mut s = space(page, &page.value(&name)?, deep + 1)?;
        s.used.push(name);
        return Some(s);
    }
    if let Some(n) = whole(t) {
        let along = (0..n).map(|k| (0..n).map(|j| if j == k { Cx::one() } else { Cx::zero() }).collect()).collect();
        return Some(Space { piece: spanned(along)?, own: false, flat: false, used: Vec::new() });
    }
    // {(0,0)}・{0}（波括弧は、文では丸括弧になっていることがある）
    let zeros = |p: &str| p.split(',').all(|x| x.trim() == "0") && p.contains(',');
    let inner = braced(t).map(bare).or_else(|| t.strip_prefix('(').and_then(|t| t.strip_suffix(')')));
    if let Some(p) = inner.map(|p| p.trim().trim_start_matches('(').trim_end_matches(')')).filter(|p| zeros(p)) {
        let n = p.split(',').count();
        return Some(Space { piece: Piece::Flat { from: vec![Cx::zero(); n], along: Vec::new() }, own: false, flat: false, used: Vec::new() });
    }
    if let Some(m) = t.strip_prefix("@ker") {
        let m = bare(m.trim()).trim();
        let own = differential(page, m)?;
        let a = matrix(page, m).filter(|_| own)?;
        let flat = a.2.iter().all(Cx::is_zero);
        return Some(Space { piece: kernel(&[a.clone()], a.1)?, own: true, flat, used: names_in(page, m) });
    }
    if let Some(inner) = braced(t).filter(|i| i.contains('∣')) {
        let (v, cond) = inner.split_once('∣')?;
        let v = name_of(v)?;
        let parts: Vec<&str> = split(cond, |c| matches!(c, '∧' | ',')).into_iter().map(|p| bare(p.trim())).collect();
        let n = parts.iter().find_map(|p| { let (x, s) = p.split_once('∈')?; (name_of(x)? == v).then(|| whole(s)).flatten() })?;
        let mut all = Vec::new();
        for p in parts.iter().filter(|p| !p.contains('∈')) {
            let [l, r] = split(p, |c| c == '=')[..] else { return None };
            let nil = |r: &str| { let r = bare(r.trim()); r == "0" || r.starts_with('(') && r.ends_with(')') && r[1..r.len() - 1].split(',').all(|x| x.trim() == "0") };
            let m = applied(l, &v).filter(|_| nil(r))?;
            // 微分のほかの書き方（行列の核など）は、今までの道
            differential(page, &m)?;
            all.push(matrix(page, &m)?);
        }
        let flat = !all.is_empty() && all.iter().all(|a| a.2.iter().all(Cx::is_zero));
        let used = names_in(page, cond).into_iter().filter(|x| *x != v).collect();
        return if all.is_empty() { None } else { Some(Space { piece: kernel(&all, n)?, own: true, flat, used }) };
    }
    // span・span_ℂ・span_ℝ
    let (real, list) = match t.strip_prefix("{scalars}").map(str::trim_start) {
        Some(r) if r.starts_with("(ℝ)") => (true, &r["(ℝ)".len()..]),
        Some(r) => (false, r.strip_prefix("(ℂ)")?),
        None => (false, t),
    };
    let list = list.trim_start().strip_prefix("@span")?.trim();
    if !list.starts_with('(') || matching(list) != Some(list.len() - 1) {
        return None;
    }
    let vs: Vec<Vec<Cx>> = split(&list[1..list.len() - 1], |c| c == ',').into_iter().map(|v| page.with(v.trim(), |v| {
        let e = crate::parser::parse_with(v, &crate::expand::names()).map_err(|e| e.to_string())?;
        let Ok(Expr::Tuple(v)) = crate::expand::expand(&e, page.params) else { return Ok(None) };
        Ok(v.iter().map(|x| cx(x, page)).collect::<Option<Vec<_>>>())
    }).ok()?).collect::<Option<_>>()?;
    let n = vs.first()?.len();
    let piece = if real { vs.iter().all(|v| v.len() == n).then(|| Piece::Real { from: vec![Cx::zero(); n], along: vs })? } else { spanned(vs)? };
    Some(Space { piece, own: false, flat: false, used: names_in(page, list) })
}

/// 基底の文「span_ℂ{(0, 1)}」
fn face(p: &Piece) -> String {
    let (real, v) = match p { Piece::Real { along, .. } => (true, along), Piece::Flat { along, .. } => (false, along), _ => return String::new() };
    let n = p.size();
    if !real && v.len() == n {
        return format!("ℂ{} 全体", crate::derivatives::show::words(&format!("^{{{n}}}")).unwrap_or_else(|| format!("^{n}")));
    }
    if v.is_empty() { "{0}".into() } else { format!("span_{}{{{}}}", if real { "ℝ" } else { "ℂ" }, v.iter().map(|v| numbers::point(v)).collect::<Vec<_>>().join(", ")) }
}

fn along(p: &Piece) -> &[Vec<Cx>] {
    match p { Piece::Flat { along, .. } | Piece::Real { along, .. } => along, _ => &[] }
}

/// `a` のベクトルで `b` に入らないもの
fn outside(a: &Piece, b: &Piece) -> Option<Option<Vec<Cx>>> {
    let ways: Vec<Vec<Cx>> = match (a, b) {
        // 複素の部分空間が、実の部分空間に入るか: v と iv
        (Piece::Flat { along, .. }, Piece::Real { .. }) => along.iter().flat_map(|v| [v.clone(), v.iter().map(|c| c.mul(&unit())).collect()]).collect(),
        _ => along(a).to_vec(),
    };
    for v in ways {
        if !b.has(&v)? {
            return Some(Some(v));
        }
    }
    Some(None)
}

fn note_of(s: &Space) -> String {
    let d = along(&s.piece).len();
    let size = if d == 0 { "0 次元。どの向きにも、1 次で値が変わります".to_string() } else { format!("複素 {d} 次元、実 {} 次元", 2 * d) };
    if s.flat {
        format!("この点では微分が 0 なので、全部の向き（{}。{size}）です。この点は特異点の候補で、値の変化は 2 次以上の項で決まります", face(&s.piece))
    } else {
        format!("微分が 0 になる向きは {}（{size}）です。複素の部分空間なので、v が入れば iv も入ります", face(&s.piece))
    }
}

/// 集合だけの行と、集合どうしの関係の行
fn relation(page: &Page, line: &str) -> Option<(String, Told)> {
    let ops = |c: char| matches!(c, '=' | '≠' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈' | '⇒' | '⇔' | '∧' | '∨' | ',' | ';' | '<' | '>' | '∈' | '∉');
    let parts = split(line, ops);
    if let [_] = parts[..] {
        let s = space(page, line, 0).filter(|s| s.own)?;
        let mut told = Told::default();
        told.uses(s.used.clone());
        // 核だけの行は、複素の核の答えに（実数の文字の核の図は出さない）
        if line.trim_start().starts_with("@ker") {
            let v = along(&s.piece);
            let tex = if v.is_empty() { "\\{0\\}".to_string() } else {
                let one = |v: &Vec<Cx>| format!("({})", v.iter().map(|c| latex(&term(c))).collect::<Vec<_>>().join(",\\ "));
                format!("\\operatorname{{span}}_{{\\mathbb C}}\\{{{}\\}}", v.iter().map(one).collect::<Vec<_>>().join(",\\ "))
            };
            return Some((said(format!("核 {}。{}", face(&s.piece), note_of(&s)), tex), told));
        }
        told.note(note_of(&s));
        return Some((opened(page, line), told));
    }
    let [a, b] = parts[..] else { return None };
    // 名前だけの左辺の = は、定義の行
    let op = line[a.as_ptr() as usize - line.as_ptr() as usize + a.len()..].trim_start().chars().next()?;
    if op == '=' && name_of(a).is_some() && page.lines.iter().find(|l| l.split_once('=').is_some_and(|(h, _)| h.trim() == a.trim())).is_none_or(|l| l.trim() == line.trim()) {
        return None;
    }
    let (x, y) = (space(page, a, 0)?, space(page, b, 0)?);
    if !x.own && !y.own || x.piece.size() != y.piece.size() {
        return None;
    }
    let left = |v: &[Cx]| format!("{} は左にあって右にありません", numbers::point(v));
    let right = |v: &[Cx]| format!("{} は右にあって左にありません", numbers::point(v));
    let (p, q) = (outside(&x.piece, &y.piece)?, outside(&y.piece, &x.piece)?);
    let equal = p.is_none() && q.is_none();
    let gap = p.as_ref().map(|v| left(v)).or_else(|| q.as_ref().map(|v| right(v)));
    let same = || format!("どちらも {}", face(&x.piece));
    let (truth, why) = match op {
        '=' => (equal, gap.map_or_else(same, |g| format!("反例: {g}"))),
        '≠' => (!equal, gap.map_or_else(same, |g| format!("例: {g}"))),
        '⊂' | '⊆' => (p.is_none(), p.map_or_else(|| format!("左の基底 {} が全部、右に入ります", face(&x.piece)), |v| format!("反例: {}", left(&v)))),
        '⊄' | '⊈' => (p.is_some(), p.map_or_else(|| "左の基底が全部、右に入ります".into(), |v| format!("例: {}", left(&v)))),
        '⊃' | '⊇' => (q.is_none(), q.map_or_else(|| format!("右の基底 {} が全部、左に入ります", face(&y.piece)), |v| format!("反例: {}", right(&v)))),
        '⊊' => (p.is_none() && q.is_some(), if equal { same() } else { p.as_ref().map(|v| left(v)).or(q.as_ref().map(|v| right(v)))? }),
        '⊋' => (q.is_none() && p.is_some(), if equal { same() } else { q.as_ref().map(|v| right(v)).or(p.as_ref().map(|v| left(v)))? }),
        _ => return None,
    };
    let mut told = Told::default();
    for s in [&x, &y] {
        told.uses(s.used.clone());
        if s.own {
            told.note(note_of(s));
        }
    }
    if [a, b].iter().any(|t| bare(t.trim()).starts_with("@span")) {
        told.note("体を書いていない span は、ℂ の上で張る集合と読みました（相手が ℂⁿ の部分空間なので）");
    }
    Some((super::verdict(truth, &why), told))
}

/// $dF_p$ を行列に直した行の文。後の段が行列に直すと、行に付けた注が外れるので、先に直しておく
fn opened(page: &Page, line: &str) -> String {
    page.with(line, |t| Ok(t.to_string())).ok().filter(|t| !t.contains("@space") && !t.contains("@derived")).unwrap_or_else(|| line.to_string())
}

fn term(c: &Cx) -> Term {
    neat(&add(vec![c.re.to_term(), mul(vec![c.im.to_term(), Term::Atom(Atom::I)])]))
}

/// $\dim_{\mathbb C}\ker dF_p$・$\dim\{v\in\mathbb C^2\mid dF_p(v)=0\}$ を、複素の次元の数に（$\dim_{\mathbb R}$ なら 2 倍）
fn dimension(page: &Page, line: &str) -> Option<(String, Told)> {
    let at = line.find("@dim")?;
    let rest = &line[at + "@dim".len()..];
    let end = split(rest, |c| matches!(c, '=' | '≠' | '<' | '>' | '+' | '∧' | '∨' | ',')).first().map(|p| p.as_ptr() as usize - rest.as_ptr() as usize + p.len())?;
    let (own, real) = match rest[..end].trim().strip_prefix("{scalars}").map(str::trim_start) {
        Some(r) => (r.strip_prefix("(ℂ)").or_else(|| r.strip_prefix("(ℝ)"))?, r.starts_with("(ℝ)")),
        None => (rest[..end].trim(), false),
    };
    let s = space(page, own, 0).filter(|s| s.own)?;
    let mut told = Told::default();
    told.uses(s.used.clone());
    told.note(note_of(&s));
    let n = along(&s.piece).len() * if real { 2 } else { 1 };
    Some((format!("{}{n}{}", &line[..at], &rest[end..]), told))
}

/// 式 `e` が、ベクトルの文字 `vs` の 1 次結合か。係数に虚数・複素数の文字があるかも
fn combination(e: &Expr, vs: &[String], scalars: &[(String, bool)]) -> Option<bool> {
    fn number(e: &Expr, scalars: &[(String, bool)]) -> Option<bool> {
        match e {
            Expr::Num(_) | Expr::Const(Constant::Pi | Constant::E) => Some(false),
            Expr::Const(Constant::I) => Some(true),
            Expr::Var(n) => scalars.iter().find(|s| s.0 == *n).map(|s| s.1),
            Expr::Neg(a) => number(a, scalars),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Pow, a, b) => Some(number(a, scalars)? | number(b, scalars)?),
            // 0 で割らないと分かる数だけ
            Expr::Bin(BinOp::Div, a, b) => matches!(**b, Expr::Num(n) if n != 0.0).then(|| number(a, scalars)).flatten(),
            _ => None,
        }
    }
    let sub = |e: &Expr| combination(e, vs, scalars);
    match e {
        Expr::Var(n) if vs.contains(n) => Some(false),
        Expr::Neg(a) => sub(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => Some(sub(a)? | sub(b)?),
        Expr::Bin(BinOp::Mul, a, b) => match (number(a, scalars), number(b, scalars)) {
            (Some(c), _) => Some(c | sub(b)?),
            (_, Some(c)) => Some(c | sub(a)?),
            _ => None,
        },
        Expr::Bin(BinOp::Div, a, b) => Some(sub(a)? | number(&Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), b.clone()), scalars)?),
        _ => None,
    }
}

/// $\forall v\in V\ (iv\in V)$・$\forall v,w\in V\ \forall c\in\mathbb C\ (cv+w\in V)$
fn closed(page: &Page, line: &str) -> Option<(String, Told)> {
    let (mut t, mut vs, mut scalars, mut set) = (bare(line.trim()).trim(), Vec::new(), Vec::new(), None::<String>);
    while let Some(rest) = t.strip_prefix("@forall").map(str::trim_start).filter(|r| r.starts_with('(')) {
        let e = crate::views::set_of_sets::thin(rest)?;
        let (v, s) = rest[1..e].split_once('∈')?;
        let v = name_of(v)?;
        match bare(s.trim()) {
            "ℂ" => scalars.push((v, true)),
            "ℝ" => scalars.push((v, false)),
            s => {
                if set.as_ref().is_some_and(|x| x != s) {
                    return None;
                }
                set = Some(s.to_string());
                vs.push(v);
            }
        }
        t = bare(rest[e + 1..].trim().trim_start_matches(':').trim()).trim();
    }
    let set = set?;
    let [e, to] = split(t, |c| matches!(c, '∈' | '⇒' | '⇔' | '∧' | '∨' | '='))[..] else { return None };
    if !t.contains('∈') || bare(to.trim()) != set {
        return None;
    }
    let s = space(page, &set, 0)?;
    // スライダーの名前は、数として読む
    scalars.extend(page.params.iter().map(|(n, v)| (n.clone(), v.im != 0.0)));
    let imaginary = combination(&crate::parser::parse_with(e.trim(), &[]).ok()?, &vs, &scalars)?;
    let shown = crate::expand::screen_name(&set);
    let mut told = Told::default();
    told.uses(s.used.clone());
    if s.own {
        told.note(note_of(&s));
    }
    let (truth, why) = match &s.piece {
        Piece::Real { along, .. } if imaginary => {
            let turned = along.iter().find_map(|v| { let w: Vec<Cx> = v.iter().map(|c| c.mul(&unit())).collect(); (s.piece.has(&w) == Some(false)).then_some((v.clone(), w)) });
            // 1 次結合の全体の真偽は、iv だけのときに言う
            let only = e.trim().replace([' ', '(', ')', '*'], "") == format!("i{}", crate::views::written(vs.first()?));
            match turned {
                None => (true, format!("{shown} の基底の i 倍も {shown} に入ります")),
                Some((v, w)) if only => (false, format!("反例: v = {} は {shown} に入りますが、iv = {} は入りません", numbers::point(&v), numbers::point(&w))),
                Some(_) => return None,
            }
        }
        Piece::Real { .. } => (true, format!("{shown} は実数の係数の 1 次結合で閉じています")),
        _ => (true, format!("{shown} = {} は、複素数の係数の 1 次結合で閉じています", face(&s.piece))),
    };
    Some((super::verdict(truth, &why), told))
}

/// 「$V$ は $\mathbb C^2$ の（複素）部分空間」
fn subspace(page: &Page, line: &str) -> Option<(String, Told)> {
    let (head, tail) = line.split_once('は')?;
    if tail.contains('は') || line.contains('@') && !head.contains('@') {
        return None;
    }
    let tail = tail.trim().trim_end_matches("である").trim_end_matches("です").trim();
    let kind = ["部分ベクトル空間", "線形部分空間", "部分線形空間", "部分空間"].iter().find_map(|w| tail.strip_suffix(w))?.trim();
    let (complex, field) = match kind.strip_suffix("複素") { Some(k) => (true, k.trim()), None => (false, kind) };
    let field = field.trim_end_matches('の').trim();
    let n = whole(field);
    if n.is_none() && !(complex && field.is_empty()) {
        return None;
    }
    let s = space(page, head, 0)?;
    if n.is_some_and(|n| n != s.piece.size()) {
        return None;
    }
    let mut told = Told::default();
    told.uses(s.used.clone());
    if s.own {
        told.note(note_of(&s));
    }
    let shown = if let Some(n) = name_of(head) { crate::expand::screen_name(&n) } else { "この集合".into() };
    let (truth, why) = match &s.piece {
        Piece::Real { along, .. } => match along.iter().find(|v| s.piece.has(&v.iter().map(|c| c.mul(&unit())).collect::<Vec<_>>()) == Some(false)) {
            Some(v) => (false, format!("反例: v = {} は入りますが、iv は入りません（実数の係数の部分空間ではあります）", numbers::point(v))),
            None => (true, format!("{shown} は 0 を含み、和と複素数倍で閉じています")),
        },
        p => (true, format!("{shown} = {} は 0 を含み、和と複素数倍で閉じています", face(p))),
    };
    Some((super::verdict(truth, &why), told))
}

/// $A^*A$ の最大の固有値の平方根と、その向き（複素数の成分を実部・虚部に分けた並びの、固有空間の基底）
struct Most {
    size: Term,
    ways: Vec<Vec<Term>>,
    /// 固有空間が全体か
    all: bool,
    complex: bool,
}

fn most((rows, cols, a): &(usize, usize, Vec<Cx>), complex: bool, low: bool) -> Option<Most> {
    let q = |x: &QRad| Cx { re: x.clone(), im: zero() }.as_rational();
    // 複素数の行列は、[[Re, −Im], [Im, Re]] の実数の行列に
    let real: Vec<Vec<Rat>> = if complex {
        let mut out = Vec::new();
        for part in 0..2 {
            for r in 0..*rows {
                out.push((0..2 * cols).map(|c| { let z = &a[r * cols + c % cols]; match (part, c / cols) { (0, 0) | (1, 1) => q(&z.re), (0, _) => q(&z.im).map(|v| -v), _ => q(&z.im) } }).collect::<Option<Vec<_>>>()?);
            }
        }
        out
    } else {
        if !a.iter().all(Cx::is_real) {
            return None;
        }
        (0..*rows).map(|r| (0..*cols).map(|c| q(&a[r * cols + c].re)).collect::<Option<Vec<_>>>()).collect::<Option<_>>()?
    };
    let n = real.first()?.len();
    let gram: Vec<Term> = (0..n * n).map(|k| Term::Num(real.iter().fold(Rat::ZERO, |s, r| s + r[k / n].clone() * &r[k % n]))).collect();
    let e = eigen::eigen(&EMat { rows: n, cols: n, a: gram }, eigen::MAX_EIG, &Budget::new(200_000)).ok()?;
    let spaces = eigen::spaces(&e)?;
    let (root, ways) = spaces.into_iter().max_by(|a, b| { let v = |t: &Term| crate::complex_rows::number(t).map_or(f64::NAN, |v| v.re); let o = v(&a.0).total_cmp(&v(&b.0)); if low { o.reverse() } else { o } })?;
    Some(Most { size: neat(&pow(root, Term::rat(1, 2))), all: ways.len() == n, ways, complex })
}

impl Most {
    /// 単位ベクトルにした向きの、式の文と LaTeX
    fn ways(&self) -> Option<(String, String)> {
        if self.all {
            return Some(("どの単位ベクトルでも同じ".into(), String::new()));
        }
        // 複素の固有空間は、v と iv が対になる
        let two = if self.complex { 2 } else { 1 };
        if self.ways.len() != two {
            return Some((format!("{} 次元の固有空間の、どの単位ベクトルでも同じ", self.ways.len() / two), String::new()));
        }
        let v = &self.ways[0];
        let m = v.len() / two;
        let long = neat(&pow(add(v.iter().map(|x| mul(vec![x.clone(), x.clone()])).collect()), Term::rat(-1, 2)));
        let parts: Vec<Term> = (0..m).map(|k| {
            let c = if self.complex { add(vec![v[k].clone(), mul(vec![v[k + m].clone(), Term::Atom(Atom::I)])]) } else { v[k].clone() };
            neat(&crate::exact::commands::expand(&mul(vec![c, long.clone()])))
        }).collect();
        let sign = if self.complex { ("e^(iθ) ", "e^{i\\theta}") } else { ("±", "\\pm") };
        // 根号の重なる長い式は、小数で
        let one = |t: &Term| { let w = crate::complex_rows::words(t); if w.chars().count() <= 12 { return w } crate::complex_rows::number(t).map_or(w, |v| format!("約 {}", crate::complex_rows::short(v))) };
        let words = parts.iter().map(one).collect::<Vec<_>>().join(", ");
        Some((format!("{}({words})", sign.0), format!("{}\\left({}\\right)", sign.1, parts.iter().map(latex).collect::<Vec<_>>().join(",\\ "))))
    }
}

/// $\max_{\lvert v\rvert=1}\lvert Av\rvert$ と $\operatorname{argmax}$
fn largest(page: &Page, line: &str) -> Option<(String, Told)> {
    let line = line.trim();
    // 値の行（max・sup・min・inf）か、向きの行（argmax・argmin）か
    let head = ["@max", "@sup", "@min", "@inf"].into_iter().find(|h| line.starts_with(&format!("{h}(")));
    let (low, valued) = (matches!(head, Some("@min" | "@inf")) || line.starts_with("{argmin}"), head.is_some());
    let (cond, body) = if let Some(h) = head {
        let e = h.len() + matching(&line[h.len()..])?;
        let (_, c) = line[h.len() + 1..e].split_once(';')?;
        (c.to_string(), &line[e + 1..])
    } else {
        let t = line.strip_prefix("{argmax}_").or_else(|| line.strip_prefix("{argmin}_")).filter(|r| r.starts_with('('))?;
        let e = crate::views::set_of_sets::thin(t)?;
        (t[1..e].to_string(), &t[e + 1..])
    };
    // 範囲 v∈ℝ²（文では [-∞,∞]×[-∞,∞]）・v∈ℂ² を分ける
    let conds: Vec<&str> = split(&cond, |c| matches!(c, ',' | '∧')).into_iter().map(str::trim).collect();
    let (over, conds): (Vec<&str>, Vec<&str>) = conds.into_iter().partition(|c| c.contains('∈'));
    let over = match over[..] { [] => None, [o] => Some(o.contains('ℂ')), _ => return None };
    if over == Some(false) && !cond.contains("ℝ^") && !cond.contains("[-∞,∞]×[-∞,∞]") {
        return None;
    }
    let [cond] = conds[..] else { return None };
    let sized = |t: &str| -> Option<(String, usize)> {
        let gap = t.len() - t.trim_start().len();
        let u = t.trim_start();
        let head = ["abs", "@norm"].iter().find(|h| u.starts_with(&format!("{h}(")))?.len();
        let e = head + matching(&u[head..])?;
        Some((u[head + 1..e].trim().to_string(), gap + e + 1))
    };
    // |v| = 1
    let (v, end) = sized(cond)?;
    let v = name_of(&v)?;
    let one: String = cond[end..].chars().filter(|c| !c.is_whitespace()).collect();
    // |v| = r・|v| ≤ r
    let (upto, radius) = match one.strip_prefix("<=") { Some(r) => (true, r), None => (false, one.strip_prefix('=')?) };
    let radius = neat(&page.term(radius, &[]).ok()?);
    if upto && low || page.params.contains_key(&v) || !crate::complex_rows::number(&radius).is_some_and(|r| r.im == 0.0 && r.re > 0.0) {
        return None;
    }
    let (inside, end) = sized(body)?;
    let tail = body[end..].trim();
    if !(tail.is_empty() || valued && tail.starts_with(['=', '<', '>', '≠'])) {
        return None;
    }
    let m = applied(&inside, &v)?;
    let a = matrix(page, &m)?;
    // 向きは、写像の文字が複素数なら ℂⁿ から
    let complex = over.unwrap_or_else(|| differential(page, &m) == Some(true) || a.2.iter().any(|c| !c.is_real()));
    let mut big = most(&a, complex, low)?;
    let unit = radius.is_one();
    if !unit {
        big.size = neat(&mul(vec![big.size.clone(), radius.clone()]));
    }
    let (end, value) = if low { ("最小", "最小値") } else { ("最大", "最大値") };
    let mut told = Told::default();
    told.uses(names_in(page, &m));
    let (ways, tex) = big.ways()?;
    told.note(format!("{}{} の{end}の固有値の固有ベクトルが{end}になる向きで、{value}はその固有値の平方根{} {} です", if valued { format!("{end}になる向き: {v} = {ways}。") } else { String::new() }, if complex { "A*A" } else { "AᵀA" }, if unit { String::new() } else { format!("の {} 倍、", crate::complex_rows::words(&radius)) }, crate::complex_rows::words(&big.size)));
    if complex {
        told.note("向き v は、ℂⁿ の長さ 1 のベクトルから選びました");
    }
    if !valued {
        // 長さが 1 でない向き・A = 0 で |v| ≤ r のときは、ここでは言わない
        if !unit || upto && big.size.is_zero() {
            return None;
        }
        return Some((said(format!("{end}にする向き {v} = {ways}"), tex), told));
    }
    // 実行列の値だけの行は、文を変えない（単位円と像の楕円の図を選べる）。厳密な値は注に
    if tail.is_empty() && !complex && differential(page, &m).is_none() {
        return Some((line.to_string(), told));
    }
    // 厳密な最大値にしてから、今までの道へ（数値で探した最大値では、等号の真偽を言えない）
    let out = format!("{} {tail}", text(&big.size)).trim().to_string();
    Some((out, told))
}

pub(super) fn answer(page: &Page, line: &str) -> Option<(String, Told)> {
    if ["{argmax}", "{argmin}", "@max(", "@min(", "@sup(", "@inf("].iter().any(|h| line.trim_start().starts_with(h)) {
        return largest(page, line);
    }
    if line.contains("部分") && line.contains('は') {
        return subspace(page, line);
    }
    if line.trim_start().starts_with("@forall") {
        return closed(page, line);
    }
    // 微分のある行だけ（名前で書いた集合も）
    let d = |t: &str| t.contains("dF") || t.contains("@ker") || t.contains("@grad") || Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(x)) if x == "d" || x == "D") && matches!(s.tok(k + 1), Some(Tok::Var(_)))));
    let named = |t: &str| split(t, |c| matches!(c, '=' | '≠' | '⊂' | '⊆' | '⊊' | '⊃' | '⊇' | '⊋' | '⊄' | '⊈')).into_iter().filter_map(name_of).filter_map(|n| page.value(&n)).any(|v| d(&v));
    if !d(line) && !named(line) {
        return None;
    }
    if line.contains("@dim") {
        return dimension(page, line);
    }
    relation(page, line)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cxs(v: &[(i64, i64)]) -> Vec<Cx> {
        v.iter().map(|(a, b)| Cx { re: QRad::rational(Rat::from(*a)), im: QRad::rational(Rat::from(*b)) }).collect()
    }

    /// 行 (1, i) の大きさは、実の向きなら 1、複素の向きなら √2
    #[test]
    fn complex_directions_reach_further() {
        let a = (1, 2, cxs(&[(1, 0), (0, 1)]));
        assert_eq!(crate::complex_rows::words(&most(&a, true, false).unwrap().size), "√2");
        assert!(super::super::pieces::real_form(&spanned(vec![cxs(&[(1, 0), (0, 1)])]).unwrap()).is_some());
    }
}
