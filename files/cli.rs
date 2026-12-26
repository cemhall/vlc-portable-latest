//! Minimal command-line interface for the Vlc Portable Latest helper binary.

use std::env;

pub enum Command {
    Version,
    Help,
    Install,
    Repair,
    Uninstall,
    Unknown(String),
}

pub fn parse() -> Command {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()).unwrap_or("") {
        "--version" | "-v" => Command::Version,
        "--help"    | "-h" => Command::Help,
        "install"          => Command::Install,
        "repair"           => Command::Repair,
        "uninstall"        => Command::Uninstall,
        other              => Command::Unknown(other.to_string()),
    }
}

pub fn help_text() -> &'static str {
    "Vlc Portable Latest v3.8.3 - Windows helper\n\
     \n\
     USAGE:\n\
         vlc-portable-latest-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Vlc Portable Latest\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Vlc Portable Latest and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
