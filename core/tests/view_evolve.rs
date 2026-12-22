//! 偏微分方程式の時間発展（1 次元）（文書 25 の FV3）のテスト。中身は `core/src/views/evolve.rs`、計算の芯のテストは `core/fieldnum/`。
//! 正解は、解の公式・保存則・手計算の値（計算の出力を正解にしない）。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest --test view_evolve < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Part, Role, Scene, Target};
use std::f64::consts::PI;
use view::{points, Sheet};

/// ▶ のコマの曲線（層の番号・コマの番号）: 横の座標と高さ
struct Movie {
    s: Scene,
    xs: Vec<f64>,
    times: Vec<f64>,
}

impl Movie {
    fn of(sheet: &Sheet, k: usize) -> Movie {
        let s = sheet.scene(k);
        assert!(s.problem.is_none(), "{:?}", s.problem);
        let f = s.frames.as_ref().expect("コマ");
        let Target::Lines(l) = f.tracks[0].target else { panic!() };
        let xs = points(&s.lines[l]).iter().map(|p| p[0]).collect();
        let times = f.times.clone();
        Movie { s, xs, times }
    }
    fn new(row: &str, view: (f64, f64)) -> Movie {
        let mut sheet = Sheet::new(&[row]);
        (sheet.view[0], sheet.view[1]) = view;
        Movie::of(&sheet, 0)
    }
    /// q 番目に動く線の、コマ j の高さ
    fn curve(&self, q: usize, j: usize) -> &[f64] {
        let t = &self.s.frames.as_ref().unwrap().tracks[q];
        assert_eq!(t.part, Part::Axis(1));
        &t.data[j * self.xs.len()..(j + 1) * self.xs.len()]
    }
    /// 式で書いた解との、いちばん大きな差（全部のコマ）
    fn error(&self, q: usize, exact: impl Fn(f64, f64) -> f64) -> f64 {
        let mut most = 0.0f64;
        for (j, &t) in self.times.iter().enumerate() {
            for (x, u) in self.xs.iter().zip(self.curve(q, j)) {
                most = most.max((u - exact(*x, t)).abs());
            }
        }
        most
    }
    /// 高さが level を（左から見て）下に切る、いちばん右の場所
    fn front(&self, j: usize, level: f64) -> f64 {
        let c = self.curve(0, j);
        let i = (0..c.len() - 1).rev().find(|&i| c[i] >= level && c[i + 1] < level).expect("切る所");
        self.xs[i] + (self.xs[i + 1] - self.xs[i]) * (c[i] - level) / (c[i] - c[i + 1])
    }
    fn at(&self, j: usize, x: f64) -> f64 {
        let c = self.curve(0, j);
        let i = self.xs.windows(2).position(|w| w[0] <= x && x <= w[1]).expect("範囲の中");
        let w = self.xs[i + 1] - self.xs[i];
        if w == 0.0 { c[i] } else { c[i] + (c[i + 1] - c[i]) * (x - self.xs[i]) / w }
    }
    fn graph(&self, title: &str) -> &[f64] {
        &self.s.graphs.iter().find(|g| g.title.contains(title)).unwrap_or_else(|| panic!("{title}")).series[0].ys
    }
    fn noted(&self, what: &str) -> bool {
        self.s.notes.iter().any(|n| n.contains(what))
    }
}

/// 始めからの、いちばん大きなずれ
fn drift(v: &[f64]) -> f64 {
    v.iter().map(|x| (x - v[0]).abs()).fold(0.0, f64::max)
}

const BELL: &str = "u(x,0)=e^(-x^(2))";

#[test]
fn heat_between_cold_ends() {
    // sin 2x は e^(−4t) 倍、sin x は e^(−t) 倍に小さくなる（端は 0）
    let m = Movie::new("u_(t)=u_(xx), u(x,0)= sin 2x,u(0,t)=0,u( pi ,t)=0", (-10.0, 10.0));
    assert!(m.error(0, |x, t| (-4.0 * t).exp() * (2.0 * x).sin()) < 1e-4);
    assert_eq!((m.times.len(), m.times[0], m.times[240]), (241, 0.0, 5.0));
    // 書いた 2 つの端が、計算する範囲になる
    assert!(m.xs[0] == 0.0 && (m.xs[m.xs.len() - 1] - PI).abs() < 1e-12);
    assert!(m.s.keep.is_empty());
    let m = Movie::new("@diff(t) u = @diff(x,2) u , u(x,0)= sin 2x+ sin x,u(0,t)=0,u( pi ,t)=0", (-10.0, 10.0));
    assert!(m.error(0, |x, t| (-4.0 * t).exp() * (2.0 * x).sin() + (-t).exp() * x.sin()) < 1e-4);
}

#[test]
fn a_heated_bell_spreads() {
    // e^(−x²) → e^(−x²/(1+4t))/√(1+4t)。まわりが遠いので、端はまだ効かない
    let m = Movie::new(&format!("u_(t)=u_(xx),{BELL},0<=t<=2"), (-15.0, 15.0));
    assert!(m.error(0, |x, t| (-x * x / (1.0 + 4.0 * t)).exp() / (1.0 + 4.0 * t).sqrt()) < 2e-4);
    // 流れ出さない端: 全体の量 √π が変わらない
    assert!((m.graph("∫u dx")[0] - PI.sqrt()).abs() < 1e-6 && drift(m.graph("∫u dx")) < 1e-9);
    assert!(m.noted("刻みを半分にした差 0.000") && m.noted("端は傾き 0"), "{:?}", m.s.notes);
    // 初めの形は薄く残る
    assert_eq!(m.s.lines[0].role, Role::Faint);
}

#[test]
fn waves_split_in_two() {
    // ダランベールの公式 (f(x−t) + f(x+t))/2。速さ 2 なら t の代わりに 2t
    let m = Movie::new(&format!("u_(tt)=u_(xx),{BELL}"), (-10.0, 10.0));
    let f = |x: f64| (-x * x).exp();
    assert!(m.error(0, |x, t| 0.5 * (f(x - t) + f(x + t))) < 1e-3);
    assert!(m.noted("u_t(x, 0) は書いていないので 0"));
    let m = Movie::new(&format!("@diff(t,2) u =4 @diff(x,2) u ,{BELL},t<=3"), (-10.0, 10.0));
    assert!(m.error(0, |x, t| 0.5 * (f(x - 2.0 * t) + f(x + 2.0 * t))) < 1e-3);
    // u_t(x,0) から始まる立った波 sin x sin t、弱まる波 u_tt + 2u_t = u_xx − … の 1 つの山
    let m = Movie::new("u_(tt)=u_(xx),u(x,0)=0,u_(t)(x,0)= sin x,u(0,t)=0,u( pi ,t)=0", (-10.0, 10.0));
    assert!(m.error(0, |x, t| x.sin() * t.sin()) < 1e-4);
    // u_tt + 0.4u_t = −0.04u + u_xx, sin x: 特性方程式 r² + 0.4r + 1.04 = 0 → r = −0.2 ± i
    let m = Movie::new("u_(tt)+0.4u_(t)=u_(xx)-0.04u,u(x,0)= sin x,u_(t)(x,0)=-0.2sin(x),u(0,t)=0,u( pi ,t)=0", (-10.0, 10.0));
    assert!(m.error(0, |x, t| (-0.2 * t).exp() * t.cos() * x.sin()) < 1e-4);
}

#[test]
fn a_shock_moves_at_the_right_speed() {
    // 左 3・右 1 の段: 速さは (3² − 1²)/2/(3 − 1) = 2（u の値 3 や 1 ではない）。書き方によらない
    let step = "u(x,0)= @cases(3, x<0; 1, x>=0),0<=t<=3";
    for row in [format!("u_(t)+uu_(x)=0,{step}"), format!("u_(t)=-u @diff(x) u ,{step}"), format!("u_(t)+ @falling(((u^(2))/(2)),x) =0,{step}")] {
        let m = Movie::new(&row, (-5.0, 10.0));
        let speed = (m.front(240, 2.0) - m.front(80, 2.0)) / 2.0;
        assert!((speed - 2.0).abs() < 0.02, "{row}: {speed}");
        // 段のそばでも、初めの値の範囲から出ない
        assert!((0..=240).all(|j| m.curve(0, j).iter().all(|u| (0.999..=3.001).contains(u))), "{row}");
        assert!(m.noted("跳びの所で最大"), "{:?}", m.s.notes);
    }
    assert!(Movie::new(&format!("u_(t)+uu_(x)=0,{step}"), (-5.0, 10.0)).noted("保存則の形"));
    // u²u_x なら F = u³/3: 速さ (27 − 1)/3/2 = 13/3
    let m = Movie::new("u_(t)+u^(2)u_(x)=0,u(x,0)= @cases(3, x<0; 1, x>=0),t<=2", (-5.0, 12.0));
    let speed = (m.front(240, 2.0) - m.front(120, 2.0)) / 1.0;
    assert!((speed - 13.0 / 3.0).abs() < 0.04, "{speed}");
    // 交通の流れ ρ(1−ρ): 左 0.2・右 0.8 の段は止まったまま（流れが等しい）
    let m = Movie::new(" {rho}_(t)+ @falling(rho (1- rho ),x) =0, rho (x,0)= @cases(0.2, x<0; 0.8, x>=0)", (-10.0, 10.0));
    assert!((m.at(240, -0.5) - 0.2).abs() < 1e-3 && (m.at(240, 0.5) - 0.8).abs() < 1e-3 && (m.at(240, 0.0) - 0.5).abs() < 0.31);
}

#[test]
fn a_fan_opens_from_a_low_to_a_high_step() {
    // 左 1・右 3 は段にならず、u = x/t の扇に開く（段のまま速さ 2 で進むのは間違いの解）
    let m = Movie::new("u_(t)+uu_(x)=0,u(x,0)= @cases(1, x<0; 3, x>=0),t<=3", (-5.0, 15.0));
    for x in [4.0, 5.0, 6.0, 7.0, 8.0] {
        assert!((m.at(240, x) - x / 3.0).abs() < 0.02, "{x}: {}", m.at(240, x));
    }
    // 0 をまたぐ扇（−1 → 1）も、0 で止まらない
    let m = Movie::new("u_(t)+uu_(x)=0,u(x,0)= @cases(-1, x<0; 1, x>=0),t<=2", (-5.0, 5.0));
    for x in [-1.0, -0.5, 0.5, 1.0] {
        assert!((m.at(240, x) - x / 2.0).abs() < 0.02, "{x}: {}", m.at(240, x));
    }
}

#[test]
fn a_spreading_population_reaches_speed_two() {
    // u_t = u_xx + u(1−u) の先端の速さは 2√(1·1) = 2（ゆっくり近づく）
    let m = Movie::new(&format!("u_(t)=u_(xx)+u(1-u),{BELL},0<=t<=40"), (-100.0, 100.0));
    let speed = (m.front(240, 0.5) - m.front(120, 0.5)) / 20.0;
    assert!((speed - 2.0).abs() < 0.1, "{speed}");
}

#[test]
fn totals_are_kept_between_joined_ends() {
    for row in [
        "u_(t)+uu_(x)=0.1u_(xx),u(x,0)=1+ sin x,u(- pi ,t)=u( pi ,t)",
        "u_(t)+uu_(x)=0,u(x,0)=1+ sin x,u(- pi ,t)=u( pi ,t)",
        "u_(t)= @falling(u^(2),xx),u(x,0)=1+0.5cos(x),u(- pi ,t)=u( pi ,t)",
        "u_(t)=-6uu_(x)-u_(xxx),u(x,0)=1+0.5cos(x),u(- pi ,t)=u( pi ,t),t<=1",
    ] {
        let m = Movie::new(row, (-10.0, 10.0));
        assert!((m.graph("∫u dx")[0] - 2.0 * PI).abs() < 1e-9 && drift(m.graph("∫u dx")) < 1e-10, "{row}: {}", drift(m.graph("∫u dx")));
        assert!(m.noted("端は左右がつながる"));
    }
    // 右へ回る波は、周の長さ 2π を速さ 1 で 1 周して戻る
    let m = Movie::new("u_(t)+u_(x)=0,u(x,0)= sin x,u(- pi ,t)=u( pi ,t),0<=t<=2 pi ", (-10.0, 10.0));
    assert!(m.error(0, |x, t| (x - t).sin()) < 1e-3);
}

#[test]
fn a_quantum_packet_moves_and_spreads() {
    // |ψ|² = e^(−2(x−4t)²/(1+4t²))/√(1+4t²): 右へ速さ 4 で動きながら広がる
    let m = Movie::new(" i {psi}_(t)=-((1)/(2)) {psi}_(xx), psi (x,0)=e^(-x^(2)+4ix),0<=t<=2", (-15.0, 25.0));
    let w = |t: f64| 1.0 + 4.0 * t * t;
    let e = m.error(0, |x, t| (-2.0 * (x - 4.0 * t).powi(2) / w(t)).exp() / w(t).sqrt());
    assert!(e < 2e-3, "{e}");
    assert!(!m.noted("差が大きい"), "{:?}", m.s.notes);
    let p = m.graph("∫|ψ|² dx");
    assert!((p[0] - (PI / 2.0).sqrt()).abs() < 1e-6 && drift(p) < 1e-6, "{}", drift(p));
    // 既定の範囲（端で跳ね返る）でも、ばねの中でも保つ
    for row in [
        " i {psi}_(t)=-((1)/(2)) {psi}_(xx), psi (x,0)=e^(-x^(2)+4ix)",
        "i @diff(t) psi =-((1)/(2)) @diff(x,2) psi +((x^(2))/(2)) psi , psi (x,0)=e^(-((x-2)^(2))/(2))",
        "i {psi}_(t)=- {psi}_(xx)-2 abs( psi )^(2) psi , psi (x,0)=((e^(ix))/(cosh (x)))",
    ] {
        let m = Movie::new(row, (-10.0, 10.0));
        assert!(drift(m.graph("∫|ψ|² dx")) < 1e-6, "{row}: {}", drift(m.graph("∫|ψ|² dx")));
    }
    // ばねの中の山は、形を変えずに x = 2cos t と往復する: |ψ|² = e^(−(x − 2cos t)²)
    let m = Movie::new("i {psi}_(t)=-((1)/(2)) {psi}_(xx)+((x^(2))/(2)) psi , psi (x,0)=e^(-((x-2)^(2))/(2))", (-10.0, 10.0));
    let e = m.error(0, |x, t| (-(x - 2.0 * t.cos()).powi(2)).exp());
    assert!(e < 5e-3, "{e}");
    // 形を変えない波（iψ_t + ψ_xx + 2|ψ|²ψ = 0）: |ψ|² = 1/cosh²(x − 2t)
    let m = Movie::new("i {psi}_(t)=- {psi}_(xx)-2 abs( psi )^(2) psi , psi (x,0)=((e^(ix))/(cosh (x))),t<=3", (-10.0, 16.0));
    let e = m.error(0, |x, t| (x - 2.0 * t).cosh().powi(-2));
    assert!(e < 1e-2, "{e}");
}

#[test]
fn a_solitary_wave_keeps_its_shape() {
    // u_t + 6uu_x + u_xxx = 0: 2/cosh²(x − 4t)
    let m = Movie::new("u_(t)=-6uu_(x)-u_(xxx),u(x,0)=((2)/(cosh (x)^(2))),t<=2", (-10.0, 20.0));
    let e = m.error(0, |x, t| 2.0 * (x - 4.0 * t).cosh().powi(-2));
    assert!(e < 0.03, "{e}");
}

#[test]
fn blowing_up_is_told() {
    // u_t = u² は、いちばん高い所（1 と 2）の 1/u₀ の時刻に限りなく大きくなる
    let m = Movie::new("u_(t)=u^(2),u(x,0)=((1)/(1+x^(2)))", (-10.0, 10.0));
    assert!(m.noted("t = 1 で発散"), "{:?}", m.s.notes);
    assert!((0.95..=1.0).contains(m.times.last().unwrap()));
    // u = 1/(1/u₀ − t)
    for j in [12, 24, 40] {
        let t = m.times[j];
        assert!(m.curve(0, j).iter().zip(&m.xs).all(|(u, x)| (u * (1.0 + x * x - t) - 1.0).abs() < 1e-3), "{t}");
    }
    let m = Movie::new("u_(t)=u^(2),u(x,0)=2", (-10.0, 10.0));
    assert!(m.noted("t = 0.5 で発散"), "{:?}", m.s.notes);
    // 大きくなるだけ（e^(3t)）は、発散と言わない
    let m = Movie::new("u_(t)=3u,u(x,0)=1", (-10.0, 10.0));
    assert!(m.times.len() == 241 && !m.noted("発散") && (m.at(240, 0.0) / 15f64.exp() - 1.0).abs() < 1e-3);
    // u_t = −1 − √u は、t = 2(1 − ln 2) = 0.614 で 0 に着く。その先は √ の中が負で、進めない
    let m = Movie::new("u_(t)=-1-sqrt(u),u(x,0)=1", (-10.0, 10.0));
    let end = 2.0 * (1.0 - 2f64.ln());
    assert!(m.noted("実数の値にならなくなった") && m.noted("t = 0.61") && (0.0..0.022).contains(&(end - m.times.last().unwrap())), "{:?} {:?}", m.s.notes, m.times.last());
}

#[test]
fn ends_with_values_and_slopes() {
    // 左 1・右 0 に保つと、まっすぐな温度 1 − x に落ち着く
    let m = Movie::new("u_(t)=u_(xx),u(x,0)=0,u(0,t)=1,u(1,t)=0", (-10.0, 10.0));
    assert!(m.curve(0, 240).iter().zip(&m.xs).all(|(u, x)| (u - (1.0 - x)).abs() < 1e-4));
    // 右から熱が入る（傾き 1）: u = x²/2 + t（全体の量は毎秒 1 増える）
    let m = Movie::new("u_(t)=u_(xx),u(x,0)=((x^(2))/(2)),u_(x)(0,t)=0, @diff(x) u (1,t)=1", (-10.0, 10.0));
    assert!(m.error(0, |x, t| x * x / 2.0 + t) < 1e-3, "{}", m.error(0, |x, t| x * x / 2.0 + t));
    // 端の値が時刻で変わる: u = e^(−t) sin(x)... の代わりに、x + sin t（u_t = u_xx + cos t）
    let m = Movie::new("u_(t)=u_(xx)+cos(t),u(x,0)=x,u(0,t)= sin t,u(1,t)=1+ sin t", (-10.0, 10.0));
    assert!(m.error(0, |x, t| x + t.sin()) < 1e-4);
    // 片方の端だけなら、近いほうの端。もう片方は範囲の端
    let m = Movie::new(&format!("u_(t)=u_(xx),{BELL},u(-3,t)=0"), (-10.0, 8.0));
    assert_eq!((m.xs[0], *m.xs.last().unwrap()), (-3.0, 8.0));
    assert!(m.noted("書いていない右の端は傾き 0"), "{:?}", m.s.notes);
}

#[test]
fn a_formula_of_your_own() {
    // 熱源 sin 3x を足すと、sin(3x)/9 に落ち着く（0 = u_xx + sin 3x）
    let m = Movie::new("u_(t)=u_(xx)+ sin (3x),u(x,0)= sin x,u(0,t)=0,u( pi ,t)=0,t<=12", (-10.0, 10.0));
    assert!(m.curve(0, 240).iter().zip(&m.xs).all(|(u, x)| (u - (3.0 * x).sin() / 9.0).abs() < 1e-4));
    // 自分の関数とスライダー
    let sheet = Sheet::new(&["f(s)=s-s^3", "u_(t)=a u_(xx)+f(u),u(x,0)=0.5"]).param("a", 0.1);
    let l = sheet.read(1).unwrap();
    assert_eq!((l.used, l.used_params), (vec!["f".to_string()], vec!["a".to_string()]));
    // どこも同じ値なら u' = u − u³: u² = 1/(1 + 3e^(−2t))
    let m = Movie::of(&sheet, 1);
    assert!(m.error(0, |_, t| (1.0 + 3.0 * (-2.0 * t).exp()).powf(-0.5)) < 1e-5);
    // 流れにも自分の関数: F(u) = u²/2 の段の速さ 2
    let sheet = Sheet::new(&["F(s)=s^2/2", "u_(t)+ @falling(F(u),x) =0,u(x,0)= @cases(3, x<0; 1, x>=0),t<=3"]);
    let m = Movie::of(&sheet, 1);
    assert!(((m.front(240, 2.0) - m.front(80, 2.0)) / 2.0 - 2.0).abs() < 0.02);
    // 場所で変わる係数（球の熱 u_t = (x² u_x)_x / x²）: 6t + x² が解
    let m = Movie::new("u_(t)=((1)/(x^(2))) @diff(x) (x^(2)u_(x)),u(x,0)=x^(2),0.5<=x<=2,u(0.5,t)=0.25+6t,u(2,t)=4+6t", (-10.0, 10.0));
    assert!(m.error(0, |x, t| x * x + 6.0 * t) < 2e-3, "{}", m.error(0, |x, t| x * x + 6.0 * t));
    // すき間を通る水 u_t = (u²)_xx: 先端のある解 t^(−1/3)(1 − x²/(12 t^(2/3)))₊（t = 1 から始める）
    let m = Movie::new("u_(t)= @falling(u^(2),xx),u(x,1)=max(0,1-((x^(2))/(12))),1<=t<=3", (-10.0, 10.0));
    let exact = |x: f64, t: f64| t.powf(-1.0 / 3.0) * (1.0 - x * x / (12.0 * t.powf(2.0 / 3.0))).max(0.0);
    assert!(m.error(0, exact) < 0.01 && drift(m.graph("∫u dx")) < 1e-9, "{}", m.error(0, exact));
}

#[test]
fn stiff_and_high_orders() {
    // 梁の揺れ u_tt = −u_xxxx: 両端を支えた sin 2x は、角振動数 4 で揺れる
    let m = Movie::new("u_(tt)=-u_(xxxx),u(x,0)= sin 2x,u(0,t)=0,u( pi ,t)=0,t<=3", (-10.0, 10.0));
    let e = m.error(0, |x, t| (2.0 * x).sin() * (4.0 * t).cos());
    assert!(e < 2e-3, "{e}");
    // u_t = −u_xxxx: e^(−16t) sin 2x
    let m = Movie::new("u_(t)=-u_(xxxx),u(x,0)= sin 2x,u(0,t)=0,u( pi ,t)=0,t<=1", (-10.0, 10.0));
    assert!(m.error(0, |x, t| (-16.0 * t).exp() * (2.0 * x).sin()) < 1e-4);
    // 速い反応 −1000(u − cos t): すぐ cos t に張り付く
    let m = Movie::new("u_(t)=u_(xx)-1000(u-cos(t)),u(x,0)=1", (-10.0, 10.0));
    assert!((m.at(240, 0.0) - 5f64.cos()).abs() < 2e-3);
}

#[test]
fn two_unknowns_together() {
    // u_t = v, v_t = −u: 円を回る（u = cos t・v = −sin t）。場所にもよる波の組 u_t = v_x, v_t = u_x は速さ 1 の波
    let m = Movie::new("u_(t)=v+0u_(x),v_(t)=-u,u(x,0)=1,v(x,0)=0", (-10.0, 10.0));
    assert!(m.error(0, |_, t| t.cos()) < 1e-4 && m.error(1, |_, t| -t.sin()) < 1e-4);
    assert_eq!((m.s.lines[2].name.as_str(), m.s.lines[3].name.as_str(), m.s.lines[3].tone), ("u", "v", 1));
    let m = Movie::new(&format!("u_(t)=v_(x),v_(t)=u_(x),{BELL},v(x,0)=0,t<=3"), (-10.0, 10.0));
    let f = |x: f64| (-x * x).exp();
    assert!(m.error(0, |x, t| 0.5 * (f(x - t) + f(x + t))) < 5e-3);
    // 浅い水の堰が切れる（水深 h・流量 q）: 段の後ろの水深と速さが、跳びの条件 s = (hv)/(h − 1) を満たす
    let m = Movie::new("h_(t)+q_(x)=0,q_(t)+ @falling(((q^(2))/(h))+((h^(2))/(2)),x) =0,h(x,0)= @cases(2, x<0; 1, x>=0),q(x,0)=0,t<=3", (-10.0, 10.0));
    let (h, q) = (m.at(240, 1.0), {
        let i = m.xs.iter().position(|x| *x > 1.0).unwrap();
        m.curve(1, 240)[i]
    });
    // 中の一定の水深は 2(√2 − √h) = (h − 1)√((h + 1)/(2h)) の根 1.45384
    let gap = |h: f64| 2.0 * (2f64.sqrt() - h.sqrt()) - (h - 1.0) * ((h + 1.0) / (2.0 * h)).sqrt();
    let (mut lo, mut hi) = (1.0, 2.0);
    for _ in 0..60 {
        let c = 0.5 * (lo + hi);
        if gap(c) > 0.0 { lo = c } else { hi = c }
    }
    assert!((h - lo).abs() < 3e-3 && (q / h - 2.0 * (2f64.sqrt() - lo.sqrt())).abs() < 3e-3, "{h} {lo} {q}");
    let speed = (m.front(240, 1.2) - m.front(120, 1.2)) / 1.5;
    assert!((speed - q / (h - 1.0)).abs() < 0.03, "{speed}");
}

#[test]
fn moving_the_view_does_not_change_the_answer() {
    let row = format!("u_(t)=u_(xx),{BELL}");
    let first = Sheet::new(&[&row]).scene(0);
    assert_eq!(first.keep, [("x0".to_string(), "-10".to_string()), ("x1".to_string(), "10".to_string())]);
    // 画面が覚えた値を付けて、拡大した表示範囲で解いても同じ
    let mut zoomed = Sheet::new(&[&row]).set("x0", -10).set("x1", 10);
    zoomed.view = [-1.0, 2.0, 0.0, 1.0, -1.0, 1.0];
    let second = zoomed.scene(0);
    assert_eq!(first.frames.unwrap().tracks[0].data, second.frames.unwrap().tracks[0].data);
    // ⚙ の範囲・時間・点の数
    let s = Sheet::new(&[&row]).set("x0", -4).set("x1", 6).set("t1", 2).set("points", 100).scene(0);
    let l = points(s.lines.last().unwrap());
    assert_eq!((l.len(), l[0][0], l[101][0], s.frames.unwrap().times[240]), (102, -4.0, 6.0, 2.0));
    // ⚙ の端: くり返し・値 0
    assert!(Sheet::new(&[&row]).set("ends", "periodic").scene(0).notes.iter().any(|n| n.contains("つながる")));
    let s = Sheet::new(&[&row]).set("ends", "zero").scene(0);
    assert!(s.frames.unwrap().tracks[0].data.last() == Some(&0.0) && s.notes.iter().any(|n| n.contains("端の値は 0")));
}

#[test]
fn a_colour_map_and_a_surface_show_the_same_answer() {
    let row = "u_(t)=u_(xx), u(x,0)= sin x,u(0,t)=0,u( pi ,t)=0,t<=2";
    let s = Sheet::new(&[row]).set("show", "map").scene(0);
    let c = s.cells.as_ref().unwrap();
    assert_eq!((c.raster.w, c.raster.h, c.raster.rect), (512, 240, [0.0, PI, 0.0, 2.0]));
    for (i, j) in [(256, 0), (100, 120), (400, 239)] {
        let (x, t) = c.raster.center(i, j);
        assert!((f64::from(c.raster.data[j * 512 + i]) - (-t).exp() * x.sin()).abs() < 1e-3);
    }
    // ▶ は、今の時刻の横線
    assert_eq!(s.frames.as_ref().unwrap().tracks[0].data[240 * 6 + 1], 2.0);
    // 3D: 面 z = u(x, t) と、その上を動く曲線
    let s = Sheet::new(&[row]).solid().scene(0);
    let mut most = 0.0f64;
    for p in points(&s.fills[0]) {
        most = most.max((p[2] - (-p[1]).exp() * p[0].sin()).abs());
    }
    assert!(s.fills[0].len() > 10_000 && most < 1e-3);
    let t = &s.frames.as_ref().unwrap().tracks[0];
    assert_eq!(t.part, Part::All);
    assert!(t.data[t.data.len() - 3..].iter().zip([PI, 2.0, 0.0]).all(|(a, b)| (a - b).abs() < 1e-9));
}

#[test]
fn other_rows_stay_as_they_were() {
    // 数列
    for (row, name) in [("u_(t)=1", "u"), ("u_(n)=2u_(n-1),u_1=1", "u")] {
        let l = Sheet::new(&[row]).read(0).unwrap();
        assert!(!matches!(l.plot, Plot::Scene(_)) && l.kind.contains("数列") && l.def.as_deref() == Some(name), "{}", l.kind);
    }
    // u, v の媒介変数の面: 同じ図に時間発展の行があっても、点まで同じ
    let surface = "(u cos(v), u sin(v), u(1+v))";
    let (alone, with) = (Sheet::new(&[surface]), Sheet::new(&[&format!("u_(t)=u_(xx),{BELL}"), surface]));
    let (mut a, mut b) = (alone.clone().solid().mesh(0), with.solid().mesh(1));
    assert!(a.kind().contains("曲面") && a.kind() == b.kind() && !a.positions().is_empty());
    assert_eq!(a.positions(), b.positions());
    assert!(a.take_scene_data().is_empty() && b.take_scene_data().is_empty());
    // 利用者の関数の微分の等式
    let rows = ["f(x,t)=e^(-t) sin x", " @diff(t) f(x,t)= @diff(x,2) f(x,t)", "@diff(t) (e^(-t) sin x)= @diff(x,2) (e^(-t) sin x)"];
    for k in [1, 2] {
        let l = Sheet::new(&rows).param("t", 1.0).read(k).unwrap();
        assert!(!matches!(l.plot, Plot::Scene(_)), "{}", l.kind);
    }
    // 未知の関数の名前は、ほかの行で使うと誤り（黙ってスライダーの掛け算にしない）
    assert!(Sheet::new(&["T_(t)=T_(xx),T(x,0)=1", "y=T(x,1)"]).error(1).contains("ほかの行ではまだ使えません"));
}

#[test]
fn missing_starts_have_a_button() {
    // ∂u/∂t = ∂²u/∂x² が「成り立つ」にならず、初めの形を足すボタンが出る
    for row in ["u_(t)=u_(xx)", "@diff(t) u = @diff(x,2) u ", "u_(t)= @lap u", "u_(tt)=u_(xx)"] {
        let s = Sheet::new(&[row]).scene(0);
        assert!(s.problem.as_ref().unwrap().contains("u(x, 0) = …"), "{row}");
        assert_eq!(s.actions[0].what, Act::Append(",u\\left(x,0\\right)=e^{-x^2}".into()));
    }
    let s = Sheet::new(&["u_(t)=u_(xx)-v,v_(t)=u,u(x,0)=1"]).scene(0);
    assert_eq!(s.actions[0].what, Act::Append(",v\\left(x,0\\right)=0".into()));
    let s = Sheet::new(&["i {psi}_(t)=- {psi}_(xx)"]).scene(0);
    assert_eq!(s.actions[0].what, Act::Append(",\\psi\\left(x,0\\right)=e^{-x^2}".into()));
}

#[test]
fn mistakes_are_explained() {
    for (row, want) in [
        ("u_(t)=-u_(xx),u(x,0)=1", "u_xx の係数が −1"),
        ("u_(tt)=-u_(xx),u(x,0)=1", "符号を確かめて"),
        ("u_(t)=x u_(xx),u(x,0)=1", "x = −9.98 で"),
        ("u_(t)=u_(yy),u(x,0)=1", "平面の上の時間発展はまだ"),
        ("u_(t)= @lap u,u(x,y,0)=1", "条件として読めません"),
        ("u_(t)=u_(xx),u(0,x)=1,u(x,0)=1", "「u(0,x)=1」は、時間発展の条件として読めません"),
        ("u_(t)=u_(xx),u(x,0)=y", "y は使えません"),
        ("u_(t)=u_(xx),u(x,0)=t", "x だけの式"),
        ("u_(t)=u_(xx),u(x,0)=1,u(0,t)=x", "数か t の式"),
        ("u_(t)=u_(xx)+k u,u(x,0)=1", "変数 'k' はここでは使えません（パラメータとして定義"),
        ("u_(t)=u_(xx)+v,u(x,0)=1,v(x,0)=1", "v の時間の式"),
        ("u_(t)=u'',u(x,0)=1", "u_xx と書いてください"),
        ("u_(t)=u_(xx),u(x,0)=ln(x)", "実数の値になりません"),
        ("u_(t)=u_(xx),u(x,0)=1,u(0,t)=0,u(1,t)=0,u(2,t)=0", "3 か所"),
        ("u_(t)=u_(xx),u(x,0)=1,u(0,t)=0,u_(x)(0,t)=0,u(1,t)=0", "端の条件が 2 つ"),
        ("u_(t)= @int(s,0,x)(u),u(x,0)=1", "積分・極限などの中"),
        ("u_(t)=u(x-1,t),u(x,0)=1", "決まった場所・時刻の値"),
        ("u_(t)^(2)=u_(xx),u(x,0)=1", "について解けません"),
        ("u_(xt)=u,u(x,0)=1", "まだ使えません"),
        ("u_(t)=u_(xx),u(x,0)=1,u_(t)(x,0)=0", "u(x, 0) だけを書いて"),
        ("u_(ttt)=u_(xx),u(x,0)=1", "2 階（u_tt）まで"),
        ("u_(t)=u_(xx),u(x,0)=1,0<=t<=-1", "後になっていません"),
        ("u_(t)=u_(xx),u(x,0)=[1,2]", "リスト"),
        ("u_(t)=u_(xx),v_(t)=u,u(x,0)=1,v(x,1)=1", "2 通り"),
        ("u(x,0)=e^(-x^(2))", "時間の式と同じ行に"),
    ] {
        let e = Sheet::new(&[row]).error(0);
        assert!(e.contains(want), "{row}: {e}");
        assert!(!e.contains('#'), "内部の名前が出ている: {e}");
    }
    // 限りなく大きくなる初めの形は、値が点の数で変わると知らせる
    assert!(Movie::new("u_(t)=u_(xx),u(x,0)=((1)/(x^(2)))", (-10.0, 10.0)).noted("限りなく大きくなる所"));
    // 保存則の形に直せないものは、段の速さが正しくないかもしれないと知らせる
    assert!(Movie::new("u_(t)+ sin (u)u_(x)=0,u(x,0)=e^(-x^(2))", (-10.0, 10.0)).noted("正しくないことがあります"));
}

#[test]
fn a_slice_of_time_gives_the_same_answer() {
    // 持ち時間がとても短くても、同じ頼みを続けて出せば最後まで進み、答えは一度に解いたものと同じ
    let row = "u_(t)+uu_(x)=0,u(x,0)= sin x,u(- pi ,t)=u( pi ,t),t<=2";
    let ask = || {
        graph_core::definitions(row);
        let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
        graph_core::plot(row, &view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, true, 0)
            .unwrap_or_else(|_| panic!("描けない"))
    };
    graph_core::timing::set_work_slice(3.0);
    let (mut seen, mut last) = (Vec::new(), ask());
    loop {
        let left = last.unfinished();
        if left.is_empty() || seen.len() > 5000 {
            break;
        }
        seen.push(left);
        last = ask();
    }
    assert!(seen.len() > 2 && seen[0].contains("t = ") && seen.len() < 5000, "{}", seen.len());
    graph_core::timing::forget_all();
    graph_core::timing::set_work_slice(1e6);
    let mut whole = ask();
    assert!(whole.unfinished().is_empty());
    assert_eq!(last.take_scene_data(), whole.take_scene_data());
}

#[test]
fn a_flux_is_not_read_as_a_falling_factorial() {
    // (ρ(1−ρ))_x は「下降階乗」とも読める形。微分として解いた行に、下降階乗の読み方の行を出さない
    let sheet = Sheet::new(&["{rho}_(t)+@falling({rho}(3-{rho}),x)=0,{rho}(x,0)=0.8+1.6e^(-x^2),-5<=x<=5,0<=t<=3", "y=@falling(x,3)"]);
    assert_eq!(sheet.mesh(0).ellipsis_reading(), "");
    assert!(sheet.mesh(1).ellipsis_reading().contains("下降階乗"));
}
