//! まとめて決めた正規分布の組の行 $(X,Y)\sim N(\mu,\Sigma)$（いくつでも）と、$(X,Y)\sim N(\mu_1,\mu_2,\sigma_1^2,\sigma_2^2,\rho)$。
//!
//! 独立な正規分布の 1 次式に直す: $\Sigma=LDL^{\mathsf T}$（$L$ は対角が 1 の下三角）と分け、$X_i=\mu_i+\sum_{j\le i}L_{ij}N_j$・$N_j\sim N(0,D_j)$。
//! 平方根を取らないので、整数や分数の $\Sigma$ から共分散・条件つきの平均が短い数のまま出る。直した後は、宣言した乱数の 1 次式なので、
//! 周辺の密度・条件つきの密度・確率・平均・散布図がどれも今までの道で出る

use super::*;

/// 決めた組: 名前と、母数の文
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Vector {
    pub names: Vec<String>,
    args: Vec<String>,
}

/// 左の名前の並び `(X,Y)`・`⟦X;Y⟧`・`⟦X,Y⟧ ^(T)`
fn left(text: &str) -> Option<Vec<String>> {
    let t = text.trim();
    let t = ["^(T)", "^(⊤)", "^( top )"].iter().find_map(|s| t.strip_suffix(s)).unwrap_or(t).trim();
    let inside = |a: char, b: char| t.strip_prefix(a).and_then(|r| r.strip_suffix(b));
    let list = match inside('(', ')') {
        Some(s) => s.to_string(),
        None => inside('⟦', '⟧')?.replace(';', ","),
    };
    let names: Vec<String> = split_args(&list)?.iter().map(|a| named(&a.text).filter(|n| n.1.is_empty()).map(|n| n.0)).collect::<Option<_>>()?;
    let capital = |n: &String| n.starts_with(|c: char| c.is_uppercase());
    (names.len() >= 2 && names.iter().all(capital) && (1..names.len()).all(|k| !names[..k].contains(&names[k]))).then_some(names)
}

/// 宣言の行
pub(super) fn read(line: &str) -> Option<Vector> {
    let (l, right) = line.split_once('∼')?;
    let right = right.trim();
    let names = left(l)?;
    let open = right.find('(')?;
    // N・N_2・𝒩_n・MVN・BVN
    let head = right[..open].trim();
    let (head, open) = match head.strip_suffix('_') {
        // N_(2)(…)
        Some(h) => (h, right[open..].find(")(")? + open + 1),
        None => (head.split_once("_").filter(|(h, s)| *h != "{cal" && s.chars().all(char::is_alphanumeric)).map_or(head, |p| p.0), open),
    };
    let head = head.rsplit_once("}_").map_or(head.to_string(), |(h, _)| format!("{h}}}"));
    if !matches!(head.trim().trim_matches(['{', '}']), "N" | "cal_N" | "MVN" | "BVN" | "Normal") {
        return None;
    }
    let args: Vec<String> = split_args(right[open..].strip_prefix('(')?.strip_suffix(')')?)?.into_iter().map(|a| a.text).collect();
    let fits = args.len() == 2 || args.len() == 5 && names.len() == 2;
    (fits && args.iter().all(|a| !a.trim().is_empty())).then_some(Vector { names, args })
}

/// 平均と共分散の行列の値
fn numbers(x: &mut Expander, v: &Vector) -> Result<(Vec<f64>, Vec<Vec<f64>>), String> {
    let n = v.names.len();
    let mut open = |t: &String| -> Result<Vec<f64>, String> {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let e = match x.val(&e)? {
            Val::S(e) => e,
            Val::Fn { .. } => return Err(format!("正規分布の組の母数 {t} が関数になっています")),
        };
        let items = match e {
            Expr::Tuple(items) | Expr::List(items, ..) | Expr::Matrix { items, .. } => items,
            e => vec![e],
        };
        items.iter().map(|e| constant(e, x.params).ok_or_else(|| crate::eval::param_error_in(e, &[], x.params).unwrap_or_else(|| format!("正規分布の組の母数 {t} は、数とスライダーだけで書いてください")))).collect()
    };
    if let [a, b, s, t, r] = v.args.as_slice() {
        let one = |v: Vec<f64>| v.first().copied().filter(|_| v.len() == 1).ok_or("N(μ₁, μ₂, σ₁², σ₂², ρ) の母数は、数 1 つずつにしてください");
        let (a, b, s, t, r) = (one(open(a)?)?, one(open(b)?)?, one(open(s)?)?, one(open(t)?)?, one(open(r)?)?);
        if s < 0.0 || t < 0.0 || r.abs() > 1.0 {
            return Err(format!("N(μ₁, μ₂, σ₁², σ₂², ρ) は、分散を 0 以上、相関を −1 から 1 の間にしてください（今は {}・{}・{}）", short(s), short(t), short(r)));
        }
        let c = r * (s * t).sqrt();
        return Ok((vec![a, b], vec![vec![s, c], vec![c, t]]));
    }
    let mut mean = open(&v.args[0])?;
    if mean == [0.0] {
        mean = vec![0.0; n];
    }
    if mean.len() != n {
        return Err(format!("乱数が {n} 個なので、平均も成分 {n} 個にしてください（今は {} 個）", mean.len()));
    }
    let items = open(&v.args[1])?;
    if items.len() != n * n {
        return Err(format!("乱数が {n} 個なので、共分散は {n}×{n} の行列にしてください"));
    }
    let cov: Vec<Vec<f64>> = items.chunks(n).map(<[f64]>::to_vec).collect();
    for i in 0..n {
        for j in 0..i {
            if (cov[i][j] - cov[j][i]).abs() > 1e-12 * (cov[i][i] * cov[j][j]).abs().sqrt().max(cov[i][j].abs()) {
                return Err(format!("共分散の行列は、対称にしてください（{0} 行 {1} 列が {2}、{1} 行 {0} 列が {3}）", i + 1, j + 1, short(cov[i][j]), short(cov[j][i])));
            }
        }
    }
    Ok((mean, cov))
}

/// $\Sigma=LDL^{\mathsf T}$ の、$L$ と $D$（負の向きがあれば誤り）
fn split(cov: &[Vec<f64>]) -> Result<(Vec<Vec<f64>>, Vec<f64>), String> {
    let n = cov.len();
    let (mut l, mut d) = (vec![vec![0.0; n]; n], vec![0.0; n]);
    let bad = || "共分散の行列に負の固有値があるので、分布になりません（どの向きの分散も 0 以上にしてください）".to_string();
    for j in 0..n {
        let gone = 1e-12 * cov[j][j].abs();
        d[j] = cov[j][j] - (0..j).map(|k| l[j][k] * l[j][k] * d[k]).sum::<f64>();
        if d[j] < -gone || cov[j][j] < 0.0 {
            return Err(bad());
        }
        if d[j] <= gone {
            d[j] = 0.0;
        }
        l[j][j] = 1.0;
        for i in j + 1..n {
            let rest = cov[i][j] - (0..j).map(|k| l[i][k] * l[j][k] * d[k]).sum::<f64>();
            if d[j] > 0.0 {
                l[i][j] = rest / d[j];
            } else if rest.abs() > 1e-9 * (cov[i][i] * cov[j][j]).sqrt().max(f64::MIN_POSITIVE) {
                return Err(bad());
            }
        }
    }
    Ok((l, d))
}

/// 組の成分 `name` の、独立な正規分布の 1 次式
pub(super) fn value(x: &mut Expander, line: &str, v: &Vector, of: &Use) -> Result<Val, String> {
    if of.index.is_some() {
        return Err(format!("乱数 {} には番号がありません", of.name));
    }
    let i = v.names.iter().position(|n| n == of.name).ok_or("内部エラー: 組の成分の名前")?;
    let (mean, cov) = numbers(x, v)?;
    component(line, &mean, &cov, i).map(Val::S)
}

/// 平均と共分散で決めた組の `i` 番目の、独立な正規分布の 1 次式（`line` は決めた行の名前）
pub(super) fn component(line: &str, mean: &[f64], cov: &[Vec<f64>], i: usize) -> Result<Expr, String> {
    let (l, d) = split(cov)?;
    let kind = laws::find("N").ok_or("内部エラー: 正規分布")?.0;
    let sample = sample_expr();
    let mut out = num(mean[i]);
    for j in (0..=i).filter(|j| d[*j] > 0.0 && l[i][*j] != 0.0) {
        let id = fieldnum::rng::name_id(&format!("#vector{line}")) as f64;
        let node = rand_node(vec![num(kind as f64), num(0.0), num(d[j]), num(seed_of(line)), num(id), num(j as f64), sample.clone()]);
        let t = if l[i][j] == 1.0 { node } else { mul(num(l[i][j]), node) };
        out = if out == num(0.0) { t } else { add(out, t) };
    }
    Ok(out)
}

/// 楕円（1σ・2σ）の倍
const RINGS: [f64; 2] = [1.0, 2.0];

/// 平均と共分散の、2 次元の楕円 $(p-m)^{\mathsf T}\Sigma^{-1}(p-m)=k^2$ の点（つぶれていれば線分になる）と、大きい順の (固有値, 向き)
pub(in crate::views) fn ellipse(mean: [f64; 2], cov: [f64; 3], k: f64) -> (Vec<[f64; 2]>, [(f64, [f64; 2]); 2]) {
    let [a, b, d] = cov;
    let (half, gap) = (0.5 * (a + d), (0.5 * (a - d)).hypot(b));
    let (big, small) = (half + gap, (half - gap).max(0.0));
    // 大きいほうの向き
    let v = if gap == 0.0 { [1.0, 0.0] } else if a >= d { [0.5 * (a - d) + gap, b] } else { [b, 0.5 * (d - a) + gap] };
    let r = v[0].hypot(v[1]);
    let u = [v[0] / r, v[1] / r];
    let w = [-u[1], u[0]];
    let points = (0..=180)
        .map(|j| {
            let (s, c) = (std::f64::consts::TAU * f64::from(j) / 180.0).sin_cos();
            let (p, q) = (k * big.sqrt() * c, k * small.sqrt() * s);
            [mean[0] + p * u[0] + q * w[0], mean[1] + p * u[1] + q * w[1]]
        })
        .collect();
    (points, [(big, u), (small, w)])
}

/// 平均と共分散の楕円を重ねる
pub(in crate::views) fn rings(row: &Row, s: &mut Scene, mean: [f64; 2], cov: [f64; 3]) {
    for k in RINGS {
        let points: Vec<P3> = ellipse(mean, cov, k).0.iter().map(|p| row.place(p)).collect();
        s.line(Layer::new(Role::Result, &points).named(&format!("{}σ の楕円", k)));
    }
}

/// 宣言の行の絵: 2 つなら散布図と楕円、3 つなら点の雲
pub(super) fn scene(row: &Row, v: &Vector) -> Result<Scene, String> {
    if let Some(name) = v.names.iter().find(|n| row.params.contains_key(*n)) {
        return Err(format!("{name} という名前のスライダーがあるので、乱数の名前に使えません（スライダーの行を消すか、別の文字にしてください）"));
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    owned_by(&v.names[0], || {
        let (mean, cov) = numbers(&mut x, v)?;
        let n = v.names.len();
        let parts: Vec<Expr> = v
            .names
            .iter()
            .map(|name| match reading(Which::All, || value(&mut x, &v.names[0], v, &Use { name, index: None, args: &[] }))? {
                Val::S(e) => Ok(e),
                Val::Fn { .. } => Err("内部エラー: 乱数の値が関数です".to_string()),
            })
            .collect::<Result<_, _>>()?;
        let list = |v: &[f64]| v.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ");
        let mut notes = vec![format!("{} の平均 ({})、分散 ({})", v.names.join("・"), list(&mean), list(&(0..n).map(|i| cov[i][i]).collect::<Vec<_>>()))];
        for i in 0..n {
            for j in i + 1..n {
                let size = (cov[i][i] * cov[j][j]).sqrt();
                let rho = if size > 0.0 { format!("、相関 {}", short(cov[i][j] / size)) } else { String::new() };
                notes.push(format!("{} と {} の共分散 {}{rho}", v.names[i], v.names[j], short(cov[i][j])));
            }
        }
        if n > 3 {
            split(&cov)?;
            let mut s = Scene::new(format!("{n} 個の正規分布の組"));
            notes.into_iter().for_each(|t| s.note(t));
            return Ok(s);
        }
        let mut s = distribution(row, &format!("{n} 次元の正規分布"), &Expr::Tuple(parts), &notes, false)?;
        if row.draw && n == 2 {
            rings(row, &mut s, [mean[0], mean[1]], [cov[0][0], cov[0][1], cov[1][1]]);
            s.note("楕円は、平均から 1σ・2σ の所（軸の向きは共分散の行列の固有ベクトル、半分の長さは固有値の平方根の 1 倍と 2 倍）。中に入る確率は 39.3 %・86.5 %");
        }
        let seed = seed_of(&v.names[0]);
        s.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), format!("{}", seed + 1.0)) });
        Ok(s)
    })
}
