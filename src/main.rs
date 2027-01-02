//! `e2`: validate the E2 repository and install its Agent Skills into other projects.
mod checks;
mod detect;
mod export;
mod governance;
mod intelligence;
mod knowledge;
mod links;
mod principles;
mod score;
mod sources;
mod util;
mod workflows;

use clap::error::ErrorKind;
use clap::{ArgGroup, Args, CommandFactory, Parser, Subcommand, ValueEnum};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

#[derive(Parser)]
#[command(
    name = "e2",
    version,
    about = "Validate and install the E2 Engineering Excellence Agent Skills"
)]
struct Cli {
    /// E2 checkout to use (default: the current directory or a parent, then the checkout this was built from)
    #[arg(long, global = true)]
    root: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Run offline repository checks (every check when none is named)
    Validate {
        #[arg(value_enum)]
        check: Option<Check>,
    },
    /// Check source registry metadata and, optionally, remote reachability
    CheckSources {
        /// Perform remote HTTP checks (may be rate-limited or blocked)
        #[arg(long)]
        network: bool,
        /// Per-request timeout in seconds (greater than 0, at most 120)
        #[arg(long, default_value_t = 8.0, value_parser = sources::parse_timeout)]
        timeout: f64,
        /// Maximum concurrent checks (1-8)
        #[arg(long, default_value_t = 4, value_parser = sources::parse_workers)]
        workers: usize,
    },
    /// Export selected skills to a project's Agent Skills directory
    Export(ExportArgs),
    /// Score recorded agent evaluation runs and compare baseline and treatment
    Score {
        /// JSON file containing a list of recorded runs
        #[arg(long)]
        input: PathBuf,
        /// Optional path for the JSON summary
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Validate a recorded workflow execution against its process definition
    ValidateInstance {
        #[arg(long)]
        workflow: String,
        #[arg(long)]
        instance: PathBuf,
    },
    /// Regenerate workflow specs from the playbook catalogue and playbooks
    BuildWorkflows,
    /// Regenerate evidence/external-coverage-matrix.json from the external audit records
    BuildCoverageMatrix,
    /// Print generated inventory counts; --write updates the marked blocks in README and IMPLEMENTATION_STATUS
    Counts {
        #[arg(long)]
        write: bool,
    },
    /// List the claims, skills, references, workflows, evaluations, sectors, jurisdictions and principles that depend on a source
    Impact {
        #[arg(long)]
        source: String,
    },
    /// Identify the registered language of source files; reports ambiguous candidates instead of guessing
    DetectLanguage {
        /// Files to classify (a path that does not exist is classified by its name only)
        #[arg(required = true)]
        paths: Vec<PathBuf>,
        /// Print JSON instead of text
        #[arg(long)]
        json: bool,
    },
    /// Measure detect-language against a labelled corpus laid out as <corpus>/<Language>/<files>
    EvaluateDetection {
        /// Corpus directory, for example a checkout of GitHub Linguist's samples/
        #[arg(long)]
        corpus: PathBuf,
        /// Optional path for the JSON report
        #[arg(long)]
        report: Option<PathBuf>,
        /// Corpus identity recorded in the report, for example a repository URL and commit
        #[arg(long)]
        source: Option<String>,
    },
    /// Print a per-skill quality report (review status, Must claims, scenarios, references)
    QualityReport {
        /// Optional path for the JSON report
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Select the minimum sufficient quality controls for a project profile
    QualityPlan {
        /// JSON object with "languages" (registry ids or aliases) and "traits" from intelligence/quality-controls.json
        #[arg(long)]
        profile: PathBuf,
        /// Optional path for the JSON plan
        #[arg(long)]
        output: Option<PathBuf>,
    },
    /// Compare recorded source versions with live sources (read-only; never edits records)
    CheckFreshness {
        /// Contact remote sources (git ls-remote, HTTP HEAD)
        #[arg(long)]
        network: bool,
        /// Per-request timeout in seconds (greater than 0, at most 120)
        #[arg(long, default_value_t = 10.0, value_parser = sources::parse_timeout)]
        timeout: f64,
        /// Optional path for a JSON report
        #[arg(long)]
        report: Option<PathBuf>,
    },
}

#[derive(Clone, Copy, ValueEnum)]
enum Check {
    Repo,
    Sources,
    Evaluations,
    Playbooks,
    Sectors,
    Workflows,
    Jurisdictions,
    Compatibility,
    Links,
    Routing,
    External,
    Claims,
    Freshness,
    Reviews,
    Audit,
    Principles,
    SkillReviews,
    Rules,
    Compliance,
    Languages,
    Intelligence,
    Docs,
}

#[derive(Args)]
#[command(group(ArgGroup::new("destination_choice").required(true).args(["destination", "target"])))]
#[command(group(ArgGroup::new("selection").required(true).args(["skills", "all"])))]
struct ExportArgs {
    /// Explicit skill directory confirmed from the target agent's documentation
    #[arg(long)]
    destination: Option<PathBuf>,
    /// Known project-level adapter
    #[arg(long, value_enum)]
    target: Option<export::Target>,
    /// Target repository for --target
    #[arg(long, default_value = ".")]
    repository: PathBuf,
    /// One or more skill directory names
    #[arg(long, num_args = 1..)]
    skills: Vec<String>,
    /// Export every skill (usually not recommended)
    #[arg(long)]
    all: bool,
    #[arg(long, value_enum, default_value = "copy")]
    mode: export::Mode,
    /// Replace existing target skill directories
    #[arg(long)]
    overwrite: bool,
    /// Install a target-specific repository instruction entry point
    #[arg(long)]
    install_guidance: bool,
    /// Replace an existing instruction entry point
    #[arg(long, requires = "install_guidance")]
    overwrite_guidance: bool,
    /// Export only the named skills, without the foundation skills and parent domain skills
    /// that skills/routing.json says they load alongside
    #[arg(long, conflicts_with = "all")]
    no_dependencies: bool,
}

/// Prints a usage error for `subcommand` and exits with status 2.
fn usage_error(subcommand: &str, message: String) -> ! {
    let mut command = Cli::command();
    command.build();
    let mut target = command
        .find_subcommand(subcommand)
        .cloned()
        .unwrap_or(command);
    target.error(ErrorKind::ValueValidation, message).exit()
}

fn root_or_exit(explicit: Option<&Path>, subcommand: &str) -> PathBuf {
    util::find_root(explicit).unwrap_or_else(|e| usage_error(subcommand, e))
}

fn run_check(root: &Path, check: Check) -> bool {
    match check {
        Check::Repo => checks::repo(root),
        Check::Sources => sources::run(root, false, 8.0, 1),
        Check::Evaluations => checks::evaluations(root),
        Check::Playbooks => checks::playbooks(root),
        Check::Sectors => checks::sectors(root),
        Check::Workflows => checks::workflows(root),
        Check::Jurisdictions => checks::jurisdictions(root),
        Check::Compatibility => checks::compatibility(root),
        Check::Links => links::run(root),
        Check::Routing => governance::routing(root),
        Check::External => governance::external(root),
        Check::Claims => governance::claims(root),
        Check::Freshness => governance::freshness(root),
        Check::Reviews => governance::reviews(root),
        Check::Audit => governance::audit(root),
        Check::Principles => principles::run(root),
        Check::SkillReviews => governance::skill_reviews(root),
        Check::Rules => knowledge::rules(root),
        Check::Compliance => knowledge::compliance(root),
        Check::Languages => knowledge::languages(root),
        Check::Intelligence => intelligence::validate(root),
        Check::Docs => governance::docs(root),
    }
}

fn exit(ok: bool) -> ExitCode {
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let root = cli.root.as_deref();
    match cli.command {
        Command::Validate { check: Some(check) } => {
            exit(run_check(&root_or_exit(root, "validate"), check))
        }
        Command::Validate { check: None } => {
            let root = root_or_exit(root, "validate");
            let all = Check::value_variants();
            let mut failed = Vec::new();
            for check in all {
                let name = check.to_possible_value().unwrap().get_name().to_string();
                println!("== {name}");
                if !run_check(&root, *check) {
                    failed.push(name);
                }
                println!();
            }
            if failed.is_empty() {
                println!("PASS: all {} checks passed", all.len());
            } else {
                println!(
                    "FAIL: {} of {} checks failed: {}",
                    failed.len(),
                    all.len(),
                    failed.join(", ")
                );
            }
            exit(failed.is_empty())
        }
        Command::CheckSources {
            network,
            timeout,
            workers,
        } => exit(sources::run(
            &root_or_exit(root, "check-sources"),
            network,
            timeout,
            workers,
        )),
        Command::Export(args) => {
            let root = root_or_exit(root, "export");
            let options = export::Options {
                destination: args.destination,
                target: args.target,
                repository: args.repository,
                skills: args.skills,
                all: args.all,
                mode: args.mode,
                overwrite: args.overwrite,
                install_guidance: args.install_guidance,
                overwrite_guidance: args.overwrite_guidance,
                dependencies: !args.no_dependencies,
            };
            match export::run(&root, options) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => usage_error("export", e),
            }
        }
        Command::Score { input, output } => {
            let data = util::read_json(&input).unwrap_or_else(|e| {
                usage_error("score", format!("cannot read valid JSON input: {e}"))
            });
            let errors = score::validate(&data);
            if !errors.is_empty() {
                eprintln!("{}", errors.join("\n"));
                return ExitCode::from(2);
            }
            let text = serde_json::to_string_pretty(&score::summarize(&data))
                .expect("summary serializes")
                + "\n";
            if let Some(path) = output
                && let Err(e) = std::fs::write(&path, &text)
            {
                usage_error("score", format!("cannot write {}: {e}", path.display()));
            }
            print!("{text}");
            ExitCode::SUCCESS
        }
        Command::ValidateInstance { workflow, instance } => {
            let root = root_or_exit(root, "validate-instance");
            match workflows::validate_instance(&root, &workflow, &instance) {
                Ok(ok) => exit(ok),
                Err(e) => usage_error("validate-instance", e),
            }
        }
        Command::BuildWorkflows => {
            let root = root_or_exit(root, "build-workflows");
            match workflows::build(&root) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::BuildCoverageMatrix => {
            let root = root_or_exit(root, "build-coverage-matrix");
            match governance::build_matrix(&root) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Counts { write } => {
            let root = root_or_exit(root, "counts");
            match governance::counts(&root, write) {
                Ok(()) => ExitCode::SUCCESS,
                Err(e) => {
                    eprintln!("ERROR: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Impact { source } => exit(governance::impact_report(
            &root_or_exit(root, "impact"),
            &source,
        )),
        Command::DetectLanguage { paths, json } => exit(detect::run(
            &root_or_exit(root, "detect-language"),
            &paths,
            json,
        )),
        Command::EvaluateDetection {
            corpus,
            report,
            source,
        } => exit(detect::evaluate(
            &root_or_exit(root, "evaluate-detection"),
            &corpus,
            report.as_deref(),
            source.as_deref(),
        )),
        Command::QualityReport { output } => {
            let root = root_or_exit(root, "quality-report");
            exit(governance::quality_report(&root, output.as_deref()))
        }
        Command::QualityPlan { profile, output } => exit(intelligence::quality_plan(
            &root_or_exit(root, "quality-plan"),
            &profile,
            output.as_deref(),
        )),
        Command::CheckFreshness {
            network,
            timeout,
            report,
        } => {
            let root = root_or_exit(root, "check-freshness");
            exit(governance::check_freshness(
                &root,
                network,
                timeout,
                report.as_deref(),
            ))
        }
    }
}
