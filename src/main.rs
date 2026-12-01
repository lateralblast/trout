//! trout: Turn Router Off Using Tapo.
//!
//! Reads information from a Tapo smart plug on the local network.

mod config;

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use clap::{ArgGroup, Parser, ValueEnum};
use tapo::ApiClient;

/// Environment variable holding the TP-Link (Tapo) account email.
const USERNAME_VAR: &str = "TAPO_USERNAME";
/// Environment variable holding the TP-Link (Tapo) account password.
const PASSWORD_VAR: &str = "TAPO_PASSWORD";
/// Default number of seconds a `--power cycle` keeps the plug off before turning it back on.
const DEFAULT_INTERVAL_SECS: u64 = 30;

/// Turn Router Off Using Tapo: query or switch a Tapo smart plug.
#[derive(Parser, Debug)]
#[command(name = "trout", version, about)]
#[command(group(ArgGroup::new("action").required(true).args(["get", "power"])))]
struct Cli {
    /// IP address or hostname of the Tapo plug, for example 192.168.11.86.
    #[arg(long, alias = "plug", value_name = "IP")]
    ip: String,

    /// What to read from the plug: `info` for the full plug information,
    /// or `status` for `on` or `off`.
    #[arg(long, value_enum, value_name = "WHAT")]
    get: Option<Get>,

    /// Set the plug's power: `on`, `off`, or `cycle` (`reset` is the same),
    /// which turns it off, waits, then turns it on.
    #[arg(long, alias = "set", value_enum, value_name = "STATE")]
    power: Option<Power>,

    /// Seconds the plug stays off during `--power cycle` before it is turned on again.
    #[arg(long, value_name = "SECONDS", default_value_t = DEFAULT_INTERVAL_SECS)]
    interval: u64,

    /// Show what would be done without changing the plug or the config file.
    /// The plug is still contacted to read its state.
    #[arg(long)]
    dryrun: bool,

    /// Tapo account email. Overrides TAPO_USERNAME and the config file.
    #[arg(long, value_name = "EMAIL")]
    username: Option<String>,

    /// Tapo account password. Overrides TAPO_PASSWORD and the config file.
    #[arg(long, value_name = "PASSWORD")]
    password: Option<String>,
}

/// The values accepted by `--get`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Get {
    /// Full plug information.
    Info,
    /// Whether the plug is on or off.
    Status,
}

/// The values accepted by `--power`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
enum Power {
    /// Turn the plug on.
    On,
    /// Turn the plug off.
    Off,
    /// Turn the plug off, wait, then turn it on.
    #[value(alias = "reset")]
    Cycle,
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(&cli).await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("trout: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run(cli: &Cli) -> Result<(), Box<dyn Error>> {
    let path = config::config_path(&home_dir()?, &cli.ip)?;
    let stored = config::load(&path)?;
    let saved = stored.clone().unwrap_or_default();

    let username = pick(
        cli.username.clone(),
        std::env::var(USERNAME_VAR).ok(),
        saved.username,
    )
    .ok_or_else(|| missing("username", USERNAME_VAR, "--username", &path))?;
    let password = pick(
        cli.password.clone(),
        std::env::var(PASSWORD_VAR).ok(),
        saved.password,
    )
    .ok_or_else(|| missing("password", PASSWORD_VAR, "--password", &path))?;

    if cli.dryrun {
        println!("dry run: no changes will be made");
        println!("dry run: logging in to {}", cli.ip);
    }
    let plug = ApiClient::new(username, password)
        .p100(cli.ip.clone())
        .await?;

    // Save the flags only once the login has worked, and only when no config
    // file exists yet. An existing file is never changed.
    if stored.is_none() {
        if let (Some(username), Some(password)) = (&cli.username, &cli.password) {
            if cli.dryrun {
                println!("dry run: would save credentials to {}", path.display());
            } else {
                config::save(&path, username, password)?;
                eprintln!("trout: saved credentials to {}", path.display());
            }
        }
    }

    if let Some(power) = cli.power {
        if cli.dryrun {
            let info = plug.get_device_info().await?;
            println!("dry run: plug is currently {}", status_text(info.device_on));
            println!("dry run: would {}", power_plan(power, cli.interval));
            return Ok(());
        }
        let state = match power {
            Power::On => {
                plug.on().await?;
                "on"
            }
            Power::Off => {
                plug.off().await?;
                "off"
            }
            Power::Cycle => {
                plug.off().await?;
                tokio::time::sleep(Duration::from_secs(cli.interval)).await;
                plug.on().await?;
                "on"
            }
        };
        println!("{state}");
    } else if let Some(get) = cli.get {
        let info = plug.get_device_info().await?;
        match get {
            Get::Info => print_info(&info),
            Get::Status => println!("{}", status_text(info.device_on)),
        }
    }
    Ok(())
}

/// Returns the user's home directory from `$HOME`.
fn home_dir() -> Result<PathBuf, String> {
    std::env::var_os("HOME")
        .filter(|home| !home.is_empty())
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set, so the config file cannot be found".to_string())
}

/// Picks a credential in this order: command-line flag, environment variable,
/// config file. Empty values are skipped.
fn pick(flag: Option<String>, env: Option<String>, file: Option<String>) -> Option<String> {
    [flag, env, file]
        .into_iter()
        .flatten()
        .find(|value| !value.is_empty())
}

/// The error shown when a credential is found in none of the three places.
fn missing(what: &str, env_name: &str, flag_name: &str, path: &Path) -> String {
    format!(
        "no Tapo {what}: set {env_name}, pass {flag_name}, or save {what}= in {}",
        path.display()
    )
}

/// Describes what `--power` would do, for `--dryrun` output.
fn power_plan(power: Power, interval: u64) -> String {
    match power {
        Power::On => "turn the plug on".to_string(),
        Power::Off => "turn the plug off".to_string(),
        Power::Cycle => format!("turn the plug off, wait {interval} seconds, then turn it on"),
    }
}

/// Maps the plug's power state to the word printed by `--get status`.
fn status_text(device_on: bool) -> &'static str {
    if device_on {
        "on"
    } else {
        "off"
    }
}

/// Prints the plug information as `label: value` lines.
fn print_info(info: &tapo::responses::DeviceInfoPlugResult) {
    println!("nickname: {}", info.nickname);
    println!("model: {}", info.model);
    println!("type: {}", info.r#type);
    println!("device_id: {}", info.device_id);
    println!("ip: {}", info.ip);
    println!("mac: {}", info.mac);
    println!("fw_ver: {}", info.fw_ver);
    println!("hw_ver: {}", info.hw_ver);
    println!("ssid: {}", info.ssid);
    println!("rssi: {}", info.rssi);
    println!("status: {}", status_text(info.device_on));
    println!("on_time: {}s", info.on_time);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ip_and_get_info() {
        let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--get", "info"]).unwrap();
        assert_eq!(cli.ip, "192.168.11.86");
        assert_eq!(cli.get, Some(Get::Info));
        assert_eq!(cli.power, None);
    }

    #[test]
    fn parses_power_on_off_and_cycle() {
        for (arg, expected) in [("on", Power::On), ("off", Power::Off), ("cycle", Power::Cycle)] {
            let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", arg]).unwrap();
            assert_eq!(cli.power, Some(expected), "{arg}");
            assert_eq!(cli.get, None);
        }
    }

    #[test]
    fn dryrun_is_off_by_default_and_can_be_set() {
        let off = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "on"]).unwrap();
        assert!(!off.dryrun);
        let on = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "on", "--dryrun"]).unwrap();
        assert!(on.dryrun);
    }

    #[test]
    fn power_plan_describes_each_action() {
        assert_eq!(power_plan(Power::On, 30), "turn the plug on");
        assert_eq!(power_plan(Power::Off, 30), "turn the plug off");
        assert_eq!(
            power_plan(Power::Cycle, 7),
            "turn the plug off, wait 7 seconds, then turn it on"
        );
    }

    #[test]
    fn interval_defaults_to_30_seconds() {
        let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "cycle"]).unwrap();
        assert_eq!(cli.interval, 30);
    }

    #[test]
    fn parses_interval_seconds() {
        let cli = Cli::try_parse_from([
            "trout", "--ip", "192.168.11.86", "--power", "cycle", "--interval", "5",
        ])
        .unwrap();
        assert_eq!(cli.interval, 5);
    }

    #[test]
    fn rejects_non_numeric_or_negative_interval() {
        for value in ["abc", "-5", "1.5"] {
            assert!(
                Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "cycle", "--interval", value])
                    .is_err(),
                "{value}"
            );
        }
    }

    #[test]
    fn set_is_an_alias_for_power() {
        let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--set", "off"]).unwrap();
        assert_eq!(cli.power, Some(Power::Off));
        assert_eq!(cli.get, None);
    }

    #[test]
    fn reset_is_an_alias_for_cycle() {
        let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "reset"]).unwrap();
        assert_eq!(cli.power, Some(Power::Cycle));
    }

    #[test]
    fn rejects_unknown_power_value() {
        assert!(Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--power", "toggle"]).is_err());
    }

    #[test]
    fn requires_exactly_one_of_get_or_power() {
        assert!(Cli::try_parse_from(["trout", "--ip", "192.168.11.86"]).is_err());
        assert!(Cli::try_parse_from([
            "trout", "--ip", "192.168.11.86", "--get", "status", "--power", "on"
        ])
        .is_err());
    }

    #[test]
    fn plug_is_an_alias_for_ip() {
        let cli = Cli::try_parse_from(["trout", "--plug", "192.168.11.86", "--get", "status"]).unwrap();
        assert_eq!(cli.ip, "192.168.11.86");
    }

    #[test]
    fn accepts_hostname() {
        let cli = Cli::try_parse_from(["trout", "--ip", "plug.lan", "--get", "status"]).unwrap();
        assert_eq!(cli.ip, "plug.lan");
    }

    #[test]
    fn parses_get_status() {
        let cli = Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--get", "status"]).unwrap();
        assert_eq!(cli.get, Some(Get::Status));
    }

    #[test]
    fn rejects_unknown_get_value() {
        assert!(Cli::try_parse_from(["trout", "--ip", "192.168.11.86", "--get", "energy"]).is_err());
    }

    #[test]
    fn parses_username_and_password_flags() {
        let cli = Cli::try_parse_from([
            "trout",
            "--ip",
            "192.168.11.86",
            "--get",
            "status",
            "--username",
            "you@example.com",
            "--password",
            "secret",
        ])
        .unwrap();
        assert_eq!(cli.username.as_deref(), Some("you@example.com"));
        assert_eq!(cli.password.as_deref(), Some("secret"));
    }

    #[test]
    fn flag_wins_over_env_and_file() {
        let value = pick(
            Some("flag".into()),
            Some("env".into()),
            Some("file".into()),
        );
        assert_eq!(value.as_deref(), Some("flag"));
    }

    #[test]
    fn env_wins_over_file_when_no_flag() {
        let value = pick(None, Some("env".into()), Some("file".into()));
        assert_eq!(value.as_deref(), Some("env"));
    }

    #[test]
    fn file_used_when_flag_and_env_absent_or_empty() {
        let value = pick(None, Some(String::new()), Some("file".into()));
        assert_eq!(value.as_deref(), Some("file"));
    }

    #[test]
    fn missing_everywhere_is_none() {
        assert_eq!(pick(None, None, None), None);
        assert_eq!(pick(Some(String::new()), None, Some(String::new())), None);
    }

    #[test]
    fn missing_message_names_all_sources() {
        let msg = missing(
            "username",
            USERNAME_VAR,
            "--username",
            Path::new("/home/u/.trout/x/config"),
        );
        assert_eq!(
            msg,
            "no Tapo username: set TAPO_USERNAME, pass --username, or save username= in /home/u/.trout/x/config"
        );
    }

    #[test]
    fn status_text_maps_power_state() {
        assert_eq!(status_text(true), "on");
        assert_eq!(status_text(false), "off");
    }
}
