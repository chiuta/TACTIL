use tactil_core::brf_to_unicode;
use tactil_core::display::{EmulatedDisplay, cells_from_unicode};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["--version"] => println!("tactil {}", env!("CARGO_PKG_VERSION")),
        ["brf", text] => println!("{}", brf_to_unicode(text)),
        ["display", n, text] => {
            let Some(d) = n.parse().ok().and_then(EmulatedDisplay::new) else {
                eprintln!("tactil: cell count must be 1 to 80");
                std::process::exit(2);
            };
            match cells_from_unicode(&brf_to_unicode(text)) {
                Ok(cells) => {
                    for w in d.windows(&cells) {
                        println!("{}\n", d.render_dots(&w));
                    }
                }
                Err(c) => {
                    eprintln!("tactil: character {c:?} has no six-dot cell");
                    std::process::exit(1);
                }
            }
        }
        _ => {
            eprintln!("usage: tactil brf TEXT | display CELLS TEXT | --version");
            std::process::exit(2);
        }
    }
}
