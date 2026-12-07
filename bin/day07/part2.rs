use std::{collections::HashSet, io::Write};

fn main() {
    let input = include_str!("input1.txt");
    println!("{}", solve(input, "X"));
}

#[derive(PartialEq, Clone, Copy)]
struct Float(f64);

impl std::fmt::Debug for Float {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?}", self.0)
    }
}

impl std::fmt::Display for Float {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Eq for Float {}

impl std::hash::Hash for Float {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.to_bits().hash(state);
    }
}

impl std::ops::Add for Float {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl std::ops::Neg for Float {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(-self.0)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct F2(Float, Float);

impl std::ops::Add for F2 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl std::ops::Neg for F2 {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self(-self.0, -self.1)
    }
}

impl std::fmt::Display for F2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

#[derive(Debug, Clone)]
enum Expr<'a> {
    Fixed(F2),
    Var(&'a str),
    Neg(Box<Expr<'a>>),
    Add(Box<Expr<'a>>, Box<Expr<'a>>),
    Div(Box<Expr<'a>>, f64),
    Mul(Box<Expr<'a>>, f64),
}
impl<'a> Expr<'a> {
    fn fixed(x: f64, y: f64) -> Box<Self> {
        Box::new(Self::Fixed(F2(Float(x), Float(y))))
    }
    fn var(var: &'a str) -> Box<Self> {
        Box::new(Self::Var(var))
    }
}

impl std::fmt::Display for Expr<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Expr::Fixed(f2) => write!(f, "{f2}"),
            Expr::Var(var) => write!(f, "{var}"),
            Expr::Neg(expr) => write!(f, "-({expr})"),
            Expr::Add(lhs, rhs) => write!(f, "({lhs} + {rhs})"),
            Expr::Div(lhs, rhs) => write!(f, "{lhs} / {rhs}"),
            Expr::Mul(lhs, rhs) => write!(f, "{lhs} * {rhs}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Dump {
    X,
    Y,
}

impl<'a> Expr<'a> {
    fn collect_vars(&self, out: &mut Vec<&'a str>) {
        match self {
            Expr::Fixed(_) => {}
            Expr::Var(var) => out.push(var),
            Expr::Neg(expr) => expr.collect_vars(out),
            Expr::Add(lhs, rhs) => {
                lhs.collect_vars(out);
                rhs.collect_vars(out);
            }
            Expr::Div(lhs, _value) => {
                lhs.collect_vars(out);
            }
            Expr::Mul(lhs, _value) => {
                lhs.collect_vars(out);
            }
        }
    }

    fn dump(&self, dump: Dump) -> String {
        match self {
            Expr::Fixed(f2) => match dump {
                Dump::X => format!("{}", f2.0.0),
                Dump::Y => format!("{}", f2.1.0),
            },
            Expr::Var(var) => format!("{var}"),
            Expr::Neg(expr) => format!("-({})", expr.dump(dump)),
            Expr::Add(lhs, rhs) => format!("({} + {})", lhs.dump(dump), rhs.dump(dump)),
            Expr::Div(lhs, n) => format!("({} / {n})", lhs.dump(dump)),
            Expr::Mul(lhs, n) => format!("({} * {n})", lhs.dump(dump)),
        }
    }
}

#[derive(Debug, Clone)]
struct Equation<'a> {
    var: &'a str,
    expr: Expr<'a>,
}

impl<'a> Equation<'a> {
    fn vars(&self) -> Vec<&'a str> {
        let mut out = vec![self.var];
        self.expr.collect_vars(&mut out);
        out
    }

    fn dump(&self, dump: Dump) -> String {
        format!("{} = {}", self.var, self.expr.dump(dump))
    }
}

impl core::fmt::Display for Equation<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} = {}", self.var, self.expr)
    }
}

fn solve(input: &str, looking_for: &str) -> String {
    let mut equations = Vec::<Equation>::new();

    for line in input.trim().lines() {
        let line = line.trim();

        let (name, rest) = line.split_once(" ").unwrap();
        let rest = rest.strip_prefix("is ").unwrap();

        if let Some(at) = rest.strip_prefix("at ") {
            let (x, y) = at.split_once(',').unwrap();
            let x = x.parse::<f64>().unwrap();
            let y = y.parse::<f64>().unwrap();
            equations.push(Equation {
                var: name,
                expr: *Expr::fixed(x, y),
            });
        } else if let Some(between) = rest.strip_prefix("between ") {
            let b = name;
            let (a, c) = between.split_once(" and ").unwrap();

            equations.push(Equation {
                var: a,
                expr: Expr::Add(
                    Box::new(Expr::Mul(Expr::var(b), 2.0)),
                    Box::new(Expr::Neg(Box::new(Expr::Var(c)))),
                ),
            });
            equations.push(Equation {
                var: b,
                expr: Expr::Add(
                    Box::new(Expr::Div(Expr::var(a), 2.0)),
                    Box::new(Expr::Div(Expr::var(c), 2.0)),
                ),
            });
            equations.push(Equation {
                var: c,
                expr: Expr::Add(
                    Box::new(Expr::Mul(Expr::var(b), 2.0)),
                    Box::new(Expr::Neg(Box::new(Expr::Var(a)))),
                ),
            });
        } else if let Some((dxdy, from)) = rest.split_once(" from ") {
            let to = name;
            let (dx, dy) = dxdy.split_once(',').unwrap();
            let dx = dx.parse::<f64>().unwrap();
            let dy = dy.parse::<f64>().unwrap();
            equations.push(Equation {
                var: to,
                expr: Expr::Add(Box::new(Expr::Var(from)), Expr::fixed(dx, dy)),
            });
            equations.push(Equation {
                var: from,
                expr: Expr::Add(Box::new(Expr::Var(to)), Expr::fixed(-dx, -dy)),
            });
        }
    }

    let mut groups = Vec::<HashSet<&str>>::new();
    for eq in &equations {
        let vars = eq.vars();
        let (containing, not_containing): (Vec<_>, Vec<_>) = groups
            .into_iter()
            .partition(|group| vars.iter().any(|var| group.contains(var)));

        let mut merged = HashSet::new();
        for to_be_merged in containing {
            for item in to_be_merged {
                merged.insert(item);
            }
        }
        for var in vars {
            merged.insert(var);
        }

        groups = not_containing;
        groups.push(merged);
    }

    for group in groups {
        if !group.contains(looking_for) {
            for var in group {
                equations.retain(|eq| !eq.vars().contains(&var));
            }
        }
    }

    fn calculate(
        equations: &[Equation<'_>],
        dump: Dump,
        filename: &str,
        looking_for: &str,
    ) -> String {
        let mut file = std::fs::File::create(filename).unwrap();
        for eq in equations {
            file.write_all(eq.dump(dump).as_bytes()).unwrap();
            file.write(b"\n").unwrap();
        }
        drop(file);

        let output = std::process::Command::new("mise")
            .args(&["x", "--", "uv", "run", "bin/day07/solve.py", filename])
            .output()
            .unwrap()
            .stdout;
        let output = String::from_utf8(output).unwrap();
        let line = output
            .lines()
            .find(|line| line.starts_with(looking_for))
            .unwrap();
        let (_, value) = line.split_once(" = ").unwrap();
        value.to_string()
    }

    let x = calculate(&equations, Dump::X, "xs.list", looking_for);
    let y = calculate(&equations, Dump::Y, "ys.list", looking_for);
    let result = format!("{x},{y}");
    std::fs::remove_file("xs.list").unwrap();
    std::fs::remove_file("ys.list").unwrap();
    result
}

#[test]
fn test() {
    assert_eq!(
        solve(
            "
            A is at 10606,13707
            B is +17,-161 from A
            C is -91,+60 from D
            E is at 10379,13888
            G is +0,-0 from H
            SHOVEL is between F and C
            F is at 9960,13817
            D is between E and B
        ",
            "SHOVEL"
        ),
        "10185,13797"
    );
}
