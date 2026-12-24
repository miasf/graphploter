//! 番号の式で作った大きな行列（絵）の、低い階数の近似の行 `lowrank(c, k, m, n)`（文書 37 の LN6）。
//!
//! $c(i,j)$ の $m\times n$ の表を特異値分解し、大きい方から k 個の「縦の並び × 横の並び」を足した絵を、色のマス目で出す。
//! ▶ で k が 1 つずつ増える。式の下のグラフは、1 つずつの大きさ（特異値）

use fieldnum::decompose::{low_rank, svd, Svd, C};

use crate::equation::format_number;
use crate::scene::{Follow, MiniSeries, Scene, Series};
use crate::views::table::{board, steps, Paint, Place};
use crate::views::{Row, Shaped};

/// ▶ で見せる段の数の上限（後ろの段は、ほとんど変わらない）
const STAGES: usize = 24;

/// 引数が 4 つの行か（2 つなら、ふつうの行列の命令）
pub(super) fn mine(row: &Row) -> bool {
    row.source.starts_with("{lowrank}") && row.args().len() == 4
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let whole = |k: usize, what: &str| -> Result<usize, String> {
        let v = row.number(&args[k].text, what)?;
        if v >= 0.0 && v < 1e6 { Ok(v.round() as usize) } else { Err(format!("{what}は、0 以上の整数にしてください")) }
    };
    let name = args[0].text.trim();
    if crate::expand::function_arity(&crate::views::unwritten(name)) != Some(2) {
        return Err(format!("{name} は、行の番号と列の番号の関数 {name}(i, j) = … で決めてください"));
    }
    let (k, m, n) = (whole(1, "足す数 k ")?, whole(2, "行の数 m ")?, whole(3, "列の数 n ")?);
    if m == 0 || n == 0 {
        return Err("行と列の数は、1 以上にしてください".into());
    }
    let mut out = Scene::new(format!("{m} × {n} の表の、階数 {} の近似", k.min(m.min(n))));
    if !row.draw {
        return Ok(Shaped::Scene(out));
    }
    let program = row.program(&format!("{name}(u,v)"), &["u", "v"])?;
    let [program] = program.as_slice() else { return Err(format!("{name}(i, j) の値は、数 1 つにしてください")) };
    let (us, vs): (Vec<f64>, Vec<f64>) = (0..m * n).map(|p| ((p / n + 1) as f64, (p % n + 1) as f64)).unzip();
    let mut values = vec![0.0; m * n];
    program.eval_batch_real(&[&us, &vs], &mut values);
    if let Some(p) = values.iter().position(|v| !v.is_finite()) {
        return Err(format!("{name}({}, {}) の値が、有限の数になりません", p / n + 1, p % n + 1));
    }
    // 大きな表の分解は時間がかかるので、同じ表なら覚えておく（k のスライダーは表を変えない）
    let key = crate::timing::digest(&[&"lowrank", &m, &n, &values]);
    let f: Svd = match remembered(&key) {
        Some(f) => f,
        None => {
            let f = svd(m, n, &values.iter().map(|v| C(*v, 0.0)).collect::<Vec<_>>()).ok_or("表の値が、有限の数になりません")?;
            LAST.with(|l| *l.borrow_mut() = Some((key, f.clone())));
            f
        }
    };
    let short = m.min(n);
    let real = |k: usize| low_rank(m, n, &f, k).iter().map(|c| c.0).collect::<Vec<f64>>();
    // 絵は下の行から
    let upside = |a: &[f64]| (0..m).rev().flat_map(|i| a[i * n..(i + 1) * n].to_vec()).collect::<Vec<f64>>();
    let place = Place::matrix([1, 1], m, n);
    // 色は、もとの表の大きさにそろえる
    let paint = Paint::Value;
    let shown = k.min(short);
    out.cells = Some(board(&upside(&real(shown)), &place, &paint, Vec::new(), false));
    let total = f.s.iter().fold(0.0f64, |s, v| s.hypot(*v));
    let left = f.s.iter().skip(shown).fold(0.0f64, |s, v| s.hypot(*v));
    let rank = f.s.iter().filter(|s| **s > 1e-10 * f.s[0]).count();
    out.note(format!(
        "使う数は {} 個（もとの表は {} 個）。残った誤差は、もとの大きさの {} %",
        shown * (m + n),
        m * n,
        format_number((if total > 0.0 { 100.0 * left / total } else { 0.0 } * 100.0).round() / 100.0)
    ));
    if rank < short {
        out.note(format!("この表は、{rank} 個でほとんどちょうどに戻ります"));
    }
    // k がスライダーなら、▶ はそちらに任せる（同じ k の棒が 2 本並ばないように）
    if args[1].text.trim().parse::<f64>().is_ok() {
        let last = rank.clamp(1, STAGES).max(shown.min(STAGES));
        let mut stages: Vec<f64> = Vec::with_capacity((last + 1) * m * n);
        (0..=last).for_each(|k| stages.extend(upside(&real(k))));
        out.frames = Some(steps("k", (0..=last).map(|k| k as f64).collect(), shown.min(last), &stages, &paint, (0..=last).map(|k| format!("大きい方から {k} 個を足した絵")).collect()));
    }
    let count = rank.max(shown).clamp(2, short.max(2)).min(short);
    out.graphs.push(MiniSeries {
        title: "1 つずつの大きさ（特異値）".into(),
        xs: (1..=count).map(|k| k as f64).collect(),
        series: vec![Series { name: "σ".into(), ys: f.s[..count].to_vec() }],
        log: [false, false],
        follow: Follow::default(),
    });
    Ok(Shaped::Scene(out))
}

thread_local! {
    static LAST: std::cell::RefCell<Option<(String, Svd)>> = const { std::cell::RefCell::new(None) };
}

fn remembered(key: &str) -> Option<Svd> {
    LAST.with(|l| l.borrow().as_ref().filter(|l| l.0 == key).map(|l| l.1.clone()))
}
