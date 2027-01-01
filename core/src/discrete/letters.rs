//! 決めていない文字の入った等式 $\sum_{k=a}^{b-1}\Delta f(k)=f(b)-f(a)$・$n^{\underline3}=n(n-1)(n-2)$・$D_qx^3=(1+q+q^2)x^2$ の行。
//!
//! 今までは「変数 a は使えません」の誤りだった行だけを受け、どの値でも成り立つかを答える:
//!
//! 1. 左辺と右辺を**別々に**式の値にする（片方をもう片方に書き直さない）。差が式の計算だけで 0 になれば「どの値でも成り立つ」
//! 2. そうでなければ、文字に数を入れて両辺を比べる。違う値が 1 つでもあれば、それを反例にして「偽」
//! 3. どちらでもなければ「調べた何個では成り立つ（すべてで成り立つかは決められません）」。数の近さだけで真とは言わない
//!
//! 番号の文字と、和・時間尺度の端の文字は整数として、小さい順に入れる（端は $a\le b$）。$q$ と階数は 0 と 1 の間の数、ほかは実数

use super::shown;
use crate::eval::{Params, Program};
use crate::exact::term::{neg, Term};
use crate::exact::zero_test::{self, Verdict};
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};

/// この機能の書き方の文（これが無い行は、読まずに返す）
const SIGNS: [&str; 17] = [
    "@findiff", "@backdiff", "@lap", "@grad", "@under", "@over", "@fracd", "@capd", "@fraci", "@qint", "@qnum", "@qbinom", "@tsint", "@class", "D_(", "D^(", "I^(",
];
/// Σ・Π の端が文字の行も（定義のままの $\sum(f(k+1)-f(k))$ を、短い記号と同じに答える）。条件で書いた $\sum_{1\le k\le n}$・… で書いた $1+2+\cdots+n$ も
const ALSO: [&str; 7] = ["@sum(", "@prod(", "@sumset(", "@prodset(", "({Delta})", "Ea", "…"];
/// 積分と微分の行 $\int_a^bx\,dx=\frac{b^2-a^2}2$・$\frac d{dx}x^n=nx^{n-1}$ は、決めていない文字が両辺にあるときだけ（片側だけの文字は、値を決める文字かもしれないので、スライダーの案内のまま）
/// 極限 $\lim_{x\to a}\frac{x^2-a^2}{x-a}=2a$ も
const CALCULUS: [&str; 4] = ["@int(", "@diff(", "@lim(", ")'="];

/// 決めていない値の名前に使うギリシャ文字（角の $\theta$ などは [`super::complex_letters`] に別にある）
pub(super) const GREEK: [&str; 11] = ["alpha", "beta", "gamma", "lambda", "xi", "eta", "zeta", "tau", "sigma", "kappa", "mu"];

const XYZT: [&str; 4] = ["x", "y", "z", "t"];

/// 記号で 0 と示せるか
pub(crate) fn vanishes(d: &Term, letters: &[String]) -> bool {
    if d.is_zero() || crate::exact::commands::expand(d).is_zero() {
        return true;
    }
    crate::exact::commands::expand(&crate::exact::finite_prod::common_gamma(d)).is_zero() || letters.iter().any(|v| zero_test::is_zero(d, v) == Verdict::Zero)
}

/// 行にこの機能だけの書き方があるか。Δ・∇・Σ・[ ] は、ほかの機能（ラプラシアン・未定乗数・格子の漸化式・類）も使う。
/// `D_(x)f`（偏微分・ブール微分）も、$q$ や階数が無ければ数えない
fn own_sign(s: &str) -> bool {
    let shared = |w: &str| matches!(w, "@lap" | "@grad" | "@sum(" | "@prod(" | "@sumset(" | "@prodset(" | "@class" | "D_(" | "…");
    let d = s.match_indices("D_(").any(|(i, w)| {
        let rest = &s[i + w.len()..];
        rest.starts_with(|c: char| c == 'q' || c.is_ascii_digit()) || rest.split_once(')').is_some_and(|(_, r)| r.trim_start().starts_with('^'))
    });
    d || SIGNS.iter().chain(&ALSO).any(|w| !shared(w) && s.contains(w))
}

/// Δ・∇・Σ・[ ] だけの行は、ほかの機能がどれも受けなかった後で見る（`views::SHAPES` の終わり）
pub(crate) fn late(row: &Row) -> Result<Shaped, String> {
    if let Some(shaped) = super::any_sequence::row(row).or_else(|| super::complex_points::row(row)) {
        return Ok(shaped);
    }
    if own_sign(row.source) { Ok(Shaped::No) } else { tried(row, false) }
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if let Some(shaped) = super::tail_words::row(row).or_else(|| super::congruence::row(row)).or_else(|| super::whole_sums::row(row)) {
        return Ok(shaped);
    }
    if let Some(scene) = super::scale::scene(row) {
        return scene.map(Shaped::Scene);
    }
    // [n]_q だけの行: 同値類の行でなく q 数（q という名前の関係を決めていれば、今までどおり）
    if let Some(rest) = s.strip_prefix("@class(") {
        if rest.contains(",q)") && !s.contains('=') && !crate::expand::is_set_name("q") && !super::taken("q") | row.params.contains_key("q") {
            return Ok(Shaped::Rewrite(format!("@qnum({rest}")));
        }
    }
    if let Some(kind) = antiderivative(row) {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    if own_sign(s) { tried(row, true) } else { Ok(Shaped::No) }
}

/// 不定積分の等式 $\int f\,dx=F+C$: 右辺を微分して、中身と比べる。左辺が範囲の無い積分 1 つの行だけ。
/// 保存した古い行の、文字の無い $\int2x\,dx=x^3$ は、今までどおり x の方程式
pub(crate) fn antiderivative(row: &Row) -> Option<String> {
    let s = row.source.trim_start();
    if !s.starts_with("@int(") || !s.contains('=') || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;".contains(c)) {
        return None;
    }
    // 決めていない関数 f(x) のある式は、f(x) を積 f·x と読まない道で（antiderivatives/formal.rs）
    if crate::antiderivatives::unknown_functions(s, row.params) {
        return None;
    }
    let chains = crate::parser::parse_system_with(s, &crate::expand::names()).ok()?;
    let ([chain], true) = (chains.as_slice(), chains.len() == 1) else { return None };
    let ([Expr::Binder { op, var, args, body }, right], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    // ∫2x dx = y は、右辺が座標のグラフ
    let graph = matches!(right, Expr::Var(n) if n != var && crate::equation::coord_index(n).is_some());
    if op != "int" || !args.is_empty() || graph || row.params.contains_key(var) {
        return None;
    }
    let slope = Expr::Binder { op: "diff".into(), var: var.clone(), args: Vec::new(), body: Box::new(right.clone()) };
    let unknown = |e: &Expr| {
        let mut names = Vec::new();
        e.collect_vars(&mut names);
        names.retain(|n| n != var && !row.params.contains_key(n) && !crate::expand::is_defined(n));
        names.sort();
        names.dedup();
        names
    };
    let (inside, outside) = (unknown(body), unknown(right));
    let coordinate = |n: &String| crate::equation::coord_index(n).is_some();
    if inside.iter().chain(&outside).any(|n| n.chars().count() > 1 && !n.is_ascii()) || (inside.is_empty() && outside.is_empty() && !row.settings.on("line", false)) {
        return None;
    }
    let constants: Vec<&String> = outside.iter().filter(|n| !inside.contains(n) && !coordinate(n)).collect();
    let mut free: Vec<String> = inside.iter().chain(&outside).cloned().chain([var.clone()]).collect();
    free.sort();
    free.dedup();
    let name = crate::expand::screen_name(var);
    let about = match constants.as_slice() {
        [] => "積分定数を除いて等しい".to_string(),
        list => format!("積分定数 {} は、どの定数でもよい", list.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")),
    };
    crate::views::note_sliders(row.source, row.params);
    if proved(body, &slope, &free, &[], row.params) {
        return Some(format!("成り立つ（真）。右辺を {name} で微分すると、被積分関数と同じ（{about}）"));
    }
    let mut good = 0;
    for k in 0..12 {
        let mut params = row.params.clone();
        params.extend(assignment(&free, &[], k).into_iter().map(|(n, v)| (n, num_complex::Complex64::new(v, 0.0))));
        let (Some(p), Some(q)) = (number(body, &params), number(&slope, &params)) else { continue };
        if (p.0 - q.0).abs() > if p.1 || q.1 { 1e-4 } else { 1e-8 } * p.0.abs().max(q.0.abs()).max(1.0) {
            let at = free.iter().filter(|n| !constants.contains(n)).map(|n| format!("{} = {}", crate::expand::screen_name(n), shown(params[n].re))).collect::<Vec<_>>().join("、");
            return Some(format!("成り立たない（偽）。右辺を {name} で微分しても、被積分関数になりません（{at} のとき、被積分関数 {}・右辺の微分 {}）", shown(p.0), shown(q.0)));
        }
        good += 1;
    }
    (good > 0).then(|| format!("調べた {good} 組の値では、右辺の微分が被積分関数と同じ（すべてで同じかは決められません）"))
}

/// 決めていない関数の呼び出し $f(k)$ を、数列の項 $f_k$ の書き方に。無ければ None
fn as_sequences(row: &Row) -> Option<String> {
    use crate::parser::Tok;
    let s = crate::generic::Scan::new(row.source).filter(|_| row.source.contains('='))?;
    let mut names = crate::antiderivatives::general_names(row.source);
    // φ(12)=4 は、オイラーの関数
    names.retain(|n| n != "phi");
    // f(a+b)=fa+fb のように、括弧の無い f もあれば数の文字
    names.retain(|n| !(0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n) && s.tok(s.after_primes(k)) != Some(&Tok::LParen)));
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if names.contains(n) && s.tok(k + 1) == Some(&Tok::LParen) && !row.params.contains_key(n) && !crate::expand::is_defined(n) {
            out += &s.chars(from, s.end(k));
            out.push('_');
            from = s.end(k);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 答えの文の、数列の書き方 $f_2=7$ を $f(2)=7$ に
fn as_calls(kind: &str, names: &[String]) -> String {
    names.iter().fold(kind.replace("どの数列", "どの関数"), |text, n| {
        let mut parts = text.split(&format!("{}_", crate::expand::screen_name(n))).map(String::from).collect::<Vec<_>>();
        for p in parts.iter_mut().skip(1) {
            let digits = p.chars().take_while(char::is_ascii_digit).count();
            *p = format!("({}){}", &p[..digits], &p[digits..]);
        }
        parts.join(&crate::expand::screen_name(n))
    })
}

/// $\nabla$・$\Delta$ のある行の、括弧を付けずに使った決めていない場の名前（番号の文字のある行は差分なので見ない）
fn unknown_fields(row: &Row) -> Option<String> {
    use crate::parser::Tok;
    if !["@grad", "@lap", "@div", "@rot"].iter().any(|w| row.source.contains(w)) {
        return None;
    }
    let s = crate::generic::Scan::new(row.source)?;
    let mut names = s.names();
    if names.iter().any(|n| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n")) {
        return None;
    }
    let fields = ["f", "g", "h", "F", "G", "phi", "varphi", "psi", "u", "v", "w"];
    names.retain(|n| fields.contains(&n.as_str()) && !row.params.contains_key(n) && !crate::expand::is_defined(n) && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n)));
    names.sort();
    names.dedup();
    (!names.is_empty()).then(|| names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・"))
}

/// 決めていない関数の案内
fn undefined(row: &Row) -> String {
    let names: Vec<String> = crate::antiderivatives::general_names(row.source).into_iter().filter(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n)).map(|n| crate::expand::screen_name(&n)).collect();
    format!("{0} が決まっていません。{1}(x) = … の行を足してください", names.join("・"), names.first().map_or("f", |n| n))
}

/// [`equation`] を試す。文字に数を入れて比べた後は、その文字を「使ったスライダー」に残さない（`Q(a) = e^{aB}` の a）
fn tried(row: &Row, own: bool) -> Result<Shaped, String> {
    let out = equation(row, own);
    crate::expand::keep_params(row.params);
    if let Ok(Shaped::Scene(_)) = &out {
        // 決めていない場 f の ∇f・Δf は 0 でない（f を数と読んだ答えを出さない）
        if let Some(names) = unknown_fields(row) {
            return Err(format!("{names} が決まっていません。{}(x, y) = … の行を足してください", names.split('・').next().unwrap_or("f")));
        }
        // 決めていない関数の値 f(k) は、番号ごとに別の値。積 f·k と読んだ答え（Σf(k)=f(1)n(n+1)/2 は真）を出さない
        if let Some(text) = as_sequences(row) {
            return match super::any_sequence::row(&Row { source: &text, ..*row }) {
                Some(Shaped::Scene(mut s)) => {
                    s.kind = as_calls(&s.kind, &crate::antiderivatives::general_names(row.source));
                    Ok(Shaped::Scene(s))
                }
                Some(shaped) => Ok(shaped),
                None => Err(undefined(row)),
            };
        }
        if let Some(name) = unreadable_name(row.source) {
            return Err(format!("{0} を決めた行 {0} = … を読めないので、この式が正しいかは決められません", crate::expand::screen_name(&name)));
        }
    }
    out
}

/// 文の中の、決めた行 `名前=右辺` が一覧にあるのに使えない名前（$p=1+2i+3j$ の $j$ が分からないときの $p$）。どんなものか分からないので、
/// 勝手に動く数の文字として真偽を言わない。右辺がまだ決めていない数の文字の式だけ（$p=mv$）なら、数の文字のまま
fn unreadable_name(source: &str) -> Option<String> {
    let names = crate::generic::Scan::new(source)?.names();
    let defs = crate::expand::current_defs();
    let lines = defs.views.lines();
    fn plain(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Var(_) | Expr::Const(_) => true,
            Expr::Neg(a) => plain(a),
            Expr::Bin(_, a, b) => plain(a) && plain(b),
            Expr::Call(_, v) => v.iter().all(plain),
            _ => false,
        }
    }
    names.into_iter().filter(|n| !crate::expand::is_defined(n)).find(|n| {
        let head = crate::views::written(n);
        lines.iter().filter(|l| l.trim() != source.trim()).filter_map(|l| l.split_once('=')).any(|(h, r)| {
            h.trim() == head && !crate::parser::parse_with(r, &crate::expand::names()).is_ok_and(|e| plain(&e) && !crate::parser::uses_i(&e))
        })
    })
}

fn equation(row: &Row, own: bool) -> Result<Shaped, String> {
    let s = row.source;
    // 番号の条件の中の ≤ は、関係の行の印に数えない
    let bare = outside_heads(s);
    // 円の上の複素積分 $\oint_{|z|=1}z^{m-n-1}dz=2\pi i\delta_{mn}$（ほかの範囲の積分は、今までの道）
    let circle = s.contains("@intset((");
    if !bare.contains('=') || bare.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;".contains(c)) {
        return Ok(Shaped::No);
    }
    let signed = own || SIGNS.iter().chain(&ALSO).any(|w| s.contains(w));
    let calculus = !signed && (circle || CALCULUS.iter().any(|w| s.contains(w)));
    // 広義積分 ∫_0^∞ e^(-st) dt = 1/s は、成り立つ範囲を言う道（`limits_state::row`）へ
    if calculus && s.contains('∞') && !(s.contains("@lim(") && !s.contains("@int(")) {
        return Ok(Shaped::No);
    }
    let named = !signed && !calculus;
    let Ok(chains) = crate::parser::parse_system_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    let mut chain = chain.clone();
    if circle {
        let Some(new) = super::circles::turned(&chain.exprs) else { return Ok(Shaped::No) };
        chain.exprs = new;
    }
    // ヤコビ行列式 $\det\begin{pmatrix}\partial x/\partial r&\cdots\end{pmatrix}=r$ は、値の式の等式
    let jacobian = calculus && !circle && s.contains("@det(⟦") && !s.contains("@int") && !s.contains("@lim");
    if jacobian {
        chain.exprs = chain.exprs.iter().map(|e| crate::views::coordinate_functions::opened(e).unwrap_or_else(|| e.clone())).collect();
    }
    // 角の文字のある偏微分の等式 $\frac\partial{\partial r}(r\cos\theta)=\cos\theta$ も
    let polar = calculus && !circle && s.contains("@diff(") && !s.contains("@int") && !s.contains("@lim") && super::complex_letters::polar_slopes(&chain.exprs);
    if (named || jacobian || polar) && chain.exprs.len() >= 2 && chain.rels.iter().all(|r| *r == Rel::Eq) && !chain.exprs.iter().any(|e| calls_sum(e) || uses_sequence(e)) {
        if let Some(shaped) = super::complex_letters::identity(row, &chain.exprs) {
            return Ok(shaped);
        }
    }
    if named && !s.contains('(') {
        return Ok(Shaped::No);
    }
    if chain.exprs.len() < 2 || chain.rels.iter().any(|r| *r != Rel::Eq) || is_head(&chain.exprs[0]) && !shifted_call(&chain.exprs[0]) {
        return Ok(Shaped::No);
    }
    // 漸化式で数列を決めている行 a_(n+2)-5a_(n+1)+6a_(n)=0・a_(n+1)/a_(n)=3 自身は、主張でない
    if let Some(r) = crate::expand::sequence_row(&chains) {
        if crate::expand::sequence_head(&r.lhs).is_some_and(|h| crate::expand::seq_def(&h.name).is_some() && crate::expand::sequence_twice(&h, &r.rhs).is_none()) {
            return Ok(Shaped::No);
        }
    }
    // 記号の無い行は、Σ・Π で決めた関数を呼ぶもの（$S(n+1)-S(n)=n+1$）と、決めてある数列の項の等式（$S_{n+1}-S_n=n+1$）だけ
    if named && !chain.exprs.iter().any(|e| calls_sum(e) || uses_sequence(e)) {
        return Ok(along_parameter(&chain.exprs, row.params));
    }
    // 決めていない文字
    let mut names = Vec::new();
    chain.exprs.iter().for_each(|e| e.collect_vars(&mut names));
    // 番号の条件で書いた Σ・Π の番号は、動く文字
    let bound: Vec<String> = chain.exprs.iter().flat_map(super::moving::letters).collect();
    names.retain(|n| !bound.contains(n));
    names.sort();
    names.dedup();
    let known = |n: &String| row.params.contains_key(n) || crate::expand::is_defined(n);
    let free: Vec<String> = names.into_iter().filter(|n| !known(n) && !n.contains('′')).collect();
    // 次元を 4 以上にしていれば w も座標: ∏(x² + y² + z² + w² − k/100) = 0 は、どの w でも成り立つかでなく、4 次元の図形の式
    let coordinate = |n: &str| XYZT.contains(&n) || crate::equation::coord_index(n).is_some_and(|k| k < row.space.dims);
    let letters: Vec<String> = free.iter().filter(|n| !coordinate(n)).cloned().collect();
    // 1 文字の名前だけ（関数の名前 u・v や、決め忘れた長い名前は、今までの誤りの案内へ）
    // f^Δ(t) = 2t + 1 の t（𝕋 の点の文字）も、決めていない文字に数える
    let scale = s.contains("({Delta})") || s.contains("^(@lap)");
    // 微積分の等式 $\frac d{dt}\int_0^{e^t}x\,dx=e^{2t}$・$\lim_{s\to t}\frac{|s^3-t^3|}{|s-t|}=3t^2$ の t も（描く座標が無いので、どの t でも成り立つかの文）
    let moving = calculus && !circle && free.len() == 1 && free[0] == "t";
    let mut alone = moving || scale && !free.is_empty() && free.iter().all(|n| n == "t");
    // 座標の文字だけの等式（I^{1/2}I^{1/2}f(x) = x³/3）は、どの x でも成り立つときだけ答える。ほかは、今までどおり x の方程式
    if letters.is_empty() && !alone && own && matches!(free.as_slice(), [x] if x == "x" || x == "t") {
        if chain.exprs.windows(2).all(|p| proved(&p[0], &p[1], &free, &[], row.params)) {
            return Ok(Shaped::Scene(Scene::new(format!("成り立つ（真）。両辺が決まるどの {} でも（両辺を別々に計算した式が同じ）", free[0]))));
        }
        // t は図の座標でないので、方程式の図にならない。数を入れて、違えば偽
        if free[0] == "x" {
            return Ok(Shaped::No);
        }
        alone = true;
    }
    // 座標の x だけの $\sum_{n\ge0}\binom{2n}nx^n=\frac1{\sqrt{1-4x}}$・$\prod(1-\frac{x^2}{k^2\pi^2})=\frac{\sin x}x$ も、恒等式なら答える（ほかは、今までどおり x の方程式）
    if letters.is_empty() && !alone && signed && ["∞", "@sumset(", "@prodset("].iter().any(|w| s.contains(w)) && matches!(free.as_slice(), [x] if x == "x" || x == "t") {
        if let Some(kind) = ranged(&chain.exprs, &free, &[], row.params) {
            return Ok(Shaped::Scene(Scene::new(kind)));
        }
    }
    // 記号のある行の t だけの等式 $\sum_{i=0}^3\binom3it^i(1-t)^{3-i}=1$ も（t が図の座標でないとき）
    if letters.is_empty() && !alone && signed && !row.params.contains_key("t") && matches!(free.as_slice(), [t] if t == "t") && crate::equation::coord_index("t").is_none_or(|k| k >= row.space.dims) {
        alone = true;
    }
    let letters = if alone { free.clone() } else { letters };
    if let Some(kind) = super::kronecker::answer(&chain.exprs, &free, row.params) {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    // 名前から整数と読んだ文字
    let mut numbers: Vec<String> = Vec::new();
    let short = |n: &String| n.chars().count() == 1 || GREEK.contains(&n.as_str()) || n == "nu";
    if letters.is_empty() || !letters.iter().all(|n| short(n) && !matches!(n.as_str(), "u" | "v" | "D" | "I" | "E")) {
        return Ok(Shaped::No);
    }
    // ζ(s)=Σ1/n^s は、文字 ζ と s の積でなく、関数 ζ を決める行
    let head = |n: &String| GREEK.contains(&n.as_str()) && s.split_once('=').is_some_and(|(l, _)| {
        let l: String = l.chars().filter(|c| !c.is_whitespace() && !matches!(c, '{' | '}')).collect();
        l.strip_prefix(n.as_str()).and_then(|r| r.strip_prefix('(')).and_then(|r| r.strip_suffix(')')).is_some_and(|a| letters.iter().any(|m| m == a))
    });
    if letters.iter().any(head) {
        return Ok(Shaped::No);
    }
    // 次元が 3 のままの ∏(x² + y² + z² + w² − k) = 0: 文字が座標の名前だけで、数を入れると違う等式は、恒等式の「偽」でなく、
    // 図形の式と読んで「次元を 4 にする」の案内へ（文字のまま展開すると、因数の数の指数で時間がかかる）
    let figure = !own && free.iter().filter(|n| matches!(n.as_str(), "x" | "y" | "z")).count() >= 2 && letters.iter().all(|n| crate::equation::coord_index(n).is_some());
    if figure && (0..2).any(|k| differs_at(&chain.exprs, &free, k, row.params)) {
        return Ok(Shaped::No);
    }
    if calculus {
        // 決めていない関数 f(x) は、文字 f と x の積でない（「f の定義を追加」の案内へ）
        let called = |n: &String| matches!(n.as_str(), "f" | "g" | "h" | "F" | "G" | "H") && s.replace(' ', "").contains(&format!("{n}("));
        if letters.iter().any(called) {
            return Ok(Shaped::No);
        }
        // t で微分した式は、片側だけに t があっても、t の方程式でなく、どの t でも成り立つかの文
        let slope = moving && chain.exprs.iter().any(|e| differentiates(e, "t"));
        let both = |n: &String| slope || chain.exprs.iter().all(|e| e.uses_var(n));
        // 未知の関数の微分 dy/dx は、微分方程式
        let unknown = |e: &Expr| {
            let found = std::cell::Cell::new(false);
            let _ = e.rewrite(&|x| {
                found.set(found.get() || matches!(x, Expr::Prime { .. }) || matches!(x, Expr::Binder { op, var, body, .. } if op == "diff" && matches!(&**body, Expr::Var(n) if n != var)));
                None
            });
            found.get()
        };
        if chain.exprs.iter().any(unknown) {
            return Ok(Shaped::No);
        }
        if let Some(kind) = exception(&chain.exprs, &letters, &free, &[], row.params) {
            return Ok(Shaped::Scene(Scene::new(kind)));
        }
        // $\int_0^{2\pi}\sin mx\cos nx\,dx=0$ の m・n は、整数の名前（実数では成り立たない）
        numbers = letters.iter().filter(|n| (matches!(n.as_str(), "j" | "k" | "l" | "m" | "n") || crate::textbook::letter_conditions::whole(n)) && !chain.exprs.iter().any(|e| differentiates(e, n))).cloned().collect();
        let all = |whole: &[String]| chain.exprs.windows(2).all(|p| proved(&p[0], &p[1], &free, whole, row.params) || !whole.is_empty() && proved_by_primitives(&p[0], &p[1], &free, whole, row.params));
        if letters.iter().all(both) || numbers.is_empty() || all(&[]) || !all(&numbers) {
            numbers.clear();
        } else if let Some(kind) = exception(&chain.exprs, &letters, &free, &numbers, row.params) {
            return Ok(Shaped::Scene(Scene::new(kind)));
        }
        // 片側だけの文字: どの値でも成り立つと示せる $\lim_{n\to\infty}\frac{a^n}{n!}=0$ だけ（円の半径と中心は、反例も言う）
        if !circle && !letters.iter().all(both) && !all(&numbers) {
            return Ok(Shaped::No);
        }
    }
    let mut ends = Vec::new();
    let mut whole = integers(&chain.exprs, &letters, &mut ends);
    // その文字で微分しているなら、整数だけを動く番号でなく実数（d/dk sin πk = π(−1)^k は、実数の k では偽）
    whole.retain(|n| !chain.exprs.iter().any(|e| differentiates(e, n)));
    numbers.retain(|n| !whole.contains(n));
    whole.append(&mut numbers);
    if scale && free.iter().any(|n| n == "t") {
        whole.push("t".into());
    }
    if !row.draw && own {
        return Ok(Shaped::Scene(Scene::new("文字の等式")));
    }

    let limited = crate::textbook::letter_conditions::about(&free);
    let mut undecided = false;
    let mut tried = 0;
    let mut kind = String::new();
    for pair in chain.exprs.windows(2) {
        let counted = || {
            let (a, b) = (super::complex_letters::constant_sums(&pair[0]), super::complex_letters::constant_sums(&pair[1]));
            (a != pair[0] || b != pair[1]) && proved(&a, &b, &free, &whole, row.params)
        };
        if proved(&pair[0], &pair[1], &free, &whole, row.params) || counted() || calculus && proved_by_primitives(&pair[0], &pair[1], &free, &whole, row.params) {
            continue;
        }
        undecided = true;
        let mut good = 0;
        let started = crate::timing::now_ms();
        let chosen = limited.then(|| crate::textbook::letter_conditions::points(&free, &whole, &[], row.params, 12));
        for k in 0..13 {
            // 遅い級数（ζ(s)）で、画面を止めない
            if good > 0 && crate::timing::now_ms() - started > 1500.0 {
                break;
            }
            // 最後に、下の端が 0 の和の端の場合 n = 0（$\sum_{k=0}^n(-1)^k\binom nk=0$ は、n = 0 だけ違う）
            let corner = k == 12;
            if corner && (ends.is_empty() || whole.is_empty()) {
                break;
            }
            let usual = match &chosen {
                Some(c) if !corner => match c.get(k) {
                    Some(at) => at.clone(),
                    None => continue,
                },
                _ => assignment(&free, &whole, k % 12),
            };
            let at: Vec<(String, f64)> = usual.into_iter().map(|(n, v)| if corner && whole.contains(&n) { (n, 0.0) } else { (n, v) }).collect();
            let mut params = row.params.clone();
            params.extend(at.iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(*v, 0.0))));
            if limited && !crate::textbook::letter_conditions::allows(&params) {
                continue;
            }
            // 端の順が逆の和（Σ_{k=5}^{2}）になる値は試さない
            if !ends.iter().all(|(lo, hi)| number(lo, &params).zip(number(hi, &params)).is_none_or(|(l, h)| l.0 <= h.0 + if corner { 0.0 } else { 1.0 })) {
                continue;
            }
            let (Some(p), Some(q)) = (value(&pair[0], &params), value(&pair[1], &params)) else { continue };
            if super::stray::differ(p, q) {
                let when = at.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), shown(*v))).collect::<Vec<_>>().join("、");
                let rest = if corner { format!("（ほかに調べた {good} 組の値では成り立つ）") } else { String::new() };
                kind = format!("成り立たない（偽）。反例: {when} のとき、{}{rest}", super::stray::both(p.0, q.0));
                break;
            }
            good += 1;
        }
        tried = good;
        if !kind.is_empty() || good == 0 {
            break;
        }
    }
    // 値を 1 つも計算できない ∇f = λ∇g などは、何が足りないかを言う今までの案内へ
    if !own && kind.is_empty() && undecided && tried == 0 {
        return Ok(Shaped::No);
    }
    // とびとびの番号でだけ違う等式 $\int_0^{2\pi}\cos((n-3)x)\,dx=0$
    let mut unseen = "";
    if calculus && kind.is_empty() && !undecided {
        for pair in chain.exprs.windows(2) {
            let (found, all, timely) = super::stray::find([&pair[0], &pair[1]], &free, &whole, row.params);
            if let Some(s) = found {
                kind = format!("いつでも成り立つ式ではありません（偽）。例外: {}（{}）。例外でない値では、文字のまま計算した両辺の式が同じ", s.when(), s.values());
                break;
            }
            if !timely {
                kind = "ほとんどの番号では成り立つ（文字のまま計算した両辺の式が同じ）。とびとびの番号の例外を時間の中に調べ終わらなかったので、どの番号でも成り立つかは決められません".into();
                break;
            }
            if !all {
                unseen = "。とびとびの番号の例外は、全部は調べていません";
            }
        }
    }
    // 二項係数の和などは、番号の漸化式で（反例の無かった式だけ）
    let mut climbed = None;
    if undecided && kind.is_empty() && tried > 0 && !whole.is_empty() {
        // Σcos kx・∏cos(x/2^k)（上の端は下の端以上で、両辺が決まる所で）。漸化式を探す道より、ずっと軽い
        let climbs = chain.exprs.windows(2).all(|p| proved(&p[0], &p[1], &free, &whole, row.params) || crate::judge::climbing::proved(&p[0], &p[1], &free, &whole, &|_| true, row.params));
        climbed = climbs.then_some(true).or_else(|| by_recurrence(&chain.exprs, &free, &whole, row.params)).or_else(|| from_the_first(&chain.exprs, &free, &whole, row.params).then_some(true));
        undecided = climbed.is_none();
    }
    // 約数の和・乗法的関数は、素数べきでの値で
    if undecided && kind.is_empty() && tried > 0 && whole.len() == free.len() && chain.exprs.windows(2).all(|p| crate::judge::arithmetic::same(&p[0], &p[1], &free, false, row.params)) {
        let names = free.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        kind = format!("成り立つ（真）。どの正の整数 {names} でも（{}）", crate::judge::PRIME_POWERS);
    }
    // 積分で決めた数列 I_n の、部分積分の漸化式（by_parts.rs）
    if let ([n], [l, r]) = (free.as_slice(), chain.exprs.as_slice()) {
        if undecided && kind.is_empty() && tried > 0 && super::by_parts::holds(l, r, n, row.params) {
            kind = format!("成り立つ（真）。両辺の番号の積分が決まるどの整数 {} でも（部分積分で確かめました）", crate::expand::screen_name(n));
        }
    }
    let list = |v: Vec<String>| v.join("、");
    let title = |n: &&String| crate::expand::screen_name(n).to_string();
    if kind.is_empty() {
        let ints: Vec<String> = whole.iter().collect::<Vec<_>>().iter().map(title).collect();
        let reals: Vec<String> = free.iter().filter(|n| !whole.contains(n)).collect::<Vec<_>>().iter().map(title).collect();
        kind = if undecided && tried == 0 {
            "真か偽か、この方法では決められません".into()
        } else if undecided {
            format!("調べた {tried} 組の値では成り立つ（すべてで成り立つかは決められません）")
        } else {
            let mut about = Vec::new();
            if scale && whole.iter().any(|n| n == "t") {
                about.push("𝕋 の点 t".to_string());
            }
            let ints: Vec<String> = ints.into_iter().filter(|n| !(scale && n == "t")).collect();
            if !ints.is_empty() {
                about.push(format!("整数 {}", list(ints)));
            }
            if !reals.is_empty() {
                about.push(list(reals));
            }
            let order = if ends.is_empty() { "" } else { "。和・積分の下の端 ≦ 上の端のとき" };
            let how = match climbed {
                Some(true) => "和の漸化式を見つけて、初めの番号と次の番号で確かめた",
                Some(false) => "和の漸化式を見つけて、初めの番号と次の番号で確かめた。階乗の中が 0 以上になる範囲で",
                None => "両辺を別々に計算した式が同じ",
            };
            if let Some(k) = super::complex_letters::by_matrices(row.source, &chain.exprs, &free, row.params) {
                return Ok(Shaped::Scene(Scene::new(k)));
            }
            super::complex_letters::as_numbers(&free);
            format!("成り立つ（真）。両辺が決まるどの {} でも（{how}{order}{unseen}）", about.join("、"))
        };
    }
    if limited {
        kind += crate::textbook::letter_conditions::SAID;
    }
    Ok(Shaped::Scene(Scene::new(kind)))
}

/// 終わりの無い和・積と極限の等式で、数を入れて調べただけの行の、文字の範囲（収束する範囲・正の数）を補った答え。
/// ほかの道（[`crate::limits_state`]）が範囲を言えなかった後に使う
pub(crate) fn ranged_row(source: &str, params: &Params) -> Option<String> {
    let bare = outside_heads(source);
    if !["∞", "@lim(", "@sumset(", "@prodset("].iter().any(|w| source.contains(w)) || !bare.contains('=') || bare.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;".contains(c)) {
        return None;
    }
    let chains = crate::parser::parse_system_with(source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    if chain.exprs.len() < 2 || chain.rels.iter().any(|r| *r != Rel::Eq) {
        return None;
    }
    let mut free = Vec::new();
    chain.exprs.iter().for_each(|e| e.collect_vars(&mut free));
    let bound: Vec<String> = chain.exprs.iter().flat_map(super::moving::letters).collect();
    free.retain(|n| !bound.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
    free.sort();
    free.dedup();
    if free.is_empty() || !free.iter().all(|n| n.chars().count() == 1 || GREEK.contains(&n.as_str())) {
        return None;
    }
    let letters: Vec<String> = free.iter().filter(|n| crate::equation::coord_index(n).is_none()).cloned().collect();
    let whole = integers(&chain.exprs, &letters, &mut Vec::new());
    ranged(&chain.exprs, &free, &whole, params)
}

/// 範囲を補って示せた等式の答え
fn ranged(sides: &[Expr], free: &[String], whole: &[String], params: &Params) -> Option<String> {
    let when = crate::expand::isolated(|| crate::judge::within_ranges(sides, free, whole, params))?;
    Some(format!("成り立つ（真）。どの {when} でも（文字を残した閉じた形が、両辺で同じ）"))
}

/// どの 2 つの辺も、和の漸化式で等しいと示せるか。階乗の中の正負が番号の範囲から言えたかも返す
fn by_recurrence(sides: &[Expr], free: &[String], whole: &[String], params: &Params) -> Option<bool> {
    use crate::parser::{Formula, SetE};
    let sure = |need: Formula| {
        let all = whole.iter().fold(need, |f, n| Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(SetE::Numbers('ℤ'))), body: Box::new(f) });
        crate::judge::holds(&all, params) == Some(true)
    };
    let mut clear = true;
    for pair in sides.windows(2) {
        if proved(&pair[0], &pair[1], free, whole, params) {
            continue;
        }
        clear &= crate::judge::creative::proved(&pair[0], &pair[1], free, whole, false, &sure, params)?.needs.is_empty();
    }
    Some(clear)
}

/// 和の上の端が番号 n そのもので、下の端が数 a のとき: n = a は直に、その先は「どの番号でも」の文で
/// （$\sum_{k=0}^nk\binom nkp^k(1-p)^{n-k}=np$ は、漸化式の比 $\frac{n+1}n$ が n = 0 では使えない）
fn from_the_first(sides: &[Expr], free: &[String], whole: &[String], params: &Params) -> bool {
    use crate::parser::{Formula, Rel, SetE};
    let [n] = whole else { return false };
    let first = std::cell::Cell::new(None::<f64>);
    let same = std::cell::Cell::new(true);
    for e in sides {
        let _ = e.rewrite(&|x| {
            if let Expr::Binder { op, args, .. } = x {
                match args.as_slice() {
                    [Expr::Num(a), Expr::Var(v)] if matches!(op.as_str(), "sum" | "prod") && v == n && first.get().is_none_or(|b| b == *a) => first.set(Some(*a)),
                    _ => same.set(false),
                }
            }
            None
        });
    }
    let Some(a) = first.get().filter(|a| same.get() && a.fract() == 0.0 && a.abs() < 1e6) else { return false };
    let reals: Vec<String> = free.iter().filter(|v| *v != n).cloned().collect();
    // 下の端だけの和は、その 1 項
    let one = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 => Some(body.substitute(&|v| (v == var).then_some(Expr::Num(a)))),
            _ => None,
        })
    };
    let at = |e: &Expr| one(e).substitute(&|v| (v == n).then_some(Expr::Num(a)));
    if !sides.windows(2).all(|p| proved(&at(&p[0]), &at(&p[1]), &reals, &[], params)) {
        return false;
    }
    let equal = Formula::Chain(crate::parser::Chain { exprs: sides.to_vec(), rels: vec![Rel::Eq; sides.len() - 1], pos: vec![0; sides.len()] });
    let quant = |v: &String, range, body| Formula::Quant { exists: false, var: v.clone(), range: Some(Box::new(range)), body: Box::new(body) };
    let body = reals.iter().rev().fold(equal, |f, v| quant(v, SetE::Numbers('ℝ'), f));
    let later = SetE::Interval { lo: Expr::Num(a + 1.0), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
    let all = quant(n, SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(later)), body);
    crate::expand::isolated(|| crate::judge::truth(&all, params)) == Some(true)
}

/// 数を入れる文字 $t$ で微分している式 $\frac d{dt}\lvert\gamma(t)\rvert^2$ は、微分してから数を入れる形 `@at(式, t, 数)` に
/// （数を先に入れると、定数の微分で 0 になり、正しい等式を偽と言う）。そういう文字が無ければ None
fn after_differentiating(e: &Expr, params: &Params) -> Option<Expr> {
    let found = std::cell::RefCell::new(Vec::<String>::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Binder { op, var, .. } = x {
            let mut found = found.borrow_mut();
            if op == "diff" && params.contains_key(var) && !found.contains(var) {
                found.push(var.clone());
            }
        }
        None
    });
    let found = found.into_inner();
    let point = found.iter().flat_map(|v| [Expr::Var(v.clone()), Expr::Num(params[v].re)]);
    (!found.is_empty()).then(|| Expr::Op { op: "at".into(), args: std::iter::once(e.clone()).chain(point).collect() })
}

/// 文字 `v` での微分が入っているか
pub(super) fn differentiates(e: &Expr, v: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, var, .. } if op == "diff" && var == v) || matches!(x, Expr::Apply { primes: 1.., args, .. } if args.iter().any(|a| a.uses_var(v))));
        None
    });
    found.get()
}

/// 文字に `k` 番目の数の組を入れると、隣り合う辺のどれかの値が違うか
fn differs_at(sides: &[Expr], free: &[String], k: usize, params: &Params) -> bool {
    let mut at = params.clone();
    at.extend(assignment(free, &[], k).into_iter().map(|(n, v)| (n, num_complex::Complex64::new(v, 0.0))));
    sides.windows(2).any(|p| value(&p[0], &at).zip(value(&p[1], &at)).is_some_and(|(p, q)| super::stray::differ(p, q)))
}

/// 1 段の漸化式 $a_{n+1}=f(n,a_n)$ の一般項 $a_n=g(n)$ を、数学的帰納法で: 初項が同じで、$f(n,g(n))=g(n+1)$ が式のまま示せて、
/// 途中の式にどの番号でも値がある（$a_{n+1}=\frac{a_n}{a_n+1}$ の $\frac1n$）
fn by_step(head: &crate::expand::SequenceHead, var: &str, shift: i64, rhs: &Expr, params: &Params) -> bool {
    const AT: &str = "k";
    let name = head.name.as_str();
    let steps = || -> Option<bool> {
        let defs = crate::expand::current_defs();
        let (n, s, rule) = defs.seq(name)?.plain_step()?;
        let first = crate::expand::sequence_start(head, params);
        let shifted = |k: Expr, by: i64| match by {
            0 => k,
            by if by < 0 => Expr::Bin(BinOp::Sub, Box::new(k), Box::new(Expr::Num(-by as f64))),
            by => Expr::Bin(BinOp::Add, Box::new(k), Box::new(Expr::Num(by as f64))),
        };
        // k 番の項の式
        let general = |k: Expr| rhs.substitute(&|v| (v == var).then(|| shifted(k.clone(), -shift)));
        if rhs.uses_var(AT) && var != AT || rule.uses_var(AT) && n != AT {
            return None;
        }
        // 規則は、1 つ前の項 a_(n+s−1) だけを使う。k = n+s−1
        let before = crate::exact::commands::expand(&index_term(&shifted(Expr::Var(n.into()), s - 1))?);
        let odd = std::cell::Cell::new(false);
        let step = rule.rewrite(&|x| {
            let Expr::Index { name: a, index } = x else { return None };
            if a == name && index_term(index).map(|t| crate::exact::commands::expand(&t)).as_ref() == Some(&before) {
                return Some(Expr::Var("#before".into()));
            }
            odd.set(true);
            None
        });
        if odd.get() {
            return None;
        }
        let k = Expr::Var(AT.into());
        let step = step.substitute(&|v| (v == n).then(|| shifted(k.clone(), 1 - s))).substitute(&|v| (v == "#before").then(|| general(k.clone())));
        let (now, next) = (general(k.clone()), general(shifted(k.clone(), 1)));
        let letters = [AT.to_string()];
        let start = Expr::Index { name: name.into(), index: Box::new(Expr::Num(first as f64)) };
        Some(
            crate::claim::sign_of_difference(&start, &general(Expr::Num(first as f64)), params) == Some(std::cmp::Ordering::Equal)
                && crate::limits_state::exceptions::defined_from(&now, AT, first, params)
                && crate::limits_state::exceptions::defined_from(&step, AT, first, params)
                && proved(&step, &next, &letters, &letters, params),
        )
    };
    crate::expand::isolated(steps) == Some(true)
}

/// 番号の式の項
fn index_term(e: &Expr) -> Option<Term> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    crate::exact::convert::Converter::new(&crate::expand::current_defs(), &Params::new()).with_letters(&names, &names, e).ok()
}

/// 前の行で決めた数列をもう一度書いた行（[`sequence_again`]）の点: この行の右辺の値。漸化式の行は、初めの項を足す
pub(crate) fn written_again(head: &crate::expand::SequenceHead, rhs: &Expr, first: i64, from: i64, to: i64, params: &Params) -> Option<Vec<(i64, num_complex::Complex64)>> {
    let (var, shift) = crate::expand::sequence_twice(head, rhs).filter(|_| head.is_term())?;
    let real = |v: f64| num_complex::Complex64::new(v, 0.0);
    let start = if uses_term(rhs, &head.name) { first + shift.max(0) } else { first };
    let mut out: Vec<_> = if from < start { crate::expand::real_terms(&head.name, from, (start - from).min(to - from + 1), params).into_iter().map(|(k, v)| (k, real(v))).collect() } else { Vec::new() };
    let mut at = params.clone();
    for k in from.max(start)..=to.min(from.saturating_add(crate::expand::MAX_TERMS as i64)) {
        at.insert(var.clone(), real((k - shift) as f64));
        out.extend(number(rhs, &at).map(|v| (k, real(v.0))));
    }
    (!out.is_empty()).then_some(out)
}

/// 式に数列 `name` の項があるか
fn uses_term(e: &Expr, name: &str) -> bool {
    let own = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        own.set(own.get() || matches!(x, Expr::Index { name: n, .. } if n == name));
        None
    });
    own.get()
}

/// 前の行で決めた数列をもう一度書いた行 $S_n=\frac{n(n+1)}2$（前は $S_n=\sum_{k=1}^nk$）が、同じ数列か。はじめて決める行は None
pub(crate) fn sequence_again(head: &crate::expand::SequenceHead, lhs: &Expr, rhs: &Expr, first: i64, params: &Params) -> Option<String> {
    let (var, shift) = crate::expand::sequence_twice(head, rhs)?;
    let shown_name = format!("{}_n", crate::expand::screen_name(&head.name));
    let letters = [var.clone()];
    let term = head.is_term();
    if proved(lhs, rhs, &letters, &letters, params) {
        return Some(if term { format!("ほかの行の {shown_name} と、どの番号でも同じ（真）") } else { format!("前の行の {shown_name} で、どの番号でも成り立つ（真）") });
    }
    if !term {
        let mut good = 0;
        for k in first..first + 30 {
            let mut at = params.clone();
            at.insert(var.clone(), num_complex::Complex64::new(k as f64, 0.0));
            let (Some(p), Some(q)) = (number(lhs, &at), number(rhs, &at)) else { continue };
            if (p.0 - q.0).abs() > if p.1 || q.1 { 1e-4 } else { 1e-8 } * p.0.abs().max(q.0.abs()).max(1.0) {
                return Some(format!("前の行の {shown_name} では成り立たない（偽）（{} = {k} のとき、左辺 {}・右辺 {}）。ほかの行の {shown_name} には、前の行を使います", crate::expand::screen_name(&var), shown(p.0), shown(q.0)));
            }
            good += 1;
        }
        return (good > 0).then(|| format!("前の行の {shown_name} で、調べた {good} 個の番号では成り立つ（すべてで成り立つかは決められません）"));
    }
    // 漸化式 $B_{n+1}=\sum_{k=0}^n\binom nkB_k$ の $n$ は、初項の番号から（$n=-1$ の空の和 0 を $B_0$ と比べない）
    let start = if uses_term(rhs, &head.name) { first + shift.max(0) } else { first };
    let mut good = 0;
    for (k, v) in crate::expand::real_terms(&head.name, first, 30, params).into_iter().filter(|t| t.0 >= start) {
        let mut at = params.clone();
        at.insert(var.clone(), num_complex::Complex64::new((k - shift) as f64, 0.0));
        let Some((own, rough)) = number(rhs, &at) else { continue };
        if (own - v).abs() > if rough { 1e-4 } else { 1e-8 } * own.abs().max(v.abs()).max(1.0) {
            return Some(format!("前の行の {shown_name} とは違う数列です（{k} 番は、前の行 {}・この行 {}）。ほかの行の {shown_name} には、前の行を使います", shown(v), shown(own)));
        }
        good += 1;
    }
    // 線形の漸化式の一般項などは、どの番号でも同じと示す
    let all = || {
        use crate::parser::{Chain, Formula, Rel, SetE};
        let from = crate::expand::real_terms(&head.name, first, 1, params).first().map(|t| t.0.max(start))? - shift;
        let end = |k: f64| if k < 0.0 { Expr::Neg(Box::new(Expr::Num(-k))) } else { Expr::Num(k) };
        let range = SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(SetE::Interval { lo: end(from as f64), hi: crate::parser::parse("∞").ok()?, lo_open: false, hi_open: true }));
        let index = if shift == 0 { Expr::Var(var.clone()) } else { crate::parser::parse(&format!("{var}+({shift})")).ok()? };
        let same = Formula::Chain(Chain { exprs: vec![Expr::Index { name: head.name.clone(), index: Box::new(index) }, rhs.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
        let all = Formula::Quant { exists: false, var: var.clone(), range: Some(Box::new(range)), body: Box::new(same) };
        crate::expand::isolated(|| crate::judge::sequence_claim(&all, params)).filter(|t| *t)
    };
    // カタラン数・撹乱順列の数などの、2 つの決め方
    let counted = || {
        let defs = crate::expand::current_defs();
        let (n, shift, body) = defs.seq(&head.name)?.first_rule()?;
        let index = |n: &str, d: i64| if d == 0 { Expr::Var(n.into()) } else { crate::parser::parse(&format!("{n}+({d})")).unwrap_or(Expr::Var(n.into())) };
        let left = Expr::Index { name: head.name.clone(), index: Box::new(index(n, shift)) };
        crate::textbook::number_names::same_numbers(&head.name, (&left, body, n), (lhs, rhs, &var)).then_some(())
    };
    if good > 0 && (counted().is_some() || all().is_some() || by_step(head, &var, shift, rhs, params) || shift == 0 && super::by_parts::holds(&Expr::Index { name: head.name.clone(), index: Box::new(Expr::Var(var.clone())) }, rhs, &var, params)) {
        return Some(format!("ほかの行の {shown_name} と、どの番号でも同じ（真）"));
    }
    (good > 0).then(|| format!("ほかの行の {shown_name} と、調べた {good} 個の項では同じ（すべてで同じかは決められません）"))
}

/// 媒介変数 t だけの等式 $|\vec r'(t)|=1$ が、どの t でも成り立つと示せるとき（示せない行は、今までの案内のまま）
fn along_parameter(sides: &[Expr], params: &Params) -> Shaped {
    let mut names = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut names));
    let moving: Vec<String> = sides.iter().flat_map(super::moving::letters).collect();
    names.retain(|n| !moving.contains(n) && !params.contains_key(n) && !crate::expand::is_defined(n));
    let free = ["t".to_string()];
    if names.is_empty() || names.iter().any(|n| n != "t") || !sides.windows(2).all(|p| proved(&p[0], &p[1], &free, &[], params)) {
        return Shaped::No;
    }
    Shaped::Scene(Scene::new("成り立つ（真）。両辺が決まるどの t でも（両辺を別々に計算した式が同じ）"))
}

/// 文字のまま計算した式は両辺で同じでも、文字が 0・1・−1 のときだけ違う等式（$\lim_{n\to\infty}\sqrt[n]a=1$ の a = 0）の答え
fn exception(sides: &[Expr], letters: &[String], free: &[String], whole: &[String], params: &Params) -> Option<String> {
    let [a, b] = sides else { return None };
    if whole.is_empty() && !proved(a, b, free, whole, params) {
        return None;
    }
    let limited = crate::textbook::letter_conditions::about(free);
    let mut found = Vec::new();
    // 試す文字の値。ほかの整数の文字は、互いに違う 3, 5, 7, …
    let mut test = |set: &[(&String, f64)], title: String| {
        let at = |n: &String, v: f64| set.iter().find(|s| s.0 == n).map(|s| s.1).or_else(|| whole.iter().position(|w| w == n).map(|k| 3.0 + 2.0 * k as f64)).unwrap_or(v);
        let mut p = params.clone();
        p.extend(assignment(free, whole, 0).into_iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(at(&n, v), 0.0))));
        // 上の行の条件に合わない値は、例外と言わない
        if limited && !crate::textbook::letter_conditions::allows(&p) {
            let set: Vec<(&String, f64)> = set.to_vec();
            let Some(at) = crate::textbook::letter_conditions::points(free, whole, &set, params, 1).pop() else { return };
            p.extend(at.into_iter().map(|(n, v)| (n, num_complex::Complex64::new(v, 0.0))));
        }
        let (Some(l), Some(r)) = (value(a, &p), value(b, &p)) else { return };
        if (l.0 - r.0).norm() > 1e-3 * l.0.norm().max(r.0.norm()).max(1.0) {
            found.push(format!("{title}{}）", super::stray::both(l.0, r.0)));
        }
    };
    let name = |n: &str| crate::expand::screen_name(n).to_string();
    // m = ±n のときだけ違う式（割り算の m − n が消えている）
    for (k, n) in whole.iter().enumerate() {
        for m in &whole[..k] {
            test(&[(m, 2.0), (n, 2.0)], format!("{} = {}（どちらも 2 なら、", name(m), name(n)));
            test(&[(m, 2.0), (n, -2.0)], format!("{} = −{}（2 と −2 なら、", name(m), name(n)));
        }
    }
    for n in letters {
        for v in [0.0, 1.0, -1.0] {
            test(&[(n, v)], format!("{} = {}（", name(n), shown(v)));
        }
    }
    (!found.is_empty()).then(|| format!("いつでも成り立つ式ではありません（偽）。例外: {}。例外でない値では、文字のまま計算した両辺の式が同じ（0・±1 と、文字どうしが ± で等しい所を調べた）", found.join("、")))
}

/// 番号の条件 `@sumset(k; …)`・`@prodset(k; …)` の頭と、行列式の中の行の区切りを除いた文
pub(super) fn outside_heads(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(at) = ["@sumset(", "@prodset(", "@intset("].iter().filter_map(|w| rest.find(w).map(|k| k + w.len())).min() {
        out.push_str(&rest[..at]);
        let mut depth = 1;
        let end = rest[at..].char_indices().find(|(_, c)| {
            depth += i32::from(*c == '(') - i32::from(*c == ')');
            depth == 0
        });
        rest = end.map_or("", |(k, _)| &rest[at + k..]);
    }
    out += rest;
    // 行列式 @det(⟦a,b;c,d⟧) の中の、行の区切りの ; も、条件の区切りではない（行列そのものの等式は、行列の行が判定する）
    if out.matches('⟦').count() != out.matches("@det(⟦").count() + out.matches("@det ⟦").count() {
        return out;
    }
    let mut depth = 0;
    out.retain(|c| {
        depth += i32::from(c == '⟦') - i32::from(c == '⟧');
        depth <= 0 || c != ';'
    });
    out
}

/// 中身が Σ・Π の関数（端に引数を使うもの）を呼んでいるか
pub(crate) fn calls_sum(e: &Expr) -> bool {
    let defs = crate::expand::current_defs();
    let found = std::cell::Cell::new(false);
    let ranged = |args: &[String], body: &Expr| {
        let hit = std::cell::Cell::new(false);
        let _ = body.rewrite(&|x| {
            if let Expr::Binder { op, args: ends, .. } = x {
                hit.set(hit.get() || matches!(op.as_str(), "sum" | "prod") && ends.iter().any(|e| args.iter().any(|a| e.uses_var(a))));
            }
            None
        });
        hit.get()
    };
    let _ = e.rewrite(&|x| {
        if let Expr::Apply { name, .. } = x {
            found.set(found.get() || matches!(defs.get(name), Some(crate::expand::Def::Function { args, body }) if ranged(args, body)));
        }
        None
    });
    found.get()
}

/// 決めてある数列の項 $a_{n+1}$ が入っているか
fn uses_sequence(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Index { name, .. } if crate::expand::seq_def(name).is_some()));
        None
    });
    found.get()
}

/// Σ・Π で決めた関数を、番号の文字 1 つでないものに当てた $P(n+1)$（$P(n)$ の行と違って、定義の左辺でない）
fn shifted_call(e: &Expr) -> bool {
    matches!(e, Expr::Apply { args, .. } if !args.iter().all(|a| matches!(a, Expr::Var(_)))) && calls_sum(e)
}

/// 定義・漸化式の左辺の形か: `F`・`F(n)`・`a_(n)`・格子の `a_(n+1)(i,j)`
pub(super) fn is_head(e: &Expr) -> bool {
    matches!(e, Expr::Var(_) | Expr::Apply { primes: 0, .. } | Expr::Index { .. }) || matches!(e, Expr::Op { op, .. } if op == crate::parser::INDEXED)
}

/// 整数を入れる文字: 番号の文字と、Σ・Δt の端に出てくる文字
fn integers(sides: &[Expr], letters: &[String], pairs: &mut Vec<(Expr, Expr)>) -> Vec<String> {
    let mut ends: Vec<String> = Vec::new();
    let pairs = std::cell::RefCell::new(pairs);
    for e in sides {
        let cell = std::cell::RefCell::new(&mut ends);
        // 全部の節を見るだけの書き換え
        let _ = e.rewrite(&|e| {
            if let Expr::Binder { op, args, .. } = e {
                if matches!(op.as_str(), "sum" | "prod" | "tsint") {
                    args.iter().for_each(|a| a.collect_vars(&mut cell.borrow_mut()));
                    if let [lo, hi] = args.as_slice() {
                        let mut v = Vec::new();
                        lo.collect_vars(&mut v);
                        hi.collect_vars(&mut v);
                        // 外の番号を使う内側の和は、値を入れて比べられない
                        if v.iter().any(|n| letters.contains(n)) {
                            pairs.borrow_mut().push((lo.clone(), hi.clone()));
                        }
                    }
                }
            }
            // Σ・Π で決めた関数の引数も番号
            if let Expr::Apply { args, .. } = e {
                if calls_sum(e) {
                    args.iter().for_each(|a| a.collect_vars(&mut cell.borrow_mut()));
                }
            }
            // 数列の項 a_{p+1} の番号も
            if let Expr::Index { index, .. } = e {
                index.collect_vars(&mut cell.borrow_mut());
            }
            if let Expr::Op { op, args } = e {
                if matches!(op.as_str(), "qnum" | "qfact" | "qbinom") {
                    args[..args.len() - 1].iter().for_each(|a| a.collect_vars(&mut cell.borrow_mut()));
                }
            }
            None
        });
    }
    letters.iter().filter(|n| matches!(n.as_str(), "n" | "k" | "m" | "j" | "l" | "N" | "M") || ends.contains(n)).cloned().collect()
}

/// 両辺の式の差が、式の計算だけで 0 になるか
pub(crate) fn proved(a: &Expr, b: &Expr, free: &[String], whole: &[String], params: &Params) -> bool {
    let defs = crate::expand::current_defs();
    let work = crate::exact::DEFAULT_WORK / 5;
    crate::exact::with_work_limit(work, || {
        let side = |e: &Expr| {
            let e = &whole_powers(e, whole);
            let mut c = crate::exact::convert::Converter::new(&defs, params);
            c.with_letters(free, whole, e).ok().filter(|t| !t.has_division_by_zero())
        };
        let (Some(p), Some(q)) = (side(a), side(b)) else { return false };
        let gap = crate::exact::term::add(vec![p.clone(), neg(q.clone())]);
        if p == q || vanishes(&gap, free) {
            return true;
        }
        if by_exponentials(&p, &q, &gap, free, whole) {
            return true;
        }
        // 整数の文字の $\sin2\pi n=0$・$\cos2\pi n=1$
        let ints = whole.iter().fold(crate::exact::assume::Assumptions::new(), |a, n| a.with(n, crate::exact::assume::Props::INTEGER));
        !whole.is_empty() && vanishes(&crate::exact::assume::refine(&crate::exact::commands::expand(&gap), &ints), free)
    })
    .0
}

/// 整数の文字の累乗 $(\cos u+i\sin u)^n$・$(e^w)^n$ を $e^{inu}$・$e^{nw}$ に。積の累乗は、因子ごとに分ける
pub(crate) fn whole_powers(e: &Expr, whole: &[String]) -> Expr {
    use crate::functions::Func;
    use crate::parser::Constant;
    fn integer(k: &Expr, whole: &[String]) -> bool {
        match k {
            Expr::Num(n) => n.fract() == 0.0,
            Expr::Var(v) => whole.contains(v),
            Expr::Neg(a) => integer(a, whole),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => integer(a, whole) && integer(b, whole),
            _ => false,
        }
    }
    let imaginary = |e: &Expr| matches!(e, Expr::Const(Constant::I));
    // i sin u・sin u · i・−i sin u の u と符号
    let sine = |e: &Expr| -> Option<(Expr, bool)> {
        let (e, minus) = if let Expr::Neg(a) = e { (&**a, true) } else { (e, false) };
        let Expr::Bin(BinOp::Mul, a, b) = e else { return None };
        match (&**a, &**b) {
            (i, Expr::Call(Func::Sin, u)) | (Expr::Call(Func::Sin, u), i) if imaginary(i) => Some((u[0].clone(), minus)),
            _ => None,
        }
    };
    let turned = |a: &Expr| -> Option<Expr> {
        let (a, b, minus) = match a {
            Expr::Bin(BinOp::Add, a, b) => (a, b, false),
            Expr::Bin(BinOp::Sub, a, b) => (a, b, true),
            _ => return None,
        };
        let (u, less) = match (&**a, &**b) {
            (Expr::Call(Func::Cos, u), s) => sine(s).filter(|s| s.0 == u[0])?,
            (s, Expr::Call(Func::Cos, u)) if !minus => sine(s).filter(|s| s.0 == u[0])?,
            _ => return None,
        };
        let w = crate::diff::mul(Expr::Const(Constant::I), u);
        Some(if less != minus { crate::diff::neg(w) } else { w })
    };
    if whole.is_empty() {
        return e.clone();
    }
    e.rewrite(&|x| {
        let Expr::Bin(BinOp::Pow, a, k) = x else { return None };
        if matches!(**k, Expr::Num(_)) || !integer(k, whole) {
            return None;
        }
        let raise = |a: &Expr| Expr::Bin(BinOp::Pow, Box::new(a.clone()), k.clone());
        let to_e = |w: Expr| Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::E)), Box::new(crate::diff::mul(whole_powers(&w, whole), (**k).clone())));
        match &**a {
            Expr::Bin(BinOp::Pow, b, w) if matches!(**b, Expr::Const(Constant::E)) => Some(to_e((**w).clone())),
            Expr::Call(Func::Exp, w) => Some(to_e(w[0].clone())),
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), p, q) if turned(p).is_some() || turned(q).is_some() => {
                Some(Expr::Bin(*op, Box::new(whole_powers(&raise(p), whole)), Box::new(whole_powers(&raise(q), whole))))
            }
            a => turned(a).map(to_e),
        }
    })
}

/// $\cos$・$\sin$ を $e^{\pm i\theta}$ に開いて比べる（$e^{ik}-e^{-ik}=2i\sin k$）。どちらの辺も絶対値・根号で負にならなければ、2 乗どうしで
/// （$\lvert1+e^{it}\rvert=2\lvert\cos\frac t2\rvert$。$\lvert u\rvert^2=u\bar u$）。文字は実数
fn by_exponentials(p: &Term, q: &Term, gap: &Term, free: &[String], whole: &[String]) -> bool {
    use crate::exact::assume::{conjugate, Assumptions, Props};
    use crate::exact::commands::expand;
    use crate::exact::term::{has_i, mul, pow};
    let asm = free.iter().fold(Assumptions::new(), |a, n| a.with(n, if whole.contains(n) { Props::INTEGER } else { Props::REAL }));
    let opened = |t: &Term| expand(&crate::exact::fourier::opened(t, &|_| true));
    if has_i(gap) && (vanishes(&opened(gap), free) || cleared(&opened(gap))) {
        return true;
    }
    // $\tan(a+b)=\frac{\tan a+\tan b}{1-\tan a\tan b}$ は、正弦と余弦の分数にして、分子どうしで
    if !has_i(gap) && crate::exact::radical_identity::zero(gap) {
        return true;
    }
    // 番号の入った角 $\sin(n+1)x=\sin nx\cos x+\cos nx\sin x$ も、指数関数に開いて
    if !has_i(gap) && !whole.is_empty() && turns(gap) && vanishes(&opened(gap), free) {
        return true;
    }
    if let Some((up, down)) = tangents(gap) {
        if vanishes(&opened(&up), free) && !vanishes(&opened(&down), free) {
            return true;
        }
    }
    // 負にならない積の 2 乗
    let square = |t: &Term| -> Option<Term> {
        let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        factors
            .iter()
            .map(|t| match t {
                Term::Num(n) if crate::exact::num::sign(n) >= 0 => Some(pow(t.clone(), Term::int(2))),
                Term::Fn(crate::functions::Func::Abs, v) => Some(mul(vec![v[0].clone(), conjugate(&v[0], &asm)?])),
                Term::Pow(b, e) if e.as_rat().is_some_and(|e| *e == crate::exact::num::Rat::ONE / crate::exact::num::Rat::from(crate::exact::num::Int::from(2))) => Some((**b).clone()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>()
            .map(mul)
    };
    let (Some(a), Some(b)) = (square(p), square(q)) else { return false };
    vanishes(&opened(&crate::exact::term::sub(a, b)), free)
}

/// 正弦・余弦のある式か
fn turns(t: &Term) -> bool {
    match t {
        Term::Fn(crate::functions::Func::Sin | crate::functions::Func::Cos, _) => true,
        Term::Fn(_, v) | Term::Add(v) | Term::Mul(v) => v.iter().any(turns),
        Term::Pow(a, b) => turns(a) || turns(b),
        _ => false,
    }
}

/// 正接のある式を、正弦と余弦の分数 1 つ（分子・分母）に。正接が無い・大きくなりすぎるときは None
fn tangents(t: &Term) -> Option<(Term, Term)> {
    use crate::exact::term::{add, call, mul, pow};
    use crate::functions::Func::{Cos, Sin, Tan};
    fn fraction(t: &Term, seen: &mut bool) -> Option<(Term, Term)> {
        Some(match t {
            Term::Fn(Tan, u) if u.len() == 1 => {
                *seen = true;
                (call(Sin, u.clone()), call(Cos, u.clone()))
            }
            Term::Add(v) => {
                let parts = v.iter().map(|t| fraction(t, seen)).collect::<Option<Vec<_>>>()?;
                let mut dens: Vec<Term> = Vec::new();
                for (_, d) in &parts {
                    if !d.is_one() && !dens.contains(d) {
                        dens.push(d.clone());
                    }
                }
                if dens.len() > 4 {
                    return None;
                }
                let up = parts.into_iter().map(|(u, d)| mul(dens.iter().filter(|x| **x != d).cloned().chain([u]).collect())).collect();
                (add(up), mul(dens))
            }
            Term::Mul(v) => {
                let (up, down): (Vec<_>, Vec<_>) = v.iter().map(|t| fraction(t, seen)).collect::<Option<Vec<_>>>()?.into_iter().unzip();
                (mul(up), mul(down))
            }
            Term::Pow(b, e) => match e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 6) {
                Some(k) => {
                    let (u, d) = fraction(b, seen)?;
                    let (u, d) = if k < 0 { (d, u) } else { (u, d) };
                    (pow(u, Term::int(k.abs())), pow(d, Term::int(k.abs())))
                }
                None => (t.clone(), Term::one()),
            },
            t => (t.clone(), Term::one()),
        })
    }
    let mut seen = false;
    let found = fraction(t, &mut seen)?;
    seen.then_some(found)
}

/// 分母を払うと 0 になるか（$\frac1{1+ik}+\frac1{1-ik}=\frac2{1+k^2}$。$i^2=-1$ は展開が使う）
pub(crate) fn cleared(t: &Term) -> bool {
    use crate::exact::term::{add, mul, pow};
    let terms = if let Term::Add(v) = t { v.clone() } else { vec![t.clone()] };
    // 分母ごとの、いちばん高いべき
    let mut below: Vec<(Term, i64)> = Vec::new();
    for t in &terms {
        for f in if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] } {
            let Term::Pow(b, e) = f else { continue };
            let Some(k) = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| i64::try_from(&k).ok()).filter(|k| *k < 0 && *k >= -8) else { continue };
            match below.iter_mut().find(|(d, _)| *d == *b) {
                Some((_, n)) => *n = (*n).max(-k),
                None => below.push((*b, -k)),
            }
        }
    }
    if below.is_empty() || below.len() > 6 {
        return false;
    }
    let whole: Vec<Term> = below.into_iter().map(|(b, k)| pow(b, Term::int(k))).collect();
    let pieces = terms.iter().map(|t| crate::exact::commands::expand(&mul(whole.iter().cloned().chain([t.clone()]).collect())));
    crate::exact::commands::expand(&add(pieces.collect())).is_zero()
}

/// 端が文字の定積分を、原始関数の差 $F(b)-F(a)$ に直して比べる。中身が実数全体で連続と、式の形で分かるものだけ（$\int_a^b\frac{dx}x$ は、0 をまたぐと言えないので直さない）
pub(crate) fn proved_by_primitives(a: &Expr, b: &Expr, free: &[String], whole: &[String], params: &Params) -> bool {
    let hit = std::cell::Cell::new(false);
    let open = |e: &Expr| {
        e.rewrite(&|x| {
            let Expr::Binder { op, var, args, body } = x else { return None };
            let [lo, hi] = args.as_slice() else { return None };
            if op != "int" || !continuous(body, var) || lo.uses_var(var) || hi.uses_var(var) {
                return None;
            }
            hit.set(true);
            let primitive = Expr::Binder { op: "int".into(), var: var.clone(), args: Vec::new(), body: body.clone() };
            let at = |p: &Expr| Expr::Op { op: "at".into(), args: vec![primitive.clone(), Expr::Var(var.clone()), p.clone()] };
            Some(Expr::Bin(BinOp::Sub, Box::new(at(hi)), Box::new(at(lo))))
        })
    };
    let (p, q) = (open(a), open(b));
    hit.get() && proved(&p, &q, free, whole, params)
}

/// 変数 `var` の実数全体で連続と、式の形で分かるか: 多項式・$e^u$・$\sin u$・$\cos u$・$\arctan u$ などの和・差・積と合成、`var` の無い分母
fn continuous(e: &Expr, var: &str) -> bool {
    use crate::functions::Func;
    let ok = |e: &Expr| continuous(e, var);
    if !e.uses_var(var) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => ok(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => ok(a) && ok(b),
        Expr::Bin(BinOp::Div, a, b) => ok(a) && !b.uses_var(var),
        Expr::Bin(BinOp::Pow, a, b) => match (&**a, &**b) {
            (a, Expr::Num(n)) => *n >= 0.0 && n.fract() == 0.0 && ok(a),
            (Expr::Const(crate::parser::Constant::E), b) => ok(b),
            (Expr::Num(n), b) => *n > 0.0 && ok(b),
            _ => false,
        },
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh, args) => args.iter().all(ok),
        _ => false,
    }
}

/// k 番目に試す値
fn assignment(free: &[String], whole: &[String], k: usize) -> Vec<(String, f64)> {
    let mut step = 0;
    let mut real = 0;
    let mut small = 0;
    free.iter()
        .map(|n| {
            let v = if whole.contains(n) {
                step += 1;
                // a < b < … になる整数と、その逆の順
                let at = if k < 6 { step } else { whole.len() + 1 - step };
                (at * (k % 6 / 2 + 1) + k % 3) as f64
            } else if matches!(n.as_str(), "q" | "alpha" | "beta" | "gamma" | "nu") {
                // α と β に同じ値を入れない（∫_α^β の両辺が、いつも 0 になる）
                small += 1;
                [0.5, 0.3, 0.7, 0.2, 0.9, 0.4][(k + small - 1) % 6]
            } else {
                real += 1;
                [0.7, 1.3, 2.1, 0.4, 3.2, 1.9][(k + real - 1) % 6] + 0.1 * real as f64
            };
            (n.clone(), v)
        })
        .collect()
}

/// 値と、数値の手続きを通ったか
pub(crate) fn number(e: &Expr, params: &Params) -> Option<(f64, bool)> {
    value(e, params).map(|(v, rough)| (crate::eval::as_real(v), rough)).filter(|v| v.0.is_finite())
}

/// 値（複素数のまま）と、数値の手続きを通ったか
pub(super) fn value(e: &Expr, params: &Params) -> Option<(num_complex::Complex64, bool)> {
    let placed = after_differentiating(e, params);
    let mut open = params.clone();
    if let Some(Expr::Op { args, .. }) = &placed {
        open.retain(|n, _| !args[1..].iter().step_by(2).any(|v| *v == Expr::Var(n.clone())));
    }
    let (e, params) = (placed.as_ref().unwrap_or(e), &open);
    let (out, rough) = crate::expand::numeric_in(|| {
        crate::expand::isolated(|| {
            let e = crate::expand::expand(e, params).ok()?;
            let p = Program::compile_with(&e, &[], params).ok()?;
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
        })
    });
    // 端で大きくなる積分は、数値の積分の誤差が大きい
    out.map(|v| (v, rough || singular(e, params)))
}

/// 中身に、整数でない指数の累乗のある積分があるか
fn singular(e: &Expr, params: &Params) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Binder { op, var, body, .. } = x {
            if op == "int" {
                body.rewrite(&|y| {
                    if let Expr::Bin(crate::parser::BinOp::Pow, b, k) = y {
                        let value = Program::compile_with(k, &[], params).ok().map(|p| {
                            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                            p.eval_batch(&[], &mut out);
                            out[0].re
                        });
                        hit.set(hit.get() || b.uses_var(var) && !k.uses_var(var) && value.is_none_or(|v| v.fract() != 0.0));
                    }
                    None
                });
            }
        }
        None
    });
    hit.get()
}
