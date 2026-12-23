//! The command line. Help text here is the English source; command descriptions are
//! replaced by the user's language at run time (see `lib.rs`).

use clap::{Args, Parser, Subcommand, ValueEnum};
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "slimmy",
    version,
    about = "More free disk space, automatically and safely.",
    propagate_version = true,
    arg_required_else_help = true
)]
pub struct Cli {
    /// Print one JSON document on standard output instead of text
    #[arg(long, global = true)]
    pub json: bool,
    /// Answer yes to confirmations
    #[arg(short = 'y', long, global = true)]
    pub yes: bool,
    /// Never ask anything: a command that needs an answer fails instead
    #[arg(long, global = true, env = "SLIMMY_NO_INPUT", value_parser = clap::builder::FalseyValueParser::new())]
    pub no_input: bool,
    /// Language of the messages (en, fr, de, es, it, pt, tr, ru, zh, ja)
    #[arg(long, global = true, value_name = "LANG", env = "SLIMMY_LANG")]
    pub lang: Option<String>,
    /// Colors: auto follows the terminal and NO_COLOR
    #[arg(long, global = true, value_enum, default_value_t = Color::Auto, value_name = "WHEN")]
    pub color: Color,
    /// Only print results and errors
    #[arg(short, long, global = true)]
    pub quiet: bool,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Color {
    Auto,
    Always,
    Never,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Find what takes space and estimate what can be saved, without changing anything
    Scan(ScanArgs),
    /// Show what Slimmy manages, what it saved and what the daemon is doing
    Status,
    /// Scan, show the plan, and carry it out after confirmation
    Optimize(OptimizeArgs),
    /// Build the plan of the last scan and save it for `slimmy apply`
    Plan(PlanArgs),
    /// Carry out the plan saved by `slimmy plan`
    Apply(ApplyArgs),
    /// Projects and directories: list, approve, exclude, restore
    #[command(subcommand)]
    Projects(ProjectsCommand),
    /// Transparent compression
    #[command(subcommand)]
    Compression(StatusOnly),
    /// Deduplication
    #[command(subcommand)]
    Dedup(StatusOnly),
    /// The background service
    #[command(subcommand)]
    Daemon(DaemonCommand),
    /// Hold automatic work back
    Pause(PauseArgs),
    /// Let automatic work continue
    Resume,
    /// Docker and BuildKit: analysis and selective cleanup
    #[command(subcommand)]
    Docker(DockerCommand),
    /// What was done, with measured sizes
    History(HistoryArgs),
    /// Read or change the configuration
    #[command(subcommand)]
    Config(ConfigCommand),
    /// Check that this machine and this installation are healthy
    Doctor,
    /// How the disks wear, and what is written to them each day
    Disk {
        #[command(subcommand)]
        command: Option<DiskCommand>,
    },
    /// Read every stored block back and check it
    Verify(VerifyArgs),
    /// Give back the space of data that managed directories no longer use
    Compact(CompactArgs),
    /// Finish or undo interrupted operations and bring managed directories back
    Repair {
        /// Repair only these managed directories, or those under these folders. A folder without any
        /// is searched for moved mount points. Without folders, everything is repaired
        #[arg(value_name = "FOLDER")]
        folders: Vec<PathBuf>,
    },
    /// Tool settings that keep space from being used in the first place
    #[command(subcommand)]
    Tune(TuneCommand),
    /// Run the reproducible benchmarks (needs the slimmy-bench tool)
    Benchmark(BenchmarkArgs),
    /// Look for a new version of Slimmy and install it
    Update(UpdateArgs),
    /// Prepare the removal of Slimmy without losing access to any data
    Uninstall(UninstallArgs),
    /// Print a shell completion script
    Completions(CompletionsArgs),
    /// Write the manual pages
    Man(ManArgs),
}

#[derive(Debug, Args)]
pub struct ScanArgs {
    /// Directories to scan instead of the configured roots
    pub paths: Vec<PathBuf>,
    /// Scan every mounted local volume
    #[arg(long, conflicts_with = "paths")]
    pub full: bool,
}

#[derive(Debug, Args)]
pub struct OptimizeArgs {
    /// Directories to optimize instead of the configured roots
    pub paths: Vec<PathBuf>,
    /// Show the plan and stop
    #[arg(long, visible_alias = "plan-only")]
    pub dry_run: bool,
    /// Also offer to delete regenerable directories (asked separately, never by default)
    #[arg(long)]
    pub cleanup: bool,
    /// Scan every mounted local volume
    #[arg(long, conflicts_with = "paths")]
    pub full: bool,
    /// Vouch that nothing uses the directories, where the system cannot tell
    #[arg(long)]
    pub assume_idle: bool,
}

#[derive(Debug, Args)]
pub struct PlanArgs {
    /// Include the deletion of regenerable directories as unselected proposals
    #[arg(long)]
    pub cleanup: bool,
    /// Scan again instead of using the last scan
    #[arg(long)]
    pub rescan: bool,
}

#[derive(Debug, Args)]
pub struct ApplyArgs {
    /// Carry out only these actions (numbers from `slimmy plan`)
    #[arg(long, value_delimiter = ',', value_name = "N")]
    pub only: Vec<u32>,
    /// Leave these actions out
    #[arg(long, value_delimiter = ',', value_name = "N")]
    pub except: Vec<u32>,
}

#[derive(Debug, Subcommand)]
pub enum DiskCommand {
    /// Tell the disks now which space was freed; the system asks for the administrator
    Trim,
}

#[derive(Debug, Subcommand)]
pub enum TuneCommand {
    /// The settings offered for the tools on this machine, and their state
    List,
    /// Set one in the tool's configuration file, remembering what was there
    Apply { id: String },
    /// Put back what was there before Slimmy set it
    Undo { id: String },
}

#[derive(Debug, Subcommand)]
pub enum ProjectsCommand {
    /// Projects of the last scan and directories Slimmy manages
    List,
    /// Approve a folder for automatic optimization
    Add { path: PathBuf },
    /// Never touch anything under a folder
    Exclude { path: PathBuf },
    /// Turn managed directories back into ordinary ones
    Restore(RestoreArgs),
    /// Find detached stores and possible new mount points
    Detached { roots: Vec<PathBuf> },
    /// Attach a detached store to a new mount point
    Relocate { old: PathBuf, new: PathBuf },
    /// Permanently delete the old copy of a folder that is gone or was recreated
    Discard { path: PathBuf },
}

#[derive(Debug, Args)]
pub struct RestoreArgs {
    /// The managed directory to restore
    #[arg(required_unless_present = "all")]
    pub path: Option<PathBuf>,
    /// Restore every managed directory
    #[arg(long, conflicts_with = "path")]
    pub all: bool,
    /// Put the files of an old copy in this new folder: the managed one is gone or was recreated
    #[arg(long, value_name = "NEW", requires = "path")]
    pub to: Option<PathBuf>,
    /// Vouch that nothing uses the directory, where the system cannot tell
    #[arg(long)]
    pub assume_idle: bool,
}

#[derive(Debug, Subcommand)]
pub enum StatusOnly {
    /// Show the current state and measured savings
    Status,
}

#[derive(Debug, Subcommand)]
pub enum DaemonCommand {
    /// Start the background service
    Start,
    /// Stop it; managed directories stay available
    Stop,
    /// Show what it is doing
    Status,
    /// Start it with your session from now on
    Install,
    /// Stop starting it with your session
    Uninstall,
}

#[derive(Debug, Args)]
pub struct PauseArgs {
    /// How long: 30m, 2h, 1d. Without it, until `slimmy resume`
    #[arg(long = "for", value_name = "DURATION")]
    pub duration: Option<String>,
}

#[derive(Debug, Args, Default)]
pub struct ContextArg {
    /// Docker context to work with instead of the current one
    #[arg(long, value_name = "NAME")]
    pub context: Option<String>,
}

#[derive(Debug, Subcommand)]
pub enum DockerCommand {
    /// List images, containers, volumes, networks and build cache with what protects each
    Scan(ContextArg),
    /// Summarize Docker's disk usage and recommendations
    Status(ContextArg),
    /// Remove unused images (and, when asked, stopped containers and unused networks)
    Cleanup(DockerCleanupArgs),
    /// Show or change what a cleanup never removes
    Protect(DockerProtectArgs),
    /// Build cache: usage, pruning, and BuildKit's own garbage collection
    Cache(DockerCacheArgs),
    /// List volumes; remove only those named explicitly
    Volumes(DockerVolumesArgs),
}

#[derive(Debug, Args)]
pub struct DockerCleanupArgs {
    /// Show what would be removed and stop
    #[arg(long)]
    pub dry_run: bool,
    /// Also remove stopped containers
    #[arg(long)]
    pub containers: bool,
    /// Also remove unused networks
    #[arg(long)]
    pub networks: bool,
    /// Leave images alone
    #[arg(long)]
    pub no_images: bool,
    /// Leave the build cache alone
    #[arg(long)]
    pub no_build_cache: bool,
    #[command(flatten)]
    pub context: ContextArg,
}

#[derive(Debug, Args)]
pub struct DockerProtectArgs {
    /// Protect resources carrying this label (`key` or `key=value`)
    #[arg(long, value_name = "LABEL")]
    pub label: Vec<String>,
    /// Protect images matching this pattern (`registry.example.com/base/*`)
    #[arg(long, value_name = "PATTERN")]
    pub image: Vec<String>,
    /// Protect everything of this Compose project
    #[arg(long, value_name = "PROJECT")]
    pub compose_project: Vec<String>,
    /// Remove the given protections instead of adding them
    #[arg(long)]
    pub remove: bool,
}

#[derive(Debug, Args)]
pub struct DockerCacheArgs {
    #[command(subcommand)]
    pub command: Option<DockerCacheCommand>,
    #[command(flatten)]
    pub context: ContextArg,
}

#[derive(Debug, Subcommand)]
pub enum DockerCacheCommand {
    /// Show the build cache and the builders
    Status,
    /// Ask BuildKit to prune its cache now
    Prune {
        /// Cache BuildKit may keep (10GB, 500MiB)
        #[arg(long, value_name = "SIZE")]
        keep: Option<String>,
        /// Only records unused for this many hours
        #[arg(long, value_name = "HOURS")]
        older_than: Option<u64>,
    },
    /// Turn on BuildKit's own garbage collection in Docker's daemon.json
    Gc {
        /// Cache budget (20GB)
        #[arg(long, value_name = "SIZE")]
        budget: Option<String>,
        /// Write the file (a backup is kept); without it the change is only shown
        #[arg(long)]
        write: bool,
        /// The daemon.json to change instead of the default one
        #[arg(long, value_name = "FILE")]
        file: Option<PathBuf>,
    },
}

#[derive(Debug, Args)]
pub struct DockerVolumesArgs {
    /// Remove these volumes, by exact name, when nothing uses or protects them
    #[arg(long, value_name = "NAME", num_args = 1..)]
    pub remove: Vec<String>,
    #[command(flatten)]
    pub context: ContextArg,
}

#[derive(Debug, Args)]
pub struct HistoryArgs {
    /// How many entries, newest first
    #[arg(long, default_value_t = 30)]
    pub limit: u32,
    /// Print the whole history as CSV or JSON
    #[arg(long, value_enum, value_name = "FORMAT")]
    pub export: Option<ExportFormat>,
    /// Forget the history (savings counters included)
    #[arg(long, conflicts_with = "export")]
    pub clear: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExportFormat {
    Csv,
    Json,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCommand {
    /// Print the whole configuration
    Show,
    /// Print one value (`compression.level_warm`)
    Get { key: String },
    /// Change one value; the result is validated before it is saved
    Set { key: String, value: String },
    /// Print where the configuration file is
    Path,
    /// List the detection rules, built in and yours
    Rules,
}

#[derive(Debug, Args)]
pub struct VerifyArgs {
    /// The managed directory to verify
    #[arg(required_unless_present = "all")]
    pub path: Option<PathBuf>,
    /// Verify every managed directory
    #[arg(long, conflicts_with = "path")]
    pub all: bool,
}

#[derive(Debug, Args)]
pub struct UpdateArgs {
    /// Only say whether a new version exists; change nothing
    #[arg(long)]
    pub check: bool,
    /// Which versions to consider: auto, stable or pre-release (default: updates.channel)
    #[arg(long, value_name = "CHANNEL")]
    pub channel: Option<String>,
}

#[derive(Debug, Args)]
pub struct CompactArgs {
    /// The managed directory to compact
    #[arg(required_unless_present = "all")]
    pub path: Option<PathBuf>,
    /// Compact every managed directory
    #[arg(long, conflicts_with = "path")]
    pub all: bool,
    /// Rewrite the parts of a store of which at least this much is waste. Lower gives back more
    /// space for more writes [default: 50, or 10 when the disk is almost full]
    #[arg(long, value_name = "PERCENT", value_parser = clap::value_parser!(u8).range(1..=100))]
    pub min_waste: Option<u8>,
}

#[derive(Debug, Args)]
pub struct BenchmarkArgs {
    /// Arguments passed to slimmy-bench
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub arguments: Vec<OsString>,
}

#[derive(Debug, Args)]
pub struct UninstallArgs {
    /// Turn every managed directory back into an ordinary one first
    #[arg(long)]
    pub restore_all: bool,
    /// Keep managed directories as they are; they need Slimmy (or slimmy-rescue) to be read
    #[arg(long, conflicts_with = "restore_all")]
    pub leave_managed: bool,
    /// Also delete the configuration
    #[arg(long)]
    pub purge_config: bool,
    /// Save the history to this file first (.csv or .json)
    #[arg(long, value_name = "FILE")]
    pub export_history: Option<PathBuf>,
    /// Vouch that nothing uses the directories, where the system cannot tell
    #[arg(long)]
    pub assume_idle: bool,
}

#[derive(Debug, Args)]
pub struct CompletionsArgs {
    #[arg(value_enum)]
    pub shell: clap_complete::Shell,
}

#[derive(Debug, Args)]
pub struct ManArgs {
    /// Directory to write the pages into
    #[arg(long, value_name = "DIR", default_value = ".")]
    pub out: PathBuf,
}
