//! `slimmy-fs`: serves one Slimmy store at one mount point, in the foreground.
//!
//! It is started and supervised by the daemon (or by hand); it deliberately knows nothing about
//! scanning, policies or user interfaces.

#[cfg(target_os = "linux")]
use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "Usage: slimmy-fs mount <store> <mount-point> [--codec zstd|lz4|none] [--level N] [--cache-mib N] [--no-writeback] [--read-only] [--guard]
       slimmy-fs serve <store> [--mount <member>=<mount-point>]... [--codec ...] [--level N] [--cache-mib N] [--no-writeback]
       slimmy-fs create <store> [--block-kib 64|128|256]

`serve` serves several members of one store (top-level directories, one per folder), each at
its own sealed mount point, and takes requests on the store's control socket until nothing is
mounted any more.

Serves a Slimmy store as a directory. With --guard the directory under the mount is kept at
mode 000, so that it can never be mistaken for the (empty) real thing while the mount is down. Stop it with `fusermount3 -u <mount-point>` or SIGTERM.";

#[cfg(target_os = "linux")]
fn run(args: Vec<String>) -> slimmy_core::Result<()> {
    use slimmy_compression::{Codec, Settings};
    use slimmy_core::Error;
    use slimmy_fuse::{MountGuard, MountSettings, serve};
    use slimmy_storage::{Store, StoreOptions};

    let mut positional = Vec::new();
    let mut options = StoreOptions::default();
    let mut settings = MountSettings::default();
    let mut guarded = false;
    let mut members: Vec<(String, PathBuf)> = Vec::new();
    let mut iter = args.into_iter();
    let value = |iter: &mut std::vec::IntoIter<String>, flag: &str| iter.next().ok_or_else(|| Error::Invalid(format!("{flag} needs a value")));
    while let Some(arg) = iter.next() {
        match arg.as_str() {
            "--codec" => options.compression.codec = Codec::from_name(&value(&mut iter, "--codec")?)?,
            "--level" => {
                let level: i32 = value(&mut iter, "--level")?.parse().map_err(|_| Error::Invalid("--level must be a number".into()))?;
                if !(1..=19).contains(&level) {
                    return Err(Error::Invalid("--level must be between 1 and 19".into()));
                }
                options.compression.level = level;
            }
            "--cache-mib" => {
                let mib: usize = value(&mut iter, "--cache-mib")?.parse().map_err(|_| Error::Invalid("--cache-mib must be a number".into()))?;
                options.cache_bytes = mib.clamp(4, 4096) << 20;
            }
            "--block-kib" => {
                let kib: u32 = value(&mut iter, "--block-kib")?.parse().map_err(|_| Error::Invalid("--block-kib must be a number".into()))?;
                options.block_size = kib * 1024;
            }
            "--no-writeback" => settings.writeback_cache = false,
            "--read-only" => settings.read_only = true,
            "--guard" => guarded = true,
            "--mount" => {
                let pair = value(&mut iter, "--mount")?;
                let (member, path) = pair.split_once('=').ok_or_else(|| Error::Invalid("--mount needs <member>=<mount-point>".into()))?;
                slimmy_storage::shared::check_member(member)?;
                members.push((member.to_string(), PathBuf::from(path)));
            }
            flag if flag.starts_with("--") => return Err(Error::Invalid(format!("unknown option {flag}"))),
            _ => positional.push(arg),
        }
    }
    let _: Settings = options.compression;
    match positional.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["create", store] => {
            Store::create(&PathBuf::from(store), options)?.close()?;
            Ok(())
        }
        ["serve", store] => {
            let store = open_patiently(&PathBuf::from(store), options)?;
            let report = store.recovery().clone();
            if !report.clean {
                tracing::warn!(?report, "the store was not closed cleanly and has been recovered");
            }
            slimmy_fuse::serve_group(store, &members, settings)
        }
        ["mount", store, mount_point] => {
            let mount_point = PathBuf::from(mount_point);
            // Refuse before touching the store: a mount that cannot start must leave it closed
            // cleanly, and a mount over existing files would hide them.
            let guard = if guarded {
                Some(MountGuard::open(&mount_point)?)
            } else {
                let mut entries = std::fs::read_dir(&mount_point).map_err(|e| Error::io(format!("reading {}", mount_point.display()), e))?;
                if entries.next().is_some() {
                    return Err(Error::Refused(format!("{} is not empty; mounting there would hide its content", mount_point.display())));
                }
                None
            };
            let store = open_patiently(&PathBuf::from(store), options)?;
            let report = store.recovery().clone();
            if !report.clean {
                tracing::warn!(?report, "the store was not closed cleanly and has been recovered");
            }
            serve(store, &mount_point, settings, guard)
        }
        _ => Err(Error::Invalid(USAGE.into())),
    }
}

/// Open a store whose lock may be held for an instant by whoever just inspected it (or by a
/// process forked from it that has not reached exec yet): patiently, briefly.
#[cfg(target_os = "linux")]
fn open_patiently(dir: &std::path::Path, options: slimmy_storage::StoreOptions) -> slimmy_core::Result<slimmy_storage::Store> {
    let patience = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        match slimmy_storage::Store::open(dir, options) {
            Err(slimmy_core::Error::Busy(_)) if std::time::Instant::now() < patience => std::thread::sleep(std::time::Duration::from_millis(50)),
            other => return other,
        }
    }
}

#[cfg(not(target_os = "linux"))]
fn run(_args: Vec<String>) -> slimmy_core::Result<()> {
    Err(slimmy_core::Error::Unsupported("the FUSE backend is only available on Linux".into()))
}

fn main() -> ExitCode {
    tracing_subscriber::fmt().with_writer(std::io::stderr).with_ansi(false).init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if args.iter().any(|a| a == "--version") {
        println!("slimmy-fs {}", slimmy_core::VERSION);
        return ExitCode::SUCCESS;
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("slimmy-fs: {e}");
            ExitCode::from(e.exit_code() as u8)
        }
    }
}
