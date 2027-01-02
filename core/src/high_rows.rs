//! 複素数・四元数・高い次元の宣言の、まだ読めなかった書き方（担当 cx7）。どれも、今までの道が読む文に**書き直して**渡すか、
//! 今までの道が誤りにした行だけを受ける。読めていた行の答えは変えない。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`ranges`] | 文字の範囲だけの行 $a>0$・$\Re s>1$ と、それを条件に使う行。行の後ろの条件 $\sqrt{a^2}=a\ (a>0)$・$a>0\Rightarrow\dots$ も同じ |
//! | [`inline`] | 1 行に並べた宣言と条件 $(z,w)\in\mathbb C^2,\ \lvert z\rvert^2+\lvert w\rvert^2=1$・$p\in\mathbb R^4,\ \lVert p\rVert=1$、球面への所属 $(z,w)\in S^3$ |
//! | [`frames`] | 列の直交する行列の全体 $U\in\mathbb R^{4\times2},\ U^\top U=I$ と、その次元 |
//! | [`definite`] | 決めていない文字の入った行列の順序 $M\succ0$・$M\succeq0$ を、文字の条件の領域に |
//! | [`numbered_curves`] | とびとびの座標との組 $(x,k)\in\mathbb R\times\mathbb Z$ の下の $y=x^2+k$（番号ごとの曲線） |
//! | [`poles`] | 番号を文字のままにした $\operatorname{Res}_{z=-n}\Gamma(z)$ |
//! | [`volumes`] | $n$ 次元の球・球面・立方体の体積 $\operatorname{vol}(B^4)$・$\mu(\{x\in\mathbb R^4\mid\lVert x\rVert\le1\})$ |
//!
//! 四元数の値の行は [`crate::textbook::quaternion_rows`]、$\Gamma$・$\zeta$ の極は [`crate::exact::known_poles`]。

use crate::equation::Plot;
use crate::eval::Params;

mod definite;
mod frames;
mod asides;
mod inline;
mod numbered_curves;
mod poles;
mod ranges;
pub(crate) use ranges::range_set;
mod same_sides;
mod volumes;

type Drawn = Result<Plot, String>;

/// 式の一覧 `src` と、これから読む行を、ほかの段より先に書き直す（[`crate::generic::install`] の頭）。読む形が無ければ None
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    inline::notes();
    let mut now: Option<String> = None;
    for step in [frames::open, poles::open, volumes::open, crate::textbook::quaternion_rows::open, inline::open, numbered_curves::open] {
        if let Some(t) = step(now.as_deref().unwrap_or(src), rows, params) {
            now = Some(t);
        }
    }
    now
}

/// ほかの行に、その文字が出てくるか（$\alpha=1+i$ の下の $\alpha^2=2$ は、方程式でなく主張）
pub(crate) fn mentioned(source: &str, letter: &str) -> bool {
    others(source).iter().any(|l| crate::generic::Scan::new(l).is_some_and(|s| s.names().iter().any(|n| n == letter)))
}

/// `l` と `r` が、両辺の決まるどの文字の値でも等しいと示せるか
pub(crate) fn always_same(l: &str, r: &str, free: &[String], params: &Params) -> bool {
    same_sides::always(l, r, free, params)
}

/// ほかの行が範囲を宣言している文字か（[`ranges`]）。その文字の等式は、範囲の中の全部の値についての主張
pub(crate) fn ranged(source: &str, letter: &str, params: &Params) -> bool {
    ranges::ranged(source, letter, params)
}

/// 行の答え `old`（今までの道）を受けて、誤りの行と、文字の条件で決まる行に答える。`again` は、書き直した文を今までの道で読む
pub(crate) fn settle(source: &str, params: &Params, old: Drawn, again: &dyn Fn(&str) -> Drawn) -> Drawn {
    if let Ok(plot) = &old {
        // 先の段か図そのものが、真偽を答えた行か
        let judged = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label()).contains(['真', '偽']);
        inline::notes().iter().chain(&crate::textbook::quaternion_rows::notes()).for_each(|n| crate::expand::add_note(n));
        asides::note(source, params);
        crate::first_sight::after::notes(source, params, judged);
        // `claim.rs` が図の種類に「恒等式」と書いた行には、添えない
        let told = crate::expand::kind_label().is_some_and(|k| k.contains("恒等式"));
        let same = if told { None } else { same_sides::identity(source, params, judged) };
        for n in [same, same_sides::again(source, params)].into_iter().flatten() {
            crate::expand::add_note(&n);
        }
    } else if let Some(kind) = (source.matches('⇔').count() < 2 && !matches!(&old, Err(e) if e.contains("もう定義されています"))).then(|| asides::verdict(source, params)).flatten() {
        // x=(-1)^n π/6+nπ のように、図を描けない条件の入った同値
        return said(kind);
    }
    if let (Err(e), Some((text, note, dims))) = (&old, inline::alone(source)) {
        return match again(&text) {
            Ok(p) => {
                crate::expand::add_note(&note);
                Ok(p)
            }
            Err(_) => Err(format!("{e}（次元を {dims} 以上にしてください。断面か射影で見られます）")),
        };
    }
    // 座標の無い等式の誤りのうち、点の成分の主張 a_2=2
    if let (true, Some(claim)) = (old.is_err(), old.as_ref().err().filter(|e| e.contains("のどれかを使った式に")).and_then(|_| crate::one_line_rules::component(source, params))) {
        if let Ok(p) = again(&claim) {
            return Ok(p);
        }
    }
    if let Some(p) = definite::row(source, params, old.is_err(), again) {
        return p;
    }
    match ranges::settle(source, params, old, again) {
        // 文字だけの「ならば」$\alpha+\beta=3\land\alpha\beta=2\Rightarrow\dots$ は、どの値でもの主張
        Err(e) => match asides::letters_only(source, params) {
            Some((text, note)) => again(&text).inspect(|_| crate::expand::add_note(&note)).map_err(|_| e),
            None => Err(e),
        },
        done => done,
    }
}

/// 種類の文だけの行（描く図形は無い）
fn said(kind: String) -> Drawn {
    crate::expand::clear_notes();
    crate::expand::set_kind(kind);
    Ok(Plot::Multi(Vec::new()))
}

/// 一覧の行（これから読む行のほか）
pub(crate) fn others(source: &str) -> Vec<String> {
    crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).filter(|l| l != source.trim()).collect()
}

/// 値の決まっていない文字か（座標・媒介変数・角度の名前は、図の変数）
fn undecided(name: &str, params: &Params) -> bool {
    !params.contains_key(name) && !crate::expand::is_defined(name) && crate::equation::coord_index(name).is_none() && !matches!(name, "theta" | "phi" | "I" | "O" | "E" | "T" | "NA")
}

/// 計算エンジンの文を、画面の字に近く
fn shown(text: &str) -> String {
    let mut t: String = text.split_whitespace().collect::<Vec<_>>().join(" ").replace(">=", " ≥ ").replace("<=", " ≤ ").replace('-', "−");
    for (a, b) in [("pi", "π"), ("^(2)", "²"), ("^(3)", "³")] {
        t = t.replace(a, b);
    }
    // ((1)/(2)) → 1/2
    let c: Vec<char> = t.chars().collect();
    if let Some(inner) = t.strip_prefix("((").and_then(|r| r.strip_suffix("))")).filter(|_| c.len() < 16) {
        if let Some((p, q)) = inner.split_once(")/(").filter(|(p, q)| [p, q].iter().all(|s| s.chars().all(|c| c.is_alphanumeric()))) {
            return format!("{p}/{q}");
        }
    }
    t
}
