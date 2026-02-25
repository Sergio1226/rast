mod formatter;
mod random;

use formatter::string_to_range;
use random::get_random;
use random::get_random_number;

use arboard::Clipboard;
use clap::Parser;
use owo_colors::OwoColorize;

/// Program about gettting random numbers fast
#[derive(Parser, Debug)]
#[command(name="rast",version, about="Program about gettting random numbers fast", long_about = None,arg_required_else_help(true))]
struct Args {
    /// Get a random number from a range inclusive(min-max)
    #[arg(short='r', long,default_value=None)]
    range: Option<String>,

    ///Get a random number beetween 0.0 and 1.0
    #[arg(short='n', long,default_value=None)]
    number: bool,

    ///Amount preccision digits to show
    #[arg(short = 'p', long, default_value = "2")]
    preccision: usize,
}

fn main() {
    match Args::try_parse() {
        Ok(mut args) => {
            if args.preccision > 10 {
                eprintln!(
                    "{} {}\n",
                    "Error: ".on_bright_red().white().bold(),
                    "Preccision digits must be less or equal than 10"
                );
                args.preccision = 2;
            }
            run_options(args);
        }
        Err(e) => {
            println!("{}", e.to_string());
        }
    }
}

fn run_options(args: Args) {
    let mut clipboard = Clipboard::new().unwrap();
    if let Some(random_range) = args.range {
        match string_to_range(&random_range) {
            Ok(range) => {
                let random = get_random_number(range);

                let formatted = if random.fract() == 0.0 {
                    format!("{:.0}", random) 
                } else {
                    format!("{:.*}", args.preccision, random)
                };
                println!(
                    "{}{}\n",
                    " Random range ".on_bright_blue().white().bold(),
                    random_range.on_bright_blue().white().bold()
                );
                print!(
                    "{} {} {} ",
                    " Result ".on_bright_blue().white().bold(),
                    "→".bright_black(),
                    formatted.bright_green().bold()
                );
                clipboard.set_text(formatted).unwrap_or_default();
                println!("{}", "Copied to clipboard".bright_green().bold());
            }
            Err(e) => {
                println!("{} {}", "Error: ".on_bright_red().white().bold(), e);
                return;
            }
        }
    }
    if args.number {
        let number = format!("{:.*}", args.preccision, get_random());
        print!(
            "{} {} ",
            "Random number :".on_purple().white().bold(),
            number.bright_magenta()
        );
        clipboard.set_text(number.to_string()).unwrap_or_default();
        println!("{}", "Copied to clipboard".bright_green().bold());
    }
}
