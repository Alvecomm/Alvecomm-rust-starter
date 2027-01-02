//! `ars` (Alvecomm Rust Start): creates a new desktop app from Alvecomm-rust-starter.
//!
//! ```text
//! ars new my-app                      # asks for anything it needs
//! ars new my-app --github --yes       # also creates a private GitHub repo with labels and settings
//! ```
//! It performs exactly the steps in SETUP.md, so the manual and agent setups match.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

const DEFAULT_TEMPLATE: &str = "https://github.com/Alvecomm/Alvecomm-rust-starter";
const TEMPLATE_PACKAGE: &str = "alvecomm-app";
const TEMPLATE_DISPLAY: &str = "Alvecomm App";
const USAGE: &str = "\
ars: Alvecomm Rust Start

Usage:
  ars new <name> [options]

Options:
  --display-name <text>   Name shown in the window (default: from <name>, e.g. \"My App\")
  --owner <github-owner>  GitHub user or organisation (default: your gh login)
  --db <choice>           none | sqlite | postgres-lan | postgres-api (asked if omitted)
  --github                Create the GitHub repo, push, and set labels and merge settings
  --public                Make that repo public (default: private)
  --dir <folder>          Where to create the app folder (default: current folder)
  --template <url|path>   Template repo or local folder (default: the official starter)
  --no-git                Don't run git init, the first commit or the identity check
  --yes                   Don't ask; use defaults for anything not given
  -h, --help              Show this help
";

const DB_CHOICES: &[(&str, &str)] = &[
    ("none", "none"),
    ("sqlite", "SQLite, single user"),
    (
        "postgres-lan",
        "Postgres on office LAN (login per user, TLS)",
    ),
    (
        "postgres-api",
        "Postgres behind API server (app never holds DB credentials)",
    ),
];

const LABELS: &[(&str, &str, &str)] = &[
    ("release:major", "B60205", "Breaking change (after 1.0)"),
    ("release:minor", "FBCA04", "New capability"),
    ("release:patch", "0E8A16", "Fix, polish or small addition"),
    ("release:none", "CCCCCC", "No user-visible change"),
];

#[derive(Debug, Default)]
struct Options {
    name: String,
    display_name: Option<String>,
    owner: Option<String>,
    db: Option<String>,
    github: bool,
    public: bool,
    dir: Option<PathBuf>,
    template: Option<String>,
    yes: bool,
    no_git: bool,
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    match args.first().map(String::as_str) {
        Some("new") => {
            let opts = parse(&args[1..])?;
            new_app(opts)
        }
        Some("-h" | "--help") | None => {
            print!("{USAGE}");
            Ok(())
        }
        Some("--version" | "-V") => {
            println!("ars {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Some(other) => Err(format!("unknown command {other:?}\n\n{USAGE}")),
    }
}

fn parse(args: &[String]) -> Result<Options, String> {
    let mut o = Options::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = |flag: &str| {
            it.next()
                .cloned()
                .ok_or_else(|| format!("{flag} needs a value"))
        };
        match a.as_str() {
            "--display-name" => o.display_name = Some(value(a)?),
            "--owner" => o.owner = Some(value(a)?),
            "--db" => o.db = Some(value(a)?),
            "--dir" => o.dir = Some(PathBuf::from(value(a)?)),
            "--template" => o.template = Some(value(a)?),
            "--github" => o.github = true,
            "--public" => o.public = true,
            "--no-git" => o.no_git = true,
            "--yes" | "-y" => o.yes = true,
            "-h" | "--help" => return Err(USAGE.into()),
            s if s.starts_with('-') => return Err(format!("unknown option {s}")),
            s if o.name.is_empty() => o.name = s.to_string(),
            s => return Err(format!("unexpected argument {s:?}")),
        }
    }
    if o.name.is_empty() {
        return Err(format!("missing app name\n\n{USAGE}"));
    }
    validate_name(&o.name)?;
    if let Some(db) = &o.db
        && !DB_CHOICES.iter().any(|(k, _)| k == db)
    {
        return Err(format!("--db must be one of: {}", keys(DB_CHOICES)));
    }
    if o.no_git && o.github {
        return Err(
            "--no-git and --github can't be used together: pushing a repo needs git.".into(),
        );
    }
    Ok(o)
}

fn keys(choices: &[(&str, &str)]) -> String {
    choices
        .iter()
        .map(|(k, _)| *k)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Cargo package names: lowercase letters, digits and dashes, starting with a letter.
fn validate_name(name: &str) -> Result<(), String> {
    let ok = name.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !name.ends_with('-')
        && name.len() <= 64;
    if ok {
        Ok(())
    } else {
        Err(format!(
            "{name:?} isn't a valid app name: use lowercase letters, digits and dashes, starting with a letter (e.g. my-app)"
        ))
    }
}

/// "my-app" -> "My App"
fn title_case(name: &str) -> String {
    name.split('-')
        .filter(|w| !w.is_empty())
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn ask(question: &str, default: &str, interactive: bool) -> String {
    if !interactive {
        return default.to_string();
    }
    print!("{question} [{default}]: ");
    let _ = io::stdout().flush();
    let mut line = String::new();
    if io::stdin().read_line(&mut line).is_err() {
        return default.to_string();
    }
    let line = line.trim();
    if line.is_empty() {
        default.to_string()
    } else {
        line.to_string()
    }
}

fn ask_yes_no(question: &str, default: bool, interactive: bool) -> bool {
    let d = if default { "Y/n" } else { "y/N" };
    let answer = ask(question, d, interactive);
    match answer.to_lowercase().as_str() {
        "y" | "yes" => true,
        "n" | "no" => false,
        _ => default,
    }
}

fn new_app(mut o: Options) -> Result<(), String> {
    let interactive = !o.yes && io::stdin().is_terminal();
    let parent = o.dir.clone().unwrap_or_else(|| PathBuf::from("."));
    let target = parent.join(&o.name);
    if target.exists() {
        return Err(format!("{} already exists", target.display()));
    }
    require_tool("git")?;
    if !o.no_git {
        require_git_identity()?;
    }

    let display = o
        .display_name
        .take()
        .unwrap_or_else(|| ask("Display name", &title_case(&o.name), interactive));
    let default_owner = gh_login().unwrap_or_else(|| "my-github-user".into());
    let owner = o.owner.take().unwrap_or_else(|| {
        ask(
            "GitHub owner (user or organisation)",
            &default_owner,
            interactive,
        )
    });
    let db_key = match o.db.take() {
        Some(db) => db,
        None => {
            if interactive {
                println!("Who uses this app, and where?");
                println!("  none          no database (settings files only)");
                println!("  sqlite        one person, one PC (or backups/export to other PCs)");
                println!("  postgres-lan  several people in one office, on the local network");
                println!("  postgres-api  several people over the internet (via an API server)");
            }
            let db = ask("Database", "none", interactive);
            if !DB_CHOICES.iter().any(|(k, _)| *k == db) {
                return Err(format!("database must be one of: {}", keys(DB_CHOICES)));
            }
            db
        }
    };
    let db_line = DB_CHOICES
        .iter()
        .find(|(k, _)| *k == db_key)
        .map(|(_, v)| *v)
        .unwrap_or("none");
    let github =
        o.github || (!o.yes && ask_yes_no("Create the GitHub repo now?", false, interactive));
    let public = o.public
        || (github && !o.yes && !o.public && ask_yes_no("Make it public?", false, interactive));

    let template = o
        .template
        .clone()
        .unwrap_or_else(|| DEFAULT_TEMPLATE.into());
    println!("\nCreating {} in {}", o.name, target.display());
    fetch_template(&template, &target)?;
    customize(&target, &o.name, &display, &owner, db_line)?;

    if o.no_git {
        println!("  skipping git init and first commit (--no-git)");
    } else {
        git(&target, &["init", "-q", "-b", "main"])?;
        git(&target, &["add", "-A"])?;
        git(
            &target,
            &[
                "commit",
                "-q",
                "-m",
                "chore: start from Alvecomm-rust-starter",
            ],
        )?;
        println!("  git repository initialised on main");
    }

    if github {
        create_github_repo(&target, &owner, &o.name, public)?;
    }

    println!("\nDone. Next:");
    println!("  cd {}", target.display());
    println!("  cargo run");
    if !github {
        println!(
            "  (later) create the GitHub repo: see .claude/skills/app-workflow/SKILL.md, section 1"
        );
    }
    if db_key != "none" {
        println!(
            "  ask your agent to add the database layer (it follows .claude/skills/rust-data)"
        );
    }
    Ok(())
}

fn require_tool(tool: &str) -> Result<(), String> {
    Command::new(tool)
        .arg("--version")
        .output()
        .map(|_| ())
        .map_err(|_| format!("{tool} is required but wasn't found on PATH"))
}

/// The first commit needs a git name and email; check before creating anything.
fn require_git_identity() -> Result<(), String> {
    let ok = Command::new("git")
        .args(["var", "GIT_AUTHOR_IDENT"])
        .output()
        .is_ok_and(|o| o.status.success());
    if ok {
        Ok(())
    } else {
        Err("git doesn't know who you are yet. Run:\n  git config --global user.name \"Your Name\"\n  git config --global user.email \"you@example.com\"".into())
    }
}

fn gh_login() -> Option<String> {
    let out = Command::new("gh")
        .args(["api", "user", "--jq", ".login"])
        .output()
        .ok()?;
    let login = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !login.is_empty()).then_some(login)
}

fn git(dir: &Path, args: &[&str]) -> Result<(), String> {
    run_cmd(Command::new("git").current_dir(dir).args(args), "git")
}

fn run_cmd(cmd: &mut Command, what: &str) -> Result<(), String> {
    let out = cmd
        .output()
        .map_err(|e| format!("couldn't run {what}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{what} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

/// Clones a URL (shallow) or copies a local folder, then drops the template's git history and tooling.
fn fetch_template(template: &str, target: &Path) -> Result<(), String> {
    let local = Path::new(template);
    if local.is_dir() {
        copy_dir(local, target).map_err(|e| format!("copying template: {e}"))?;
    } else {
        run_cmd(
            Command::new("git")
                .args(["clone", "-q", "--depth", "1", template])
                .arg(target),
            "git clone",
        )?;
    }
    // The starter's own tooling, docs and Alvecomm branding/funding don't belong in generated apps.
    for p in [
        ".git",
        "tools",
        "SETUP.md",
        "SUPPORT.md",
        "CONTRIBUTING.md",
        ".github/FUNDING.yml",
        "assets/brand",
        "docs",
    ] {
        let path = target.join(p);
        if path.is_dir() {
            fs::remove_dir_all(&path).map_err(|e| format!("removing {p}: {e}"))?;
        } else if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("removing {p}: {e}"))?;
        }
    }
    println!("  template copied");
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "target" || name == ".git" {
            continue;
        }
        let dest = to.join(&name);
        if entry.file_type()?.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

fn customize(
    target: &Path,
    name: &str,
    display: &str,
    owner: &str,
    db_line: &str,
) -> Result<(), String> {
    let repo = format!("{owner}/{name}");
    let edit = |rel: &str, f: &dyn Fn(String) -> String| -> Result<(), String> {
        let path = target.join(rel);
        let text = fs::read_to_string(&path).map_err(|e| format!("reading {rel}: {e}"))?;
        fs::write(&path, f(text)).map_err(|e| format!("writing {rel}: {e}"))
    };

    let package_line = |text: String| {
        text.replacen(
            &format!("name = \"{TEMPLATE_PACKAGE}\""),
            &format!("name = \"{name}\""),
            1,
        )
    };
    edit("Cargo.toml", &package_line)?;
    if target.join("Cargo.lock").exists() {
        edit("Cargo.lock", &package_line)?;
    }
    edit("src/config.rs", &|t| {
        set_const(
            &set_const(
                &set_const(&set_const(&t, "APP_NAME", name), "DISPLAY_NAME", display),
                "ORG",
                owner,
            ),
            "GITHUB_REPO",
            &repo,
        )
    })?;
    edit(".github/workflows/release.yml", &|t| {
        t.replace(&format!("APP: {TEMPLATE_PACKAGE}"), &format!("APP: {name}"))
    })?;
    edit(".github/workflows/ci.yml", &|t| {
        strip_blocks(&t, "# starter-only:start", "# starter-only:end")
    })?;
    edit("AGENTS.md", &|t| {
        let t = strip_blocks(
            &t,
            "<!-- starter-only:start -->",
            "<!-- starter-only:end -->",
        );
        let t = t.replacen(
            &format!("# {TEMPLATE_DISPLAY}: agent instructions"),
            &format!("# {display}: agent instructions"),
            1,
        );
        set_database_line(&t, db_line)
    })?;
    fs::write(target.join("README.md"), app_readme(name, display, &repo))
        .map_err(|e| format!("writing README.md: {e}"))?;
    println!("  named {name} ({display}), repo {repo}, database: {db_line}");
    Ok(())
}

/// Replaces the value of `pub const NAME: &str = "...";` in config.rs.
fn set_const(text: &str, name: &str, value: &str) -> String {
    let prefix = format!("pub const {name}: &str = ");
    text.lines()
        .map(|l| {
            if l.starts_with(&prefix) {
                format!("{prefix}{value:?};")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn set_database_line(text: &str, db_line: &str) -> String {
    text.lines()
        .map(|l| {
            if l.starts_with("Database: ") {
                format!("Database: {db_line}")
            } else {
                l.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// Removes everything between start/end marker lines (inclusive).
fn strip_blocks(text: &str, start: &str, end: &str) -> String {
    let mut out = String::new();
    let mut skipping = false;
    for line in text.lines() {
        let t = line.trim();
        if t == start {
            skipping = true;
        } else if t == end {
            skipping = false;
        } else if !skipping {
            out.push_str(line);
            out.push('\n');
        }
    }
    // Collapse the blank line a removed block can leave behind at the top.
    out.replace("\n\n\n", "\n\n")
}

fn app_readme(name: &str, display: &str, repo: &str) -> String {
    format!(
        "# {display}\n\n\
         Desktop app built with Rust and egui, started from \
         [Alvecomm-rust-starter](https://github.com/Alvecomm/Alvecomm-rust-starter).\n\n\
         ## Run\n\n```\ncargo run\n```\n\n\
         ## Develop\n\n\
         Every change: issue → branch → PR with a `release:*` label → squash merge. \
         Agents follow `AGENTS.md`; details are in `.claude/skills/`.\n\n\
         ## Release\n\n\
         GitHub → Actions → **Release** → Run workflow → pick patch, minor or major. \
         The workflow builds `{name}-windows-x64.exe` and publishes it; installed apps offer the update.\n\n\
         Source: https://github.com/{repo}\n"
    )
}

fn create_github_repo(target: &Path, owner: &str, name: &str, public: bool) -> Result<(), String> {
    require_tool("gh")?;
    let repo = format!("{owner}/{name}");
    let visibility = if public { "--public" } else { "--private" };
    run_cmd(
        Command::new("gh").current_dir(target).args([
            "repo", "create", &repo, visibility, "--source", ".", "--push",
        ]),
        "gh repo create",
    )?;
    println!(
        "  created {} repo https://github.com/{repo}",
        if public { "public" } else { "private" }
    );
    run_cmd(
        Command::new("gh").current_dir(target).args([
            "repo",
            "edit",
            &repo,
            "--enable-squash-merge",
            "--enable-merge-commit=false",
            "--enable-rebase-merge=false",
            "--delete-branch-on-merge",
        ]),
        "gh repo edit",
    )?;
    run_cmd(
        Command::new("gh").args([
            "api",
            "-X",
            "PATCH",
            &format!("repos/{repo}"),
            "-f",
            "squash_merge_commit_title=PR_TITLE",
            "-f",
            "squash_merge_commit_message=PR_BODY",
        ]),
        "gh api (merge settings)",
    )?;
    for (label, color, description) in LABELS {
        run_cmd(
            Command::new("gh").args([
                "label",
                "create",
                label,
                "-R",
                &repo,
                "-c",
                color,
                "-d",
                description,
                "--force",
            ]),
            "gh label create",
        )?;
    }
    println!("  squash-only merges, branch cleanup and release labels set");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert!(validate_name("my-app").is_ok());
        assert!(validate_name("app2").is_ok());
        for bad in ["My-App", "2app", "my_app", "my-app-", ""] {
            assert!(validate_name(bad).is_err(), "{bad}");
        }
        assert_eq!(title_case("my-cool-app"), "My Cool App");
    }

    #[test]
    fn consts_and_db_line() {
        let src = "pub const APP_NAME: &str = \"alvecomm-app\";\npub const X: u8 = 1;\n";
        assert_eq!(
            set_const(src, "APP_NAME", "my-app"),
            "pub const APP_NAME: &str = \"my-app\";\npub const X: u8 = 1;\n"
        );
        let md = "Intro\n\nDatabase: none  <!-- hint -->\nNext\n";
        assert_eq!(
            set_database_line(md, "SQLite, single user"),
            "Intro\n\nDatabase: SQLite, single user\nNext\n"
        );
    }

    #[test]
    fn strips_marked_blocks() {
        let t = "a\n\n<!-- s -->\nhidden\n<!-- e -->\n\nb\n";
        assert_eq!(strip_blocks(t, "<!-- s -->", "<!-- e -->"), "a\n\nb\n");
    }

    #[test]
    fn parses_flags() {
        let args: Vec<String> = ["my-app", "--db", "sqlite", "--github", "--yes"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let o = parse(&args).unwrap();
        assert_eq!(o.name, "my-app");
        assert_eq!(o.db.as_deref(), Some("sqlite"));
        assert!(o.github && o.yes && !o.public);
        assert!(parse(&["x".into(), "--db".into(), "mongo".into()]).is_err());
    }

    #[test]
    fn parses_no_git_flag() {
        let o = parse(&["my-app".into(), "--no-git".into()]).unwrap();
        assert!(o.no_git);
        assert!(!o.github);
        // --no-git and --github are mutually exclusive.
        assert!(parse(&["my-app".into(), "--no-git".into(), "--github".into()]).is_err());
    }
}
