mod formatter;
mod random;
mod commands;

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
    precision: usize,
}

fn main() {
    match Args::try_parse() {
        Ok(mut args) => {
            if args.precision > 10 {
                eprintln!(
                    "{} {}\n",
                    "Error: ".on_bright_red().white().bold(),
                    "Preccision digits must be less or equal than 10"
                );
                args.precision = 2;
            }
            run_options(args);
        }
        Err(e) => {
            println!("{}", e.to_string());
        }
    }
}

fn run_options(args: Args) {
    if let Some(range) = args.range {
        commands::random_range(&range, args.precision);
    }
    if args.number {
        commands::number(args.precision);
    }
}
