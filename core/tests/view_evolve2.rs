//! 平面の上の時間発展（文書 25 の FV15）のテスト。中身は `core/src/views/evolve/plane.rs`、計算の芯のテストは `core/fieldnum/src/pde2/`。
//! 正解は、解の公式・保存則・手計算の値（計算の出力を正解にしない）。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest --test view_evolve2 < /dev/null`
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Part, Scene, Target};
use std::f64::consts::PI;
use view::Sheet;

/// ▶ のコマの塗り: 1 つの向きのマスの数・真ん中の座標
struct Film {
    s: Scene,
    n: usize,
    xs: Vec<f64>,
    ys: Vec<f64>,
    times: Vec<f64>,
}

impl Film {
    fn of(sheet: &Sheet) -> Film {
        let s = sheet.scene(0);
        assert!(s.problem.is_none(), "{:?}", s.problem);
        assert!(s.check().is_ok());
        let r = &s.cells.as_ref().expect("塗り").raster;
        let n = r.w;
        let [a, b, c, d] = r.rect;
        let line = |a: f64, b: f64| (0..n).map(|i| a + (i as f64 + 0.5) * (b - a) / n as f64).collect();
        let (xs, ys) = (line(a, b), line(c, d));
        let times = s.frames.as_ref().expect("コマ").times.clone();
        Film { s, n, xs, ys, times }
    }
    /// 表示範囲（どちらの向きも −half〜half）で
    fn new(row: &str, half: f64) -> Film {
        let mut sheet = Sheet::new(&[row]);
        sheet.view[..4].copy_from_slice(&[-half, half, -half, half]);
        Film::of(&sheet)
    }
    fn frame(&self, k: usize) -> &[f64] {
        let t = &self.s.frames.as_ref().unwrap().tracks[0];
        assert_eq!((t.target, t.part), (Target::Cells, Part::Values));
        &t.data[k * self.n * self.n..][..self.n * self.n]
    }
    /// 式で書いた解との、いちばん大きな差（全部のコマ）
    fn error(&self, exact: impl Fn(f64, f64, f64) -> f64) -> f64 {
        let mut most = 0.0f64;
        for (k, &t) in self.times.iter().enumerate() {
            let u = self.frame(k);
            for (j, y) in self.ys.iter().enumerate() {
                for (i, x) in self.xs.iter().enumerate() {
                    most = most.max((u[j * self.n + i] - exact(*x, *y, t)).abs());
                }
            }
        }
        most
    }
    /// 重心
    fn middle(&self, k: usize) -> [f64; 2] {
        let u = self.frame(k);
        let total: f64 = u.iter().sum();
        let mut m = [0.0; 2];
        for (j, y) in self.ys.iter().enumerate() {
            for (i, x) in self.xs.iter().enumerate() {
                m[0] += x * u[j * self.n + i] / total;
                m[1] += y * u[j * self.n + i] / total;
            }
        }
        m
    }
    fn graph(&self, title: &str, which: usize) -> &[f64] {
        &self.s.graphs.iter().find(|g| g.title.starts_with(title)).unwrap_or_else(|| panic!("{title}")).series[which].ys
    }
    fn noted(&self, what: &str) -> bool {
        self.s.notes.iter().any(|n| n.contains(what))
    }
}

/// 始めからの、いちばん大きなずれ
fn drift(v: &[f64]) -> f64 {
    v.iter().map(|x| (x - v[0]).abs()).fold(0.0, f64::max)
}

const BELL: &str = "u(x,y,0)=e^(-x^(2)-y^(2))";
/// 一辺 π の正方形の、4 辺を 0 に
const COLD: &str = "u(0,y,t)=0,u( pi ,y,t)=0,u(x,0,t)=0,u(x, pi ,t)=0";

#[test]
fn a_heated_bell_spreads() {
    // e^(−r²) → e^(−r²/(1+4t))/(1+4t)。まわりが遠いので、端はまだ効かない
    let f = Film::new(&format!("u_(t)=u_(xx)+u_(yy),{BELL},0<=t<=2"), 12.0);
    let e = f.error(|x, y, t| (-(x * x + y * y) / (1.0 + 4.0 * t)).exp() / (1.0 + 4.0 * t));
    assert!(e < 1e-3, "{e}");
    assert_eq!((f.times.len(), f.times[0], f.times[240], f.n), (241, 0.0, 2.0, 128));
    // 流れ出さない端: 全体の量 π が変わらない。∬u² は π/(2(1+4t)) → 1/9 に
    assert!((f.graph("∬u dx", 0)[0] - PI).abs() < 1e-6 && drift(f.graph("∬u dx", 0)) < 1e-9);
    let squares = f.graph("∬u²", 0);
    assert!((squares[240] / squares[0] - 1.0 / 9.0).abs() < 1e-3);
    assert!(f.noted("格子の刻みを半分にした差 0.00") && f.noted("64 × 64 と 128 × 128") && f.noted("端は傾き 0"), "{:?}", f.s.notes);
    assert!(f.s.kind.contains("平面の上の時間発展"));
    assert!(f.noted("色は u の値（0 〜 0.9"), "{:?}", f.s.notes);
}

#[test]
fn every_way_to_write_the_laplacian() {
    let ends = format!("{BELL},0<=t<=1");
    let first = Film::new(&format!("u_(t)= @lap u,{ends}"), 4.0);
    for row in [
        "u_(t)=u_(xx)+u_(yy)",
        "@diff(t) u = @diff(x,2) u + @diff(y,2) u ",
        "@diff(t) u= @diff(x) ^(2)u+ @diff(y) ^(2)u",
        "u_(t)(x,y,t)= @lap u(x,y,t)",
        "((∂u(x,y,t))/(∂t))=((∂^(2)u(x,y,t))/(∂x^(2)))+((∂^(2)u(x,y,t))/(∂y^(2)))",
        "u_(t)= @div ( @grad u)",
        "u_(t)= @falling(u_(x),x) + @falling(u_(y),y)",
        "u_(t)- @lap u=0",
    ] {
        let f = Film::new(&format!("{row},{ends}"), 4.0);
        assert!((0..=240).all(|k| f.frame(k) == first.frame(k)), "{row}");
    }
}

#[test]
fn a_cooling_square() {
    // sin 2x sin y は e^(−5t) 倍、sin x sin y は e^(−2t) 倍
    let f = Film::new(&format!("u_(t)= @lap u,u(x,y,0)= sin(2x) sin y + sin x sin y,{COLD},t<=1"), 10.0);
    let e = f.error(|x, y, t| (-5.0 * t).exp() * (2.0 * x).sin() * y.sin() + (-2.0 * t).exp() * x.sin() * y.sin());
    assert!(e < 1e-5, "{e}");
    // 書いた端が範囲になる
    let r = f.s.cells.as_ref().unwrap().raster.rect;
    assert!(r[0] == 0.0 && (r[1] - PI).abs() < 1e-12 && r[2] == 0.0 && (r[3] - PI).abs() < 1e-12 && f.s.keep.is_empty());
    // −Δ²u なら sin x sin y は e^(−4t) 倍
    let f = Film::new(&format!("u_(t)=- @lap  @lap u,u(x,y,0)= sin x sin y,{COLD},t<=1"), 10.0);
    let e = f.error(|x, y, t| (-4.0 * t).exp() * x.sin() * y.sin());
    assert!(e < 1e-3, "{e}");
    // 斜めの微分とくり返しの端: sin(x + y) は e^(−3t) 倍
    let f = Film::new("u_(t)= @lap u+u_(xy),u(x,y,0)= sin(x+y),u(- pi ,y,t)=u( pi ,y,t),u(x,- pi ,t)=u(x, pi ,t),t<=1", 10.0);
    let e = f.error(|x, y, t| (-3.0 * t).exp() * (x + y).sin());
    assert!(e < 2e-3, "{e}");
    assert!(f.noted("左右・上下がつながる"));
}

#[test]
fn a_membrane_beats() {
    // 正方形の膜: sin 2x sin y は角速度 √5 で揺れる。速さ 3 なら 3√5
    let f = Film::new(&format!("u_(tt)=9 @lap u,u(x,y,0)= sin(2x) sin y,{COLD}"), 10.0);
    let e = f.error(|x, y, t| (3.0 * 5f64.sqrt() * t).cos() * (2.0 * x).sin() * y.sin());
    assert!(e < 1e-4, "{e}");
    assert!(f.noted("u_t(x, y, 0) は書いていないので 0"));
    // 初めの速さから: sin x sin y → sin(√2 t)/√2
    let f = Film::new(&format!("u_(tt)= @lap u,u(x,y,0)=0,u_(t)(x,y,0)= sin x sin y,{COLD}"), 10.0);
    let e = f.error(|x, y, t| (2f64.sqrt() * t).sin() / 2f64.sqrt() * x.sin() * y.sin());
    assert!(e < 1e-4, "{e}");
    // 弱まる揺れ u_tt + 0.4u_t = Δu + 0.96u: r² + 0.4r + 1.04 = 0 → r = −0.2 ± i
    let f = Film::new(&format!("u_(tt)+0.4u_(t)= @lap u+0.96u,u(x,y,0)= sin x sin y,u_(t)(x,y,0)=-0.2sin(x) sin(y),{COLD}"), 10.0);
    let e = f.error(|x, y, t| (-0.2 * t).exp() * t.cos() * x.sin() * y.sin());
    assert!(e < 1e-4, "{e}");
    // 場所で速さが変わる波でも、エネルギーの代わりに、y によらない 1 次元の解と比べる: x によらない形 cos(3t) cos 3y
    let f = Film::new("u_(tt)=(1+x^(2))u_(xx)+u_(yy),u(x,y,0)= cos(3y),-1<=x<=1,0<=y<= pi ,t<=2", 10.0);
    let e = f.error(|_, y, t| (3.0 * t).cos() * (3.0 * y).cos());
    assert!(e < 5e-3, "{e}");
}

#[test]
fn sources_and_places() {
    // u_t = Δu + sin 3x、左右 0・上下は傾き 0 → sin 3x (1 − e^(−9t))/9
    let f = Film::new("u_(t)= @lap u+ sin (3x),u(x,y,0)=0,u(0,y,t)=0,u( pi ,y,t)=0,0<=y<=1,t<=1", 10.0);
    let e = f.error(|x, _, t| (3.0 * x).sin() * (1.0 - (-9.0 * t).exp()) / 9.0);
    assert!(e < 1e-4, "{e}");
    assert!(f.noted("書いていない下・上の端は傾き 0"), "{:?}", f.s.notes);
    // 場所で変わる係数と、時刻で変わる端: u = x² e^(2t) は u_t = x² u_xx + u_yy の解
    let f = Film::new("u_(t)=x^(2)u_(xx)+u_(yy),u(x,y,0)=x^(2),u(1,y,t)=e^(2t),u(2,y,t)=4e^(2t),0<=y<=1,t<=1", 10.0);
    let e = f.error(|x, _, t| x * x * (2.0 * t).exp());
    assert!(e < 5e-3, "{e}");
    // 傾きを決めた端・y で変わる端: u = xy + 2t + x² は u_t = Δu の解
    let f = Film::new("u_(t)= @lap u,u(x,y,0)=xy+x^(2),u_(x)(0,y,t)=y,u(1,y,t)=y+1+2t,u_(y)(x,0,t)=x,u(x,1,t)=x+x^(2)+2t,t<=1", 10.0);
    let e = f.error(|x, y, t| x * y + x * x + 2.0 * t);
    assert!(e < 1e-3, "{e}");
    // |∇u|²: v = e^u は熱の式の解。u = ln(1 + ½ e^(−2t) cos x cos y)
    for square in ["abs( @grad u)^(2)", "(u_(x)^(2)+u_(y)^(2))", " @grad u· @grad u"] {
        let f = Film::new(&format!("u_(t)= @lap u+{square},u(x,y,0)= ln(1+((1)/(2)) cos x cos y),0<=x<= pi ,0<=y<= pi ,t<=1"), 10.0);
        let e = f.error(|x, y, t| (1.0 + 0.5 * (-2.0 * t).exp() * x.cos() * y.cos()).ln());
        assert!(e < 1e-3, "{square}: {e}");
    }
}

#[test]
fn carried_along() {
    // u_t + u_x + 2u_y = 0: 山がそのまま (1, 2) の向きに
    let f = Film::new(&format!("u_(t)+u_(x)+2u_(y)=0,{BELL},t<=2"), 8.0);
    let [x, y] = f.middle(240);
    assert!((x - 2.0).abs() < 0.01 && (y - 4.0).abs() < 0.01, "{x} {y}");
    let u = f.frame(240);
    assert!(u.iter().all(|v| (-1e-9..=1.0).contains(v)) && u.iter().fold(0.0f64, |m, v| m.max(*v)) > 0.9);
    // (−y, x)·∇u で回る渦に乗る: 1/4 周で (2, 0) → (0, 2)
    let f = Film::new("u_(t)+(-y,x)· @grad u=0,u(x,y,0)=e^(-2(x-2)^(2)-2y^(2)),t<= pi /2", 5.0);
    let [x, y] = f.middle(240);
    assert!(x.abs() < 0.01 && (y - 2.0).abs() < 0.01, "{x} {y}");
    // 広がりながら運ばれる: 熱の核が動く
    let f = Film::new(&format!("u_(t)= @lap u-u_(x)+2u_(y),{BELL},t<=1"), 9.0);
    let e = f.error(|x, y, t| (-((x - t).powi(2) + (y + 2.0 * t).powi(2)) / (1.0 + 4.0 * t)).exp() / (1.0 + 4.0 * t));
    assert!(e < 5e-3, "{e}");
    // 左 3・右 1 の段は (3 + 1)/2 = 2 の速さで（保存の形）
    for row in ["u_(t)+uu_(x)=0", "u_(t)+ @falling(((u^(2))/(2)),x) =0"] {
        let f = Film::new(&format!("{row},u(x,y,0)= @cases(3, x<0; 1, x>=0),-5<=x<=10,0<=y<=1,t<=3"), 8.0);
        let front = |k: usize| f.xs[(0..f.n).find(|&i| f.frame(k)[i] < 2.0).unwrap()];
        let speed = (front(240) - front(80)) / 2.0;
        assert!((speed - 2.0).abs() < 0.13, "{row}: {speed}");
        assert!(f.noted("跳びの所で最大"), "{:?}", f.s.notes);
        assert!(!row.contains("uu_") || f.noted("保存則の形"));
    }
}

#[test]
fn diffusion_that_depends_on_the_value() {
    // u_t = Δ(u²): t^(−1/2) max(0, 1 − r²/(16 √t))（ちぎれずに、はっきりした縁のまま広がる）
    for row in ["u_(t)= @lap (u^(2))", "u_(t)= @div (2u @grad u)"] {
        let f = Film::new(&format!("{row},u(x,y,1)= max(0,1-((x^(2)+y^(2))/(16))),1<=t<=3"), 6.0);
        let e = f.error(|x, y, t| (1.0 - (x * x + y * y) / (16.0 * t.sqrt())).max(0.0) / t.sqrt());
        assert!(e < 0.03, "{row}: {e}");
        assert!(drift(f.graph("∬u dx", 0)) < 1e-8, "{row}: 量は変わらない");
        assert_eq!((f.times[0], f.times[240]), (1.0, 3.0));
    }
}

#[test]
fn two_unknowns_together() {
    // u_t = Δu − uv, v_t = ½Δv + uv: 足した量は変わらない
    let row = format!("u_(t)= @lap u-uv,v_(t)=((1)/(2)) @lap v+uv,u(x,y,0)=1,v(x,y,0)=e^(-x^(2)-y^(2)),t<=2");
    let f = Film::new(&row, 5.0);
    let sum: Vec<f64> = f.graph("∬u dx", 0).iter().zip(f.graph("∬u dx", 1)).map(|(a, b)| a + b).collect();
    assert!((sum[0] - 100.0 - PI).abs() < 1e-3 && drift(&sum) < 1e-4, "{}", drift(&sum));
    assert!(f.noted("色は u の値") && f.noted("v は ⚙"));
    // 見る量を替える
    let mut sheet = Sheet::new(&[&row]).set("which", 2);
    sheet.view[..4].copy_from_slice(&[-5.0, 5.0, -5.0, 5.0]);
    let g = Film::of(&sheet);
    assert!(g.noted("色は v の値") && (g.frame(0)[64 * 128 + 64] - 1.0).abs() < 0.02);
    // 微分の無い組: u_t = v, v_t = −u は (x cos t, −x sin t)
    let f = Film::new("u_(t)=v,v_(t)=-u,u(x,y,0)=x,v(x,y,0)=0", 2.0);
    let e = f.error(|x, _, t| x * t.cos());
    assert!(e < 1e-4, "{e}");
}

#[test]
fn growing_and_blowing_up() {
    // 一様な 1/2 から u(1 − u): 1/(1 + e^(−t))
    let f = Film::new("u_(t)= @lap u+u(1-u),u(x,y,0)=((1)/(2))", 3.0);
    let e = f.error(|_, _, t| 1.0 / (1.0 + (-t).exp()));
    assert!(e < 1e-5, "{e}");
    // 一様な 1 から u²: 1/(1 − t) は t = 1 で発散。それまでのコマだけを出す
    let f = Film::new("u_(t)= @lap u+u^(2),u(x,y,0)=1", 3.0);
    assert!(f.noted("t = 1 で発散"), "{:?}", f.s.notes);
    assert!(f.times.len() < 50 && f.times.iter().all(|t| *t <= 1.0));
    assert!(f.frame(f.times.len() - 1).iter().all(|v| v.is_finite()));
    // √(1 − 2t) は t = 1/2 で実数でなくなる
    assert!(Film::new("u_(t)= @lap u+ sqrt(1-2t),u(x,y,0)=1", 3.0).noted("t = 0.5 で、右辺が実数の値にならなくなった"));
}

#[test]
fn a_jump_stays_inside_its_range() {
    // 0 と 1 の四角は、広がっても 0〜1 から出ない（なめらかでない初めの形では、揺れない差分を使う）
    let f = Film::new("u_(t)= @lap u,u(x,y,0)= @cases(1, max( abs(x), abs(y))<1; 0, max( abs(x), abs(y))>=1),t<=1", 3.0);
    assert!((0..=240).all(|k| f.frame(k).iter().all(|v| (-1e-7..=1.0 + 1e-7).contains(v))));
}

#[test]
fn moving_the_view_does_not_change_the_answer() {
    let row = "u_(t)= @lap u+k u,u(x,y,0)=e^(-x^(2)-y^(2)),t<=1";
    let base = Sheet::new(&[row]).param("k", 0.5);
    let first = base.scene(0);
    let keep: Vec<(&str, &str)> = first.keep.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
    assert_eq!(keep, [("x0", "-10"), ("x1", "10"), ("y0", "-10"), ("y1", "10")]);
    let mut zoomed = base.clone();
    for (k, v) in &first.keep {
        zoomed = zoomed.set(k, v);
    }
    zoomed.view = [-1.0, 1.0, 0.0, 1.0, -1.0, 1.0];
    let (a, b) = (Film::of(&base), Film::of(&zoomed));
    assert_eq!((a.xs.clone(), a.frame(200)), (b.xs.clone(), b.frame(200)));
    // スライダーは効く: 全体の量は e^(kt) 倍
    let total = a.graph("∬u dx", 0);
    assert!((total[240] / total[0] - 0.5f64.exp()).abs() < 1e-4);
    // マスの数・時間の終わり・端の決まり
    let f = Film::of(&base.clone().set("cells", 33).set("ends", "zero"));
    assert!(f.n == 34 && f.noted("端の値は 0") && f.noted("17 × 17 と 34 × 34"));
    let f = Film::of(&Sheet::new(&["u_(t)= @lap u,u(x,y,0)=x"]).set("t1", 2).set("ends", "periodic"));
    assert!(f.times[240] == 2.0 && f.noted("つながる"));
}

#[test]
fn a_surface_shows_the_same_answer() {
    let row = format!("u_(t)= @lap u,u(x,y,0)=1+ sin x sin y,u(0,y,t)=1,u( pi ,y,t)=1,u(x,0,t)=1,u(x, pi ,t)=1,t<=1");
    let s = Sheet::new(&[&row]).solid().scene(0);
    assert!(s.check().is_ok() && s.cells.is_none());
    let l = &s.fills[0];
    assert_eq!(l.grid, Some([130, 130]));
    let t = &s.frames.as_ref().unwrap().tracks[0];
    assert_eq!((t.target, t.part, t.data.len()), (Target::Fills(0), Part::Raised, 241 * 130 * 130));
    // 点 (x, y, z) は 1 + e^(−2t) sin x sin y の上。端は 1
    for k in [0, 100, 240] {
        let time = k as f64 / 240.0;
        for (p, z) in l.points.chunks_exact(3).zip(&t.data[k * 130 * 130..]) {
            assert!((z - 1.0 - (-2.0 * time).exp() * p[0].sin() * p[1].sin()).abs() < 1e-4, "{p:?} {z}");
        }
    }
    let ends: Vec<f64> = (0..3).map(|k| l.points[k]).collect();
    assert!(ends[..2] == [0.0, 0.0] && (ends[2] - 1.0).abs() < 1e-12);
    // 3D でも、⚙ で床の塗りに
    let s = Sheet::new(&[&row]).solid().set("show", "map").scene(0);
    assert!(s.cells.is_some() && s.fills.is_empty());
}

#[test]
fn missing_starts_have_a_button() {
    let s = Sheet::new(&["u_(t)= @lap u"]).scene(0);
    assert!(s.problem.as_ref().unwrap().contains("u(x, y, 0) = …"));
    assert_eq!(s.actions[0].what, Act::Append(",u\\left(x,y,0\\right)=e^{-x^2-y^2}".into()));
    // Δ だけなら 1 次元とも読める: 2 つ目のボタン
    assert_eq!(s.actions[1].what, Act::Append(",u\\left(x,0\\right)=e^{-x^2}".into()));
    for row in ["u_(t)=u_(xx)+u_(yy)", "@diff(t) u = @diff(y,2) u ", "u_(tt)= @lap u-u_(y)"] {
        let s = Sheet::new(&[row]).scene(0);
        assert_eq!(s.actions.len(), 1, "{row}");
        assert_eq!(s.actions[0].what, Act::Append(",u\\left(x,y,0\\right)=e^{-x^2-y^2}".into()), "{row}");
    }
    let s = Sheet::new(&["u_(t)= @lap u-v,v_(t)=u,u(x,y,0)=1"]).scene(0);
    assert_eq!(s.actions[0].what, Act::Append(",v\\left(x,y,0\\right)=0".into()));
    // 足した行は、どちらも解ける
    assert!(Sheet::new(&["u_(t)= @lap u,u(x,y,0)=e^(-x^(2)-y^(2))"]).scene(0).cells.is_some());
    assert!(!Sheet::new(&["u_(t)= @lap u,u(x,0)=e^(-x^(2))"]).scene(0).lines.is_empty());
}

#[test]
fn mistakes_are_explained() {
    for (row, want) in [
        ("u_(t)=- @lap u,u(x,y,0)=1", "u_xx の係数が −1"),
        ("u_(t)=u_(xx)-2u_(yy),u(x,y,0)=1", "u_yy の係数が −2"),
        ("u_(tt)=- @lap u,u(x,y,0)=1", "符号を確かめて"),
        ("u_(t)=y u_(xx)+u_(yy),u(x,y,0)=1", "u_xx の係数が（(x, y) = (−9.844, −9.844) で） −9.844"),
        ("u_(t)= @lap @lap u,u(x,y,0)=1", "u_xxxx の係数が 1"),
        ("u_(t)=u_(yy),u(x,0)=1", "u(x, y, 0) = …"),
        ("u_(t)= @lap u,u(x,y,0)=1,u(0,t)=1", "3 つの場所で"),
        ("u_(t)= @lap u,u(x,y,0)=1,u(0,x,t)=1", "「u(0,x,t)=1」は、平面の上の時間発展の条件として読めません"),
        ("u_(t)= @lap u,u(x,y,0)=z", "x・y・t・未知の関数"),
        ("u_(t)= @lap u,u(x,y,0)=t", "x と y だけの式"),
        ("u_(t)= @lap u,u(x,y,0)=1,u(0,y,t)=x", "数か y・t の式"),
        ("u_(t)= @lap u+k u,u(x,y,0)=1", "変数 'k' はここでは使えません（パラメータとして定義"),
        ("u_(t)= @lap u+v,u(x,y,0)=1,v(x,y,0)=1", "v の時間の式"),
        ("u_(t)= @lap u,u(x,y,0)=ln(x)", "実数の値になりません"),
        ("u_(t)= @lap u,u(x,y,0)=1,u(0,y,t)=0,u(1,y,t)=0,u(2,y,t)=0", "3 か所"),
        ("u_(t)= @lap u,u(x,y,0)=1,u(0,y,t)=0,u_(x)(0,y,t)=0,u(1,y,t)=0", "端の条件が 2 つ"),
        ("u_(t)= @lap u+ @grad u,u(x,y,0)=1", "∇u はベクトル"),
        ("u_(t)=u(x-1,y,t)+u_(yy),u(x,y,0)=1", "決まった場所・時刻の値"),
        ("i u_(t)= @lap u,u(x,y,0)=1", "実数の式だけ"),
        ("u_(t)= @lap u,u(x,y,0)=1,u_(t)(x,y,0)=0", "u(x, y, 0) だけを書いて"),
        ("u_(t)= @lap u,u(x,y,0)=1,1<=y<=0", "計算する範囲"),
        ("u(x,y,0)=e^(-x^(2))", "時間の式と同じ行に"),
    ] {
        let e = Sheet::new(&[row]).error(0);
        assert!(e.contains(want), "{row}: {e}");
        assert!(!e.contains('#'), "内部の名前が出ている: {e}");
    }
    assert!(Film::new("u_(t)+ sin (u)u_(x)=0,u(x,y,0)=e^(-x^(2)-y^(2)),t<=1", 3.0).noted("正しくないことがあります"));
}

#[test]
fn lines_and_other_rows_stay_as_they_were() {
    // u(x, 0) と x・t だけの行は、Δ を使っても 1 次元の曲線のまま
    for row in ["u_(t)=u_(xx),u(x,0)=e^(-x^(2))", "u_(t)= @lap u,u(x,0)=e^(-x^(2))", "u_(t)= @lap u,u(x,0)=e^(-x^(2)),u(-3,t)=0,u(3,t)=0"] {
        let s = Sheet::new(&[row]).scene(0);
        assert!(s.cells.is_none() && s.kind.starts_with("時間発展") && s.graphs[0].title == "∫u dx", "{row}");
    }
    // y の入る、時間発展でない行
    for row in ["y=x_(t)", "u_(t)=1", "z=x^2-y^2", "f(x,y,0)=1"] {
        if let Ok(l) = Sheet::new(&[row]).read(0) {
            assert!(!matches!(l.plot, Plot::Scene(_)), "{row}");
        }
    }
    let rows = ["f(x,y,t)=e^(-2t) sin x sin y", " @diff(t) f(x,y,t)= @lap f(x,y,t)"];
    if let Ok(l) = Sheet::new(&rows).param("t", 1.0).read(1) {
        assert!(!matches!(l.plot, Plot::Scene(_)), "利用者の関数の等式: {}", l.kind);
    }
}

#[test]
fn a_slice_of_time_gives_the_same_answer() {
    // 持ち時間がとても短くても、同じ頼みを続けて出せば最後まで進み、答えは一度に解いたものと同じ。途中では粗い格子の絵を見せる
    let row = "u_(t)= @lap u+u-u^(3),u(x,y,0)= sin x cos y,-3<=x<=3,-3<=y<=3,t<=2";
    let ask = || {
        graph_core::definitions(row);
        graph_core::view_settings("cells=32");
        let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
        graph_core::plot(row, &view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, true, 0)
            .unwrap_or_else(|_| panic!("描けない"))
    };
    graph_core::timing::set_work_slice(1.0);
    let (mut seen, mut last) = (Vec::new(), ask());
    loop {
        let left = last.unfinished();
        if left.is_empty() || seen.len() > 5000 {
            break;
        }
        seen.push(left);
        last = ask();
    }
    assert!(seen.len() > 2 && seen[0].contains("t = ") && seen.iter().any(|s| s.contains("32 × 32 の格子で")), "{seen:?}");
    let mut again = ask();
    assert!(again.unfinished().is_empty(), "終わった解は覚えている");
    graph_core::timing::forget_all();
    graph_core::timing::set_work_slice(1e6);
    let mut whole = ask();
    assert!(whole.unfinished().is_empty());
    let data = last.take_scene_data();
    assert_eq!(data, whole.take_scene_data());
    assert_eq!(data, again.take_scene_data());
}
