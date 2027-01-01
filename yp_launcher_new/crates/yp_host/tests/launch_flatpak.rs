mod support;

use std::path::Path;
use std::sync::Arc;

use support::FakeSteamTree;
use yp_core::testing::FakeRunner;
use yp_core::wine_paths::posix;
use yp_core::{NamsCommandRequest, NamsInvocation, Os, ProcessOutput};
use yp_host::launch::command::LaunchCommand;
use yp_host::platform::linux::linux_adapter_with;
use yp_host::platform::HostPlatform;
use yp_host::wine::WineContext;

const RUN: NamsInvocation<'static> = NamsInvocation::Run { vanilla: false };
const NO_INSTANCES: &str = "";

struct Setup {
    tree: FakeSteamTree,
    steam_root: String,
    game: String,
    proton: String,
}

impl Setup {
    fn with_steam_at(steam_root: &[&str]) -> Self {
        let tree = FakeSteamTree::create();
        let steam_root = posix::join_all(&tree.home, steam_root);
        let game = tree.add_nier(Some(&steam_root));
        let proton = posix::join_all(&steam_root, &["steamapps", "common", "Proton - Experimental", "proton"]);
        support::write(&proton, "#!/bin/sh\n");
        Self { tree, steam_root, game, proton }
    }

    fn flatpak_steam() -> Self {
        let setup = Self::with_steam_at(&[".var", "app", "com.valvesoftware.Steam", ".local", "share", "Steam"]);
        let home = posix::join_all(&setup.tree.home, &[".var", "app", "com.valvesoftware.Steam"]);
        support::write(&posix::join_all(&home, &[".steam", "sdk64", "steamclient.so"]), "");
        setup
    }

    fn add_flatpak(&self) -> String {
        support::write(&posix::join_all(&self.tree.home, &["bin", "flatpak"]), "")
    }

    fn command(&self, instances: &str, invocation: NamsInvocation<'_>) -> LaunchCommand {
        let home = &self.tree.home;
        let host = support::host_for(Os::Linux, &[("HOME", home), ("PATH", &posix::join(home, "bin"))], home);
        let ctx = WineContext::isolated(host)
            .with_steam_roots(vec![self.steam_root.clone()])
            .with_path_search(true);
        let runner = FakeRunner::new().respond_program("flatpak", ProcessOutput::success(instances));
        linux_adapter_with(ctx, Arc::new(runner))
            .build_launch_command(&NamsCommandRequest {
                nams_exe: Path::new("/run/bins/NAMS.exe"),
                launcher_dir: Path::new("/run/bins"),
                game_dir: Path::new(&self.game),
                invocation,
            })
            .unwrap()
    }
}

#[test]
fn a_flatpak_steam_runs_the_game_inside_its_sandbox() {
    let setup = Setup::flatpak_steam();
    let flatpak = setup.add_flatpak();
    let command = setup.command("71\torg.mozilla.firefox\n554\tcom.valvesoftware.Steam\n", RUN);
    assert_eq!(command.command, flatpak);
    assert_eq!(
        command.args,
        [
            "run".to_owned(),
            "--parent-pid=554".to_owned(),
            "--parent-share-pids".to_owned(),
            "--filesystem=/run/bins".to_owned(),
            "--cwd=/run/bins".to_owned(),
            format!("--command={}", setup.proton),
            "com.valvesoftware.Steam".to_owned(),
            "run".to_owned(),
            "/run/bins/NAMS.exe".to_owned(),
            "run".to_owned(),
            "--nier-path".to_owned(),
            format!("Z:{}", setup.game.replace('/', "\\")),
        ]
    );
    assert_eq!(command.label, "Proton");
    let env = command.env.unwrap();
    assert_eq!(env["STEAM_COMPAT_CLIENT_INSTALL_PATH"], setup.steam_root);
    assert!(!env.contains_key("HOME"));
}

#[test]
fn a_closed_flatpak_steam_has_no_process_ids_to_share() {
    let setup = Setup::flatpak_steam();
    setup.add_flatpak();
    let command = setup.command(NO_INSTANCES, RUN);
    assert_eq!(command.args[..2], ["run", "--filesystem=/run/bins"]);
}

#[test]
fn nams_helpers_stay_outside_the_sandbox() {
    let setup = Setup::flatpak_steam();
    setup.add_flatpak();
    assert_eq!(setup.command(NO_INSTANCES, NamsInvocation::Verify).command, setup.proton);
    assert_eq!(setup.command(NO_INSTANCES, NamsInvocation::Config(&[])).command, setup.proton);
}

#[test]
fn a_native_steam_runs_proton_directly_even_with_flatpak_installed() {
    let setup = Setup::with_steam_at(&[".local", "share", "Steam"]);
    setup.add_flatpak();
    assert_eq!(setup.command(NO_INSTANCES, RUN).command, setup.proton);
}

#[test]
fn a_launcher_already_inside_the_sandbox_runs_proton_directly() {
    let setup = Setup::flatpak_steam();
    assert_eq!(setup.command(NO_INSTANCES, RUN).command, setup.proton);
}
