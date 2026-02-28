use crate::formatter::string_to_range;
use crate::random::get_random_number;
use crate::random::get_random;
use arboard::Clipboard;
use owo_colors::OwoColorize;

pub fn random_range(string: &str, precision: usize)  { 
    let mut clip = match Clipboard::new(){
        Ok(clip) => clip,
        Err(e) => {
            println!("{} {}", "Error: ".on_bright_red().white().bold(), e);
            return;
        }
    };
    match string_to_range(&string) {
        Ok(range) => {
            let random = get_random_number(range.clone());
            
            let formatted =  if !string.contains('.') {
                format!("{:.0}", random)
            } else {
                format!("{:.*}", &precision, random)
            };
            println!(
                "{}{}\n",
                " Random range ".on_bright_blue().white().bold(),
                formatted.on_bright_blue().white().bold()
            );
            print!(
                "{} {} {} ",
                " Result ".on_bright_blue().white().bold(),
                "→".bright_black(),
                formatted.bright_green().bold()
            );
            clip.set_text(formatted).unwrap_or_default();
            println!("{}", "Copied to clipboard".bright_green().bold());
        }
        Err(e) => {
            println!("{} {}", "Error: ".on_bright_red().white().bold(), e);
        }
    }
}

pub fn number(precision: usize) {
    let mut clip = match Clipboard::new(){
        Ok(clip) => clip,
        Err(e) => {
            println!("{} {}", "Error: ".on_bright_red().white().bold(), e);
            return;
        }
    };
    let number = format!("{:.*}", &precision, get_random());
        print!(
            "{} {} ",
            "Random number :".on_purple().white().bold(),
            number.bright_magenta()
        );
        clip.set_text(number.to_string()).unwrap_or_default();
        println!("{}", "Copied to clipboard".bright_green().bold());
}
