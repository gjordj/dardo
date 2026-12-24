//! Processes as /proc tells of them: which one it is (a pid plus its start
//! time, so a reused pid never passes as the bound target), what it is called,
//! and what it was started by.

use std::fs;
use std::iter;

use dardo_console::privacy::ProcessProbe;

/// A field of /proc/<pid>/stat by its number in proc(5). The command name
/// (field 2) is in parentheses and may hold spaces or ')', so parse after the
/// last ')', where field 3 is the first.
fn field<T: std::str::FromStr>(stat: &str, number: usize) -> Option<T> {
    let rest = &stat[stat.rfind(')')? + 1..];
    rest.split_whitespace().nth(number - 3)?.parse().ok()
}

/// In clock ticks since boot.
pub fn start_time_from_stat(stat: &str) -> Option<u64> {
    field(stat, 22)
}

/// Off Linux there is none.
fn stat(pid: u32) -> Option<String> {
    let known = cfg!(target_os = "linux").then(|| fs::read_to_string(format!("/proc/{pid}/stat")));
    known?.ok()
}

const MOST_ABOVE: usize = 64;

/// The programs above this one, the nearest first. `None`: it runs in no
/// terminal.
pub fn started_by(pid: u32) -> Option<Vec<u32>> {
    above(pid, &stat)
}

fn above(pid: u32, stat: &dyn Fn(u32) -> Option<String>) -> Option<Vec<u32>> {
    let own = stat(pid)?;
    field::<i32>(&own, 7).filter(|terminal| *terminal != 0)?;
    // The first of all programs is above everything, and in a sandbox another
    // one has its number.
    let parent = |stat: &str| field::<u32>(stat, 4).filter(|pid| *pid > 1);
    let above = iter::successors(parent(&own), |pid| parent(&stat(*pid)?));
    // A number that is given again in between can lead around in a circle.
    Some(above.take(MOST_ABOVE).collect())
}

/// Whoever shows a terminal has its far end open. Also when nobody can tell.
pub fn may_be_a_terminal(pid: u32) -> bool {
    let Ok(open) = fs::read_dir(format!("/proc/{pid}/fd")) else {
        return true;
    };
    let mut files = open.flatten().filter_map(|file| fs::read_link(file.path()).ok());
    files.any(|file| file.ends_with("ptmx"))
}

/// Reads /proc on Linux; on other systems it knows no process.
pub struct ProcProbe;

impl ProcessProbe for ProcProbe {
    fn start_time(&self, pid: u32) -> Option<u64> {
        start_time_from_stat(&stat(pid)?)
    }
    fn program(&self, pid: u32) -> Option<String> {
        program(pid)
    }
}

/// The file name of /proc/PID/exe. `None` off Linux.
fn program(pid: u32) -> Option<String> {
    let known = cfg!(target_os = "linux").then(|| fs::read_link(format!("/proc/{pid}/exe")));
    exe_name(&known?.ok()?.to_string_lossy())
}

/// The names a process answers to for `--private`: /proc/PID/comm and the
/// file name of its program. Empty off Linux.
pub fn names(pid: u32) -> Vec<String> {
    let mut out = Vec::new();
    if !cfg!(target_os = "linux") {
        return out;
    }
    if let Ok(comm) = fs::read_to_string(format!("/proc/{pid}/comm")) {
        out.push(comm.trim().to_string());
    }
    let program = program(pid).filter(|name| !out.contains(name));
    out.extend(program);
    out.retain(|n| !n.is_empty());
    out
}

/// File name of an executable path; drops the " (deleted)" suffix /proc adds.
pub fn exe_name(path: &str) -> Option<String> {
    let path = path.strip_suffix(" (deleted)").unwrap_or(path);
    path.rsplit('/').next().filter(|n| !n.is_empty()).map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exe_names() {
        assert_eq!(exe_name("/usr/bin/gedit"), Some("gedit".into()));
        assert_eq!(exe_name("/opt/app/bin/app (deleted)"), Some("app".into()));
        assert_eq!(exe_name("/"), None);
    }

    #[test]
    fn parses_start_time_even_with_odd_command_names() {
        let stat = "4242 (my app) (x)) S 1 4242 4242 0 -1 4194560 1000 0 0 0 12 3 0 0 20 0 4 0 987654 123456789 2000";
        assert_eq!(start_time_from_stat(stat), Some(987654));
        assert_eq!(start_time_from_stat("garbage"), None);
        assert_eq!(start_time_from_stat("1 (x) S 1 2"), None);
    }

    /// Dardo in a shell in a terminal that a panel opened.
    fn tree(terminal: &'static str) -> impl Fn(u32) -> Option<String> {
        move |pid| {
            let (name, parent) = match pid {
                40 => ("dardo", 30),
                30 => ("bash (1) S 9", 20),
                20 => ("xterm", 10),
                10 => ("panel", 1),
                1 => ("systemd", 0),
                _ => return None,
            };
            Some(format!("{pid} ({name}) S {parent} 40 30 {terminal} 40 4194560"))
        }
    }

    #[test]
    fn what_started_a_program_in_a_terminal_is_known() {
        assert_eq!(above(40, &tree("34817")), Some(vec![30, 20, 10]));
        assert_eq!(above(40, &tree("0")), None);
        // The one above is gone, or belongs to nobody who tells.
        assert_eq!(
            above(40, &|pid| tree("34817")(pid).filter(|_| pid == 40)),
            Some(vec![30])
        );
        assert_eq!(above(41, &tree("34817")), None);
        let circle = |pid| tree("34817")(if pid == 1 { 40 } else { pid });
        assert_eq!(
            above(40, &|pid| circle(pid).map(|stat| stat.replace("S 1 ", "S 40 ")))
                .unwrap()
                .len(),
            MOST_ABOVE
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn whoever_shows_a_terminal_is_known_by_its_far_end() {
        use std::process::{Command, id};
        use std::thread;
        use std::time::Duration;

        assert!(!may_be_a_terminal(id()));
        let shows = ["-q", "-c", "sleep 9", "/dev/null"];
        let mut script = Command::new("script").args(shows).spawn().unwrap();
        let known = (0..100).any(|_| {
            thread::sleep(Duration::from_millis(20));
            may_be_a_terminal(script.id())
        });
        script.kill().unwrap();
        script.wait().unwrap();
        assert!(known);
        // It is gone.
        assert!(may_be_a_terminal(script.id()));
    }
}
