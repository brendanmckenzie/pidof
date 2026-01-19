use clap::Parser;
use std::process::ExitCode;
use sysinfo::System;

#[derive(Parser)]
#[command(name = "pidof")]
#[command(about = "Find the process ID of a running program")]
#[command(version)]
struct Args {
    /// Single shot - only return one pid
    #[arg(short = 's')]
    single: bool,

    /// Omit processes with the given pid. Can be specified multiple times.
    /// Use %PPID to refer to the parent process of pidof.
    #[arg(short = 'o', value_name = "PID")]
    omit: Vec<String>,

    /// Quiet mode - don't print PIDs, only set exit status
    #[arg(short = 'q')]
    quiet: bool,

    /// Scripts too - also return PIDs of shells running the named scripts
    #[arg(short = 'x')]
    scripts: bool,

    /// Program name(s) to find
    #[arg(required = true)]
    programs: Vec<String>,
}

fn main() -> ExitCode {
    let args = Args::parse();

    let omit_pids = resolve_omit_pids(&args.omit);

    let mut sys = System::new();
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);

    let mut all_pids: Vec<u32> = Vec::new();

    for program in &args.programs {
        let pids = find_pids(&sys, program, &omit_pids, args.scripts);
        if args.single {
            if let Some(&pid) = pids.first() {
                all_pids.push(pid);
            }
        } else {
            all_pids.extend(pids);
        }
    }

    if all_pids.is_empty() {
        return ExitCode::from(1);
    }

    if !args.quiet {
        let output: Vec<String> = all_pids.iter().map(|p| p.to_string()).collect();
        println!("{}", output.join(" "));
    }

    ExitCode::SUCCESS
}

fn resolve_omit_pids(omit: &[String]) -> Vec<u32> {
    let ppid = std::os::unix::process::parent_id();

    omit.iter()
        .filter_map(|s| {
            if s == "%PPID" {
                Some(ppid)
            } else {
                s.parse().ok()
            }
        })
        .collect()
}

fn find_pids(sys: &System, program: &str, omit_pids: &[u32], scripts: bool) -> Vec<u32> {
    let mut pids = Vec::new();

    for (pid, process) in sys.processes() {
        let pid_u32 = pid.as_u32();

        if omit_pids.contains(&pid_u32) {
            continue;
        }

        // Check process name (without path)
        let process_name = process.name().to_string_lossy();
        if process_name == program {
            pids.push(pid_u32);
            continue;
        }

        // Check the executable path basename
        if let Some(exe_path) = process.exe() {
            if let Some(exe_name) = exe_path.file_name() {
                if exe_name.to_string_lossy() == program {
                    pids.push(pid_u32);
                    continue;
                }
            }
        }

        // If -x flag, check command line for script names
        if scripts {
            let cmd = process.cmd();
            // Check if any argument matches the program name (for scripts)
            for arg in cmd.iter().skip(1) {
                let arg_str = arg.to_string_lossy();
                // Check if it's a path and extract basename
                if let Some(basename) = std::path::Path::new(arg_str.as_ref())
                    .file_name()
                    .map(|s| s.to_string_lossy())
                {
                    if basename == program || arg_str == program {
                        pids.push(pid_u32);
                        break;
                    }
                }
            }
        }
    }

    pids
}
