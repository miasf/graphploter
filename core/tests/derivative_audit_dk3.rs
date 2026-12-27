//! いろいろな微分（物質・劣・分数階・超関数・距離・形状・シュワルツ）の点検の回帰テスト。記録は `docs/record-derivatives-dk3.md`。
//!
//! 答えは手計算。文は `latexToText`・`latexToSetText` の出力の形。記号の形・定義どおりの形・正しい主張と間違った主張の対を、題材ごとの表に並べる。
//! 今は間違う行（‼）と読めない行（×）は、正しい答えを期待値にして `#[ignore = "未対応: …"]` に置く。
//!
//! 表は（ほかの行の定義, 行, 期待する答え）。定義は ` ; ` 区切りで、`$a=0.3` はスライダー。答えの書き方:
//! 真・偽／`=` 厳密値の LaTeX／`~` 近似値／`図` 同じ図になる行／`無` 値が無い（発散・存在しない・定義されない）

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::{equation, exact_eval, generic, mesh};
use num_complex::Complex64;
use sets::Sets;

/// 定義の行とスライダー
fn split(defs: &str) -> (Vec<&str>, Vec<(&str, f64)>) {
    let (sliders, rows): (Vec<&str>, Vec<&str>) = defs.split(" ; ").filter(|d| !d.is_empty()).partition(|d| d.starts_with('$'));
    let sliders = sliders.iter().map(|s| s[1..].split_once('=').map(|(n, v)| (n, v.parse().unwrap())).unwrap()).collect();
    (rows, sliders)
}

/// 描く道の数の値（有限のときだけ）
fn number(rows: &[&str], sliders: &[(&str, f64)], row: &str) -> Option<f64> {
    mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let mut own = [row.to_string()];
    let _defs = generic::install(&rows.join("\n"), &mut own, &params).ok()?;
    let v = equation::eval_constant_with(&own[0], &params).ok()?.0;
    v.is_finite().then_some(v)
}

/// 頂点の位置の最小と最大（面の図は、広さだけでは高さの違いが分からないので）
fn extent(s: &Sets, row: &str) -> Vec<f64> {
    let mut out = vec![f64::INFINITY; 3];
    out.extend([f64::NEG_INFINITY; 3]);
    for p in s.mesh(row).positions().chunks(3) {
        for k in 0..3 {
            if p[k].is_finite() {
                out[k] = out[k].min(p[k] as f64);
                out[k + 3] = out[k + 3].max(p[k] as f64);
            }
        }
    }
    out
}

/// 1 行を確かめ、違えば理由を返す
fn wrong(defs: &str, row: &str, want: &str) -> Option<String> {
    let (rows, sliders) = split(defs);
    let base = rows.iter().fold(Sets::new(), |s, d| s.def(d));
    let base = sliders.iter().fold(base, |s, (n, v)| s.slider(n, *v));
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let exact = || exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
    let mark = want.chars().next().unwrap();
    let rest = &want[mark.len_utf8()..];
    match mark {
        // 保存した行と、新しく打った行（⚙ の line）の両方で
        '真' | '偽' => {
            let head = if mark == '真' { "成り立つ（真）" } else { "成り立たない（偽）" };
            [base.clone(), base.set("line=true")].iter().find_map(|s| match s.read(row) {
                Ok(k) if k.starts_with(head) => None,
                other => Some(format!("{other:?}")),
            })
        }
        '=' => {
            let r = exact();
            (r.status() != 1 || r.latex() != rest).then(|| format!("{} {} {}", r.status(), r.latex(), r.reason()))
        }
        '~' => {
            let (v, w) = (number(&rows, &sliders, row), rest.parse::<f64>().unwrap());
            (!v.is_some_and(|v| (v - w).abs() <= 1e-6 * (1.0 + w.abs()))).then(|| format!("{v:?}"))
        }
        '図' => {
            if let Err(e) = base.read(row) {
                return Some(e);
            }
            if !rest.contains(['⦃', '∅']) {
                let (a, b) = (extent(&base.clone().solid(), row), extent(&base.solid(), rest));
                return (!a.iter().zip(&b).all(|(a, b)| a == b || (a - b).abs() < 1e-3)).then(|| format!("{a:?} / {b:?}"));
            }
            base.shape(row).differs(&base.shape(rest)).map(|d| format!("{d}が違う"))
        }
        '無' => {
            let (r, v) = (exact(), number(&rows, &sliders, row));
            (r.status() == 1 || r.status() == 2 || v.is_some()).then(|| format!("{} {v:?}", r.latex()))
        }
        _ => panic!("答えの書き方: {want}"),
    }
}

#[track_caller]
fn check(table: &[(&str, &str, &str)]) {
    let bad: Vec<String> = table.iter().filter_map(|(d, r, w)| wrong(d, r, w).map(|e| format!("{d} ; {r}\n    答え {w}、出たもの {}", e.chars().take(300).collect::<String>()))).collect();
    assert!(bad.is_empty(), "{} 個が違う:\n{}", bad.len(), bad.join("\n"));
}

// ---------------------------------------------------------------- 間違った値・真偽（‼）

#[test]
#[ignore = "未対応: 割り算のある自分の演算子の等式を、いつも「真」と言う"]
fn own_operator_quotients_are_not_always_true() {
    check(&[
        ("S(p)(x)=((p'''(x))/(p'(x)))-((3)/(2))(((p''(x))/(p'(x))))^(2)", "S(f∘g)(x)=S(f)(g(x))+S(g)(x)", "偽"),
        ("S(p)(x)=((p''(x))/(p'(x)))", "S(f)(x)=0", "偽"),
        ("S(p)(x)=((p''(x))/(p'(x)))", "S(f∘g)(x)=0", "偽"),
        ("S(p)(x)=((p'''(x))/(p'(x)))-((3)/(2))(((p''(x))/(p'(x))))^(2)", "S(f)(x)=0", "偽"),
        ("S(p)(x)=((p'''(x))/(p'(x)))-((3)/(2))(((p''(x))/(p'(x))))^(2)", "S(f∘g)(x)=0", "偽"),
    ]);
}

#[test]
#[ignore = "未対応: 定義の中の xH(x) を x·H·x と読む"]
fn heaviside_in_a_definition_keeps_its_argument() {
    check(&[
        ("f(x)=xH(x)", "D^(2)f= {delta}", "真"),
        ("f(x)=xH(x)", "Df", r"=\begin{cases}0&(x<0)\\1&(x>0)\end{cases}"),
        ("f(x)=xH(x)", "Df=H", "真"),
        ("f(x)=x*H(x)", "D^(2)f= {delta}", "真"),
        ("f(x)=e^(x)H(x)", "Df=f+ {delta}", "真"),
    ]);
}

#[test]
#[ignore = "未対応: (…)′ が跳び・折れ目を見ない微分になり、δ と比べて間違える"]
fn a_prime_on_parentheses_is_the_same_derivative() {
    check(&[
        ("", "( abs(x))''=2 dirac (x)", "真"),
        ("", "(e^(x)H(x))'=e^(x)H(x)+ dirac (x)", "真"),
        ("", "( cos (x)H(x))'=- sin (x)H(x)+ dirac (x)", "真"),
        ("", "(e^(x)H)'=e^(x)H+ {delta}", "真"),
        ("", "( cos (x)H)'=- sin (x)H+ {delta}", "真"),
        ("", "( cos (x)H)'=- sin (x)H", "偽"),
        ("", "( sign (x))'=2 dirac (x)", "真"),
        ("", "( abs(x))''=2 {delta}", "真"),
        ("", "(H)'= {delta}", "真"),
    ]);
}

#[test]
#[ignore = "未対応: ふつうの積分の中の H(x) を文字 H·x と読み、反例を出す"]
fn heaviside_inside_an_ordinary_integral() {
    check(&[
        ("phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(H(x) phi '(x)) = phi (0)", "真"),
        ("", "@int(x,-∞,∞)(H(x)e^(-x^(2))) =((sqrt(pi))/(2))", "真"),
    ]);
}

#[test]
#[ignore = "未対応: 外挿の誤差 1e-7 を見ずに等式を「偽」と言う"]
fn grunwald_letnikov_is_compared_with_its_error() {
    check(&[
        ("f(x)=x", "@glfd(1/2) f(1)=D^(1/2)f(1)", "真"),
        ("f(x)=x", "@glfd(1/2) f(1)=((2)/(sqrt(pi)))", "真"),
        ("f(x)=x^(2)", "@glfd(1/2) f(1)=D^(1/2)f(1)", "真"),
    ]);
}

#[test]
#[ignore = "未対応: ∀ を 2 つ重ねた √ の条件の所属を、12 等分の点の近似で「偽」と言う"]
fn two_quantifiers_with_a_root() {
    check(&[
        ("", "(((3)/(5)),((4)/(5)))∈ ⦃(a,b)∣@forall(x) @forall(y) sqrt(x^(2)+y^(2))>=ax+by⦄", "真"),
        ("", "(((3)/(5)),((4)/(5)))∈ ⦃(a,b)∣@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=as+bt⦄", "真"),
        ("", "(((1)/(2)),((1)/(2)))∈ ⦃(a,b)∣@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=as+bt⦄", "真"),
    ]);
}

#[test]
#[ignore = "未対応: 組で受け取る仮引数 e・i を、数の e・虚数単位と読む"]
fn parameters_named_e_or_i_in_a_pair() {
    check(&[
        ("d((a,b),(c,e))= abs(a-c)+ abs(b-e) ; {gamma} (t)=(t,t^(2))", "@lim(s,1) ((d( {gamma} (s), {gamma} (1)))/(abs(s-1)))", "~3"),
        ("d((a,b),(c,e))= abs(a-c)+ abs(b-e)", "d((1,2),(2,4))", "~3"),
        ("d((a,b),(c,e))= abs(a-c)+ abs(b-e) ; g(s)=(s,s^(2))", "d(g(2),g(1))", "~3"),
        ("d((a,b),(c,e))= abs(a-c)+ abs(b-e)", "@lim(s,1) ((d((s,s^(2)),(1,1)))/(abs(s-1)))", "~3"),
        ("d((a,b),(c,e))=c+e", "d((0,0),(1,2))", "~3"),
        ("d((a,b),(c,i))=c+i", "d((0,0),(1,2))", "~3"),
        ("h((a,e))=a+e", "h((1,2))", "~3"),
    ]);
}

// ---------------------------------------------------------------- A 物質微分

/// スカラー場の Df/Dt
#[test]
fn material_1() {
    check(&[
        ("f(x,y,t)=xe^(-t)", "@diff(t) f +x @diff(x) f -y @diff(y) f =0", "真"),
        ("f(x,y,t)=xe^(-t)", "@diff(t) f +x @diff(x) f -y @diff(y) f =xe^(-t)", "偽"),
        ("f(x,y,t)=xe^(-t)", "( @diff(t) +x @diff(x) -y @diff(y) )f=0", "真"),
        ("f(x,y,t)=xe^(-t)", "( @diff(t) +x @diff(x) + @diff(y) )f=x", "偽"),
        ("g(x,y)=x^(2)+y^(2) ; v(x,y)=(-y,x)", "v* @grad g=0", "真"),
        ("g(x,y)=x^(2)+y^(2) ; v(x,y)=(x,y)", "v* @grad g", "図2x^(2)+2y^(2)"),
        ("g(x,y,z)=xyz ; v(x,y,z)=(y,z,x)", "v* @grad g=y^(2)z+xz^(2)+x^(2)y", "真"),
        ("g(x,t)= sin (x-3t)", "@diff(t) g -3 @diff(x) g =0", "偽"),
        ("u(x,t)=((x)/(1+t))", "@diff(t) u +u @diff(x) u =0", "真"),
        ("u(x,t)=((x)/(1+t))", "@diff(t) u +u @diff(x) u =u", "偽"),
        ("M(f)(x,t)= @lim(h,0) ((f(x+3h,t+h)-f(x,t))/(h)) ; g(x,t)=x^(2)t", "M(g)(x,t)=x^(2)+6xt", "真"),
        ("M(f)(x,t)= @lim(h,0) ((f(x+3h,t+h)-f(x,t))/(h)) ; g(x,t)=x^(2)t", "M(g)(x,t)=x^(2)+2xt", "偽"),
        ("g(x,y)=x+xy ; v(x,y)=(x,-y)", "v* @grad g", "図x"),
        ("f(x,y,t)=xe^(-t) ; w(x,y,t)=(x,-y,1)", "w* @grad f=0", "真"),
        ("f(x,y,t)=xe^(-t)", "@diff(t) f +(x,-y)*( @diff(x) f , @diff(y) f )=0", "真"),
        ("f(x,y,t)=xe^(-t)", "@diff(t) f +(x,-y)*( @diff(x) f , @diff(y) f )=1", "偽"),
    ]);
}

/// スカラー場の Df/Dt（まだ読めない書き方）
#[test]
#[ignore = "未対応: スカラー場の Df/Dtの、まだ読めない書き方"]
fn material_1_unread() {
    check(&[
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((Df)/(Dt))", "図0"),
        ("f(x,y,t)=xe^(-t) ; u=(x,-y)", "((D)/(Dt))f", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((D f)/(D t))", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((Df)/(Dt))=0", "真"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((Df)/(Dt))=x", "偽"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((Df)/(Dt))= @diff(t) f +u* @grad f", "真"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "@diff(t) f +u* @grad f", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "@diff(t) f +(u* @grad )f", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "@diff(t) f +u* @grad f=0", "真"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "@diff(t) f +(u* @grad )f=0", "真"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "@diff(t) f +u* @grad f=x", "偽"),
        ("f(x,y,t)=xe^(-t)", "@diff(t) f +x @diff(x) f -y @diff(y) f", "図0"),
        ("g(x,y,t)=xyt ; v(x,y)=(x,-y)", "@diff(t) g +v* @grad g=xy", "真"),
        ("g(x,y,t)=xyt ; v(x,y)=(x,-y)", "@diff(t) g +v* @grad g=xy+t", "偽"),
        ("v(x,y,z)=(y,z,x)", "(v* @grad )v=(z,x,y)", "真"),
        ("g(x,t)= sin (x-3t) ; u(x)=3", "((Dg)/(Dt))=0", "真"),
        ("D_(t)(f)(x,y,t)= @diff(t) f +x @diff(x) f -y @diff(y) f ; g(x,y,t)=xe^(-t)", "D_(t)(g)(x,y,t)=0", "真"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((Df)/(Dt))(x,y,t)", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "((D)/(Dt))f(x,y,t)", "図0"),
        ("f(x,y,t)=xe^(-t) ; u(x,y)=(x,-y)", "D_(t)f+u* @grad f", "図0"),
    ]);
}

/// 加速度 Du/Dt
#[test]
fn material_2() {
    check(&[
        ("u(x,y)=(x,-y)", "x @diff(x) u -y @diff(y) u =(x,y)", "真"),
        ("g(x,t)= sin (x-3t)", "@diff(t) g +3 @diff(x) g =0", "真"),
        ("u(x,y)=(x,-y)", "x @diff(x) u -y @diff(y) u", "図(x,y)"),
        ("u(x,y)=(x,-y)", "Du(2,3) @gauss((2,-3))", r"=\left(2,3\right)"),
        ("u(x,y)=(x,-y)", "Du(2,3) @gauss((2,-3)) =(2,3)", "真"),
        ("u(x,y)=(x,-y)", "Du(2,3) @gauss((2,-3)) =(2,-3)", "偽"),
        ("v(x,y,z)=(y,z,x)", "y @diff(x) v +z @diff(y) v +x @diff(z) v =(z,x,y)", "真"),
        ("u(x,y)=(-y,x)", "-y @diff(x) u +x @diff(y) u =(-x,-y)", "真"),
        ("u(x,y)=(x,-y) ; J= ⟦1,0;0,-1⟧", "J ⟦x;-y⟧ =(x,y)", "真"),
    ]);
}

/// 加速度 Du/Dt（まだ読めない書き方）
#[test]
#[ignore = "未対応: 加速度 Du/Dtの、まだ読めない書き方"]
fn material_2_unread() {
    check(&[
        ("u(x,y)=(x,-y)", "((Du)/(Dt))", "図(x,y)"),
        ("u(x,y)=(x,-y)", "((Du)/(Dt))=(x,y)", "真"),
        ("u(x,y)=(x,-y)", "((Du)/(Dt))=(x,-y)", "偽"),
        ("u(x,y)=(x,-y)", "(u* @grad )u", "図(x,y)"),
        ("u(x,y)=(x,-y)", "(u* @grad )u=(x,y)", "真"),
        ("u(x,y)=(x,-y)", "(u* @grad )u=(x,-y)", "偽"),
        ("u(x,y)=(-y,x)", "(u* @grad )u=(-x,-y)", "真"),
        ("u(x,y)=(-y,x)", "(u* @grad )u=(x,y)", "偽"),
        ("u(x,y)=(x,-y)", "Du(2,3) @gauss(u(2,3))", r"=\left(2,3\right)"),
        ("v(x,y,z)=(y,z,x)", "(v* @grad )v=(x,y,z)", "偽"),
        ("u(x,y)=(x,-y)", "((D)/(Dt))u(x,y)", "図(x,y)"),
    ]);
}

/// 流れに沿う微分
#[test]
fn material_3() {
    check(&[
        ("f(x,y,t)=xe^(-t)", "@diff(t) f(2e^(t),3e^(-t),t)=0", "真"),
        ("f(x,y,t)=xe^(-t)", "@diff(t) f(2e^(t),3e^(-t),t)=2", "偽"),
        ("u(x,y)=(x,-y) ; X(t)=(2e^(t),3e^(-t))", "X'(t)=u(X(t))", "真"),
        ("X(t)=(2 cos t,2 sin t)", "X''(t)=-X(t)", "真"),
        ("f(x,y)=x^(2)+y ; X(t)=(2e^(t),3e^(-t))", "@diff(t) f(X(t))=8e^(2t)-3e^(-t)", "真"),
        ("f(x,y)=x^(2)+y ; X(t)=(2e^(t),3e^(-t))", "@diff(t) f(X(t))=X'(t)* @grad f(X(t))", "真"),
        ("f(x)= abs(x) ; X(t)=t", "@lim(h,0) ((f(X(h))-f(X(0)))/(h))", "無"),
    ]);
}

/// 流れに沿う微分（まだ読めない書き方）
#[test]
#[ignore = "未対応: 流れに沿う微分の、まだ読めない書き方"]
fn material_3_unread() {
    check(&[
        ("u(x,y)=(x,-y) ; X(t)=(2e^(t),3e^(t))", "X'(t)=u(X(t))", "偽"),
        ("f(x,y)=x^(2)+y ; X(t)=(2e^(t),3e^(-t))", "@diff(t) f(X(t))=8e^(2t)+3e^(-t)", "偽"),
    ]);
}

/// 体積の輸送
#[test]
fn material_4() {
    check(&[
        ("G(t)= @int(x,0,e^(t))(@int(y,0,e^(-t))(x))", "G'(0)", "~0.5000000000000003"),
        ("G(t)= @int(x,0,e^(t))(@int(y,0,e^(-t))(x))", "G'(t)=e^(t)", "偽"),
    ]);
}

/// 体積の輸送（まだ読めない書き方）
#[test]
#[ignore = "未対応: 体積の輸送の、まだ読めない書き方"]
fn material_4_unread() {
    check(&[
        ("", "@diff(t) @int(x,0,e^(t))(@int(y,0,e^(-t))(x)) = @int(x,0,e^(t))(@int(y,0,e^(-t))(x))", "真"),
        ("", "@diff(t) @int(x,0,e^(t))(@int(y,0,e^(-t))(x)) =0", "偽"),
        ("", "@diff(t) @int(x,0,e^(t))(@int(y,0,e^(t))(1)) = @int(x,0,e^(t))(@int(y,0,e^(t))(2))", "真"),
        ("", "@diff(t) @int(x,0,e^(t))(@int(y,0,e^(t))(1)) = @int(x,0,e^(t))(@int(y,0,e^(t))(1))", "偽"),
        ("", "@diff(t) @int(x,0,e^(t))(x) =e^(2t)", "真"),
        ("", "@diff(t) @int(x,0,e^(t))(x) =e^(t)", "偽"),
        ("G(t)= @int(x,0,e^(t))(x)", "G'(t)= @int(x,0,e^(t))(2x)", "真"),
    ]);
}

// ---------------------------------------------------------------- B 劣微分・余微分

/// |x| の劣微分
#[test]
fn subdifferential_1() {
    check(&[
        ("f(x)= abs(x)", "∂f(0)", "図⦃x∣x∈([-1,1])⦄"),
        ("f(x)= abs(x)", "∂f(0)=[-1,1]", "真"),
        ("f(x)= abs(x)", "∂f(0)=[0,1]", "偽"),
        ("f(x)= abs(x)", "⦃g∣@forall(y) f(y)>=f(0)+g*(y-0)⦄ =[-1,1]", "真"),
        ("f(x)= abs(x)", "⦃g∣@forall(y) f(y)>=f(0)+g*(y-0)⦄=[-1,1]", "真"),
        ("f(x)= abs(x)", "⦃g∣@forall(y) f(y)>=f(0)+g*(y-0)⦄ =[0,1]", "偽"),
        ("f(x)= abs(x)", "⦃g∣@forall(y) f(y)>=f(0)+g*(y-0)⦄=[0,1]", "偽"),
        ("", "⦃g∣@forall(y) abs(y)>=gy⦄", "図⦃x∣x∈([-1,1])⦄"),
        ("", "⦃g∣@forall(y) abs(y)>=gy⦄ =[-1,1]", "真"),
        ("", "⦃g∣@forall(y) abs(y)>=gy⦄=[-1,1]", "真"),
        ("", "⦃g∣@forall(y) abs(y)>=gy⦄ =[-1,2]", "偽"),
        ("", "⦃g∣@forall(y) abs(y)>=gy⦄=[-1,2]", "偽"),
        ("f(x)= abs(x)", "∂f(0)= ⦃s∣@forall(y) f(y)>=f(0)+sy⦄", "真"),
        ("f(x)= abs(x)", "∂f(0)=⦃s∣@forall(y) f(y)>=f(0)+sy⦄", "真"),
        ("f(x)= abs(x)", "∂f(0)= ⦃s∣@forall(y) f(y)>=f(0)+2sy⦄", "偽"),
        ("f(x)= abs(x)", "∂f(0)=⦃s∣@forall(y) f(y)>=f(0)+2sy⦄", "偽"),
        ("f(x)= abs(x)", "∂f(3)=⦃1⦄", "真"),
        ("f(x)= abs(x)", "∂f(0)= ⦃g∣abs(g)<=1⦄", "真"),
        ("f(x)= abs(x)", "∂f(0)=⦃g∣abs(g)<=1⦄", "真"),
    ]);
}

/// |x| の劣微分（まだ読めない書き方）
#[test]
#[ignore = "未対応: |x| の劣微分の、まだ読めない書き方"]
fn subdifferential_1_unread() {
    check(&[
        ("", "∂ abs(* abs((0)", "図⦃x∣x∈([-1,1])⦄"),
        ("", "∂ abs(* abs((0)=[-1,1]", "真"),
    ]);
}

/// max(0,1−x)
#[test]
fn subdifferential_2() {
    check(&[
        ("f(x)= max (0,1-x)", "∂f(1)=[-1,0]", "真"),
        ("f(x)= max (0,1-x)", "∂f(1)=[0,1]", "偽"),
        ("f(x)= max (0,1-x)", "⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄ =[-1,0]", "真"),
        ("f(x)= max (0,1-x)", "⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄=[-1,0]", "真"),
        ("f(x)= max (0,1-x)", "⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄ =⦃0⦄", "偽"),
        ("f(x)= max (0,1-x)", "⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄=⦃0⦄", "偽"),
        ("f(x)= max (0,1-x)", "∂f(1)= ⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄", "真"),
        ("f(x)= max (0,1-x)", "∂f(1)=⦃s∣@forall(y) f(y)>=f(1)+s(y-1)⦄", "真"),
    ]);
}

/// ℓ¹ ノルム
#[test]
fn subdifferential_3() {
    check(&[
        ("f(x,y)= abs(x)+ abs(y)", "∂f(0,0)", "図⦃(x,y)∣abs(x)<=1∧abs(y)<=1⦄"),
        ("f(x,y)= abs(x)+ abs(y)", "∂f(0,0)=[-1,1]^(2)", "真"),
        ("f(x,y)= abs(x)+ abs(y)", "∂f(0,0)=[-1,1]×[-1,1]", "真"),
        ("f(x,y)= abs(x)+ abs(y)", "∂f(0,0)=[0,1]×[-1,1]", "偽"),
        ("f(x,y)= abs(x)+ abs(y)", "(1,-1)∈∂f(0,0)", "真"),
        ("f(x,y)= abs(x)+ abs(y)", "(1,-2)∈∂f(0,0)", "偽"),
        ("", "(1,-1)∈ ⦃(a,b)∣@forall(x) @forall(y) abs(x)+ abs(y)>=ax+by⦄", "真"),
        ("", "(1,-2)∈ ⦃(a,b)∣@forall(x) @forall(y) abs(x)+ abs(y)>=ax+by⦄", "偽"),
        ("", "(1,0,-1)∈ ⦃(a,b,c)∣@forall(s) @forall(t) @forall(u) abs(s)+ abs(t)+ abs(u)>=as+bt+cu⦄", "真"),
    ]);
}

/// ℓ¹ ノルム（まだ読めない書き方）
#[test]
#[ignore = "未対応: ℓ¹ ノルムの、まだ読めない書き方"]
fn subdifferential_3_unread() {
    check(&[
        ("f(x,y,z)= abs(x)+ abs(y)+ abs(z)", "(1,0,-1)∈∂f(0,0,0)", "真"),
        ("", "⦃(a,b)∣@forall(s) @forall(t) abs(s)+ abs(t)>=as+bt⦄ =[-1,1]^(2)", "真"),
        ("", "⦃(a,b)∣@forall(s) @forall(t) abs(s)+ abs(t)>=as+bt⦄=[-1,1]×[-1,1]", "真"),
        ("", "⦃(a,b)∣@forall(s) @forall(t) abs(s)+ abs(t)>=as+bt⦄ =[0,1]^(2)", "偽"),
        ("", "⦃(a,b)∣@forall(s) @forall(t) abs(s)+ abs(t)>=as+bt⦄=[0,1]×[0,1]", "偽"),
    ]);
}

/// ℓ² ノルム
#[test]
fn subdifferential_4() {
    check(&[
        ("f(x,y)= sqrt(x^(2)+y^(2))", "∂f(0,0)", "図⦃(x,y)∣x^(2)+y^(2)<=1⦄"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "∂f(0,0)= ⦃(a,b)∣a^(2)+b^(2)<=1⦄", "真"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "∂f(0,0)=⦃(a,b)∣a^(2)+b^(2)<=1⦄", "真"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "∂f(0,0)= ⦃(a,b)∣a^(2)+b^(2)<=2⦄", "偽"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "∂f(0,0)=⦃(a,b)∣a^(2)+b^(2)<=2⦄", "偽"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "(((3)/(5)),((4)/(5)))∈∂f(0,0)", "真"),
        ("f(x,y)= sqrt(x^(2)+y^(2))", "(1,1)∈∂f(0,0)", "偽"),
        ("", "(1,1)∈ ⦃(a,b)∣@forall(x) @forall(y) sqrt(x^(2)+y^(2))>=ax+by⦄", "偽"),
        ("", "@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=((3)/(5))s+((4)/(5))t", "真"),
        ("", "@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=((3s+4t)/(5))", "真"),
        ("", "@forall(s) @forall(t) sqrt(s^(2)+t^(2))>=s+t", "偽"),
        ("", "((1)/(2))∈ ⦃a∣@forall(s) sqrt(s^(2))>=as⦄", "真"),
        ("", "((1)/(2))∈ ⦃a∣@forall(s) sqrt(s^(2)+1)>=as⦄", "真"),
        ("", "0.6∈ ⦃a∣@forall(s) sqrt(s^(2)+1)>=as+0.8⦄", "真"),
        ("", "(((1)/(2)),((1)/(2)))∈ ⦃(a,b)∣@forall(s) @forall(t) s^(2)+t^(2)>=(as+bt)^(2)⦄", "真"),
    ]);
}

/// ℓ² ノルム（まだ読めない書き方）
#[test]
#[ignore = "未対応: ℓ² ノルムの、まだ読めない書き方"]
fn subdifferential_4_unread() {
    check(&[
        ("", "⦃(a,b)∣@forall(x) @forall(y) sqrt(x^(2)+y^(2))>=ax+by⦄ = ⦃(a,b)∣a^(2)+b^(2)<=1⦄", "真"),
        ("", "⦃(a,b)∣@forall(x) @forall(y) sqrt(x^(2)+y^(2))>=ax+by⦄=⦃(a,b)∣a^(2)+b^(2)<=1⦄", "真"),
    ]);
}

/// 凸でない・空
#[test]
fn subdifferential_5() {
    check(&[
        ("f(x)=- abs(x)", "∂f(0)", "図∅"),
        ("f(x)=- abs(x)", "∂f(0)=∅", "真"),
        ("f(x)=x^(3)", "∂f(1)=∅", "真"),
        ("f(x)=x^(3)", "∂f(1)=⦃3⦄", "偽"),
        ("", "⦃s∣@forall(y) - abs(y)>=sy⦄ =∅", "真"),
        ("", "⦃s∣@forall(y) - abs(y)>=sy⦄=∅", "真"),
        ("", "3∈ ⦃s∣@forall(t) t^(3)>=1+s(t-1)⦄", "偽"),
        ("f(x,y)=- abs(x)- abs(y)", "∂f(0,0)=∅", "真"),
    ]);
}

/// 凸でない・空（まだ読めない書き方）
#[test]
#[ignore = "未対応: 凸でない・空の、まだ読めない書き方"]
fn subdifferential_5_unread() {
    check(&[
        ("", "⦃s∣@forall(y) y^(3)>=1+s(y-1)⦄ =∅", "真"),
        ("", "⦃s∣@forall(y) y^(3)>=1+s(y-1)⦄=∅", "真"),
        ("", "⦃s∣@forall(y) y^(3)>=1+s(y-1)⦄ =⦃3⦄", "偽"),
        ("", "⦃s∣@forall(y) y^(3)>=1+s(y-1)⦄=⦃3⦄", "偽"),
        ("", "⦃s∣@forall(t) t^(3)>=1+s(t-1)⦄ =∅", "真"),
        ("", "⦃s∣@forall(t) t^(3)>=1+s(t-1)⦄=∅", "真"),
        ("", "⦃s∣@forall(t) t^(3)>=1+s(t-1)⦄ =⦃3⦄", "偽"),
        ("", "⦃s∣@forall(t) t^(3)>=1+s(t-1)⦄=⦃3⦄", "偽"),
        ("f(x)= floor(x)", "∂f(0)=∅", "真"),
    ]);
}

/// 和の規則
#[test]
fn subdifferential_6() {
    check(&[
        ("f(x)= abs(x) ; g(x)= max (0,x) ; h(x)=f(x)+g(x)", "∂h(0)=∂f(0)+∂g(0)", "真"),
        ("f(x)= abs(x) ; g(x)= max (0,x) ; h(x)=f(x)+g(x)", "∂h(0)=∂f(0)", "偽"),
        ("f(x)= abs(x) ; g(x)= max (0,x) ; h(x)=f(x)+g(x)", "∂h(0)=[-1,2]", "真"),
    ]);
}

/// 最小と 0∈∂f
#[test]
fn subdifferential_7() {
    check(&[
        ("f(x)= abs(x-2)", "0∈∂f(2)", "真"),
        ("f(x)= abs(x-2)", "0∈∂f(1)", "偽"),
        ("f(x)= abs(x-2)", "0∈∂f(2)⇔ @forall(x) f(x)>=f(2)", "真"),
        ("f(x)= abs(x-2)", "0∈∂f(2)⇔ @forall(x) f(x)>=f(1)", "偽"),
        ("f(x)= abs(x-2)", "@forall(x) f(x)>=f(2)", "真"),
    ]);
}

/// 法錐
#[test]
fn subdifferential_8() {
    check(&[
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-1)⦄ =[0,∞)", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-1)⦄=[0,∞)", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-1)⦄ =(-∞,0]", "偽"),
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-1)⦄=(-∞,0]", "偽"),
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-((1)/(2)))⦄ =⦃0⦄", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=s(y-((1)/(2)))⦄=⦃0⦄", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=sy⦄ =(-∞,0]", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=sy⦄=(-∞,0]", "真"),
        ("N(x)= ⦃s∣@forall(y,0,1) 0>=s(y-x)⦄", "N(1)", "図⦃x∣x>=0⦄"),
        ("N(x)=⦃s∣@forall(y,0,1) 0>=s(y-x)⦄", "N(1)", "図⦃x∣x>=0⦄"),
    ]);
}

/// 法錐（まだ読めない書き方）
#[test]
#[ignore = "未対応: 法錐の、まだ読めない書き方"]
fn subdifferential_8_unread() {
    check(&[
        ("f(x)= @cases(0, 0<=x<=1; ∞)", "∂f(1)", "図⦃x∣x>=0⦄"),
        ("f(x)= @cases(0, 0<=x<=1; ∞)", "∂f(1)=[0,∞)", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=( @lim(t,y,-1) s(t))⦄ =(-∞,0]", "真"),
        ("", "⦃s∣@forall(y,0,1) 0>=( @lim(t,y,-1) s(t))⦄=(-∞,0]", "真"),
    ]);
}

/// 余微分 D*f
#[test]
fn subdifferential_9() {
    check(&[
        ("f(x)=x^(2)", "f'(3)*2=12", "真"),
        ("A= ⟦2,1;1,1⟧", "A^(T) ⟦1;2⟧", r"=\left(4,3\right)"),
        ("f(x)=x^(2) ; g(y)=f'(3)y", "g(2)=12", "真"),
    ]);
}

/// 余微分 D*f（まだ読めない書き方）
#[test]
#[ignore = "未対応: 余微分 D*fの、まだ読めない書き方"]
fn subdifferential_9_unread() {
    check(&[
        ("f(x)=x^(2)", "D^(∗)f(3)(1)", "~6"),
        ("f(x)=x^(2)", "D^(∗)f(3)(2)= @fracpart(12)", "真"),
        ("f(x,y)=(xy,x+y)", "Df(1,2)^(T)(1,2)=(4,3)", "真"),
        ("f(x,y)=(xy,x+y)", "D^(∗)f(1,2)(1,2)", r"=\left(4,3\right)"),
    ]);
}

/// ほかの凸関数
#[test]
fn subdifferential_10() {
    check(&[
        ("f(x)= abs(x)+x^(2)", "∂f(0)=[-1,1]", "真"),
        ("f(x)= abs(x)+x^(2)", "∂f(0)=[-2,2]", "偽"),
        ("q(s)=e^(abs(s))", "∂q(0)=[-1,1]", "真"),
        ("q(s)=e^(abs(s))", "∂q(0)=⦃1⦄", "偽"),
        ("f(x,y)= max (x,y)", "(((1)/(2)),((1)/(2)))∈∂f(0,0)", "真"),
        ("f(x,y)= max (x,y)", "(1,1)∈∂f(0,0)", "偽"),
        ("", "⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄ =⦃6⦄", "真"),
        ("", "⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄=⦃6⦄", "真"),
        ("", "⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄ =⦃5⦄", "偽"),
        ("", "⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄=⦃5⦄", "偽"),
        ("", "⦃s∣@forall(t) abs(t)+t^(2)>=st⦄ =[-1,1]", "真"),
        ("", "⦃s∣@forall(t) abs(t)+t^(2)>=st⦄=[-1,1]", "真"),
        ("N(g)= ⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄", "6∈N(1)", "真"),
        ("N(g)=⦃s∣@forall(t) t^(2)>=9+s(t-3)⦄", "6∈N(1)", "真"),
        ("f(x)= sqrt(1+x^(2))", "∂f(0)=⦃0⦄", "真"),
        ("f(x,y)=x^(2)+y^(2)", "∂f(0,0)=⦃(0,0)⦄", "真"),
    ]);
}

/// ほかの凸関数（まだ読めない書き方）
#[test]
#[ignore = "未対応: ほかの凸関数の、まだ読めない書き方"]
fn subdifferential_10_unread() {
    check(&[
        ("", "⦃s∣@forall(t) e^(abs(t))>=1+st⦄ =[-1,1]", "真"),
        ("", "⦃s∣@forall(t) e^(abs(t))>=1+st⦄=[-1,1]", "真"),
        ("f(x)=x ln x", "∂f(1)=⦃1⦄", "真"),
    ]);
}

// ---------------------------------------------------------------- C 分数階微分

/// リーマン–リウヴィル
#[test]
fn fractional_1() {
    check(&[
        ("f(x)=x", "D^(1/2)f(x)", "図2sqrt(((x)/(pi)))"),
        ("", "D^(1/2)x", "図2sqrt(((x)/(pi)))"),
        ("", "D^(1/2)x=2 sqrt(((x)/(pi)))", "真"),
        ("", "D^(1/2)1=((1)/(sqrt(pi x)))", "真"),
        ("f(x)=x", "D^(1/2)f(1)", r"=2\pi^{-\frac{1}{2}}"),
        ("f(x)=x^(2)", "D^(1/2)f(1)", r"=\frac{8\pi^{-\frac{1}{2}}}{3}"),
        ("f(x)=x", "D^(1/3)f(1)", r"=\frac{1}{\Gamma\left(\frac{5}{3}\right)}"),
        ("", "@fracd(1/2,0,x) x=2 sqrt(((x)/(pi)))", "真"),
        ("", "D^(1/3)x^(2)=((gamma (3))/(gamma (((8)/(3)))))x^(5/3)", "真"),
        ("$a=0.3", "D^(a)x^(2)=((gamma (3))/(gamma (3-a)))x^(2-a)", "真"),
        ("$a=0.3 ; f(x)=x^(2)", "D^(a)f(1)", r"=\frac{2}{\Gamma\left(2.7\right)}"),
        ("", "((1)/(gamma (((1)/(2))))) @diff(x) @int(t,0,x)(((t)/((x-t)^(1/2))))", "図2sqrt(((x)/(pi)))"),
        ("f(x)=x^(2) ; R(x)=((1)/(gamma (((1)/(2))))) @diff(x) @int(t,0,x)(((f(t))/(sqrt(x-t))))", "R(1)", "~1.5045055561267553"),
        ("f(x)=e^(x)", "D^(1/2)f(1)", "~2.854887835850994"),
        ("", "D^(3/2)x^(2)=((4 sqrt(x))/(sqrt(pi)))", "真"),
        ("", "D^(1/2) sqrt(x)=((sqrt(pi))/(2))", "真"),
        ("", "D^(1/2)((1)/(sqrt(x)))=0", "真"),
        ("f(x)=1", "D^(1/2)f(0)", "無"),
        ("f(x)=x", "D^(1/2)f(-1)", r"=2\pi^{-\frac{1}{2}}i"),
        ("g(s)=s^(3)", "D^(1/2)g(s)=((16)/(5 sqrt(pi)))s^(5/2)", "真"),
        ("g(s)=s^(3)", "D^(1/2)g(s)=((16)/(5 sqrt(pi)))s^(3/2)", "偽"),
        ("f(x)=x-1", "@fracd(1/2,1,x) f(2)", r"=2\pi^{-\frac{1}{2}}"),
        ("", "D^(1/2)t=2 sqrt(((t)/(pi)))", "真"),
        ("f(x)=x ; R(x)=((1)/(gamma (((1)/(2))))) @diff(x) @int(t,0,x)(((f(t))/(sqrt(x-t))))", "R(1)=((1)/(sqrt(pi)))", "偽"),
        ("I(x)=((4)/(3 sqrt(pi)))x^(3/2)", "I'(1)", r"=2\pi^{-\frac{1}{2}}"),
        ("", "@int(t,0,1)(((t)/(sqrt(1-t))))", r"=\frac{4}{3}"),
        ("", "((1)/(sqrt(pi))) @int(t,0,1)(((t^(2))/(sqrt(1-t)))) =((16)/(15 sqrt(pi)))", "真"),
        ("", "((1)/(sqrt(pi))) @int(t,0,1)(((t^(2))/(sqrt(1-t)))) =((15)/(16 sqrt(pi)))", "偽"),
        ("", "D^(1/2)((1)/(sqrt(x)))", "=0"),
        ("f(x)= abs(x-1)", "D^(1/2)f(1)", r"=-\pi^{-\frac{1}{2}}"),
        ("g(s)=e^(2s)", "@fracd(1/2,-∞,s) g(s)= sqrt(2)e^(2s)", "真"),
        ("", "@lim(x,0,1) ((1)/(sqrt(pi x)))", "無"),
        ("", "@fracd(1/2,0,x) x", "図2sqrt(((x)/(pi)))"),
        ("", "@fracd(1/2,0,x) 1=((1)/(sqrt(pi x)))", "真"),
    ]);
}

/// リーマン–リウヴィル（まだ読めない書き方）
#[test]
#[ignore = "未対応: リーマン–リウヴィルの、まだ読めない書き方"]
fn fractional_1_unread() {
    check(&[
        ("R(f)(x)=((1)/(gamma (((1)/(2))))) @diff(x) @int(t,0,x)(((f(t))/(sqrt(x-t)))) ; p(x)=x", "R(p)(x)=2 sqrt(((x)/(pi)))", "真"),
        ("", "D^(1)x^(2)=2x", "真"),
        ("g(t)=t", "D^(1/2)g(t)= sqrt(((t)/(pi)))", "偽"),
        ("g(t)=1", "D^(1/2)g(t)=0", "偽"),
        ("f(x)=1", "D^(1/2)f(0)=0", "偽"),
    ]);
}

/// カプート
#[test]
fn fractional_2() {
    check(&[
        ("", "@capd(1/2) 5", "=0"),
        ("f(x)=5", "@capd(1/2) f(2)", "=0"),
        ("f(x)=5", "D^(1/2)f(2)", r"=\frac{5\sqrt{2}\pi^{-\frac{1}{2}}}{2}"),
        ("f(x)=5", "((1)/(gamma (((1)/(2))))) @int(t,0,2)(((f'(t))/(sqrt(2-t))))", "=0"),
        ("f(x)=x", "((1)/(gamma (((1)/(2))))) @int(t,0,1)(((f'(t))/(sqrt(1-t))))", r"=2\pi^{-\frac{1}{2}}"),
        ("f(x)=x+1", "D^(1/2)f(x)= @capd(1/2) f(x)+((f(0))/(sqrt(pi x)))", "真"),
        ("f(x)=e^(x)", "@capd(1/2) f(1)", "~2.2906982523032378"),
        ("", "((1)/(sqrt(pi))) @int(t,0,1)(((e^(t))/(sqrt(1-t))))", "~2.29069825243757"),
        ("g(s)=s^(2)", "D^(1/2)g(s)= @capd(1/2) g(s)", "真"),
    ]);
}

/// カプート（まだ読めない書き方）
#[test]
#[ignore = "未対応: カプートの、まだ読めない書き方"]
fn fractional_2_unread() {
    check(&[
        ("g(t)=t+1", "@capd(1/2) g(t)=D^(1/2)g(t)", "偽"),
    ]);
}

/// 合成
#[test]
fn fractional_3() {
    check(&[
        ("", "D^(1/2)(D^(1/2)x)", "=1"),
        ("", "D^(1/2)(D^(1/2)x)=1", "真"),
        ("f(x)=x", "D^(1/2)D^(1/2)f(x)=1", "真"),
        ("g(x)=2 sqrt(((x)/(pi)))", "D^(1/2)g(x)", "=1"),
        ("", "I^(1/2)(I^(1/2)x)=((x^(2))/(2))", "真"),
        ("g(s)=s", "I^(1/2)I^(1/2)g(s)=s^(2)", "偽"),
    ]);
}

/// グリュンワルト–レトニコフ
#[test]
fn fractional_4() {
    check(&[
        ("f(x)=x", "@glfd(1/2) f(1)", "~1.1283791879484353"),
        ("f(x)=x", "@glfd(1/2) f(1)=1", "偽"),
        ("s_(n)= sqrt(n) @sum(k,0,n) (-1)^(k) nCr(1/2,k) (1-((k)/(n)))", "s_100", "~1.1269695801851256"),
        ("", "10 @sum(k,0,100) (-1)^(k) nCr(1/2,k) (1-((k)/(100)))", "~1.1269695801851256"),
        ("", "10 @sum(k,0,100) ((gamma (k-((1)/(2))))/(gamma (-((1)/(2))) gamma (k+1)))(1-((k)/(100)))", r"=\frac{56592821660064550728377610673427602421565368547133335525825}{50216813883093446110686315385661331328818843555712276103168}"),
    ]);
}

/// グリュンワルト–レトニコフ（まだ読めない書き方）
#[test]
#[ignore = "未対応: グリュンワルト–レトニコフの、まだ読めない書き方"]
fn fractional_4_unread() {
    check(&[
        ("", "200^(1/2) @sum(k,0,200) (-1)^(k) nCr(1/2,k) (1-((k)/(200)))", "~1.127674151190883"),
    ]);
}

// ---------------------------------------------------------------- D 超関数微分

/// H′=δ
#[test]
fn distribution_1() {
    check(&[
        ("", "H'= {delta}", "真"),
        ("", "H'=2 {delta}", "偽"),
        ("", "H'(x)= dirac (x)", "真"),
        ("phi (x)=e^(-x^(2))", "@dot(DH,phi)", "=1"),
        ("phi (x)=e^(-x^(2))", "@dot(H',phi)", "=1"),
        ("phi (x)=e^(-x^(2))", "@dot({delta},phi)", "=1"),
        ("phi (x)=e^(-x^(2))", "- @int(x,0,∞)(phi '(x))", "=1"),
        ("phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(H(x) phi '(x)) =2 phi (0)", "偽"),
        ("H(x)= @cases(0, x<0; 1, x>=0) ; phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(H(x) phi '(x))", "~1.0000000000000002"),
        ("H(x)= @cases(0, x<0; 1, x>=0) ; phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(H(x) phi '(x)) =2 phi (0)", "偽"),
        ("", "@int(x,-∞,∞)(H'(x)e^(-x^(2))) =1", "真"),
        ("", "@int(x,-∞,∞)(H'(x)e^(-x^(2))) =0", "偽"),
        ("phi (x)=e^(-x^(2))", "- @int(x,0,∞)(phi '(x)) = phi (0)", "真"),
        ("phi (x)=e^(-x^(2))", "- @int(x,0,∞)(phi '(x)) =0", "偽"),
        ("phi (x)=e^(-x^(2))", "@dot({delta},phi) = phi (0)", "真"),
        ("phi (x)=e^(-x^(2))", "@dot({delta},phi) = phi (1)", "偽"),
        ("", "@dot(H',phi) = phi (0)", "真"),
        ("", "@lim(n,∞) @int(x,-∞,∞)(((n)/(sqrt(pi)))e^(-n^(2)x^(2))e^(-x^(2)))", "~1.0000000000873086"),
        ("", "D(H(x))", r"=\delta\left(x\right)"),
    ]);
}

/// H′=δ（まだ読めない書き方）
#[test]
#[ignore = "未対応: H′=δの、まだ読めない書き方"]
fn distribution_1_unread() {
    check(&[
        ("phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(H(x) phi '(x))", "~1"),
        ("", "@diff(x) H(x-2)= dirac (x-2)", "真"),
        ("", "@diff(x) H(x-2)= dirac (x)", "偽"),
        ("", "@diff(t) H(t)= dirac (t)", "真"),
        ("", "H(2)", "~1"),
        ("phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(theta (x) phi '(x))", "~1"),
        ("phi (x)=e^(-x^(2))", "@int(x,-∞,∞)(H(x)e^(-x^(2)))", "~0.886226925452758"),
        ("phi (x)=e^(-x^(2))", "@dot(H',phi) =- @int(x,0,∞)(phi '(x))", "真"),
    ]);
}

/// |x|″=2δ・sgn
#[test]
fn distribution_2() {
    check(&[
        ("f(x)= abs(x)", "D^(2)f=2 {delta}", "真"),
        ("f(x)= abs(x)", "D^(2)f= {delta}", "偽"),
        ("f(x)= sign (x)", "Df=2 {delta}", "真"),
        ("phi (x)=e^(-x^(2))", "@int(x,-∞,∞)(abs(x) phi ''(x))", "=2"),
        ("phi (x)=e^(-x^(2))", "@int(x,-∞,∞)(abs(x) phi ''(x)) =2 phi (0)", "真"),
        ("phi (x)=e^(-x^(2))", "@int(x,-∞,∞)(abs(x) phi ''(x)) = phi (0)", "偽"),
        ("", "D^(2) abs(x)=2 {delta}", "真"),
        ("f(x)= abs(x)", "f''(x)=2 dirac (x)", "真"),
        ("f(x)= abs(x)", "f''=2 {delta}", "真"),
        ("f(x)= sign (x)", "f'=2 {delta}", "真"),
        ("f(x)= sign (x)", "Df= {delta}", "偽"),
    ]);
}

/// |x|″=2δ・sgn（まだ読めない書き方）
#[test]
#[ignore = "未対応: |x|″=2δ・sgnの、まだ読めない書き方"]
fn distribution_2_unread() {
    check(&[
        ("", "sign '(x)=2 dirac (x)", "真"),
        ("", "sign '(x)= dirac (x)", "偽"),
    ]);
}

/// ln|x| と主値
#[test]
fn distribution_3() {
    check(&[
        ("phi (x)=xe^(-x^(2))", "- @int(x,-∞,∞)(ln abs(x) phi '(x))", "~1.7724538509053192"),
        ("phi (x)=xe^(-x^(2))", "@pvint(x,-∞,∞)(((phi (x))/(x)))", "~1.7724538509055159"),
        ("", "@pvint(x,-1,1)(((1)/(x)))", "=0"),
    ]);
}

/// ln|x| と主値（まだ読めない書き方）
#[test]
#[ignore = "未対応: ln|x| と主値の、まだ読めない書き方"]
fn distribution_3_unread() {
    check(&[
        ("", "( ln abs(x))'= p.v. ((1)/(x))", "真"),
        ("f(x)= ln abs(x)", "Df=((1)/(x))", "真"),
        ("f(x)= ln abs(x) ; phi (x)=xe^(-x^(2))", "@dot(Df,phi)", "~1.772453850905516"),
        ("", "D( ln abs(x))= p.v. ((1)/(x))", "真"),
    ]);
}

/// δ′ と試験関数・x の掛け算
#[test]
fn distribution_4() {
    check(&[
        ("", "x {delta} '(x)=- dirac (x)", "真"),
        ("", "x {delta} '=- {delta}", "真"),
        ("", "x {delta} '(x)= dirac (x)", "偽"),
        ("", "x {delta} '= {delta}", "偽"),
        ("", "x^(2) {delta} ''(x)=2 dirac (x)", "真"),
        ("", "x^(2) {delta} ''(x)= dirac (x)", "偽"),
        ("phi (x)=e^(-(x-1)^(2))", "@dot({delta} ',phi)", r"=-\frac{2}{e}"),
        ("phi (x)=e^(-(x-1)^(2))", "@dot({delta} ',phi) =- phi '(0)", "真"),
        ("phi (x)=e^(-(x-1)^(2))", "@dot({delta} ',phi) = phi '(0)", "偽"),
        ("", "@int(x,-∞,∞)({delta} '(x)e^(-(x-1)^(2)))", r"=-\frac{2}{e}"),
        ("", "@int(x,-∞,∞)(dirac (x))", "=1"),
        ("", "@int(x,-∞,∞)(x^(2) dirac (x-2))", "=4"),
        ("", "@int(x,-∞,∞)({delta} ''(x)x^(2))", "=2"),
        ("", "@int(x,1,2)(dirac (x)e^(x))", "=0"),
        ("", "@dot({delta} ',phi) =- phi '(0)", "真"),
        ("", "@dot({delta} ',phi) = phi '(0)", "偽"),
        ("", "x* {delta} =0", "真"),
        ("", "x {delta} =0", "真"),
        ("", "x {delta} = {delta}", "偽"),
    ]);
}

/// 跳びのある関数・H との積
#[test]
fn distribution_5() {
    check(&[
        ("f(x)= @cases(x^(2), x<1; x+2, x>=1)", "Df", r"=\begin{cases}2x&(x<1)\\1&(x>1)\end{cases}+2\delta\left(x-1\right)"),
        ("f(x)= @cases(0, x<1; 3, x>=1)", "Df=3 dirac (x-1)", "真"),
        ("f(x)= @cases(0, x<1; 3, x>=1)", "Df=3 dirac (x)", "偽"),
        ("f(x)= @cases(0, x<1; 3, x>=1) ; phi (x)=e^(-x^(2))", "@dot(Df,phi)", r"=\frac{3}{e}"),
        ("f(x)= @cases(0, x<1; 3, x>=1) ; phi (x)=e^(-x^(2))", "- @int(x,-∞,∞)(f(x) phi '(x))", "~1.1036383235143272"),
        ("f(x)= @cases(0, x<1; 3, x>=1)", "f'(2)", "=0"),
        ("f(x)= @cases(0, x<1; 3, x>=1)", "f'(1)", "無"),
        ("f(x)=xH", "D^(2)f= {delta}", "真"),
        ("f(x)= max (x,0)", "D^(2)f= {delta}", "真"),
        ("f(x)= max (x,0)", "D^(2)f=2 {delta}", "偽"),
        ("", "D(e^(x)H)=e^(x)H+ {delta}", "真"),
        ("", "D(e^(x)H)=e^(x)H", "偽"),
        ("f(x)= @cases(0, x<0; e^(x), x>=0)", "Df=f+ {delta}", "真"),
        ("f(x)= @cases(0, x<0; e^(x), x>=0)", "Df=f", "偽"),
        ("", "D(xH)=H", "真"),
        ("", "D(xH(x))=H(x)", "真"),
        ("", "D(x^(2)H(x))=2xH(x)", "真"),
        ("", "D(xH(x))=2xH", "偽"),
        ("", "D(x sign (x))= sign (x)", "真"),
    ]);
}

/// 跳びのある関数・H との積（まだ読めない書き方）
#[test]
#[ignore = "未対応: 跳びのある関数・H との積の、まだ読めない書き方"]
fn distribution_5_unread() {
    check(&[
        ("f(x)= @cases(0, x<1; 3, x>=1) ; phi (x)=e^(-x^(2))", "@dot(Df,phi) =- @int(x,-∞,∞)(f(x) phi '(x))", "真"),
        ("f(x)= @cases(0, x<1; 3, x>=1) ; phi (x)=e^(-x^(2))", "@dot(Df,phi) = @int(x,-∞,∞)(f'(x) phi (x))", "偽"),
        ("", "(e^(x)H(x))'=e^(x)H(x)", "偽"),
        ("", "(xH(x))'=H(x)", "真"),
    ]);
}

// ---------------------------------------------------------------- E 距離微分

/// ユークリッドの距離
#[test]
fn metric_1() {
    check(&[
        ("{gamma} (t)=(t,2t)", "abs( {gamma}'(1))", r"=\sqrt{5}"),
        ("{gamma} (t)=(t,2t)", "abs( {gamma} '(1))", r"=\sqrt{5}"),
        ("{gamma} (t)=( cos t, sin t)", "abs( {gamma}'(t))=1", "真"),
        ("{gamma} (t)=( cos t, sin t)", "abs( {gamma}'(t))=2", "偽"),
        ("{gamma} (t)=(t,t^(2))", "abs( {gamma} '(t))= sqrt(1+4t^(2))", "真"),
        ("{gamma} (t)=( cos t, sin t) ; d(p,q)= abs(p-q)", "@lim(s,1) ((d( {gamma} (s), {gamma} (1)))/(abs(s-1)))", "=1"),
        ("{gamma} (t)=( cos t, sin t) ; d(p,q)= abs(p-q)", "@lim(s,t) ((d( {gamma} (s), {gamma} (t)))/(abs(s-t)))=1", "真"),
        ("{gamma} (t)=( cos t, sin t) ; d(p,q)= abs(p-q)", "@lim(s,t) ((d( {gamma} (s), {gamma} (t)))/(abs(s-t)))=2", "偽"),
        ("", "@lim(s,t) ((sqrt(( cos s- cos t)^(2)+( sin s- sin t)^(2)))/(abs(s-t)))", "=1"),
        ("", "@lim(s,1) ((sqrt(( cos s- cos 1)^(2)+( sin s- sin 1)^(2)))/(abs(s-1)))", "=1"),
        ("{gamma} (t)=(t,t^(2))", "@lim(s,1) ((abs( {gamma} (s)- {gamma} (1)))/(abs(s-1)))", r"=\sqrt{5}"),
        ("", "@lim(s,1) ((sqrt((s-1)^(2)+(s^(2)-1)^(2)))/(abs(s-1)))", r"=\sqrt{5}"),
        ("{gamma} (t)=(t,t^(2))", "@lim(s,1) ((abs( {gamma} (s)- {gamma} (1)))/(abs(s-1)))= abs( {gamma} '(1))", "真"),
        ("{gamma} (t)=(t,t^(2))", "@lim(s,1) ((abs( {gamma} (s)- {gamma} (1)))/(abs(s-1)))=2 abs( {gamma} '(1))", "偽"),
        ("d(x,y)= abs(x-y)", "@lim(s,1) ((d(s^(3),1))/(abs(s-1)))", "=3"),
        ("d(x,y)= abs(x-y) ; c(t)=t^(3)", "@lim(s,1) ((d(c(s),c(1)))/(abs(s-1)))", "=3"),
        ("{gamma} (t)=(t, abs(t))", "@lim(s,0) ((abs( {gamma} (s)- {gamma} (0)))/(abs(s)))", r"=\sqrt{2}"),
        ("", "@lim(s,0) ((sqrt(s^(2)+ sin ^(2)s+(e^(s)-1)^(2)))/(abs(s)))", r"=\sqrt{3}"),
        ("{gamma} (t)=(t, sin t,e^(t))", "@lim(s,0) ((abs( {gamma} (s)- {gamma} (0)))/(abs(s)))", r"=\sqrt{3}"),
        ("{gamma} (t)=(t, sin t,e^(t))", "abs( {gamma} '(0))", r"=\sqrt{3}"),
        ("m(t)= @lim(s,t) ((abs(s^(3)-t^(3)))/(abs(s-t)))", "m(2)=11", "偽"),
        ("m(t)= @lim(s,t) ((abs(s^(3)-t^(3)))/(abs(s-t)))", "m(2)=12", "真"),
        ("{gamma} (t)=(t,2t)", "@norm({gamma}'(1))", r"=\sqrt{5}"),
        ("", "@lim(h,0) ((abs( cos (1+h)- cos 1))/(abs(h)))= sin 1", "真"),
        ("", "@lim(s,x) ((abs(s^(3)-x^(3)))/(abs(s-x)))", "図3x^(2)"),
        ("{gamma} (t)=( cos t, sin t) ; m(t)= @lim(s,t) ((abs( {gamma} (s)- {gamma} (t)))/(abs(s-t)))", "m(1)", "=1"),
    ]);
}

/// ユークリッドの距離（まだ読めない書き方）
#[test]
#[ignore = "未対応: ユークリッドの距離の、まだ読めない書き方"]
fn metric_1_unread() {
    check(&[
        ("{gamma} (t)=(t,2t)", "abs( {gamma}')(1)", "~2.23606797749979"),
        ("{gamma} (t)=( cos t, sin t)", "abs( {gamma}')(t)=1", "真"),
        ("d(x,y)= abs(x-y) ; c(t)=t^(3)", "@lim(s,t) ((d(c(s),c(t)))/(abs(s-t)))=3t^(2)", "真"),
        ("d(x,y)= abs(x-y) ; c(t)=t^(3)", "@lim(s,t) ((d(c(s),c(t)))/(abs(s-t)))=t^(2)", "偽"),
        ("", "@lim(s,t) ((abs(s^(3)-t^(3)))/(abs(s-t)))=3t^(2)", "真"),
        ("", "@lim(s,t) ((abs(s^(3)-t^(3)))/(abs(s-t)))=t^(2)", "偽"),
        ("m(t)= @lim(s,t) ((abs(s^(3)-t^(3)))/(abs(s-t)))", "m(t)=3t^(2)", "真"),
        ("{gamma} (t)=(t,2t)", "abs(((d {gamma})/(dt)))", "~2.23606797749979"),
    ]);
}

/// ℓ¹・最大値の距離
#[test]
fn metric_2() {
    check(&[
        ("", "@lim(s,1) ((abs(s-1)+ abs(s^(2)-1))/(abs(s-1)))", "=3"),
        ("", "@lim(s,1) ((max ( abs(s-1), abs(s^(2)-1)))/(abs(s-1)))", "=2"),
        ("d((a,b),(p,q))= abs(a-p)+ abs(b-q)", "d((1,2),(2,4))", "=3"),
        ("d(p,q)= abs(p_1-q_1)+ abs(p_2-q_2) ; {gamma} (t)=(t,t^(2))", "@lim(s,1) ((d( {gamma} (s), {gamma} (1)))/(abs(s-1)))", "=3"),
        ("d(p,q)= abs(p_1-q_1)+ abs(p_2-q_2)", "d((1,2),(2,4))", "=3"),
        ("d(p,q)= @lpnorm(p-q,1) ; {gamma} (t)=(t,t^(2))", "@lim(s,1) ((d( {gamma} (s), {gamma} (1)))/(abs(s-1)))", "~3.0"),
        ("{gamma} (t)=(t,t^(2))", "@lim(s,1) ((@lpnorm({gamma} (s)- {gamma} (1),1))/(abs(s-1)))", "~3.0"),
        ("d(a,b,c,k)= abs(a-c)+ abs(b-k)", "@lim(s,1) ((d(s,s^(2),1,1))/(abs(s-1)))", "=3"),
        ("", "@lim(s,1) ((abs(s^(2)-1)+ abs( sin s- sin 1))/(abs(s-1)))=2+ cos 1", "真"),
        ("", "@lim(s,1) ((abs(s^(2)-1)+ abs( sin s- sin 1))/(abs(s-1)))= sqrt(4+ cos ^(2)1)", "偽"),
        ("", "@lim(s,1) ((abs(s^(2)-1)+ abs( sin s- sin 1))/(abs(s-1)))", r"=2+\cos 1"),
    ]);
}

/// ℓ¹・最大値の距離（まだ読めない書き方）
#[test]
#[ignore = "未対応: ℓ¹・最大値の距離の、まだ読めない書き方"]
fn metric_2_unread() {
    check(&[
        ("d(a,b,c,e)= abs(a-c)+ abs(b-e)", "@lim(s,1) ((d(s,s^(2),1,1))/(abs(s-1)))", "~3"),
        ("x(t)=t^(2) ; y(t)= sin t", "@lim(s,t) ((abs(x(s)-x(t))+ abs(y(s)-y(t)))/(abs(s-t)))= abs(x'(t))+ abs(y'(t))", "真"),
        ("x(t)=t^(2) ; y(t)= sin t", "@lim(s,t) ((abs(x(s)-x)+ abs(y(s)-y))/(abs(s-t)))= abs(x')+ abs(y')", "真"),
        ("x(t)=t^(2) ; y(t)= sin t", "@lim(s,t) ((abs(x(s)-x(t))+ abs(y(s)-y(t)))/(abs(s-t)))= sqrt(x'(t)^(2)+y'(t)^(2))", "偽"),
        ("x(t)=t^(2) ; y(t)= sin t", "@lim(s,t) ((abs(x(s)-x)+ abs(y(s)-y))/(abs(s-t)))= sqrt(x'^(2)+y'^(2))", "偽"),
        ("h(a,e)=a+e", "h(1,1)", "~2"),
        ("h(e)=2e", "h(1)", "~2"),
    ]);
}

/// 双曲の距離
#[test]
fn metric_3() {
    check(&[
        ("d(a,b)= abs( ln ((a)/(b)))", "@lim(s,0) ((d(e^(s),1))/(abs(s)))", "=1"),
        ("", "@lim(s,0) ((2 ln ((((e^(s)-1)+(e^(s)+1))/(2 sqrt(e^(s))))))/(s))", "=1"),
        ("", "@lim(s,0) ((2 arsinh (((abs(s))/(4))))/(abs(s)))", r"=\frac{1}{2}"),
        ("", "@lim(s,0) ((2 arsinh (((abs(e^(s)-1))/(2 sqrt(e^(s))))))/(abs(s)))", "=1"),
        ("", "@int(t,0,1)(((abs(e^(t)))/(e^(t))))", "=1"),
    ]);
}

/// 双曲の距離（まだ読めない書き方）
#[test]
#[ignore = "未対応: 双曲の距離の、まだ読めない書き方"]
fn metric_3_unread() {
    check(&[
        ("", "@lim(s,t) ((arcosh (1+(((e^(s)-e^(t))^(2))/(2e^(s+t)))))/(abs(s-t)))=1", "真"),
        ("", "@lim(s,t) ((arcosh (1+(((e^(s)-e^(t))^(2))/(2e^(s+t)))))/(abs(s-t)))=e^(t)", "偽"),
        ("", "@lim(s,0) ((arcosh (1+(((e^(s)-1)^(2))/(2e^(s)))))/(abs(s)))=1", "真"),
        ("", "@lim(s,0) ((arcosh (1+(((e^(s)-1)^(2))/(2e^(s)))))/(abs(s)))=2", "偽"),
    ]);
}

/// √ の距離・とびとびの距離
#[test]
fn metric_4() {
    check(&[
        ("d(x,y)= sqrt(abs(x-y))", "@lim(s,1) ((d(s,1))/(abs(s-1)))", "無"),
        ("", "@lim(s,t) ((sqrt(abs(s-t)))/(abs(s-t)))", "無"),
        ("d(x,y)= @cases(0, x=y; 1, x≠y)", "@lim(s,1) ((d(s,1))/(abs(s-1)))", "無"),
        ("", "@lim(s,1) ((sqrt(abs(s-1)))/(abs(s-1)))=∞", "真"),
        ("d(x,y)= @cases(0, x=y; 1, x≠y)", "d(1,2)", "=1"),
        ("d(x,y)= sqrt(abs(x-y)) ; m(t)= @lim(s,t) ((d(s,t))/(abs(s-t)))", "m(1)", "無"),
    ]);
}

/// 折れ点
#[test]
fn metric_5() {
    check(&[
        ("{gamma} (t)=(t, max (t,0))", "@lim(s,0) ((abs( {gamma} (s)- {gamma} (0)))/(abs(s)))", "無"),
        ("", "@lim(s,0) ((sqrt(s^(2)+ max (s,0)^(2)))/(abs(s)))", "無"),
        ("", "@lim(s,0,1) ((sqrt(s^(2)+ max (s,0)^(2)))/(abs(s)))", r"=\sqrt{2}"),
        ("", "@lim(s,0,-1) ((sqrt(s^(2)+ max (s,0)^(2)))/(abs(s)))", "=1"),
        ("{gamma} (t)=(t, abs(t))", "abs( {gamma} '(0))", "無"),
    ]);
}

/// 長さとの一致
#[test]
fn metric_6() {
    check(&[
        ("{gamma} (t)=( cos t, sin t)", "@int(t,0,2 pi)(abs( {gamma} '(t)))", r"=2\pi"),
        ("m(t)= @lim(s,t) ((abs(s^(2)-t^(2)))/(abs(s-t)))", "m(1)", "=2"),
        ("m(t)= @lim(s,t) ((abs(s^(2)-t^(2)))/(abs(s-t)))", "@int(t,0,1)(m(t))", "~0.9999999999994221"),
        ("{gamma} (t)=(3t,4t)", "@int(t,0,1)(abs( {gamma} '(t))) = abs( {gamma} (1)- {gamma} (0))", "真"),
        ("{gamma} (t)=(t,t^(2))", "@int(t,0,1)(abs( {gamma} '(t))) = abs( {gamma} (1)- {gamma} (0))", "偽"),
        ("{gamma} (t)=( cos t, sin t) ; m(t)= @lim(s,t) ((abs( {gamma} (s)- {gamma} (t)))/(abs(s-t)))", "@int(t,0,2 pi)(m(t)) =2 pi", "真"),
        ("{gamma} (t)=( cos t, sin t) ; m(t)= @lim(s,t) ((abs( {gamma} (s)- {gamma} (t)))/(abs(s-t)))", "@int(t,0,2 pi)(m(t)) = pi", "偽"),
    ]);
}

/// 長さとの一致（まだ読めない書き方）
#[test]
#[ignore = "未対応: 長さとの一致の、まだ読めない書き方"]
fn metric_6_unread() {
    check(&[
        ("{gamma} (t)=( cos t, sin t)", "@int(t,0,2 pi)(abs( {gamma}')(t))", "~6.283185307179586"),
        ("{gamma} (t)=( cos t, sin t)", "@int(t,0,2 pi)(abs( {gamma}'))", "~6.283185307179586"),
    ]);
}

// ---------------------------------------------------------------- F 形状微分

/// 円板・面積
#[test]
fn shape_1() {
    check(&[
        ("", "@lim(t,0) ((pi (3(1+t))^(2)-9 pi)/(t))", r"=18\pi"),
        ("$a=3", "@lim(t,0) ((@intset((x,y),x^(2)+y^(2)<=a^(2)(1+t)^(2); {d_A})(1) - @intset((x,y),x^(2)+y^(2)<=a^(2); {d_A})(1))/(t))", "~56.548667764691345"),
        ("", "@lim(t,0) ((@intset((x,y),x^(2)+y^(2)<=(1+t)^(2); {d_A})(1) - @intset((x,y),x^(2)+y^(2)<=1; {d_A})(1))/(t))", "~6.283185307158419"),
        ("", "@lim(t,0) ((@int(theta,0,2 pi)(@int(r,0,1+t)(r)) - @int(theta,0,2 pi)(@int(r,0,1)(r)))/(t))", r"=2\pi"),
        ("A(t)= @int(theta,0,2 pi)(@int(r,0,1+t)(r))", "A'(0)", "~6.283185307179592"),
        ("", "@int(t,0,2 pi)(( cos t, sin t)*( cos t, sin t))", r"=2\pi"),
        ("", "@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-(y),x))", r"=2\pi"),
        ("V(x,y)=(x,y)", "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(@div V)", r"=2\pi"),
        ("", "@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-(y),x)) = @intset((x,y),x^(2)+y^(2)<=1; {d_A})(2)", "真"),
        ("", "@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-(y),x)) = @intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)", "偽"),
        ("A(t)= @int(theta,0,2 pi)(@int(r,0,1+t)(r))", "A'(0)= @intset((x,y),x^(2)+y^(2)<=1; {d_A})(1)", "偽"),
        ("", "@lim(t,0) ((@intset((x,y),x^(2)+y^(2)<=(1+t)^(2); {d_A})(1) - pi)/(t))= pi", "偽"),
        ("", "@diff(t) pi (1+t)^(2)", r"=2\pi\left(t+1\right)"),
        ("a=2 ; A(t)= @intset((x,y),x^(2)+y^(2)<=4(1+t)^(2); {d_A})(1)", "A'(0)", "~25.132741228718345"),
        ("A(t)= @intset((x,y),x^(2)+y^(2)<=(1+t)^(2); {d_A})(1)", "A'(0)", "~6.283185307179586"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈ {Omega}; {d_A})(@div V)", r"=2\pi"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V)", "~6.283185307179592"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈ {Omega}; {d_A})(1)", r"=\pi"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "⦃(x,y)∣x^(2)+y^(2)<=4⦄ =T(D)", "真"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "⦃(x,y)∣x^(2)+y^(2)<=4⦄=T(D)", "真"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "⦃(x,y)∣x^(2)+y^(2)<=9⦄ =T(D)", "偽"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "⦃(x,y)∣x^(2)+y^(2)<=9⦄=T(D)", "偽"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y) ; E=T(D)", "@intset((x,y),(x,y)∈E; {d_A})(1)", r"=4\pi"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V) = pi", "偽"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V) = @intset((x,y),(x,y)∈ {Omega}; {d_A})(1)", "偽"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=4⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V)", "~25.132741228718352"),
        ("$a=0.5 ; D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=((1+a)x,(1+a)y) ; E=T(D)", "@intset((x,y),(x,y)∈E; {d_A})(1)", r"=\frac{9\pi}{4}"),
    ]);
}

/// 円板・面積（まだ読めない書き方）
#[test]
#[ignore = "未対応: 円板・面積の、まだ読めない書き方"]
fn shape_1_unread() {
    check(&[
        ("$a=3 ; J(a)= pi a^(2)", "dJ( {Omega} ) @gauss(V)", "~56.548667764616276"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; J( {Omega} )= @intset((x,y),(x,y)∈ {Omega}; {d_A})(1) ; V(x,y)=(x,y)", "dJ( {Omega} ) @gauss(V)", "~6.283185307179586"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; J(D)= @intset((x,y),(x,y)∈D; {d_A})(1) ; V(x,y)=(x,y)", "DJ( {Omega} ) @gauss(V)", "~6.283185307179586"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; J(D)= @intset((x,y),(x,y)∈D; {d_A})(1) ; V(x,y)=(x,y)", "{delta} J( {Omega} ) @gauss(V)", "~6.283185307179586"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(x cos 1-y sin 1,x sin 1+y cos 1)", "{area} (T(D))- {area} (D)", "~0"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "T(D)= ⦃(x,y)∣x^(2)+y^(2)<=4⦄", "真"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "T(D)=⦃(x,y)∣x^(2)+y^(2)<=4⦄", "真"),
        ("D= ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; T(x,y)=(2x,2y)", "abs(T(D))", "~12.566370614359172"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {d_s})(V*n)", "~6.283185307179586"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {d_s})(V*n) = @intset((x,y),(x,y)∈ {Omega}; {d_A})(@div V)", "真"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {d_s})(V*n) = @intset((x,y),(x,y)∈ {Omega}; {d_A})(1)", "偽"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(-y,x)", "@intset((x,y),(x,y)∈∂({Omega}); {d_s})(V*n)", "~0"),
    ]);
}

/// 周の長さ
#[test]
fn shape_2() {
    check(&[
        ("L(t)= @int(theta,0,2 pi)(3(1+t))", "L'(0)", r"=6\pi"),
        ("", "@int(theta,0,2 pi)(((1)/(3))*3*3)", r"=6\pi"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@intset((x,y),(x,y)∈∂({Omega}); {d_s})(1)", "~6.283185307179592"),
        ("", "@lim(t,0) ((@int(s,0,2 pi)(sqrt(((1+t) cos s)^(2)+((1+t) sin s)^(2))) -2 pi)/(t))=2 pi", "真"),
    ]);
}

/// 接線向き
#[test]
fn shape_3() {
    check(&[
        ("", "@intset((x,y),x^(2)+y^(2)=1; {vec},{d_r})((-(x),(-y)))", "=0"),
        ("V(x,y)=(-y,x)", "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(@div V)", "=0"),
        ("f(x,y)=x^(2)+y^(2)", "@intset((x,y),x^(2)+y^(2)<=1; {d_A})((-y @diff(x) f +x @diff(y) f ))", "=0"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; V(x,y)=(-y,x)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V)", "~0.0"),
    ]);
}

/// 長方形
#[test]
fn shape_4() {
    check(&[
        ("", "@lim(t,0) ((@int(y,0,1)(@int(x,t,2+t)(x)) - @int(y,0,1)(@int(x,0,2)(x)))/(t))", "=2"),
        ("", "@int(y,0,1)(@int(x,0,2)(@diff(x) (x)))", "=2"),
        ("", "@lim(t,0) ((@int(y,0,1)(@int(x,t,2+t)(x)) - @int(y,0,1)(@int(x,0,2)(x)))/(t))= @int(y,0,1)(@int(x,0,2)(@diff(x) (x)))", "真"),
        ("", "@lim(t,0) ((@int(y,0,1)(@int(x,t,2+t)(x)) - @int(y,0,1)(@int(x,0,2)(x)))/(t))=1", "偽"),
        ("", "@lim(t,0) ((@int(y,0,1)(@int(x,0,1+t)(1)) -1)/(t))", "=1"),
        ("", "@lim(t,0) ((@int(y,0,1+t)(@int(x,0,1+t)(xy)) -((1)/(4)))/(t))", "=1"),
        ("", "@int(y,0,1)(@int(x,0,1)(4xy))", "=1"),
        ("D=⦃(x,y)∣(x,y)∈[0,2]×[0,1]⦄ ; V(x,y)=(x,0)", "@intset((x,y),(x,y)∈∂(D); {vec},{d_n})(V)", "~1.9999999999983076"),
        ("D=⦃(x,y)∣(x,y)∈[0,2]×[0,1]⦄ ; V(x,y)=(x,0)", "@intset((x,y),(x,y)∈D; {d_A})(@div V)", "=2"),
    ]);
}

/// 長方形（まだ読めない書き方）
#[test]
#[ignore = "未対応: 長方形の、まだ読めない書き方"]
fn shape_4_unread() {
    check(&[
        ("D=⦃(x,y)∣(x,y)∈[0,2]×[0,1]⦄ ; V(x,y)=(1,0) ; f(x,y)=x", "@intset((x,y),(x,y)∈∂(D); {vec},{d_n})(f(x,y)V)", "~2"),
    ]);
}

/// 楕円
#[test]
fn shape_5() {
    check(&[
        ("", "@intset((x,y),((x^(2))/(9))+((y^(2))/(4))<=1; {d_A})(1)", r"=6\pi"),
        ("A(t)=3(1+t)*2 pi", "A'(0)", r"=6\pi"),
        ("V(x,y)=(x,0)", "@intset((x,y),((x^(2))/(9))+((y^(2))/(4))<=1; {d_A})(@div V)", r"=6\pi"),
        ("{Omega} = ⦃(x,y)∣((x^(2))/(9))+((y^(2))/(4))<=1⦄ ; V(x,y)=(x,0)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(V)", "~18.849555921538773"),
    ]);
}

/// 球・立方体
#[test]
fn shape_6() {
    check(&[
        ("", "@lim(t,0) ((((4)/(3)) pi (1+t)^(3)-((4)/(3)) pi)/(t))", r"=4\pi"),
        ("", "@lim(t,0) ((@intset((x,y,z),x^(2)+y^(2)+z^(2)<=(1+t)^(2); {d_V})(1) - @intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(1))/(t))", "~12.566370614571488"),
        ("V(x,y,z)=(x,y,z)", "@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div V)", r"=4\pi"),
        ("V(x,y,z)=(x,y,z)", "@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div V) =4 pi", "真"),
        ("V(x,y,z)=(x,y,z)", "@intset((x,y,z),x^(2)+y^(2)+z^(2)<=1; {d_V})(@div V) =((4)/(3)) pi", "偽"),
        ("", "@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {d_S})(1)", r"=4\pi"),
        ("", "@lim(t,0) (((1+t)^(3)-1)/(t))", "=3"),
        ("S(t)=4 pi (1+t)^(2)", "S'(0)", r"=8\pi"),
        ("", "@lim(t,0) ((pi (1+ abs(t))^(2)- pi)/(t))", "無"),
        ("B= ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄ ; V(x,y,z)=(x,y,z)", "@intset((x,y,z),(x,y,z)∈∂(B); {vec},{d_S})(V)", "~12.566370612832992"),
        ("B= ⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄ ; V(x,y,z)=(x,y,z)", "@intset((x,y,z),(x,y,z)∈∂(B); {vec},{d_S})(V) = @intset((x,y,z),(x,y,z)∈B; {d_V})(1)", "偽"),
    ]);
}

/// 重み f のある積分
#[test]
fn shape_7() {
    check(&[
        ("", "@lim(t,0) ((@int(theta,0,2 pi)(@int(r,0,1+t)(r^(3))) - @int(theta,0,2 pi)(@int(r,0,1)(r^(3))))/(t))", r"=2\pi"),
        ("", "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(4(x^(2)+y^(2)))", r"=2\pi"),
        ("", "@lim(t,0) ((@int(theta,0,2 pi)(@int(r,0,1+t)(r^(3))) - @int(theta,0,2 pi)(@int(r,0,1)(r^(3))))/(t))= @intset((x,y),x^(2)+y^(2)<=1; {d_A})(4(x^(2)+y^(2)))", "真"),
    ]);
}

/// 重み f のある積分（まだ読めない書き方）
#[test]
#[ignore = "未対応: 重み f のある積分の、まだ読めない書き方"]
fn shape_7_unread() {
    check(&[
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; f(x,y)=x^(2)+y^(2) ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈∂({Omega}); {vec},{d_n})(f(x,y)V)", "~6.283185307179586"),
        ("{Omega} = ⦃(x,y)∣x^(2)+y^(2)<=1⦄ ; f(x,y)=x^(2)+y^(2) ; V(x,y)=(x,y)", "@intset((x,y),(x,y)∈ {Omega}; {d_A})(@div (fV))", "~6.283185307179586"),
    ]);
}

// ---------------------------------------------------------------- G シュワルツ微分

/// f″′/f′ の式
#[test]
fn schwarzian_1() {
    check(&[
        ("f(x)=e^(x)", "((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2)", "図-((1)/(2))"),
        ("f(x)=x^(2)", "((f'''(0))/(f'(0)))-((3)/(2))(((f''(0))/(f'(0))))^(2)", "無"),
        ("f(x)=x^(2)", "((f'''(1))/(f'(1)))-((3)/(2))(((f''(1))/(f'(1))))^(2)", r"=-\frac{3}{2}"),
        ("q(s)=e^(2s)", "((q'''(s))/(q'(s)))-((3)/(2))(((q''(s))/(q'(s))))^(2)=-2", "真"),
        ("q(s)=e^(2s)", "((q'''(s))/(q'(s)))-((3)/(2))(((q''(s))/(q'(s))))^(2)=-1", "偽"),
        ("f(t)=e^(t)", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=-((1)/(2))", "真"),
        ("f(t)=e^(t)", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=((1)/(2))", "偽"),
        ("f(t)=((2t+1)/(t+3))", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=0", "真"),
        ("f(t)= tan t", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=2", "真"),
        ("f(t)= tan t", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=-2", "偽"),
        ("f(t)=t^(3)", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=-((4)/(t^(2)))", "真"),
        ("$a=2.5 ; f(t)=t^(a)", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=((1-a^(2))/(2t^(2)))", "真"),
        ("$a=2.5 ; f(t)=t^(a)", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=((1+a^(2))/(2t^(2)))", "偽"),
        ("f(x)=e^(x)", "@forall(x) ((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2)=((1)/(2))", "偽"),
        ("f(z)=((z-i)/(z+i))", "((f'''(1))/(f'(1)))-((3)/(2))(((f''(1))/(f'(1))))^(2)", "=0"),
        ("f(z)=e^(iz)", "((f'''(1+i))/(f'(1+i)))-((3)/(2))(((f''(1+i))/(f'(1+i))))^(2)", r"=\frac{1}{2}"),
    ]);
}

/// f″′/f′ の式（まだ読めない書き方）
#[test]
#[ignore = "未対応: f″′/f′ の式の、まだ読めない書き方"]
fn schwarzian_1_unread() {
    check(&[
        ("f(x)=e^(x)", "S(f)", "図-((1)/(2))"),
        ("f(x)=e^(x)", "S(f)(x)", "図-((1)/(2))"),
        ("f(x)=e^(x)", "(f,x)", "図-((1)/(2))"),
        ("f(x)=e^(x)", "⦃f,x⦄", "図-((1)/(2))"),
        ("f(x)=e^(x)", "⦃f∣x⦄", "図-((1)/(2))"),
        ("f(x)=e^(x)", "(f,x)=-((1)/(2))", "真"),
        ("f(x)=e^(x)", "⦃f,x⦄=-((1)/(2))", "真"),
        ("f(x)=e^(x)", "(f,x)=((1)/(2))", "偽"),
        ("f(x)=e^(x)", "⦃f,x⦄=((1)/(2))", "偽"),
        ("f(x)= tan x", "(f,x)=2", "真"),
        ("f(x)= tan x", "⦃f,x⦄=2", "真"),
        ("f(x)= tan x", "S(f)(x)=2", "真"),
        ("f(x)=((2x+1)/(x+3))", "(f,x)", "図0"),
        ("f(x)=((2x+1)/(x+3))", "⦃f,x⦄", "図0"),
        ("f(x)=e^(x)", "(f(x),x)", "図-((1)/(2))"),
        ("f(x)=e^(x)", "⦃f(x),x⦄", "図-((1)/(2))"),
        ("", "(e^(x),x)", "図-((1)/(2))"),
        ("", "⦃e^(x),x⦄", "図-((1)/(2))"),
        ("", "S(e^(x))", "図-((1)/(2))"),
        ("f(x)=e^(x)", "S_(f)(x)", "図-((1)/(2))"),
        ("f(x)=e^(x)", "(Sf)(x)", "図-((1)/(2))"),
    ]);
}

/// 自分で決めた演算子 S
#[test]
fn schwarzian_2() {
    check(&[
        ("S(f)(x)=((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2) ; g(x)=e^(x)", "S(g)(x)=((1)/(2))", "偽"),
        ("S(f)(x)=((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2) ; g(x)=x^(3)", "S(g)(x)", r"=-\frac{4}{x^{2}}"),
        ("S(f)(x)=((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2) ; f(x)=e^(x) ; g(x)=x^(3) ; h(x)=f(g(x))", "S(h)(x)=S(f)(g(x))+S(g)(x)", "偽"),
        ("S(p)(x)=((p'''(x))/(p'(x)))-((3)/(2))(((p''(x))/(p'(x))))^(2) ; g(x)=e^(x)", "S(g)(x)", "図-((1)/(2))"),
        ("S(p)(x)=((p'''(x))/(p'(x)))-((3)/(2))(((p''(x))/(p'(x))))^(2) ; g(x)= tan x", "S(g)(1)", "~2.0"),
        ("S(p)(x)=p'(x)", "S(f)(x)=f(x)", "偽"),
        ("S(p)(x)=p'(x)", "S(f)(x)=0", "偽"),
        ("S(p)(x)=p'(x)", "S(f∘g)(x)=0", "偽"),
        ("S(p)(x)=p'(x)^(2)", "S(f)(x)=0", "偽"),
        ("S(p)(x)=((p'(x))/(p(x)))", "S(f)(x)=0", "偽"),
        ("S(p)(x)=((p'(x))/(p(x)))", "S(q)(x)=7", "偽"),
    ]);
}

/// 自分で決めた演算子 S（まだ読めない書き方）
#[test]
#[ignore = "未対応: 自分で決めた演算子 Sの、まだ読めない書き方"]
fn schwarzian_2_unread() {
    check(&[
        ("S(p)(x)=((1)/(p(x)))", "S(f)(x)=0", "偽"),
        ("S(p)(x)=p(x)", "S(f∘g)(x)=f(x)", "偽"),
    ]);
}

/// もう 1 つの式
#[test]
fn schwarzian_3() {
    check(&[
        ("f(t)=t^(3)+t", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)=(((f''(t))/(f'(t))))'-((1)/(2))(((f''(t))/(f'(t))))^(2)", "真"),
    ]);
}

/// もう 1 つの式（まだ読めない書き方）
#[test]
#[ignore = "未対応: もう 1 つの式の、まだ読めない書き方"]
fn schwarzian_3_unread() {
    check(&[
        ("", "((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2)= @diff(x) ((f''(x))/(f'(x)))-((1)/(2))(((f''(x))/(f'(x))))^(2)", "真"),
        ("", "((f'''(x))/(f'(x)))-((3)/(2))(((f''(x))/(f'(x))))^(2)= @diff(x) ((f''(x))/(f'(x)))+((1)/(2))(((f''(x))/(f'(x))))^(2)", "偽"),
        ("f(t)=t^(3)+t", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)= @diff(t) (((f''(t))/(f'(t))))-((1)/(2))(((f''(t))/(f'(t))))^(2)", "真"),
        ("f(t)=t^(3)+t", "((f'''(t))/(f'(t)))-((3)/(2))(((f''(t))/(f'(t))))^(2)= @diff(t) (((f''(t))/(f'(t))))+((1)/(2))(((f''(t))/(f'(t))))^(2)", "偽"),
    ]);
}

/// 極限の形
#[test]
fn schwarzian_4() {
    check(&[
        ("f(x)=e^(x)", "@lim(y,0) 6(((f'(0)f'(y))/((f(0)-f(y))^(2)))-((1)/((0-y)^(2))))", r"=-\frac{1}{2}"),
        ("", "@lim(y,0) (((e^(y))/((1-e^(y))^(2)))-((1)/(y^(2))))=-((1)/(12))", "真"),
        ("", "@lim(y,0) (((e^(y))/((1-e^(y))^(2)))-((1)/(y^(2))))=((1)/(12))", "偽"),
    ]);
}
