use yp_core::consts::{ARG_RUN, GAME_EXE_NAME, NAMS_EXE_NAME};

fn basename(arg: &[u8]) -> &[u8] {
    arg.rsplit(|&byte| matches!(byte, b'/' | b'\\'))
        .next()
        .unwrap_or_default()
}

fn is_game_command(cmdline: &[u8]) -> bool {
    let mut args = cmdline.split(|&byte| byte == 0);
    let mut program = basename(args.next().unwrap_or_default());
    if matches!(program, b"wine" | b"wine64" | b"wine-preloader" | b"wine64-preloader") {
        program = basename(args.next().unwrap_or_default());
    }
    program.eq_ignore_ascii_case(GAME_EXE_NAME.as_bytes())
        || (program.eq_ignore_ascii_case(NAMS_EXE_NAME.as_bytes()) && args.next() == Some(ARG_RUN.as_bytes()))
}

#[cfg(target_os = "linux")]
fn game_processes() -> impl Iterator<Item = procfs::process::Process> {
    use std::io::Read;

    let uid = rustix::process::geteuid().as_raw();
    procfs::process::all_processes()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(move |process| {
            if process.uid().ok() != Some(uid) {
                return false;
            }
            let mut cmdline = Vec::new();
            process
                .open_relative("cmdline")
                .is_ok_and(|mut file| file.read_to_end(&mut cmdline).is_ok() && is_game_command(&cmdline))
        })
}

#[cfg(target_os = "linux")]
pub(in crate::platform) fn running() -> bool {
    game_processes().next().is_some()
}

#[cfg(target_os = "linux")]
pub(in crate::platform) fn terminate() -> bool {
    terminate_processes(game_processes())
}

#[cfg(target_os = "linux")]
fn terminate_processes(processes: impl Iterator<Item = procfs::process::Process>) -> bool {
    use rustix::process::{Signal, pidfd_send_signal};

    let mut stopped = false;
    for process in processes {
        if let Ok(handle) = process.open_relative(".") {
            stopped |= pidfd_send_signal(handle, Signal::TERM).is_ok();
        }
    }
    stopped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_game_and_nams_run_with_or_without_the_wine_loader() {
        for cmd in [
            &b"Steam Library/NieRAutomata.exe\0--vanilla\0"[..],
            b"proton/files/bin/wine64\0Z:\\Steam Library\\NieRAutomata.exe\0",
            b"wine-preloader\0bins/NAMS.exe\0run\0--nier-path\0game\0",
            b"C:\\Program Files\\NAMS.exe\0run\0",
        ] {
            assert!(is_game_command(cmd), "{cmd:?}");
        }
    }

    #[test]
    fn ignores_steam_wrappers_launcher_arguments_and_nams_helpers() {
        for cmd in [
            &b"steam-runtime-launch-client\0--\0sh\0-c\0launcher proton run game/NieRAutomata.exe\0"[..],
            b"steam-runtime-supervisor\0--\0sh\0-c\0launcher proton run game/NieRAutomata.exe\0",
            b"YoRHa-Protocol-Launcher\0steam-launch-wrapper\0--\0proton\0waitforexitandrun\0game/NieRAutomata.exe\0",
            b"python3\0proton\0run\0bins/NAMS.exe\0config\0get\0",
            b"wine\0c:\\windows\\system32\\steam.exe\0bins/NAMS.exe\0config\0migrate\0",
            b"wine\0bins/NAMS.exe\0config\0get\0",
            b"bins/NAMS.exe\0verify\0",
            b"NieRAutomata.exe.bak\0",
        ] {
            assert!(!is_game_command(cmd), "{cmd:?}");
        }
    }

    // https://github.com/Vluurie/yp_launcher/issues/25
    // Steam forwards the game path to the idle launcher. Stop must leave that launcher running.
    #[cfg(target_os = "linux")]
    #[test]
    fn issue_25_stop_preserves_the_steam_launched_launcher() {
        use std::os::unix::process::{CommandExt, ExitStatusExt};
        use std::process::{Command, Stdio};

        let spawn = |name: &str, args: &[&str]| {
            Command::new("sh")
                .arg0(name)
                .args(["-c", "read -r hold; exit 0"])
                .args(args)
                .stdin(Stdio::piped())
                .spawn()
                .unwrap()
        };
        let game_exe = "Steam Library/NieRAutomata/NieRAutomata.exe";
        let launcher = spawn(
            "YoRHa-Protocol-Launcher",
            &["steam-launch-wrapper", "proton", "waitforexitandrun", game_exe],
        );
        let launcher_pid = launcher.id() as i32;
        let idle = || game_processes().filter(|process| process.pid == launcher_pid);
        assert!(idle().next().is_none());
        assert!(!terminate_processes(idle()));

        let game = spawn(game_exe, &[]);
        let game_pid = game.id() as i32;
        let session = || game_processes().filter(|process| [launcher_pid, game_pid].contains(&process.pid));
        assert_eq!(session().map(|process| process.pid).collect::<Vec<_>>(), [game_pid]);
        assert!(terminate_processes(session()));
        assert_eq!(game.wait_with_output().unwrap().status.signal(), Some(15));
        assert!(session().next().is_none());
        assert!(launcher.wait_with_output().unwrap().status.success());
    }
}
