use std::{
    path::Path,
    time::{Duration, Instant},
};

use anyhow::Context as _;
use keyvalues_parser::{Parser, Value};
use tauri::{AppHandle, Manager};

use crate::{
    problem::SemanticProblem,
    services::{
        game_process::{GameProcessProbe, SystemGameProcessProbe},
        startup::InstallerContextState,
        vdf::bazaar_launch_options,
    },
};

use super::{install_action_problem, launch_selected_game, ProtonLaunchStatus};

const STEAM_ID_BASE: u64 = 76561197960265728;
const START_TIMEOUT: Duration = Duration::from_secs(60);
const PROBE_INTERVAL: Duration = Duration::from_millis(400);

fn steam_account(config: &str) -> anyhow::Result<u32> {
    let users = Parser::new()
        .parse(config)
        .context("Cannot parse Steam loginusers.vdf")?;
    let users = users
        .value
        .get_obj()
        .context("Steam loginusers.vdf has no users object")?;
    let recent = users
        .iter()
        .filter(|(_, values)| {
            values
                .first()
                .and_then(Value::get_obj)
                .and_then(|user| user.get("MostRecent"))
                .and_then(|values| values.first())
                .and_then(Value::get_str)
                == Some("1")
        })
        .map(|(id, _)| id);
    let ids = recent.collect::<Vec<_>>();
    let id = match ids.as_slice() {
        [id] => *id,
        [] if users.len() == 1 => users.keys().next().unwrap(),
        _ => anyhow::bail!("Cannot identify the active Steam account"),
    };
    id.parse::<u64>()?
        .checked_sub(STEAM_ID_BASE)
        .and_then(|account| u32::try_from(account).ok())
        .context("Invalid Steam account ID")
}

fn proton_options_ready(options: &str) -> bool {
    let Some((environment, args)) = options.split_once("%command%") else {
        return false;
    };
    !args.contains("%command%")
        && environment
            .split_whitespace()
            .filter_map(|token| token.strip_prefix("WINEDLLOVERRIDES="))
            .next_back()
            .is_some_and(|value| {
                value.trim_matches(['\'', '"']).split(';').any(|entry| {
                    let Some((dlls, modes)) = entry.split_once('=') else {
                        return false;
                    };
                    dlls.split(',').any(|dll| {
                        dll.eq_ignore_ascii_case("winhttp")
                            || dll.eq_ignore_ascii_case("winhttp.dll")
                    }) && matches!(modes.split(',').next(), Some("n" | "native"))
                })
            })
}

pub(crate) fn status(app: &AppHandle, game_path: &Path) -> anyhow::Result<ProtonLaunchStatus> {
    if SystemGameProcessProbe.is_running(game_path)? {
        return Ok(ProtonLaunchStatus::Running);
    }
    let state = app.state::<InstallerContextState>();
    let startup = state.get_or_initialize(app);
    let steam = startup
        .steam_path
        .as_deref()
        .context("Steam directory unavailable")?;
    let users = std::fs::read_to_string(steam.join("config/loginusers.vdf"))
        .context("Cannot read Steam loginusers.vdf")?;
    let account = steam_account(&users)?;
    let config = std::fs::read_to_string(
        steam
            .join("userdata")
            .join(account.to_string())
            .join("config/localconfig.vdf"),
    )
    .context("Cannot read the active Steam account's localconfig.vdf")?;
    let options = bazaar_launch_options(&config)?;
    if options.as_deref().is_some_and(proton_options_ready) {
        Ok(ProtonLaunchStatus::Ready)
    } else {
        Ok(ProtonLaunchStatus::NeedsOptions)
    }
}

pub(crate) fn launch(app: &AppHandle, game_path: &Path) -> Result<(), SemanticProblem> {
    let failed = |error| install_action_problem("launch", error);
    match status(app, game_path).map_err(failed)? {
        ProtonLaunchStatus::Running => return Ok(()),
        ProtonLaunchStatus::NeedsOptions => {
            return Err(install_action_problem(
                "proton_options",
                anyhow::anyhow!("WINEDLLOVERRIDES is missing for The Bazaar"),
            ));
        }
        ProtonLaunchStatus::Ready => {}
    }
    launch_selected_game(game_path).map_err(failed)?;
    let deadline = Instant::now() + START_TIMEOUT;
    while Instant::now() < deadline {
        if SystemGameProcessProbe
            .is_running(game_path)
            .map_err(failed)?
        {
            return Ok(());
        }
        std::thread::sleep(PROBE_INTERVAL);
    }
    Err(install_action_problem(
        "proton_start_timeout",
        anyhow::anyhow!("Steam did not start The Bazaar within 60 seconds"),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_requires_native_winhttp_before_the_steam_command() {
        assert!(proton_options_ready(
            "PROTON_LOG=1 WINEDLLOVERRIDES=\"winhttp.dll=n,b\" %command%"
        ));
        assert!(proton_options_ready(
            "env WINEDLLOVERRIDES='foo=b;winhttp=n,b' %command% -test"
        ));
        assert!(!proton_options_ready(
            "%command% WINEDLLOVERRIDES=winhttp=n,b"
        ));
        assert!(!proton_options_ready(
            "WINEDLLOVERRIDES=winhttp=b,n %command%"
        ));
        assert!(!proton_options_ready(
            "WINEDLLOVERRIDES=winhttp=n,b WINEDLLOVERRIDES=foo=b %command%"
        ));
        assert!(!proton_options_ready(
            "WINEDLLOVERRIDES=winhttp=n,b %command% %command%"
        ));
    }

    #[test]
    fn reads_the_bazaar_steam_launch_options_with_escaped_quotes() {
        let vdf = r#""UserLocalConfigStore" {
            "Software" { "Valve" { "Steam" { "apps" {
                "1617400" { "LaunchOptions" "WINEDLLOVERRIDES=\"winhttp.dll=n,b\" %command%" }
                "42" { "LaunchOptions" "WINEDLLOVERRIDES=winhttp=b %command%" }
            } } } }
        }"#;
        let options = bazaar_launch_options(vdf).unwrap().unwrap();
        assert_eq!(options, r#"WINEDLLOVERRIDES="winhttp.dll=n,b" %command%"#);
        assert!(proton_options_ready(&options));
    }

    #[test]
    fn launch_uses_the_active_account_and_accepts_a_single_remembered_account() {
        assert_eq!(
            steam_account(r#""users" { "76561197960265730" {} }"#).unwrap(),
            2
        );
        assert_eq!(
            steam_account(
                r#""users" { "76561197960265730" {} "76561197960265731" { "MostRecent" "1" } }"#
            )
            .unwrap(),
            3
        );
        assert!(
            steam_account(r#""users" { "76561197960265730" {} "76561197960265731" {} }"#).is_err()
        );
    }
}
