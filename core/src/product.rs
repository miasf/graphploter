//! ∞ までの積 $\prod_{k=a}^{\infty} f(k)$ の数値（文書 8 の LM5 で `expand.rs` に作り、文書 19 の EL10 でここに移した）

/// `Π_{k=a}^{∞} f(k)`（文書 8 の LM5）。値と、説明に出す言葉（0 になった・0 に発散した理由）を返す:
/// 1. 初めの 4096 項に 0 になる項があれば 0。実数にならない項があれば誤り。負の項の数を数える（項は最後には 1 に近いので、負の項は初めの方だけ）
/// 2. 項が 1 に近づかなければ誤り（遠くの 2 点 k = a + 2¹⁴・a + 2²⁰ の |項 − 1| が 10⁻³ より大きく、ほとんど減っていない）
/// 3. Σ ln|項| を求め、積は ±e^和（符号は負の項の数）。`h`（項 − 1 の式）があれば ln|項| は ln(1 + h)。
///    初めの 64 項はそのまま足し、残りは、h があれば [`sum_to_infinity_with`]、無ければ先に部分和の外挿（[`log_sum_extrapolated`]）。
///    h が無いと、和公式の ∫_N^∞ ln(項) は大きな x で項が 1 に丸まって定まらない（cos(1/k)）。
///    残りを k = a + 64 からにするのは、和公式が整数でない点 a + ½ の値も使い、小さな k の近くの項の式の 0（(k − ½)(k + 3/2)/(k + ½)² の ½）で止まらないように
/// 4. 和が求まらなければ、遠くの項の対数が 1/k より速く減らず、符号が一定なら、0 に発散する（値は 0 と説明）・∞ に発散する（誤り）
pub(crate) fn product_to_infinity(f: &crate::eval::Program, h: Option<&crate::eval::Program>, a: i64, var: &str) -> Result<(f64, Option<String>), String> {
    use num_complex::Complex64 as C;
    let raw = |p: &crate::eval::Program, xs: &[f64]| -> Vec<f64> {
        let mut out = vec![C::new(0.0, 0.0); xs.len()];
        p.eval_batch(&[xs], &mut out);
        out.iter().map(|v| crate::eval::as_real(*v)).collect()
    };
    // 1. 初めの 4096 項（実数にならない項があれば、0 の項より先に誤り。厳密値の道と同じ）。項が f64 で 1 そのものになったら、その先は見ない
    // （1 + 1/2^k は k ≥ 1024 で 2^k があふれて NaN になるが、積はその前に決まっている）
    let mut negatives = 0usize;
    let mut zero = None;
    let mut ones = 0;
    'scan: for from in (a..a + 4096).step_by(256) {
        for (j, t) in raw(f, &(0..256).map(|j| (from + j) as f64).collect::<Vec<_>>()).into_iter().enumerate() {
            if !t.is_finite() {
                return Err("Π の項が実数の値になりません".into());
            }
            if t == 0.0 && zero.is_none() {
                zero = Some(from + j as i64);
            }
            if t < 0.0 {
                negatives += 1;
            }
            ones = if t == 1.0 { ones + 1 } else { 0 };
            if ones >= 64 {
                break 'scan;
            }
        }
    }
    if let Some(z) = zero {
        return Ok((0.0, Some(format!("Π の項が {var} = {z} で 0 なので、積は 0"))));
    }
    // 2. 項が 1 に近づくか
    let far = [(a + (1 << 14)) as f64, (a + (1 << 17)) as f64, (a + (1 << 20)) as f64];
    let dist: Vec<f64> = match h {
        Some(h) => raw(h, &far).iter().map(|v| v.abs()).collect(),
        None => raw(f, &far).iter().map(|v| (v - 1.0).abs()).collect(),
    };
    // 遠くの項が計算できない（あふれる）ときは、この判定をしないで和に任せる
    if dist.iter().all(|d| d.is_finite()) && dist[2] > 1e-3 && dist[2] > 0.8 * dist[0] {
        return Err("Π の項が 1 に近づかないので、∞ までの積は収束しません".into());
    }
    // 3. 項の対数の和
    let ln_terms = |xs: &[f64]| -> Vec<f64> {
        match h {
            Some(h) => raw(h, xs).into_iter().map(|v| if v > -0.5 { v.ln_1p() } else { (1.0 + v).abs().ln() }).collect(),
            None => raw(f, xs).into_iter().map(|v| v.abs().ln()).collect(),
        }
    };
    const HEAD: i64 = 64;
    let head: f64 = crate::accurate::sum(&ln_terms(&(0..HEAD).map(|j| (a + j) as f64).collect::<Vec<_>>()));
    let tail = match h {
        Some(_) => crate::expand::sum_to_infinity_with(&ln_terms, a + HEAD).ok(),
        None => log_sum_extrapolated(&ln_terms, a + HEAD).or_else(|| crate::expand::sum_to_infinity_with(&ln_terms, a + HEAD).ok()),
    };
    if let Some(t) = tail {
        let v = (head + t).exp();
        if !v.is_finite() {
            return Err("Π の値が大きすぎます".into());
        }
        return Ok((if negatives % 2 == 1 { -v } else { v }, None));
    }
    // 4. 発散: 遠くの項の対数 l(k) の k·|l(k)| が減らない（1/k より遅く 0 に近づく。比較判定法）で、符号が一定
    let logs = ln_terms(&far);
    let slow = logs.iter().all(|l| l.is_finite()) && far[2] * logs[2].abs() >= 0.8 * far[0] * logs[0].abs();
    if slow && logs.iter().all(|l| *l < 0.0) {
        Ok((0.0, Some("Π は 0 に発散します（項の対数の和が −∞ に発散します）".into())))
    } else if slow && logs.iter().all(|l| *l > 0.0) {
        Err("Π が ∞ に発散します（項の対数の和が発散します）".into())
    } else {
        Err("Π が収束しないようです（発散する・収束がとても遅い）".into())
    }
}

/// $\sum_{k \ge a} l(k)$ を、部分和 $S_N$（$N = 64 \cdot 2^j$、$j = 0, …, 7$）の外挿（Richardson。$S_N = S + \frac{c_1}{N} + \frac{c_2}{N^2} + \cdots$ のとき）で。
/// 最後の 2 段（8 点と、最後の 7 点）の値の差が 10⁻¹¹ より大きければ None（指数が整数でない減り方・発散）
fn log_sum_extrapolated(l: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Option<f64> {
    const LEVELS: usize = 8;
    let n_max = 64usize << (LEVELS - 1);
    let ts = l(&(0..n_max).map(|j| (a + j as i64) as f64).collect::<Vec<_>>());
    if ts.iter().any(|t| !t.is_finite()) {
        return None;
    }
    let partial: Vec<f64> = (0..LEVELS).map(|j| crate::accurate::sum(&ts[..64usize << j])).collect();
    // table[j][m]: S_{N_j} から m 段消したもの
    let mut table = vec![partial.clone()];
    for m in 1..LEVELS {
        let prev = &table[m - 1];
        let p = (1u64 << m) as f64;
        let row: Vec<f64> = (0..LEVELS).map(|j| if j < m { f64::NAN } else { (p * prev[j] - prev[j - 1]) / (p - 1.0) }).collect();
        table.push(row);
    }
    let best = table[LEVELS - 1][LEVELS - 1];
    let other = table[LEVELS - 2][LEVELS - 1];
    (best.is_finite() && (best - other).abs() <= 1e-11).then_some(best)
}
