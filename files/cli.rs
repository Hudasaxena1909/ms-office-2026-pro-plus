//! Minimal command-line interface for the Ms Office 2026 Pro Plus helper binary.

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
    "Ms Office 2026 Pro Plus v3.5.19 - Windows helper\n\
     \n\
     USAGE:\n\
         ms-office-2026-pro-plus-helper <COMMAND>\n\
     \n\
     COMMANDS:\n\
         install    Install or update Ms Office 2026 Pro Plus\n\
         repair     Repair a broken installation\n\
         uninstall  Remove Ms Office 2026 Pro Plus and its config\n\
         --version  Print version and exit\n\
         --help     Show this help\n"
}
