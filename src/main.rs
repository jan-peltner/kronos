const RED: &str = "\x1b[31m";
const RESET: &str = "\x1b[0m";

const USAGE: &str = "\x1b[34mUSAGE:\x1b[0m chronos <start | pause | stop | help>";
const INTRO: &str = "Kronos, A simple way to manage your personio.com time-tracking needs.";
const CONFIG_KEYS: &[&str] = &["user", "password"];

enum Arg {
    Start,
    Pause,
    Stop,
    Help,
}

impl Arg {
    fn parse() -> Self {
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
}

struct Config {
    user: String,
    password: String,
}

impl Config {
    fn load_and_parse() -> Self {
        Self::parse(&Self::load())
    }

    fn load() -> String {
        let config_path = std::env::var_os("XDG_CONFIG_HOME")
            .map(std::path::PathBuf::from)
            .or_else(|| std::env::home_dir().map(|h| h.join(".config")))
            .map(|p| p.join("kronos/config"))
            .unwrap_or_else(|| {
                eprintln!("{RED}ERROR:{RESET} No Kronos config found");
                std::process::exit(1);
            });

        std::fs::read_to_string(config_path).unwrap_or_else(|e| {
            eprintln!("{RED}ERROR:{RESET} Could not read Kronos config: {e}");
            std::process::exit(1);
        })
    }

    fn parse(config: &str) -> Self {
        let mut config_map: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();

        for kv in config
            .lines()
            .filter_map(|l| {
                let trimmed = l.trim();
                if trimmed.is_empty() || trimmed.starts_with("#") {
                    return None;
                } else {
                    Some(trimmed)
                }
            })
            .map(|l| l.split_once("="))
        {
            let (k, v) = kv.unwrap_or_else(|| {
                eprintln!("{RED}ERROR:{RESET} Line could not be split by \"=\"");
                std::process::exit(1);
            });
            config_map.insert(k.trim().to_lowercase(), v.trim().to_string());
        }

        for key in CONFIG_KEYS {
            if !config_map.contains_key(*key) {
                eprintln!("{RED}ERROR:{RESET} Config is missing key: {}", *key);
                std::process::exit(1);
            }
        }

        Self {
            user: config_map.remove("user").unwrap(),
            password: config_map.remove("password").unwrap(),
        }
    }
}

fn main() {
    let config = Config::load_and_parse();
    match Arg::parse() {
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
            println!("{INTRO}\n{USAGE}");
        }
    }
}
