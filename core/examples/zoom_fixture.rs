// tools/gpu-k3/zoom.mjs 用。シェーダーと、境界の両側を含む高精度の比較点。
use graph_core::bigfloat::BigFloat;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::fractal::{escape_gpu_of_line, escape_rule_of_line};
use graph_core::perturb::{direct_count, poly_rule, BigC, BigPoly};

fn main() {
    let mut params = Params::new();
    params.insert("z0".into(), 0.0.into());
    let _defs = install(Defs::parse("z_(n+1) = z_(n)^2 + x + i y", &params));
    let line = "@escape(z_0, 2000)";
    let rule = escape_rule_of_line(line, &params).unwrap();
    let poly = poly_rule(&rule).unwrap();
    let bp = BigPoly::new(&poly, 160);
    let mut samples = vec![];
    for (x, y) in [(0., 0.), (-1., 0.), (-0.1, 0.6), (-0.75, 0.), (0.25, 0.),
                   (-1.25, 0.), (-1., 0.25), (0., 0.5), (0.25, 0.5), (0., 1.)] {
        for offset in [-0.001, -1e-7, 0., 1e-7, 0.001] {
            let x = f64::from((x + offset) as f32);
            let y = f64::from(y as f32);
            let c = BigC { re: BigFloat::from_f64(x, 160), im: BigFloat::from_f64(y, 160) };
            let n = direct_count(&bp, &c, 2000, 2.).0.map_or(-1, |n| n as i32);
            samples.push(format!("[{x},{y},{n}]"));
        }
    }
    println!("[{}]", samples.join(","));
    print!("{}", escape_gpu_of_line(line, &params, &[]).unwrap().glsl);
}
