mod literate {
    include!(concat!(env!("OUT_DIR"), "/mdlit_modules.rs"));
}

macro_rules! solve {
    ($day:ident) => {{
        let input = std::fs::read_to_string(concat!("inputs/", stringify!($day), ".txt"))
            .expect("could not read input file");
        if let Some(a) = literate::$day::solve_pt1(&input) {
            println!("[1] {a:?}");
        }
        if let Some(b) = literate::$day::solve_pt2(&input) {
            println!("[2] {b:?}");
        }
    }};
}

macro_rules! pick {
    ($arg:expr; from $($day:tt),+) => {{
        match $arg {
            $(
                stringify!($day) => solve!($day),
            )+
            x => println!("unknown day {x}")
        }
    }};
}

fn main() {
    let args = std::env::args().nth(1).expect("no day passed");
    pick!(args.as_str(); from one);
}
