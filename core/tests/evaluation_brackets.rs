use graph_core::eval::{Params, Program};
use graph_core::exact::{evaluate, Outcome};
use graph_core::{expand, parser};

#[test]
fn evaluates_upper_minus_lower() {
    let params = Params::new();
    let _defs = expand::install(expand::Defs::parse("", &params));
    for (source, expected, exact) in [
        ("@evaldiff(x^3/3,0,2)", 8.0 / 3.0, "\\frac{8}{3}"),
        ("@evaldiff(t^2,3,1)", -8.0, "-8"),
        ("@evaldiff(sin({theta}),0,pi/2)", 1.0, "1"),
        ("@evaldiff(4,0,7)", 0.0, "0"),
        ("@evaldiff(@evaldiff(x^2,0,t),1,3)", 8.0, "8"),
        ("@sum(x,1,3) (@evaldiff(x^2,0,x))", 14.0, "14"),
        ("@evaldiff(-1/(1+x),0,∞)", 1.0, "1"),
    ] {
        let ast = parser::parse(source).unwrap();
        let expr = expand::expand(&ast, &params).unwrap();
        let program = Program::compile_with(&expr, &[], &params).unwrap();
        let mut values = [num_complex::Complex64::default()];
        program.eval_batch(&[], &mut values);
        let actual = values[0].re;
        assert!((actual - expected).abs() < 1e-9, "{source}: {actual}");
        let result = evaluate(source, &params);
        assert!(matches!(result.outcome, Outcome::Found(_)), "{source}: {:?}", result.outcome);
        assert_eq!(result.latex, exact, "{source}");
    }
}

#[test]
fn explicit_variable_leaves_other_variables_free() {
    let params = Params::new();
    assert!(parser::parse("@evaldiff(xt,0,2)").is_err());
    assert!(parser::parse("@evaldiff(x,0,2,1)").is_err());
    let ast = parser::parse("3@evaldiff(xt,0,2,t)+1").unwrap();
    let expr = expand::expand(&ast, &params).unwrap();
    let program = Program::compile_with(&expr, &["x"], &params).unwrap();
    let mut values = [num_complex::Complex64::default()];
    program.eval_batch(&[&[2.0]], &mut values);
    assert_eq!(values[0].re, 13.0);
}
