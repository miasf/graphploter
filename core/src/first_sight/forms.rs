//! 読み直し方の一覧。ふつうに読んだ答えが誤り・「決められません」・図だけの行を、同じ意味の別の書き方にして今までの段に聞く
//! （聞くのは [`crate::second_reading`]。真と分かったか、ふつうの読みが誤りだったときだけ、断りを添えて使う）。
//!
//! | 直し方 | 例 |
//! |---|---|
//! | 1 行に並べた定義を、1 つずつの行に | $x=r\cos\theta,\ y=r\sin\theta$・$a_1=1,\ a_2=5$ |
//! | 後ろに書いた条件を、上の行に | $\nabla\cdot\frac{\mathbf r}{r^3}=0\ (r\ne0)$ |
//! | 引数を書かない関数に、引数を | $u=\sin x\cos2t$・$z=x^2y^3$ の下の $\frac{\partial^2z}{\partial x\partial y}$ |
//! | $f(x+iy)=u+iv$ の $u,v$ を、実部と虚部に | $\frac{\partial u}{\partial x}=\frac{\partial v}{\partial y}$ |
//! | 三角形の辺と角を、外接円の半径と 2 つの角に（正弦定理） | $a^2=b^2+c^2-2bc\cos A$ |
//! | 半径が文字の円板・球の上の積分を、極座標に | $\iiint_{x^2+y^2+z^2\le a^2}dxdydz$ |
//! | $\tilde A$ を余因子行列に・$(\mathbf x,\mathbf y)$ を内積に | $A\tilde A=\lvert A\rvert E$ |
//! | 条件の付いた座標の等式を、文字の等式に（図はそのまま） | $x+y=4,\ xy=1$ の下の $x^3+y^3=52$ |
//! | 座標と角を決めた行の下の等式に、その式を入れる | $x=\frac1{\sqrt2-1}$ の下の $x^2-2x-1=0$・$z=x^2+y^2,\ x=r\cos\theta,\ y=r\sin\theta$ の下の $z=r^2$ |
//! | 右辺の ± を「または」に | $\lvert P\rvert=\pm1$ |
//! | 比の条件を等式に | $x:y=2:3$ の下の $\frac{x+y}{x-y}=-5$ |
//! | 積分の中の対称な式・平方根の和の分母（[`spelled`] が始めに書き直す） | $\int_0^\pi\frac{x\sin x}{1+\cos^2x}dx$ |
//!
//! 行を読むたびに呼ばれるので、どれも字の並びを見てすぐ帰る。

use super::{logarithms, names, renamed};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{matching, split};

/// 読み直し方 1 つ
#[derive(Debug, Clone, Default)]
pub(crate) struct Form {
    /// 一覧（この行は入れない）
    pub src: String,
    pub row: String,
    /// 断り
    pub why: String,
    /// 一覧の行で決めた数（$a_1=1$）。画面のスライダーと同じ扱い
    pub values: Vec<(String, f64)>,
    /// 元の読みが誤りの行なら、偽の答えも使う
    pub either: bool,
    /// 図だけの行（真偽を言わなかった）でも聞く
    pub drawn: bool,
    /// 図は元のまま、真と分かったことだけを注に足す
    pub keep: bool,
    /// 偽のときに、図は元のまま足す注（`keep` の行）
    pub contrary: Option<String>,
    /// 図だけの答えは、元の読みが違う（$z$ を座標と読んだ微分方程式など）ので、偽の答えも使う
    pub misread: bool,
}

struct Page<'a> {
    others: Vec<&'a str>,
    row: &'a str,
    params: &'a Params,
}

impl Page<'_> {
    fn form(&self, others: Vec<String>, row: String, why: &str) -> Form {
        Form { src: others.join("\n"), row, why: why.into(), ..Form::default() }
    }

    fn lines(&self) -> Vec<String> {
        self.others.iter().map(|l| l.to_string()).collect()
    }

    /// 一覧にもこの行にも無い名前
    fn fresh(&self, wanted: &[&str]) -> Option<String> {
        let free = |n: &str| !self.params.contains_key(n) && !self.others.iter().chain([&self.row]).any(|l| names(l).iter().any(|m| m == n));
        wanted.iter().find(|n| free(n)).map(|n| n.to_string())
    }
}

fn squeezed(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 名前 1 つだけの文か
fn single(t: &str) -> Option<String> {
    let s = Scan::new(t.trim())?;
    match (s.len_tokens(), s.tok(0)?) {
        (1, Tok::Var(n)) => Some(n.clone()),
        _ => None,
    }
}

/// 数だけの文の値
fn number(t: &str) -> Option<f64> {
    names(t).is_empty().then(|| crate::equation::eval_constant_with(t.trim(), &Params::new()).ok().map(|v| v.0)).flatten()
}

/// この行の読み直し方の全部
pub(crate) fn alternatives(src: &str, row: &str, params: &Params) -> Vec<Form> {
    let row = row.trim();
    if row.is_empty() || row.len() > 2000 || row.starts_with("@derived(") {
        return Vec::new();
    }
    let page = Page { others: src.lines().map(str::trim).filter(|l| !l.is_empty() && *l != row).collect(), row, params };
    if page.others.len() > 40 {
        return Vec::new();
    }
    const WAYS: &[fn(&Page) -> Option<Form>] = &[split_definitions, condition_above, arguments, real_and_imaginary, triangle, round_region, adjugate, dot_product, given_coordinates, placed_coordinates, plus_minus, ratios, open_interval, same_set, given_logarithms, implied_logarithms];
    WAYS.iter().filter_map(|w| w(&page)).collect()
}

/// $x=r\cos\theta,\ y=r\sin\theta$ と 1 行に並べた定義
fn split_definitions(page: &Page) -> Option<Form> {
    let used = names(page.row);
    let (mut lines, mut values, mut done) = (Vec::new(), Vec::new(), false);
    for l in &page.others {
        let parts = split(l, |c| c == ',');
        let heads: Option<Vec<&str>> = parts.iter().map(|p| p.split_once('=').filter(|(_, r)| !r.contains(['=', '<', '>', '≤', '≥', '∈'])).map(|(h, _)| h.trim())).collect();
        let sequence = heads.as_ref().is_some_and(|h| h.iter().all(|h| initial(h).is_some()));
        let fits = parts.len() > 1 && !l.contains(['⦃', '⇒', '⇔', ';', '[']) && heads.is_some_and(|h| {
            h.iter().all(|h| single(h).is_some() || initial(h).is_some()) && h.iter().any(|h| single(h).is_some_and(|n| used.contains(&n)) || initial(h).is_some_and(|(n, _)| page.row.contains(&format!("{n}_"))))
        });
        if !fits {
            lines.push(l.to_string());
            continue;
        }
        done = true;
        for p in parts {
            let (head, right) = p.split_once('=')?;
            match (sequence, initial(head.trim()), number(right)) {
                (true, Some((n, k)), Some(v)) => values.push((format!("{n}{k}"), v)),
                _ => lines.push(p.trim().to_string()),
            }
        }
    }
    done.then(|| Form { values, either: true, drawn: page.row.contains("_("), ..page.form(lines, page.row.into(), "") })
}

/// 数列の初めの項 $a_1$ の、名前と番号
fn initial(head: &str) -> Option<(String, u32)> {
    let (n, k) = head.trim().split_once('_')?;
    let k = k.trim().trim_start_matches('(').trim_end_matches(')');
    (n.len() == 1 && n.chars().all(|c| c.is_ascii_lowercase())).then_some((n.to_string(), k.parse().ok()?))
}

/// 等式・不等式の後ろに並べた条件
fn condition_above(page: &Page) -> Option<Form> {
    let parts = split(page.row, |c| c == ',');
    let (claim, conditions) = parts.split_first()?;
    let relation = |t: &str| t.contains(['<', '>', '≤', '≥', '≠']);
    let plain = |t: &&str| relation(t) && !t.replace("<=", "").replace(">=", "").contains('=') && !t.contains(['@', '⦃', '⇒', '⇔', '∈']);
    if conditions.is_empty() || !conditions.iter().all(plain) || !claim.contains('=') || claim.contains(['⇒', '⇔', '⦃']) {
        return None;
    }
    // 級数の等式は、書いた範囲と収束する範囲を比べる道（`views/ranged_claims.rs`）だけが、範囲の外れる所を見る
    if claim.contains('…') || claim.contains('∞') && conditions.iter().any(|c| squeezed(c) != "abs(z)<1") {
        return None;
    }
    let mut lines: Vec<String> = conditions.iter().map(|c| c.trim().to_string()).collect();
    lines.extend(page.lines());
    Some(Form { either: true, drawn: true, ..page.form(lines, claim.trim().into(), "") })
}

/// 引数を書かずに決めた関数 $u=\sin x\cos2t$・$z=x^2y^3$ を微分する行
fn arguments(page: &Page) -> Option<Form> {
    let subscript = ["_(x)", "_(y)", "_(t)", "_(r)", "_(theta)"].iter().any(|w| page.row.contains(w));
    if !["@diff(", "@lap", "@grad"].iter().any(|w| page.row.contains(w)) && !subscript {
        return None;
    }
    // 微分する変数
    let mut moving: Vec<String> = ["x", "y", "z", "t"].iter().map(|s| s.to_string()).collect();
    for (k, w) in page.row.match_indices("@diff(") {
        let v = page.row[k + w.len()..].split([',', ')']).next()?.trim().trim_matches(['{', '}']).to_string();
        if !moving.contains(&v) {
            moving.push(v);
        }
    }
    let used = names(page.row);
    let (mut lines, mut row, mut done, mut misread) = (Vec::new(), page.row.to_string(), false, false);
    for l in &page.others {
        let head = l.split_once('=').and_then(|(h, r)| Some((single(h)?, r))).filter(|(n, r)| used.contains(n) && !r.contains(['=', '⦃', '⟦', ',', '<', '>', '@', '\'', '{']));
        let Some((n, right)) = head else {
            lines.push(l.to_string());
            continue;
        };
        let args: Vec<String> = names(right).into_iter().filter(|a| moving.contains(a) && *a != n && !page.params.contains_key(a)).collect();
        // 座標の名前 z・y は、微分される側にだけ使っているとき
        let coordinate = matches!(n.as_str(), "x" | "y" | "z");
        if args.is_empty() || n.len() != 1 || names(right).contains(&n) || coordinate && (n != "z" || !(page.row.contains("@diff(") || page.row.contains("z_(")) || page.row.contains("@diff(z") || args.len() < 2) {
            lines.push(l.to_string());
            continue;
        }
        if subscript && args.len() < 2 {
            return None;
        }
        let new = if coordinate { page.fresh(&["f", "g", "h", "F"])? } else { n.clone() };
        if coordinate {
            row = renamed(&row, &|m| (m == n).then(|| new.clone()))?;
            misread = true;
        }
        lines.push(format!("{new}({})={}", args.join(","), right.trim()));
        done = true;
    }
    // u_t=u_{xx} を発展方程式の図にした読みも、上の行で u を決めてあれば違う
    misread |= subscript;
    done.then(|| Form { either: true, drawn: misread, misread, ..page.form(lines, row, "") })
}

/// 上の行 $f(x+iy)=u+iv$（$f(z)=\dots$ は別の行）の $u,v$
fn real_and_imaginary(page: &Page) -> Option<Form> {
    let at = page.others.iter().position(|l| matches!(squeezed(l).split_once('=').map(|p| p.1), Some("u+iv" | "u+vi")))?;
    let head = squeezed(page.others[at].split_once('=')?.0);
    let f = head.strip_suffix("(x+iy)").or_else(|| head.strip_suffix("(x+yi)")).or_else(|| head.strip_suffix("(z)"))?.to_string();
    let used = names(page.row);
    let defined = page.others.iter().any(|l| squeezed(l).starts_with(&format!("{f}(z)=")) && !squeezed(l).contains("=u+"));
    if f.len() != 1 || !defined || !used.iter().any(|n| n == "u" || n == "v") {
        return None;
    }
    let mut lines: Vec<String> = page.others.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, l)| l.to_string()).collect();
    lines.push(format!("u(x,y)= Re {f}(x+iy)"));
    lines.push(format!("v(x,y)= Im {f}(x+iy)"));
    Some(Form { either: true, ..page.form(lines, page.row.into(), &format!("u, v は {f}(x + iy) の実部と虚部")) })
}

/// 三角形 ABC の辺と角。辺 $a=2R\sin A$、$C=\pi-A-B$ と置く
fn triangle(page: &Page) -> Option<Form> {
    let at = page.others.iter().position(|l| {
        let t = squeezed(l);
        t.strip_prefix('△').is_some_and(|r| r == "ABC")
    })?;
    let known = ["a", "b", "c", "A", "B", "C", "R", "S", "r"];
    if known.iter().any(|n| page.params.contains_key(*n)) || page.row.contains(['⦃', '⟦', '∈', ';']) || names(page.row).iter().any(|n| !known.contains(&n.as_str())) {
        return None;
    }
    // 残りの行が辺・角を決めていれば、その条件も同じ文字で
    let other: Vec<&&str> = page.others.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, l)| l).collect();
    if other.iter().any(|l| l.contains(['△', '⦃', '∈', '⟦', '(']) && names(l).iter().any(|n| known.contains(&n.as_str()))) {
        return None;
    }
    let unequal = page.row.contains(['<', '>', '≤', '≥', '≠']);
    // 辺だけの不等式: 内接円の接点までの長さ s, t, u > 0 で a = t + u、b = u + s、c = s + t（どの三角形もこの形）
    if unequal && other.is_empty() && names(page.row).iter().all(|n| matches!(n.as_str(), "a" | "b" | "c")) {
        let to = |n: &str| match n {
            "a" => Some("(t+u)".to_string()),
            "b" => Some("(u+s)".into()),
            "c" => Some("(s+t)".into()),
            _ => None,
        };
        let lines = ["s>0", "t>0", "u>0"].map(String::from).to_vec();
        return Some(Form { either: true, ..page.form(lines, renamed(page.row, &to)?, "三角形の辺を a = t + u、b = u + s、c = s + t（s, t, u > 0 は、内接円の接点までの長さ）と置いて調べました") });
    }
    let (sine_a, sine_b, sine_c) = ("sin {alpha}", "sin {beta}", "sin (pi-{alpha}-{beta})");
    let to = |n: &str| {
        Some(match n {
            "A" => "({alpha})".to_string(),
            "B" => "({beta})".into(),
            "C" => "(pi-{alpha}-{beta})".into(),
            "a" => format!("(2p {sine_a})"),
            "b" => format!("(2p {sine_b})"),
            "c" => format!("(2p {sine_c})"),
            "R" => "(p)".into(),
            "S" => format!("(2p^(2) ({sine_a})({sine_b})({sine_c}))"),
            "r" => "(4p sin (({alpha})/(2)) sin (({beta})/(2)) sin ((pi-{alpha}-{beta})/(2)))".into(),
            _ => return None,
        })
    };
    let mut lines = other.iter().map(|l| renamed(l, &to)).collect::<Option<Vec<_>>>()?;
    if unequal {
        lines.extend(["{alpha}>0", "{beta}>0", "{alpha}+{beta}<pi", "p>0"].map(String::from));
    }
    Some(Form { either: true, ..page.form(lines, renamed(page.row, &to)?, "三角形の辺 a, b, c は角 A, B, C の対辺（a = 2R sin A、C = π − A − B。α = A、β = B、p = R と置いて調べました）") })
}

/// 半径が文字の円板・球の上の積分
fn round_region(page: &Page) -> Option<Form> {
    let t = squeezed(page.row);
    let at = t.find("@intset((x,y")?;
    let solid = t[at..].starts_with("@intset((x,y,z),");
    let (head, tail) = if solid { ("@intset((x,y,z),x^(2)+y^(2)+z^(2)<", ";{d_x},{d_y},{d_z})") } else { ("@intset((x,y),x^(2)+y^(2)<", ";{d_x},{d_y})") };
    let rest = t[at..].strip_prefix(head)?;
    let (radius, rest) = rest.split_once(tail)?;
    let radius = radius.trim_start_matches('=').strip_suffix("^(2)")?;
    let positive = page.others.iter().any(|l| squeezed(l) == format!("{radius}>0"));
    if single(radius)? != radius || !positive || page.params.contains_key(radius) {
        return None;
    }
    let end = rest.starts_with('(').then(|| matching(rest)).flatten()?;
    let (body, after) = (&rest[1..end], &rest[end + 1..]);
    // ほかの場所の座標は、積分の変数ではない
    if t[..at].contains("@int") || after.contains("@int") || names(&t[..at]).iter().chain(&names(after)).any(|n| matches!(n.as_str(), "x" | "y" | "z")) {
        return None;
    }
    let free = ["t", "s", "u", "h", "g", "k"].iter().filter(|n| !names(&t).iter().any(|m| m == *n) && !page.params.contains_key(**n)).copied().collect::<Vec<_>>();
    let [r, a, b, ..] = free.as_slice() else { return None };
    let to = |n: &str| match (n, solid) {
        ("x", true) => Some(format!("({r} sin {a} cos {b})")),
        ("y", true) => Some(format!("({r} sin {a} sin {b})")),
        ("z", true) => Some(format!("({r} cos {a})")),
        ("x", false) => Some(format!("({r} cos {a})")),
        ("y", false) => Some(format!("({r} sin {a})")),
        _ => None,
    };
    let body = renamed(body, &to)?;
    let whole = if solid {
        format!("@int({r},0,{radius})(@int({a},0,pi)(@int({b},0,2pi)(({body})*{r}^(2)* sin {a})))")
    } else {
        format!("@int({r},0,{radius})(@int({a},0,2pi)(({body})*{r}))")
    };
    Some(Form { either: true, ..page.form(page.lines(), format!("{}{whole}{after}", &t[..at]), &format!("半径 {radius} の{}の上の積分を、極座標で計算しました", if solid { "球" } else { "円板" })) })
}

/// 行列 $A$ の下の $\tilde A$（決めていない）は、余因子行列。行列式も同じ行にあるとき
fn adjugate(page: &Page) -> Option<Form> {
    let at = page.row.find("{tilde_")?;
    let name = page.row[at + "{tilde_".len()..].split('}').next()?.to_string();
    let word = format!("{{tilde_{name}}}");
    let sized = ["abs(", "abs (", "@det"].iter().any(|w| page.row.contains(w));
    let matrix = page.others.iter().any(|l| {
        let t = squeezed(l);
        t.starts_with(&format!("{name}=⟦")) || t.starts_with(&format!("{name}∈M_"))
    });
    if name.len() != 1 || !name.starts_with(|c: char| c.is_ascii_uppercase()) || !sized || !matrix || page.others.iter().any(|l| l.contains(&word)) {
        return None;
    }
    Some(Form { either: true, ..page.form(page.lines(), page.row.replace(&word, &format!("{{adj}}({name})")), &format!("{name} の上の ~ は余因子行列と読みました")) })
}

/// 内積の書き方 $(\mathbf x,\mathbf y)$
fn dot_product(page: &Page) -> Option<Form> {
    let row = page.row;
    if row.matches("{vec_").count() < 2 || !row.contains(['=', '<', '>', '≤', '≥']) || row.contains(['∈', '⟦', '×', '⦃', ';', '⇒', '⇔']) {
        return None;
    }
    let (mut out, mut from, mut done) = (String::new(), 0, false);
    for (k, _) in row.match_indices('(') {
        if k < from {
            continue;
        }
        let Some(end) = matching(&row[k..]).map(|e| k + e) else { continue };
        let parts = split(&row[k + 1..end], |c| c == ',');
        // 名前の後ろの括弧は、関数の引数
        let called = row[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, '}' | '^' | '_')) && !row[..k].trim_end().ends_with("abs");
        let vector = |p: &&str| p.contains("{vec_") && !p.contains('@');
        if parts.len() != 2 || called || !parts.iter().all(vector) {
            continue;
        }
        out += &row[from..k];
        out += &format!("(({})*({}))", parts[0].trim(), parts[1].trim());
        from = end + 1;
        done = true;
    }
    out += &row[from..];
    done.then(|| Form { either: true, ..page.form(page.lines(), out, "(a, b) と書いたベクトルの組は、内積と読みました") })
}

/// 座標 $x,y,z$ の条件の下の主張を、座標でない文字の主張に
fn given_coordinates(page: &Page) -> Option<Form> {
    const AXES: [&str; 3] = ["x", "y", "z"];
    let plain = |t: &str| !t.contains(['⦃', '⟦', ';', '∈', '⇒', '⇔', '[', '\'', '∣', '…', '≈', '≡', '{']) && (!t.contains('@') || t.contains("@logbase(") && t.matches('@').count() == t.matches("@logbase(").count());
    let related = |t: &str| t.contains(['=', '<', '>', '≤', '≥', '≠']);
    let row = page.row;
    let own = names(row);
    if !related(row) || !plain(row) || own.is_empty() || !own.iter().all(|n| AXES.contains(&n.as_str())) || own == ["z"] || row.contains(',') {
        return None;
    }
    // y=…・x=… は、グラフを描く行
    if row.split_once('=').is_some_and(|(l, _)| single(l).is_some()) {
        return None;
    }
    let conditions: Vec<&&str> = page.others.iter().filter(|l| names(l).iter().any(|n| AXES.contains(&n.as_str()))).collect();
    let fits = |l: &&&str| related(l) && plain(l) && !l.contains(',') && names(l).iter().all(|n| AXES.contains(&n.as_str())) && !l.split_once('=').is_some_and(|(h, _)| single(h).is_some() || crate::parser::definition_head(l).is_some());
    if conditions.is_empty() || conditions.len() > 3 || !conditions.iter().all(fits) {
        return None;
    }
    let letters = ["a", "b", "c", "s", "t", "u"].iter().filter(|n| !page.params.contains_key(**n) && !page.others.iter().any(|l| names(l).iter().any(|m| m == *n))).copied().collect::<Vec<_>>();
    if letters.len() < 3 {
        return None;
    }
    let to = |n: &str| AXES.iter().position(|a| *a == n).map(|k| letters[k].to_string());
    let mut lines = conditions.iter().map(|l| renamed(l, &to)).collect::<Option<Vec<_>>>()?;
    let mut claim = renamed(row, &to)?;
    if let Some((given, text)) = logarithms::rewritten(&claim, &lines, true) {
        (lines, claim) = (given, text);
    }
    Some(Form { drawn: true, keep: true, ..page.form(lines, claim, "上の行の条件を満たす所では、いつでも成り立つ（真）") })
}

/// $x=\frac1{\sqrt2-1}$・$x=r\cos\theta$ と座標（か角 $\theta$）を決めた行の下の等式 $x^2-2x-1=0$・$z=r^2$ に、その式を入れた文。
/// $x=$ 数 の行は縦の直線も表すので、図の行には真のときだけ注に
fn placed_coordinates(page: &Page) -> Option<Form> {
    const PLACED: [&str; 4] = ["x", "y", "z", "theta"];
    let plain = |t: &str| !t.contains(['<', '>', '≤', '≥', '≠', ',', '⦃', '⟦', ';', '∈', '⇒', '⇔', '…', '\'', '@', '_', '[']);
    let row = page.row;
    let placed = |t: &str| names(t).into_iter().filter(|n| PLACED.contains(&n.as_str())).collect::<Vec<_>>();
    let own = placed(row);
    if row.matches('=').count() != 1 || !plain(row) || own.is_empty() {
        return None;
    }
    let mut values: Vec<(String, String)> = Vec::new();
    let mut rest = Vec::new();
    for l in &page.others {
        let found = l.split_once('=').filter(|(h, r)| plain(r) && !r.contains('=') && single(h).is_some_and(|n| PLACED.contains(&n.as_str())));
        match found {
            Some((h, r)) => {
                let n = single(h)?;
                // 2 度決めた座標・自分で決まる座標
                if values.iter().any(|v| v.0 == n) || names(r).contains(&n) {
                    return None;
                }
                values.push((n, r.trim().to_string()));
            }
            // 座標のほかの条件があれば、値だけでは決まらない
            None if !placed(l).is_empty() => return None,
            None => rest.push(l.to_string()),
        }
    }
    // y=x² は、y を決める行（曲線）
    let head = row.split_once('=').and_then(|(l, _)| single(l));
    if values.is_empty() || head.is_some_and(|n| PLACED.contains(&n.as_str()) && !values.iter().any(|v| v.0 == n)) {
        return None;
    }
    let mut claim = row.to_string();
    for _ in 0..PLACED.len() {
        claim = renamed(&claim, &|n| values.iter().find(|v| v.0 == n).map(|v| format!("({})", v.1)))?;
    }
    if !placed(&claim).iter().all(|n| n == "theta") || claim.len() > 2000 {
        return None;
    }
    Some(Form { drawn: true, keep: true, either: true, ..page.form(rest, claim, "上の行の値を入れると成り立つ（真）") })
}

/// 右辺が ± の、座標の無い等式 $\lvert P\rvert=\pm1$ を「または」の文に
fn plus_minus(page: &Page) -> Option<Form> {
    let (l, r) = page.row.split_once('=')?;
    let r = r.trim().strip_prefix('±')?;
    if page.row.matches(['±', '=']).count() != 2 || page.row.contains(['⇒', '⇔', ',', ';', '⦃']) || !page.row.contains(|c: char| c.is_ascii_uppercase()) {
        return None;
    }
    Some(Form { either: true, ..page.form(page.lines(), format!("({l}={r})∨({l}=-({r}))"), "") })
}

/// 数の組 $A=(0,1)$ を、閉包・内部を取る行 $\overline A=[0,1]$ では開区間に（組には閉包が無い）
fn open_interval(page: &Page) -> Option<Form> {
    let row = page.row;
    let (mut lines, mut done) = (Vec::new(), false);
    for l in &page.others {
        let found = l.split_once('=').and_then(|(h, r)| {
            let name = single(h).filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()))?;
            let inner = r.trim().strip_prefix('(')?.strip_suffix(')')?;
            let parts = split(inner, |c| c == ',');
            let [a, b] = parts.as_slice() else { return None };
            let closed = ["conj(", "@cl", "@interior"].iter().any(|w| row.contains(&format!("{w}{name}")) || row.contains(&format!("{w} {name}")) || row.contains(&format!("{w}({name}"))) || row.contains(&format!("{name}^(°)"));
            (closed && number(a)? < number(b)?).then(|| format!("{name}=⦃x∣{}<x<{}⦄", a.trim(), b.trim()))
        });
        done |= found.is_some();
        lines.push(found.unwrap_or_else(|| l.to_string()));
    }
    done.then(|| Form { either: true, ..page.form(lines, row.into(), "上の行の組は、開区間と読みました") })
}

/// 上の行で決めた集合 $A=\{x\in\mathbb Z\mid\lvert x\rvert\le2\}$ を、もう一度書いた行 $A=\{-2,-1,0,1,2\}$
fn same_set(page: &Page) -> Option<Form> {
    let set = |r: &str| r.contains('⦃') && !r.contains(['⇒', '⇔', ';']);
    let definition = |l: &str| l.split_once('=').and_then(|(h, r)| Some((single(h).filter(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()))?, r.trim().to_string())));
    let (name, own) = definition(page.row).filter(|d| set(&d.1))?;
    let at = page.others.iter().position(|l| definition(l).is_some_and(|d| d.0 == name))?;
    let (_, first) = definition(page.others[at]).filter(|d| set(&d.1))?;
    let rest: Vec<String> = page.others.iter().enumerate().filter(|(k, _)| *k != at).map(|(_, l)| l.to_string()).collect();
    if rest.iter().any(|l| definition(l).is_some_and(|d| d.0 == name)) || names(&own).contains(&name) {
        return None;
    }
    Some(Form { drawn: true, keep: true, contrary: Some(format!("上の行の {name} とは違う集合です（偽）")), ..page.form(rest, format!("{first}={own}"), &format!("上の行の {name} と同じ集合です（真）")) })
}

/// 比の条件 $x:y=2:3$・$a:b:c=3:4:5$ を、等式 $3x=2y$ の行に
fn ratios(page: &Page) -> Option<Form> {
    let (mut lines, mut done) = (Vec::new(), false);
    for l in &page.others {
        let pair = l.split_once('=').map(|(a, b)| (split(a, |c| c == ':'), split(b, |c| c == ':'))).filter(|(a, b)| a.len() > 1 && a.len() == b.len() && !l.contains(['⦃', '⟦', '→', '∈', '|', ';', '<', '>', '@', '\'']));
        let Some((a, b)) = pair.filter(|(a, _)| !a.iter().any(|p| p.trim().is_empty() || names(p).is_empty())) else {
            // 連比 x/2=y/3=z/4
            let equal = split(l, |c| c == '=');
            let plain = !l.contains(['⦃', '⟦', '→', '∈', '|', ';', '<', '>', '@', '\'', ',', '_', '^']);
            if equal.len() > 2 && plain && equal.iter().all(|p| names(p).len() == 1 && single(p).is_none()) {
                done = true;
                lines.extend(equal[1..].iter().map(|p| format!("{}={}", equal[0].trim(), p.trim())));
            } else {
                lines.push(l.to_string());
            }
            continue;
        };
        done = true;
        for k in 1..a.len() {
            lines.push(format!("({})*({})=({})*({})", b[k].trim(), a[0].trim(), b[0].trim(), a[k].trim()));
        }
    }
    if !done || page.row.contains([':', '⦃', '⟦', '∈', ';']) || !page.row.contains(['=', '<', '>']) {
        return None;
    }
    let axis = |n: &String| matches!(n.as_str(), "x" | "y" | "z");
    let own = names(page.row);
    if own.iter().any(axis) {
        // 座標の比は、文字に替えて
        if !own.iter().all(axis) {
            return None;
        }
        let letters = ["a", "b", "c"];
        if letters.iter().any(|n| page.params.contains_key(*n) || page.others.iter().any(|l| names(l).iter().any(|m| m == n))) {
            return None;
        }
        let to = |n: &str| ["x", "y", "z"].iter().position(|a| *a == n).map(|k| letters[k].to_string());
        let lines = lines.iter().map(|l| renamed(l, &to)).collect::<Option<Vec<_>>>()?;
        return Some(Form { drawn: true, keep: true, ..page.form(lines, renamed(page.row, &to)?, "上の行の比のとき、両辺が決まる所では、いつでも成り立つ（真）") });
    }
    Some(Form { either: true, ..page.form(lines, page.row.into(), "上の行の比を、等式の条件に直しました") })
}

/// 条件のある正の文字の対数だけの主張
fn given_logarithms(page: &Page) -> Option<Form> {
    let own = names(page.row);
    let conditions: Vec<String> = page.others.iter().filter(|l| names(l).iter().any(|n| own.contains(n))).map(|l| l.to_string()).collect();
    if own.iter().any(|n| page.params.contains_key(n)) {
        return None;
    }
    let (lines, row) = logarithms::rewritten(page.row, &conditions, true)?;
    Some(page.form(lines, row, "上の行を条件に、文字の対数を 1 つの文字に置いて調べました"))
}

/// 上の行 $f(x)=\log_2x$ の $f$ を、中身の式に開いた行。開くものが無ければ None
fn inlined(page: &Page) -> Option<String> {
    let mut row = page.row.to_string();
    let mut done = false;
    for l in page.others.iter().filter(|l| l.contains("log") || l.contains("ln")) {
        let Some((head, body)) = l.split_once('=').filter(|(_, b)| !b.contains(['=', ',', '⦃', '⟦', ';', '<', '>'])) else { continue };
        let t = squeezed(head);
        let Some((f, x)) = t.strip_suffix(')').and_then(|t| t.split_once('(')).filter(|(f, x)| f.len() == 1 && x.len() == 1) else { continue };
        // 内側の呼び出しから順に
        for _ in 0..12 {
            let s = Scan::new(&row)?;
            let Some(k) = (0..s.len_tokens()).rev().find(|k| matches!(s.tok(*k), Some(Tok::Var(n)) if n == f) && s.tok(k + 1) == Some(&Tok::LParen)) else { break };
            let end = s.close(k + 1)?;
            let arg = s.chars(s.start(k + 2), s.start(end));
            let value = renamed(body, &|n| (n == x).then(|| format!("({arg})")))?;
            row = format!("{}({value}){}", s.chars(0, s.start(k)), s.chars(s.end(end), s.len()));
            done = true;
        }
    }
    done.then_some(row)
}

/// 座標の対数の等式 $\log x+\log y=\log xy$: どの座標も、それだけの対数が式の中にあるので、両辺が決まる所では正の数
fn implied_logarithms(page: &Page) -> Option<Form> {
    use crate::functions::Func;
    use crate::parser::Expr;
    let open = inlined(page);
    let row = open.as_deref().unwrap_or(page.row);
    if !["@logbase(", "ln", "log"].iter().any(|w| row.contains(w)) || row.matches('=').count() != 1 || row.contains(['<', '>', '≤', '≥', '≠', ',', '⦃', '⟦', ';', '∈', '⇒', '⇔', '…', '\'']) {
        return None;
    }
    let own = names(row);
    if own.is_empty() || !own.iter().all(|n| matches!(n.as_str(), "x" | "y" | "z") && !page.params.contains_key(n)) || own == ["z"] {
        return None;
    }
    let (l, r) = row.split_once('=')?;
    if single(l).is_some() {
        return None;
    }
    let alone = std::cell::RefCell::new(Vec::new());
    for side in [l, r] {
        let _ = crate::parser::parse(side).ok()?.rewrite(&|e| {
            if let Expr::Call(Func::Ln | Func::Log10, v) = e {
                if let [Expr::Var(n)] = v.as_slice() {
                    alone.borrow_mut().push(n.clone());
                }
            }
            None
        });
    }
    let alone = alone.into_inner();
    if !own.iter().all(|n| alone.contains(n)) {
        return None;
    }
    let positive: Vec<String> = own.iter().map(|n| format!("{n}>0")).collect();
    let (lines, claim) = logarithms::rewritten(row, &positive, true)?;
    let point = if let [n] = own.as_slice() { n.clone() } else { format!("({})", own.join(", ")) };
    Some(Form { drawn: true, keep: true, ..page.form(lines, claim, &format!("両辺が決まるどの {point} でも等しい（真）。恒等式です")) })
}

/// 1 つの積分 `@int(x,A,B)(E)` の、変数・端・中身・後ろ
fn integral(t: &str) -> Option<(String, String, String, String, String)> {
    let rest = t.trim_start().strip_prefix("@int(")?;
    let end = matching(&format!("({rest}"))? - 1;
    let args = split(&rest[..end], |c| c == ',');
    let [v, a, b] = args.as_slice() else { return None };
    let body = rest[end + 1..].trim_start();
    let close = body.starts_with('(').then(|| matching(body)).flatten()?;
    Some((single(v)?, a.trim().into(), b.trim().into(), body[1..close].trim().into(), body[close + 1..].into()))
}

/// $\int_a^bx\,g(x)\,dx$ で $g(a+b-x)=g(x)$ なら $\frac{a+b}2\int_a^bg(x)\,dx$
fn symmetric_integral(row: &str, params: &Params, notes: &mut Vec<String>) -> Option<String> {
    let (v, a, b, body, after) = integral(row)?;
    // 分数の無い式は、今までの道で解ける
    if !(after.trim().is_empty() || after.trim_start().starts_with('=')) || after.contains("@int") || !body.contains('/') || params.contains_key(&v) || !body.contains(&format!("{v} ")) && !body.contains(&format!("({v}")) {
        return None;
    }
    let (lo, hi) = (number(&a)?, number(&b)?);
    if !(lo.is_finite() && hi.is_finite()) || !["sin", "cos"].iter().any(|w| body.contains(w)) || names(&body) != [v.clone()] {
        return None;
    }
    let g = format!("(({body})/({v}))");
    let turned = renamed(&g, &|n| (n == v).then(|| format!("(({a})+({b})-{v})")))?;
    let same = crate::high_rows::always_same(&g, &turned, std::slice::from_ref(&v), params);
    same.then(|| {
        notes.push(format!("{v} を掛けた残りの式は、{v} を端の和から引いた式に替えても同じなので、{v} を端の平均に替えて計算しました"));
        format!("((({a})+({b}))/(2))*@int({v},{a},{b})({g}){after}")
    })
}

/// 平方根の和の分母 $\frac1{\sqrt{x+1}+\sqrt x}$ を有理化する
fn root_denominator(row: &str, notes: &mut Vec<String>) -> Option<String> {
    let (v, a, b, body, after) = integral(row)?;
    let t = squeezed(&body);
    let (top, low) = {
        let inner = crate::views::set_of_sets::bare(&t);
        let end = inner.starts_with('(').then(|| matching(inner)).flatten()?;
        (inner[1..end].to_string(), inner[end + 1..].strip_prefix('/')?.to_string())
    };
    let low = crate::views::set_of_sets::bare(&low).to_string();
    let first = low.strip_prefix("sqrt(")?;
    let end = matching(&format!("({first}"))?;
    let p = &first[..end - 1];
    let rest = &first[end..];
    let (sign, rest) = rest.strip_prefix('+').map(|r| (1, r)).or_else(|| rest.strip_prefix('-').map(|r| (-1, r)))?;
    let q = rest.strip_prefix("sqrt(").and_then(|r| r.strip_suffix(')')).filter(|r| matching(&format!("({r})")) == Some(r.len() + 1))?;
    if !(after.trim().is_empty() || after.trim_start().starts_with('=')) || names(&t) != [v.clone()] {
        return None;
    }
    let other = if sign > 0 { '-' } else { '+' };
    notes.push("分母を有理化して計算しました".into());
    Some(format!("@int({v},{a},{b})((({top})*(sqrt({p}){other}sqrt({q})))/(({p})-({q}))){after}"))
}

/// 始めに書き直す行。どれも、今までは読めなかった書き方
pub(crate) fn spelled(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.starts_with("@int(") {
        return Ok(symmetric_integral(t, sheet.params, notes).or_else(|| root_denominator(t, notes)));
    }
    Ok(trailing_region(t, notes).or_else(|| total_differential(t, notes)))
}

/// 積分の領域を、行の後ろに書いた $\iint_Dx\,dxdy,\quad D:x^2+y^2\le1$
fn trailing_region(t: &str, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@intset(") {
        return None;
    }
    let parts = split(t, |c| c == ',');
    let at = parts.iter().position(|p| {
        let p = p.trim();
        p.split_once([':', '=']).is_some_and(|(n, _)| n.trim().len() == 1 && n.trim().starts_with(|c: char| c.is_ascii_uppercase()))
    })?;
    if at == 0 {
        return None;
    }
    let (name, first) = parts[at].trim().split_once([':', '='])?;
    let name = name.trim();
    let point = ["(x,y,z)", "(x,y)"].into_iter().find(|p| t.contains(&format!("{p}∈{name};")))?;
    let set = first.trim();
    let condition = if let Some(inner) = set.strip_prefix('⦃').and_then(|r| r.strip_suffix('⦄')).filter(|_| at + 1 == parts.len()) {
        let (who, cond) = inner.split_once('∣')?;
        (squeezed(who) == point).then(|| cond.trim().to_string())?
    } else if parts[at].trim()[name.len()..].trim_start().starts_with(':') {
        // 後ろのコンマは、条件の続き
        std::iter::once(set).chain(parts[at + 1..].iter().map(|p| p.trim())).collect::<Vec<_>>().join(",")
    } else {
        return None;
    };
    if !condition.contains(['<', '>', '≤', '≥']) {
        return None;
    }
    notes.push(format!("{name} は、後ろに書いた領域と読みました"));
    Some(parts[..at].join(",").trim().replace(&format!("{point}∈{name};"), &format!("{point},{condition};")).replace(&format!("{point},{point},"), &format!("{point},")))
}

/// 全微分の形の微分方程式 $M\,dx+N\,dy=0$ を $M+Ny'=0$ に
fn total_differential(t: &str, notes: &mut Vec<String>) -> Option<String> {
    let (left, right) = t.split_once('=')?;
    if right.trim() != "0" || !left.contains("dx") || !left.contains("dy") || left.contains(['@', '∧', '{', '⟦', '⦃', ',', '<', '>', '\'']) {
        return None;
    }
    let mut pieces: Vec<(char, String)> = Vec::new();
    let (mut depth, mut now, mut sign) = (0i32, String::new(), '+');
    for c in left.chars() {
        depth += i32::from(c == '(') - i32::from(c == ')');
        if depth == 0 && matches!(c, '+' | '-' | '−') {
            if !now.trim().is_empty() {
                pieces.push((sign, std::mem::take(&mut now)));
            }
            sign = if c == '+' { '+' } else { '-' };
        } else {
            now.push(c);
        }
    }
    pieces.push((sign, now));
    let (mut m, mut n) = (String::new(), String::new());
    for (sign, p) in pieces {
        let p = p.trim();
        let (out, body) = p.strip_suffix("dx").map(|b| (&mut m, b)).or_else(|| p.strip_suffix("dy").map(|b| (&mut n, b)))?;
        let body = body.trim();
        if body.contains("dx") || body.contains("dy") || body.ends_with(['/', '^', '_']) {
            return None;
        }
        out.push_str(&format!("{sign}({})", if body.is_empty() { "1" } else { body }));
    }
    // 係数に、座標 x・y のほかの文字（決めていない関数など）があれば、微分形式の行
    if m.is_empty() || n.is_empty() || names(&m).iter().chain(&names(&n)).any(|v| !matches!(v.as_str(), "x" | "y")) {
        return None;
    }
    notes.push("M dx + N dy = 0 は、微分方程式 M + N y′ = 0 と読みました".into());
    Some(format!("({})+({})y'=0", m.trim_start_matches('+'), n.trim_start_matches('+')))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rewritten(src: &str, row: &str) -> Vec<(String, String)> {
        alternatives(src, row, &Params::new()).into_iter().map(|f| (f.src, f.row)).collect()
    }

    #[test]
    fn rows_are_written_in_another_way() {
        assert_eq!(rewritten("x=r cos theta , y=r sin theta", "@det(@jacobianof((x,y),r,theta)) =r")[0].0, "x=r cos theta\ny=r sin theta");
        assert_eq!(rewritten("u= sin x cos 2t", "@diff(t,2) u =4 @diff(x,2) u")[0].0, "u(x,t)=sin x cos 2t");
        let z = &rewritten("z=x^(2)y^(3)", "@diff(x) @diff(y) z =6xy^(2)")[0];
        assert_eq!((z.0.as_str(), z.1.replace("  ", " ").as_str()), ("f(x,y)=x^(2)y^(3)", "@diff(x) @diff(y) f =6xy^(2)"));
        // グラフを描くだけの行・条件の無い行
        assert!(rewritten("x^(2)+y^(2)=1", "y=x^(2)").is_empty());
        assert!(rewritten("", "x^(2)+y^(2)=1").is_empty());
    }

    #[test]
    fn regions_and_differentials_are_spelled_out() {
        let spell = |t: &str| trailing_region(t, &mut Vec::new()).or_else(|| total_differential(t, &mut Vec::new()));
        assert_eq!(spell("(2xy+1)dx+x^(2)dy=0").as_deref(), Some("((2xy+1))+((x^(2)))y'=0"));
        assert_eq!(spell("y dx-x dy=0").as_deref(), Some("((y))+(-(x))y'=0"));
        for t in ["f dx+g dy=0", "dx∧dy=0", "x dx=0", "x dx+y dy=1", "a dx+b dy=0"] {
            assert_eq!(spell(t), None, "{t}");
        }
        let d = spell("@intset((x,y),(x,y)∈D; {d_x},{d_y})(x) , D:0<=x<=1, 0<=y<=x").unwrap();
        assert_eq!(d, "@intset((x,y),0<=x<=1,0<=y<=x; {d_x},{d_y})(x)");
    }
}
