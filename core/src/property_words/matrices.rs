//! 行列の言葉を、定義の式に。
//!
//! | 言葉 | 定義 |
//! |---|---|
//! | 対称・交代（歪対称）・直交 | $A^{\mathsf T}=A$・$A^{\mathsf T}=-A$・$A^{\mathsf T}A=I$ |
//! | エルミート・歪エルミート・ユニタリ・正規 | $A^\dagger=A$・$A^\dagger=-A$・$A^\dagger A=I$・$A^\dagger A=AA^\dagger$ |
//! | 冪零・冪等・対合 | $\exists k\ A^k=O$（$n$ 次なら $A^n=O$ と同じ）・$A^2=A$・$A^2=I$ |
//! | 対角・上三角・下三角 | $i\ne j$・$i>j$・$i<j$ の成分が 0 |
//! | 正定値・半正定値・負定値・半負定値 | $\forall x\ne0\ x^{\mathsf T}Ax>0$ など（複素数の成分があれば $A\succ0$） |
//! | 不定値 | $\exists x\ x^{\mathsf T}Ax>0\land\exists y\ y^{\mathsf T}Ay<0$ |
//! | $A$ と $B$ は可換・相似 | $AB=BA$・$\exists P\ (\det P\ne0\land P^{-1}AP=B)$ |
//! | $\lambda$ は $A$ の固有値・$v$ は $A$ の固有ベクトル | $\det(A-\lambda I)=0$・$v\ne0\land\exists\lambda\ Av=\lambda v$ |
//! | 対角化可能 | $\exists P\ \exists a,b\ (\det P\ne0\land AP=P\operatorname{diag}(a,b))$。3 次からは、固有値と固有空間の次元の計算で |
//! | $A$ の階数・行列式・トレースは … | $\operatorname{rank}A=2$・$\det A\ne0$・$\operatorname{tr}A=5$ |

use super::*;

#[derive(Clone, Copy, PartialEq)]
enum Word {
    Symmetric,
    Skew,
    Orthogonal,
    Unitary,
    Hermitian,
    SkewHermitian,
    Normal,
    Nilpotent,
    Idempotent,
    Involution,
    Diagonal,
    Upper,
    Lower,
    Identity,
    Zero,
    Regular,
    Singular,
    Rotation,
    /// 正か・0 を許すか
    Definite(bool, bool),
    Indefinite,
}

/// 言葉（「行列」を付けた形も読む）
const WORDS: &[(&[&str], Word)] = &[
    (&["対称", "symmetric"], Word::Symmetric),
    (&["交代", "歪対称", "反対称", "skewsymmetric", "skew-symmetric", "antisymmetric"], Word::Skew),
    (&["直交", "orthogonal"], Word::Orthogonal),
    (&["ユニタリ", "ユニタリー", "unitary"], Word::Unitary),
    (&["エルミート", "自己随伴", "hermitian", "Hermitian", "selfadjoint", "self-adjoint"], Word::Hermitian),
    (&["歪エルミート", "反エルミート", "skewHermitian", "skew-Hermitian", "skew-hermitian"], Word::SkewHermitian),
    (&["正規", "normal"], Word::Normal),
    (&["冪零", "べき零", "ベキ零", "nilpotent"], Word::Nilpotent),
    (&["冪等", "べき等", "ベキ等", "射影", "idempotent"], Word::Idempotent),
    (&["対合", "involutory"], Word::Involution),
    (&["対角", "diagonal"], Word::Diagonal),
    (&["上三角", "uppertriangular"], Word::Upper),
    (&["下三角", "lowertriangular"], Word::Lower),
    (&["単位", "identity", "theidentity"], Word::Identity),
    (&["零", "ゼロ", "zero", "thezero"], Word::Zero),
    (&["正則", "可逆", "regular", "invertible", "nonsingular"], Word::Regular),
    (&["非正則", "特異", "singular"], Word::Singular),
    (&["回転", "rotation"], Word::Rotation),
    (&["正定値", "正値", "正定符号", "positivedefinite", "positive-definite"], Word::Definite(true, false)),
    (&["半正定値", "非負定値", "positivesemidefinite", "positive-semidefinite"], Word::Definite(true, true)),
    (&["負定値", "負定符号", "negativedefinite", "negative-definite"], Word::Definite(false, false)),
    (&["半負定値", "非正定値", "negativesemidefinite", "negative-semidefinite"], Word::Definite(false, true)),
    (&["不定値", "不定符号", "不定", "indefinite"], Word::Indefinite),
];

/// 「…行列」の「行列」「な行列」を外した言葉と、行列と書いてあったか
fn stem(word: &str) -> (&str, bool) {
    for tail in ["な行列", "行列", "matrix"] {
        if let Some(w) = word.strip_suffix(tail) {
            return (w, true);
        }
    }
    (word, false)
}

fn vocabulary(word: &str) -> Option<(Word, bool)> {
    let (w, matrix) = stem(word);
    WORDS.iter().find(|(names, _)| is(w, names)).map(|x| (x.1, matrix))
}

const SHAPE: &str = "((1, 2), (2, 3)) のような行列";

/// 主語の行列の大きさ。行列でなければ None（「行列」と書いてあれば、決める行を頼む）
fn square(sheet: &Sheet, m: &str, said: bool, word: &str) -> Result<Option<usize>, String> {
    if !clean(m) {
        return Ok(None);
    }
    match sheet.kind(m) {
        Kind::Matrix(r, c) if r == c => Ok(Some(r)),
        Kind::Matrix(r, c) => Err(format!("{} は {r}×{c} の行列なので、正方行列の性質「{word}」は調べられません", show(m))),
        _ if said => sheet.known(m, SHAPE).map(|()| None),
        _ => Ok(None),
    }
}

/// 成分の条件 `i≠j ⇒ A_(i,j)=0`
fn entries(sheet: &Sheet, m: &str, n: usize, rel: &str) -> Result<String, String> {
    let held = |i: usize, j: usize| match rel {
        "≠" => i != j,
        ">" => i > j,
        _ => i < j,
    };
    // 名前だけなら成分の番号で。式なら、単位ベクトルではさんだ値で
    if name_of(m).is_some_and(|v| sheet.bound(&v).is_none()) {
        let l = sheet.fresh(&["p", "q", "m", "n", "j", "k"], 2, &[m])?;
        let all = format!("⦃{}⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
        return Ok(format!("@forall({0}∈{all}) @forall({1}∈{all}) {0}{rel}{1}⇒{m}_({0},{1})=0", l[0], l[1]));
    }
    let unit = |k: usize| format!("({})", (0..n).map(|j| if j == k { "1" } else { "0" }).collect::<Vec<_>>().join(","));
    let parts: Vec<String> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).filter(|(i, j)| held(*i, *j)).map(|(i, j)| format!("({}·({}*{})=0)", unit(i), wrap(m), unit(j))).collect();
    Ok(parts.join("∧"))
}

fn property(sheet: &mut Sheet, w: Word, m: &str, n: usize) -> Result<String, String> {
    let (a, s) = (wrap(m), show(m));
    let zero = if n > 1 { "O" } else { "0" };
    let (text, by) = match w {
        Word::Symmetric => (format!("{a}^(T)={a}"), format!("{s}^T = {s}")),
        Word::Skew => (format!("{a}^(T)=-{a}"), format!("{s}^T = −{s}")),
        Word::Orthogonal => (format!("{a}^(T)*{a}=I"), format!("{s}^T {s} = I")),
        Word::Unitary => (format!("{a}^(†)*{a}=I"), format!("{s}^† {s} = I（{s}^† は共役転置）")),
        Word::Hermitian => (format!("{a}^(†)={a}"), format!("{s}^† = {s}（{s}^† は共役転置）")),
        Word::SkewHermitian => (format!("{a}^(†)=-{a}"), format!("{s}^† = −{s}（{s}^† は共役転置）")),
        Word::Normal => (format!("{a}^(†)*{a}={a}*{a}^(†)"), format!("{s}^† {s} = {s} {s}^†（{s}^† は共役転置）")),
        Word::Nilpotent => (format!("{a}^({n})={zero}"), format!("∃k {s}^k = O（{n} 次の行列では {s}^{n} = O と同じ）")),
        Word::Idempotent => (format!("{a}^(2)={a}"), format!("{s}^2 = {s}")),
        Word::Involution => (format!("{a}^(2)=I"), format!("{s}^2 = I")),
        Word::Diagonal => (entries(sheet, m, n, "≠")?, "i ≠ j の (i, j) 成分がすべて 0".into()),
        Word::Upper => (entries(sheet, m, n, ">")?, "i > j の (i, j) 成分がすべて 0".into()),
        Word::Lower => (entries(sheet, m, n, "<")?, "i < j の (i, j) 成分がすべて 0".into()),
        Word::Identity => (format!("{a}=I"), format!("{s} = I")),
        Word::Zero => (format!("{a}={zero}"), format!("{s} = O")),
        Word::Regular => (format!("@det {a}≠0"), format!("逆行列がある（det {s} ≠ 0 と同じ）")),
        Word::Singular => (format!("@det {a}=0"), format!("逆行列がない（det {s} = 0 と同じ）")),
        Word::Rotation => (format!("({a}^(T)*{a}=I)∧(@det {a}=1)"), format!("{s}^T {s} = I かつ det {s} = 1")),
        Word::Indefinite if sheet.complex(m) => (format!("({a}^(†)={a})∧¬({a}⪰0)∧¬({a}⪯0)"), format!("エルミート行列で、x^† {s} x が正になるベクトル x も、負になるベクトル x もある")),
        Word::Indefinite => {
            let l = sheet.fresh(&["x", "v", "u", "y", "w"], 1, &[m])?.remove(0);
            (format!("(@exists({l}∈ℝ^({n})) {l}^(T){a}{l}>0)∧(@exists({l}∈ℝ^({n})) {l}^(T){a}{l}<0)"), format!("{l}^T {s} {l} が正になるベクトル {l} も、負になるベクトル {l} もある"))
        }
        Word::Definite(up, weak) => {
            let sign = match (up, weak) {
                (true, false) => (">", "＞", "≻"),
                (true, true) => (">=", "≧", "⪰"),
                (false, false) => ("<", "＜", "≺"),
                (false, true) => ("<=", "≦", "⪯"),
            };
            if sheet.complex(m) {
                let by = format!("エルミート行列で、0 でないどのベクトル x でも x^† {s} x {} 0", sign.1);
                (format!("{a}{}0", sign.2), by)
            } else {
                let x = sheet.fresh(&["x", "v", "u", "y", "w"], 1, &[m])?.remove(0);
                let nonzero = if weak { "" } else { "≠0⇒" };
                let head = if weak { String::new() } else { format!("{x}{nonzero}") };
                (format!("@forall({x}∈ℝ^({n})) {head}{x}^(T){a}{x}{}0", sign.0), format!("0 でないどのベクトル {x} でも {x}^T {s} {x} {} 0", sign.1))
            }
        }
    };
    sheet.by(by);
    Ok(text)
}

/// 対角化可能（範囲を書かなければ、実数と複素数で答えが同じときだけ真偽を言う）
fn diagonalizable(sheet: &mut Sheet, s: &Said) -> Text {
    let word = stem(&s.word).0;
    let Some(rest) = ["対角化可能", "対角化できる", "diagonalizable"].iter().find_map(|w| word.strip_suffix(w)) else { return Ok(None) };
    let real = match rest {
        "" => None,
        "実数の範囲で" | "ℝ上で" | "実数上で" | "ℝの上で" | "実数体上で" => Some(true),
        "複素数の範囲で" | "ℂ上で" | "複素数上で" | "ℂの上で" | "複素数体上で" => Some(false),
        _ => return Ok(None),
    };
    let m = stated(s.subject);
    let Some(n) = square(sheet, m, true, "対角化可能")? else { return Ok(None) };
    if !sheet.whole {
        // ほかの文の中では、定義の式で
        let l = sheet.fresh(&["a", "b", "c", "d", "p", "q", "s", "t"], n, &[m])?;
        let p = sheet.fresh(&["P", "Q", "S", "T"], 1, &[m])?.remove(0);
        let rows: Vec<String> = (0..n).map(|i| (0..n).map(|j| if i == j { l[i].as_str() } else { "0" }).collect::<Vec<_>>().join(",")).collect();
        sheet.by(format!("正則な行列 {p} と対角行列 D で、{} {p} = {p} D となるものがある（実数の範囲で）", show(m)));
        let some: String = l.iter().map(|v| format!("@exists({v}) ")).collect();
        return Ok(Some(format!("@exists({p}∈M_{n}(ℝ)) {some}@det {p}≠0∧{}*{p}={p}*⟦{}⟧", wrap(m), rows.join(";"))));
    }
    // 固有値ごとに、固有空間の次元が重複度と同じか。固有値がすべて実数か
    let found = sheet.page.with(m, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = crate::expand::expand(&e, sheet.page.params)?;
        let budget = crate::exact::Budget::new(20_000_000);
        let known = (|| {
            let m = crate::exact::matrix::EMat::of_term(&crate::exact::term_of(&e, sheet.page.params)?)?;
            // 実数の対称行列は、いつも直交行列で対角化できる
            let n = m.rows;
            let same = |a: &crate::exact::term::Term, b: &crate::exact::term::Term| crate::exact::ball::is_zero(&crate::exact::term::add(vec![a.clone(), crate::exact::term::neg(b.clone())]), &mut Vec::new()) == Some(true);
            let real = m.a.iter().all(|t| crate::complex_rows::number(t).is_some_and(|v| v.im == 0.0));
            if real && (0..n).all(|i| (0..i).all(|j| same(m.at(i, j), m.at(j, i)))) {
                return Some((true, true));
            }
            let e = crate::exact::eigen::eigen(&m, 12, &budget).ok()?;
            let full = e.groups.iter().all(|g| g.vectors.len() == g.mult);
            let real: Option<Vec<bool>> = e.groups.iter().map(|g| crate::exact::roots::real_roots_f64(&g.factor, &budget).ok().map(|r| r.len() as i64 == g.factor.deg())).collect();
            Some((full, real?.iter().all(|r| *r)))
        })();
        Ok(known)
    })?;
    let Some((full, all_real)) = found else { return Err(format!("{} が対角化できるかを、式の計算では決められませんでした（成分が分数の行列なら決められます）", show(m))) };
    sheet.by(format!("正則な行列 P で、P^(−1) {} P が対角行列になるものがある", show(m)));
    if !full {
        return sheet.verdict(false, "固有空間の次元が、固有値の重複度より小さいものがあります").map(Some);
    }
    match (all_real, real) {
        (true, _) => sheet.verdict(true, "固有値がすべて実数で、固有ベクトルが一次独立に次数の数だけあります").map(Some),
        (false, Some(true)) => sheet.verdict(false, "実数でない固有値があります").map(Some),
        (false, Some(false)) => sheet.verdict(true, "複素数の範囲で、固有ベクトルが一次独立に次数の数だけあります").map(Some),
        (false, None) => Err(format!("{0} は、複素数の範囲では対角化できますが、実数でない固有値があるので、実数の範囲では対角化できません。「{0} は実数の範囲で対角化可能」か「{0} は複素数の範囲で対角化可能」と書くと、真偽を答えます", show(m))),
    }
}

/// 固有値・固有ベクトル
fn eigen(sheet: &mut Sheet, s: &Said) -> Text {
    if let Some(rest) = cut(&s.rest, &["の固有ベクトル"]).or_else(|| s.rest.trim_start_matches("an").strip_prefix("eigenvectorof")) {
        let v = unlabelled(s.subject);
        if !clean(v) {
            return Ok(None);
        }
        // 「A の固有値 3 に属する固有ベクトル」
        let (m, value) = match cut(rest, &["に属する", "に対する", "に対応する"]).or(Some(rest)).and_then(|r| r.split_once("の固有値")) {
            Some((m, l)) => (m.trim(), Some(l.trim().to_string())),
            None => (rest.trim(), None),
        };
        return vector(sheet, v, unlabelled(m), value);
    }
    // 「A の固有値 3 に属する固有ベクトル」（「の」が無い）
    if let Some(rest) = cut(&s.rest, &["固有ベクトル"]) {
        let Some((m, l)) = cut(rest, &["に属する", "に対する", "に対応する"]).and_then(|r| r.split_once("の固有値")) else { return Ok(None) };
        return vector(sheet, unlabelled(s.subject), unlabelled(m), Some(l.trim().to_string()));
    }
    if let Some(m) = cut(&s.rest, &["の固有値"]).or_else(|| s.rest.trim_start_matches("an").strip_prefix("eigenvalueof")) {
        let (m, l) = (unlabelled(m), stated(s.subject));
        let values = listed(l);
        if values.is_empty() || !values.iter().all(|v| clean(v)) || square(sheet, m, true, "固有値")?.is_none() {
            return Ok(None);
        }
        sheet.by(format!("{0} v = λ v となる v ≠ 0 がある（det({0} − λI) = 0 と同じ）", show(m)));
        let parts: Vec<String> = values.iter().map(|l| format!("@det ({}-({l})*I)=0", wrap(m))).collect();
        return Ok(Some(if parts.len() == 1 { parts.into_iter().next().unwrap_or_default() } else { parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧") }));
    }
    // 「A の固有値は 1 と 3」
    if let Some(m) = cut(s.subject, &["の固有値", "のすべての固有値"]) {
        let m = unlabelled(m);
        let values = listed(&s.rest);
        if values.is_empty() || !values.iter().all(|v| clean(v)) || square(sheet, m, true, "固有値")?.is_none() {
            return Ok(None);
        }
        let Some(n) = square(sheet, m, true, "固有値")? else { return Ok(None) };
        sheet.by(format!("書いてある数がどれも {0} の固有値（det({0} − λI) = 0 の解）で、ほかに固有値が無い（全部の ({0} − λI) の積の {n} 乗が O）", show(m)));
        let shift: Vec<String> = values.iter().map(|v| format!("({}-({v})*I)", wrap(m))).collect();
        let roots: Vec<String> = shift.iter().map(|a| format!("(@det {a}=0)")).collect();
        return Ok(Some(format!("{}∧(({})^({n})=O)", roots.join("∧"), shift.join("*"))));
    }
    Ok(None)
}

fn vector(sheet: &mut Sheet, v: &str, m: &str, value: Option<String>) -> Text {
    sheet.known(v, "(1, 1)")?;
    if square(sheet, m, true, "固有ベクトル")?.is_none() || !matches!(sheet.kind(v), Kind::Vector(_)) {
        return Ok(None);
    }
    if let Some(l) = value {
        sheet.by(format!("{0} ≠ 0 かつ {1} {0} = {2} {0}", show(v), show(m), show(&l)));
        return Ok(Some(format!("({}≠0)∧({}*{}=({l})*{})", wrap(v), wrap(m), wrap(v), wrap(v))));
    }
    let l = sheet.fresh(&["lambda", "mu", "t", "s"], 1, &[m, v])?.remove(0);
    let l = if l.len() > 1 { format!("{{{l}}}") } else { l };
    let range = if sheet.complex(m) || sheet.complex(v) { "∈ℂ" } else { "" };
    sheet.by(format!("{0} ≠ 0 かつ {1} {0} = λ {0} となる数 λ がある", show(v), show(m)));
    Ok(Some(format!("({}≠0)∧(@exists({l}{range}) {}*{}={l}*{})", wrap(v), wrap(m), wrap(v), wrap(v))))
}

/// 式の値の、分数だけの行列
pub(super) fn rational(sheet: &Sheet, m: &str) -> Option<Vec<Vec<crate::exact::num::Rat>>> {
    sheet
        .page
        .with(m, |t| {
            let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
            let e = crate::expand::expand(&e, sheet.page.params)?;
            Ok(crate::exact::term_of(&e, sheet.page.params).and_then(|t| crate::exact::matrix::EMat::of_term(&t)))
        })
        .ok()
        .flatten()
        .and_then(|m| (0..m.rows).map(|i| (0..m.cols).map(|j| m.at(i, j).as_rat().cloned()).collect()).collect())
}

/// 分数の行列の階数
fn rational_rank(mut m: Vec<Vec<crate::exact::num::Rat>>) -> usize {
    let cols = m.first().map_or(0, Vec::len);
    let mut rank = 0;
    for c in 0..cols {
        let Some(k) = (rank..m.len()).find(|&k| !m[k][c].is_zero()) else { continue };
        m.swap(rank, k);
        let top = m[rank].clone();
        for row in m.iter_mut().skip(rank + 1) {
            if row[c].is_zero() {
                continue;
            }
            let q = &row[c] / &top[c];
            for j in c..cols {
                if !top[j].is_zero() {
                    row[j] = &row[j] - &(&q * &top[j]);
                }
            }
        }
        rank += 1;
    }
    rank
}

/// 分数の行列 A・B が相似か。写像 $X\mapsto AX-XB$・$AX-XA$・$BX-XB$ の階数が 3 つとも同じことと同値
/// （体を広げても変わらないので、実数の P でも複素数の P でも同じ答え）
fn similarity(sheet: &mut Sheet, a: &str, b: &str) -> Text {
    let (Some(x), Some(y)) = (rational(sheet, a), rational(sheet, b)) else { return Ok(None) };
    let n = x.len();
    if n == 0 || n > 6 || y.len() != n || x.iter().chain(&y).any(|r| r.len() != n) {
        return Ok(None);
    }
    let zero = crate::exact::num::Rat::ZERO;
    // (A ⊗ I − I ⊗ Bᵀ) の行
    let rank = |p: &[Vec<crate::exact::num::Rat>], q: &[Vec<crate::exact::num::Rat>]| {
        let rows = (0..n * n)
            .map(|r| {
                let (i, j) = (r / n, r % n);
                (0..n * n)
                    .map(|c| {
                        let (k, l) = (c / n, c % n);
                        let left = if j == l { p[i][k].clone() } else { zero.clone() };
                        let right = if i == k { q[l][j].clone() } else { zero.clone() };
                        &left - &right
                    })
                    .collect()
            })
            .collect();
        rational_rank(rows)
    };
    let (ab, aa, bb) = (rank(&x, &y), rank(&x, &x), rank(&y, &y));
    let (s, t) = (show(a), show(b));
    sheet.by(format!("正則な行列 P で、P^(−1) {s} P = {t} となるものがある"));
    let dims = [ab, aa, bb].map(|r| n * n - r);
    let why = format!("{s}X = X{t}、{s}X = X{s}、{t}X = X{t} の解 X の空間の次元は {}、{}、{} で、3 つが同じときだけ相似です", dims[0], dims[1], dims[2]);
    sheet.verdict(ab == aa && aa == bb, &why).map(Some)
}

/// 相似・対角化の定義の文 $\exists P\ (\det P\ne0\land P^{-1}AP=B)$・$\exists P\,\exists a,b\ (\dots=\begin{pmatrix}a&0\\0&b\end{pmatrix})$。
/// $AP=PB$・$A=PBP^{-1}$・$P\in GL_n$ の書き方も
pub(super) fn conjugate(sheet: &mut Sheet, t: &str) -> Text {
    let mut rest = t.trim();
    let (mut size, mut numbers) = (None, Vec::new());
    let mut regular = false;
    while let Some(r) = rest.strip_prefix("@exists") {
        let Some(end) = matching(r) else { return Ok(None) };
        let (name, range) = r[1..end].split_once('∈').unwrap_or((&r[1..end], ""));
        let Some(name) = name_of(name) else { return Ok(None) };
        let space = tight(range);
        match (Sheet::kind_in(range), &size) {
            (Kind::Matrix(n, m), None) if n == m && (space.contains("(ℝ)") || space.starts_with("ℝ^")) => {
                regular = space.contains("GL_");
                size = Some((name, n));
            }
            (Kind::Number, _) if matches!(space.as_str(), "" | "ℝ" | "[-∞,∞]") => numbers.push(name),
            _ => return Ok(None),
        }
        rest = r[end + 1..].trim();
    }
    let Some((p, n)) = size else { return Ok(None) };
    let mut equation = None;
    for part in split(bare(rest), |c| c == '∧') {
        let part = bare(part);
        let word = tight(part);
        if [format!("@det{p}≠0"), format!("@det({p})≠0"), format!("{{invertible}}({p})")].contains(&word) {
            regular = true;
        } else if equation.is_none() {
            equation = Some(part);
        } else {
            return Ok(None);
        }
    }
    let Some((l, r)) = equation.filter(|_| regular).and_then(|e| e.split_once('=')).filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
    let (Some((l, lf, lt)), Some((r, rf, rt))) = (peeled(l, &p), peeled(r, &p)) else { return Ok(None) };
    // P⁻¹AP = B・A = PBP⁻¹・AP = PB（左右は入れ替えてよい）
    let (a, b) = match ((lf, lt), (rf, rt)) {
        ((-1, 1), (0, 0)) | ((0, 1), (1, 0)) | ((0, 0), (1, -1)) => (l, r),
        ((0, 0), (-1, 1)) | ((1, 0), (0, 1)) | ((1, -1), (0, 0)) => (r, l),
        _ => return Ok(None),
    };
    if numbers.is_empty() {
        if ![&a, &b].iter().all(|m| sheet.kind(m) == Kind::Matrix(n, n)) {
            return Ok(None);
        }
        return similarity(sheet, &a, &b);
    }
    // 対角成分が別々の動く文字の、対角行列
    let Some(cells) = bare(&b).strip_prefix('⟦').and_then(|b| b.strip_suffix('⟧')) else { return Ok(None) };
    let rows: Vec<Vec<&str>> = split(cells, |c| c == ';').into_iter().map(|r| split(r, |c| c == ',')).collect();
    let mut seen: Vec<String> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        for (j, x) in row.iter().enumerate() {
            match name_of(x) {
                Some(v) if i == j && numbers.contains(&v) && !seen.contains(&v) => seen.push(v),
                None if i != j && x.trim() == "0" => {}
                _ => return Ok(None),
            }
        }
    }
    if rows.len() != n || rows.iter().any(|r| r.len() != n) || seen.len() != n || seen.len() != numbers.len() || sheet.kind(&a) != Kind::Matrix(n, n) {
        return Ok(None);
    }
    diagonalizable(sheet, &Said { subject: &a, rest: "実数の範囲で対角化可能".into(), word: "実数の範囲で対角化可能".into(), no: false })
}

/// 積の辺の、両端の P・P⁻¹ を外した中身と、外した指数（無ければ 0）
fn peeled(t: &str, p: &str) -> Option<(String, i32, i32)> {
    let s = Scan::new(t.trim())?;
    let is_p = |k: usize| matches!(s.tok(k), Some(crate::parser::Tok::Var(v)) if v == p);
    let n = s.len_tokens();
    let inverse = |k: usize| is_p(k) && tight(&s.chars(s.end(k), s.end(k + 5))) == "^(-1)";
    let (mut from, mut to, mut head, mut tail) = (0, n, 0, 0);
    if inverse(0) {
        (from, head) = (6.min(n), -1);
        // `^ ( - 1 )` の字句の数は、書き方で変わらない
        while from > 0 && !matches!(s.tok(from - 1), Some(crate::parser::Tok::RParen)) {
            from -= 1;
        }
    } else if is_p(0) {
        (from, head) = (1, 1);
    }
    if n > from && is_p(n - 1) {
        (to, tail) = (n - 1, 1);
    } else if let Some(k) = (from..n).rev().find(|&k| is_p(k)).filter(|&k| tight(&s.from(k)[p.len()..]) == "^(-1)") {
        (to, tail) = (k, -1);
    }
    if from >= to || (from..to).any(is_p) {
        return None;
    }
    let inner = s.chars(s.start(from), s.end(to - 1));
    Some((inner.trim().trim_matches('*').trim().to_string(), head, tail)).filter(|x| !x.0.is_empty())
}

/// 2 つの行列の可換・相似
fn pair(sheet: &mut Sheet, s: &Said) -> Text {
    let commute = is(&s.word, &["可換", "交換可能", "交換する", "可換な行列", "commute", "commutative"]);
    let similar = is(&s.word, &["相似", "相似な行列", "similar", "共役"]);
    let congruent = is(&s.word, &["合同な行列"]);
    if !commute && !similar && !congruent {
        return Ok(None);
    }
    let items = listed(s.subject);
    let [a, b] = items.as_slice() else { return Ok(None) };
    if !clean(a) || !clean(b) {
        return Ok(None);
    }
    sheet.known(a, SHAPE)?;
    sheet.known(b, SHAPE)?;
    let (Kind::Matrix(n, m), Kind::Matrix(p, q)) = (sheet.kind(a), sheet.kind(b)) else { return Ok(None) };
    if commute {
        sheet.by(format!("{0}{1} = {1}{0}", show(a), show(b)));
        return Ok(Some(format!("{0}*{1}={1}*{0}", wrap(a), wrap(b))));
    }
    if n != m || (n, m) != (p, q) {
        return sheet.verdict(false, "大きさの違う行列です").map(Some);
    }
    if sheet.complex(a) || sheet.complex(b) {
        return Err("成分に虚数単位のある行列の相似・合同は、まだ調べられません（実数の行列だけです）".into());
    }
    if similar && sheet.whole {
        if let Some(t) = similarity(sheet, a, b)? {
            return Ok(Some(t));
        }
    }
    let x = sheet.fresh(&["P", "Q", "S", "T"], 1, &[a, b])?.remove(0);
    if congruent {
        sheet.by(format!("∃{x} (det {x} ≠ 0 かつ {x}^T {} {x} = {})", show(a), show(b)));
        return Ok(Some(format!("@exists({x}∈M_{n}(ℝ)) (@det {x}≠0)∧({x}^(T)*{}*{x}={})", wrap(a), wrap(b))));
    }
    sheet.by(format!("∃{x} (det {x} ≠ 0 かつ {x}^(−1) {} {x} = {})（{x} の成分は実数）", show(a), show(b)));
    Ok(Some(format!("@exists({x}∈M_{n}(ℝ)) (@det {x}≠0)∧({x}^(-1)*{}*{x}={})", wrap(a), wrap(b))))
}

/// 「A の階数は 2」「A の行列式は 0 でない」「a と b の内積は 0」
fn quantity(sheet: &mut Sheet, s: &Said) -> Text {
    type Make = fn(&Sheet, &str) -> Option<String>;
    const NAMES: &[(&[&str], Make)] = &[
        (&["の階数", "のランク"], |c, m| matches!(c.kind(m), Kind::Matrix(..)).then(|| format!("@rank {}", wrap(m)))),
        (&["の行列式"], |c, m| matches!(c.kind(m), Kind::Matrix(..)).then(|| format!("@det {}", wrap(m)))),
        (&["のトレース", "の跡", "の対角成分の和", "の対角和"], |c, m| matches!(c.kind(m), Kind::Matrix(..)).then(|| format!("@tr {}", wrap(m)))),
        (&["の次元"], |c, m| (c.kind(m) == Kind::Set).then(|| format!("@dim({m})"))),
        (&["の長さ", "の大きさ", "のノルム"], |c, m| matches!(c.kind(m), Kind::Vector(_)).then(|| format!("abs({m})"))),
        (&["の絶対値"], |c, m| (c.kind(m) == Kind::Number).then(|| format!("abs({m})"))),
        (&["の内積"], |c, m| {
            let v = listed(m);
            (v.len() == 2 && v.iter().all(|x| matches!(c.kind(x), Kind::Vector(_)) && !c.complex(x))).then(|| format!("({}·{})", wrap(&v[0]), wrap(&v[1])))
        }),
        (&["の最大公約数"], |c, m| listed(m).iter().all(|x| c.kind(x) == Kind::Number).then(|| format!("gcd({})", listed(m).join(",")))),
        (&["の最小公倍数"], |c, m| listed(m).iter().all(|x| c.kind(x) == Kind::Number).then(|| format!("lcm({})", listed(m).join(",")))),
    ];
    let Some((names, make)) = NAMES.iter().find(|(names, _)| cut(s.subject, names).is_some()) else {
        // 「det A は 0」のように、値の式を主語にした文
        let x = s.subject.trim();
        let value = clean(x) && name_of(x).is_none() && !x.contains(['[', '×', '⦃', '∪', '∩']) && outside(x, |c| matches!(c, ',' | '=' | '<' | '>' | '∈')).is_empty() && sheet.kind(x) == Kind::Number && known_value(sheet, &s.rest);
        return Ok(if value { claimed(&s.rest).map(|c| format!("{x}{c}")) } else { None });
    };
    let Some(of) = cut(s.subject, names).map(unlabelled) else { return Ok(None) };
    if !clean(&of.replace('と', ",")) {
        return Ok(None);
    }
    let Some(claim) = claimed(&s.rest).filter(|_| known_value(sheet, &s.rest)) else { return Ok(None) };
    listed(of).iter().try_for_each(|x| sheet.known(x, "…"))?;
    Ok(make(sheet, of).map(|q| format!("{q}{claim}")))
}

/// 言ってある値が、数と分かるか（`is compact` の compact を、文字の積と読まない）
fn known_value(sheet: &Sheet, rest: &str) -> bool {
    if ["正", "負", "非負", "正の数", "負の数", "positive", "negative"].contains(&tight(rest).as_str()) {
        return true;
    }
    let v = ["ではない", "でない", "に等しくない", "に等しい", "と等しい", "以上", "以下", "より大きい", "より小さい", "未満"].iter().find_map(|t| cut(rest, &[t])).unwrap_or(rest);
    sheet.kind(v) == Kind::Number
}

/// 値の主張 `2`・`0 でない`・`正`・`3 以上` を、`=2`・`≠0`・`>0`・`>=3` に
pub(super) fn claimed(rest: &str) -> Option<String> {
    let t = rest.trim();
    match tight(t).as_str() {
        "正" | "正の数" | "positive" => return Some(">0".into()),
        "負" | "負の数" | "negative" => return Some("<0".into()),
        "非負" => return Some(">=0".into()),
        _ => {}
    }
    for (tail, sign) in [("ではない", "≠"), ("でない", "≠"), ("に等しくない", "≠"), ("に等しい", "="), ("と等しい", "="), ("以上", ">="), ("以下", "<="), ("より大きい", ">"), ("より小さい", "<"), ("未満", "<")] {
        if let Some(v) = cut(t, &[tail]) {
            return clean(v).then(|| format!("{sign}{}", wrap(v)));
        }
    }
    (clean(t) && !t.contains(['=', '<', '>', '∈', ','])).then(|| format!("={}", wrap(t)))
}

pub(super) fn read(sheet: &mut Sheet, s: &Said) -> Text {
    for f in [eigen, pair, quantity, diagonalizable] {
        if let Some(x) = f(sheet, s)? {
            return Ok(Some(x));
        }
    }
    // 「正定値対称行列」は、対称で正定値
    if let Some(w) = stem(&s.word).0.strip_suffix("対称").filter(|w| w.ends_with("定値")) {
        let part = |word: &str| Said { subject: s.subject, rest: word.into(), word: word.into(), no: false };
        let (a, b) = (read(sheet, &part("対称行列"))?, read(sheet, &part(&format!("{w}行列")))?);
        return Ok(a.zip(b).map(|(a, b)| format!("({a})∧({b})")));
    }
    let Some((w, matrix)) = vocabulary(&s.word) else { return Ok(None) };
    // 「A と B は対称行列」は、どちらも
    let mut parts = Vec::new();
    for m in listed(stated(s.subject)) {
        let Some(n) = square(sheet, &m, matrix, &s.word)? else { return Ok(None) };
        parts.push(property(sheet, w, &m, n)?);
    }
    Ok(match parts.len() {
        0 => None,
        1 => parts.pop(),
        _ => Some(parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧")),
    })
}
