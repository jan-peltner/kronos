const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

const USAGE: &str = "\x1b[34mUSAGE:\x1b[0m kronos <start | pause | stop | help>";
const SYNOPSIS: &str = "Kronos, A simple way to manage your personio.com time-tracking needs.";

enum Arg {
    Start,
    Pause,
    Stop,
    Help,
}

fn parse_args() -> Arg {
    let mut args = std::env::args().skip(1);
    match (args.next(), args.next()) {
        (Some(cmd), None) => match cmd.to_lowercase().as_str() {
            "start" => Arg::Start,
            "pause" => Arg::Pause,
            "stop" => Arg::Stop,
            "help" => Arg::Help,
            _ => {
                eprintln!("{RED}ERROR:{RESET} Unknown argument");
                eprintln!("{USAGE}");
                std::process::exit(2);
            }
        },
        _ => {
            eprintln!("ERROR: Expected exactly one argument");
            eprintln!("{USAGE}");
            std::process::exit(2);
        }
    }
}

fn main() {
    match parse_args() {
        Arg::Start => {
            println!("Starting tracking...")
        }
        Arg::Pause => {
            println!("Pausing tracking...")
        }
        Arg::Stop => {
            println!("Stopping tracking...")
        }
        Arg::Help => {
            println!("{SYNOPSIS}\n{USAGE}");
        }
    }
}
