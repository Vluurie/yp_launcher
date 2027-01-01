use std::time::Duration;

use yp_core::wine_paths::{posix, FLATPAK_STEAM_APP_ID};
use yp_core::{NamsInvocation, ProcessRunner, ProcessSpec};

use super::command::LaunchCommand;
use crate::wine::proton::steam_root;
use crate::wine::WineContext;

const INSTANCE_QUERY_TIMEOUT: Duration = Duration::from_secs(10);

fn starts_game(invocation: NamsInvocation<'_>) -> bool {
    matches!(invocation, NamsInvocation::Run { .. } | NamsInvocation::Game { .. })
}

fn uses_flatpak_steam(ctx: &WineContext, game_exe: &str) -> bool {
    let flatpak_home = posix::join_all(&ctx.home(), &[".var", "app", FLATPAK_STEAM_APP_ID]);
    posix::is_within(&steam_root(ctx, Some(game_exe)), &flatpak_home)
}

fn running_steam_pid(runner: &dyn ProcessRunner, flatpak: &str) -> Option<String> {
    let spec = ProcessSpec::new(flatpak).args(["ps", "--columns=child-pid,application"]);
    let output = runner.output(&spec, Some(INSTANCE_QUERY_TIMEOUT)).ok()?;
    output.stdout.lines().find_map(|line| {
        let (pid, app_id) = line.split_once('\t')?;
        (app_id == FLATPAK_STEAM_APP_ID).then(|| pid.to_owned())
    })
}

// The game can only reach a Flatpak Steam from inside its sandbox, sharing its process IDs.
pub fn wrap(
    ctx: &WineContext,
    runner: &dyn ProcessRunner,
    game_exe: &str,
    invocation: NamsInvocation<'_>,
    base: LaunchCommand,
) -> LaunchCommand {
    if !starts_game(invocation) || !uses_flatpak_steam(ctx, game_exe) {
        return base;
    }
    let Some(flatpak) = ctx.find_on_path(&["flatpak"]) else {
        return base;
    };
    let mut args = vec!["run".to_owned()];
    if let Some(pid) = running_steam_pid(runner, &flatpak) {
        args.push(format!("--parent-pid={pid}"));
        args.push("--parent-share-pids".to_owned());
    }
    args.push(format!("--filesystem={}", base.cwd));
    args.push(format!("--cwd={}", base.cwd));
    args.push(format!("--command={}", base.command));
    args.push(FLATPAK_STEAM_APP_ID.to_owned());
    args.extend(base.args);
    // Inside the sandbox, the user's own HOME already is Steam's.
    let env = base.env.map(|mut env| {
        env.shift_remove("HOME");
        env
    });
    LaunchCommand {
        command: flatpak,
        args,
        cwd: base.cwd,
        env,
        label: base.label,
    }
}
