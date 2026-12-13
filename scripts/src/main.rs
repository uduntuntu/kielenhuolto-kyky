use std::env;
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn git_blob(revision: &str, path: &str) -> Result<Vec<u8>> {
    let object = format!("{revision}:{path}");

    let output = Command::new("git")
        .args(["cat-file", "blob", &object])
        .output()?;

    if !output.status.success() {
        return Err(format!(
            "git cat-file failed for {object}:\n{}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }

    Ok(output.stdout)
}

// Keep weak common separators inside adjacent conflict areas.
fn coalesce_conflicts(input: &[u8], label_a: &str, label_b: &str) -> Result<Vec<u8>> {
    let start = format!("<<<<<<< {label_a}\n");
    let end = format!(">>>>>>> {label_b}\n");
    let mut lines = std::str::from_utf8(input)?.split_inclusive('\n');
    let mut result = String::new();
    let mut pending: Option<(String, String)> = None;
    let mut common = String::new();

    let flush = |out: &mut String, pair: (String, String)| {
        out.push_str(&start);
        out.push_str(&pair.0);
        out.push_str("=======\n");
        out.push_str(&pair.1);
        out.push_str(&end);
    };

    while let Some(line) = lines.next() {
        if line != start.as_str() {
            common.push_str(line);
            continue;
        }
        let mut a = String::new();
        let mut b = String::new();
        loop {
            match lines.next() {
                Some("=======\n") => break,
                Some(line) => a.push_str(line),
                None => return Err("Missing conflict separator".into()),
            }
        }
        loop {
            match lines.next() {
                Some(line) if line == end.as_str() => break,
                Some(line) => b.push_str(line),
                None => return Err("Missing conflict end".into()),
            }
        }
        if let Some((mut prev_a, mut prev_b)) = pending.take() {
            if !common.chars().any(char::is_alphanumeric) {
                prev_a.push_str(&common);
                prev_b.push_str(&common);
                prev_a.push_str(&a);
                prev_b.push_str(&b);
                pending = Some((prev_a, prev_b));
                common.clear();
                continue;
            }
            flush(&mut result, (prev_a, prev_b));
        }
        result.push_str(&common);
        common.clear();
        pending = Some((a, b));
    }
    if let Some(pair) = pending {
        flush(&mut result, pair);
    }
    result.push_str(&common);
    Ok(result.into_bytes())
}

fn conflict_diff(
    a: &[u8],
    b: &[u8],
    label_a: &str,
    label_b: &str,
    workdir: &Path,
) -> Result<Vec<u8>> {
    let file_a = workdir.join("a");
    let file_b = workdir.join("b");

    fs::write(&file_a, a)?;
    fs::write(&file_b, b)?;

    let escaped_a = label_a.replace('%', "%%");
    let escaped_b = label_b.replace('%', "%%");
    let format = format!("<<<<<<< {escaped_a}\n%<=======\n%>>>>>>>> {escaped_b}\n");

    let output = Command::new("diff")
        .arg("--minimal")
        .arg("--text")
        .arg(format!("--old-group-format={format}"))
        .arg(format!("--new-group-format={format}"))
        .arg(format!("--changed-group-format={format}"))
        .arg("--unchanged-group-format=%=")
        .arg("--")
        .arg(&file_a)
        .arg(&file_b)
        .output()?;

    match output.status.code() {
        Some(0) | Some(1) => coalesce_conflicts(&output.stdout, label_a, label_b),
        _ => Err(format!("diff failed:\n{}", String::from_utf8_lossy(&output.stderr)).into()),
    }
}

fn git_text(args: &[&str]) -> Result<String> {
    let output = Command::new("git").args(args).output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned().into());
    }
    Ok(String::from_utf8(output.stdout)?
        .trim_end_matches('\n')
        .to_owned())
}

fn sibling(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_os_string();
    name.push(suffix);
    PathBuf::from(name)
}

fn exists(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => Ok(true),
        Ok(_) => Err(format!("Not a regular file: {}", path.display()).into()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

fn validate(content: &[u8], label: &str) -> Result<()> {
    let text = std::str::from_utf8(content)?;
    if !content.is_empty() && !content.ends_with(b"\n") {
        return Err(format!("No terminating newline: {label}").into());
    }
    if text.lines().any(|line| {
        ["<<<<<<<", "|||||||", "=======", ">>>>>>>"]
            .iter()
            .any(|marker| line.starts_with(*marker))
    }) {
        return Err(format!(
            "Unresolved conflict markers in {label}. Replace it with a user-approved, conflict-free version and rerun the same command."
        ).into());
    }
    Ok(())
}

fn create(path: &Path, content: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(content)?;
    file.sync_all()?;
    Ok(())
}

fn compare(a: &[u8], b: &[u8], label_a: &str, label_b: &str) -> Result<Vec<u8>> {
    validate(a, label_a)?;
    validate(b, label_b)?;
    let temp = Command::new("mktemp").arg("-d").output()?;
    if !temp.status.success() {
        return Err(String::from_utf8_lossy(&temp.stderr).into_owned().into());
    }
    let directory = String::from_utf8(temp.stdout)?;
    let workdir = Path::new(directory.trim_end_matches('\n'));
    let result = conflict_diff(a, b, label_a, label_b, workdir);
    fs::remove_dir_all(workdir)?;
    result
}

fn pending(path: &Path) -> Result<()> {
    Err(format!(
        "Review {} and replace it with a user-approved version, then rerun the same command.",
        path.display()
    )
    .into())
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [revision_a, revision_b, source_path, output_path] = args.as_slice() else {
        return Err(
            "Usage: kielenhuolto-kyky-update <revision-a> <revision-b> <source-path> <output-path>"
                .into(),
        );
    };
    let root = PathBuf::from(git_text(&["rev-parse", "--show-toplevel"])?);
    let relative = Path::new(source_path);
    if relative.as_os_str().is_empty()
        || relative
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
    {
        return Err("Source path must be relative to the repository root".into());
    }
    let target = root.join(relative);
    let proposal = PathBuf::from(output_path);
    let parent = proposal
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = fs::canonicalize(parent)?;
    if parent != root.join(".sensitive") && !parent.starts_with(root.join(".sensitive")) {
        return Err("Output must be inside the repository's .sensitive directory".into());
    }
    let proposal = parent.join(proposal.file_name().ok_or("Missing output filename")?);
    let adaptation = sibling(&proposal, ".adaptation");
    let state = sibling(&proposal, ".update-state");
    let receipt = sibling(&proposal, ".update-done");
    let head_id = git_text(&["rev-parse", "--verify", &format!("HEAD:{source_path}")])?;
    let a_id = git_text(&[
        "rev-parse",
        "--verify",
        &format!("{revision_a}:{source_path}"),
    ])?;
    let b_id = git_text(&[
        "rev-parse",
        "--verify",
        &format!("{revision_b}:{source_path}"),
    ])?;
    let identity = format!("{head_id}\n{a_id}\n{b_id}\n{source_path}\n");
    let head = git_blob("HEAD", source_path)?;
    if !exists(&target)? {
        return Err(format!("Missing target: {}", target.display()).into());
    }
    let current = fs::read(&target)?;
    if exists(&receipt)? {
        let done = fs::read_to_string(&receipt)?;
        let (inputs, final_id) = done.rsplit_once('\n').ok_or("Invalid completion receipt")?;
        let current_id = git_text(&[
            "hash-object",
            "--no-filters",
            "--",
            target.to_str().ok_or("Non-UTF-8 target path")?,
        ])?;
        if inputs == identity.trim_end_matches('\n') && final_id == current_id {
            if exists(&state)? {
                if fs::read_to_string(&state)? != identity {
                    return Err("Workflow state does not match completion receipt".into());
                }
                for path in [&proposal, &adaptation, &state] {
                    if exists(path)? {
                        fs::remove_file(path)?;
                    }
                }
            }
            println!("Already completed: {}", target.display());
            return Ok(());
        }
        if exists(&state)? {
            return Err(
                "Completion receipt does not match current resources; inspect before continuing"
                    .into(),
            );
        }
        if current != head {
            return Err("Previous adaptation is not committed; review it before continuing".into());
        }
        fs::remove_file(&receipt)?;
    }
    if current != head {
        return Err(format!(
            "Target differs from HEAD: {}. Preserve or commit your changes before continuing.",
            target.display()
        )
        .into());
    }
    if !exists(&state)? {
        if exists(&proposal)? || exists(&adaptation)? {
            return Err(
                "Output already exists without workflow ownership; move it aside before continuing"
                    .into(),
            );
        }
        create(&state, identity.as_bytes())?;
    } else if fs::read_to_string(&state)? != identity {
        return Err(
            "Workflow inputs changed; restore the original revisions before continuing".into(),
        );
    }
    if !exists(&proposal)? {
        if exists(&adaptation)? {
            return Err(format!("Missing proposal: {}", proposal.display()).into());
        }
        let a = git_blob(revision_a, source_path)?;
        let b = git_blob(revision_b, source_path)?;
        let merged = compare(
            &a,
            &b,
            &format!("{revision_a}:{source_path}"),
            &format!("{revision_b}:{source_path}"),
        )?;
        create(&proposal, &merged)?;
        return pending(&proposal);
    }
    let proposed = fs::read(&proposal)?;
    validate(&proposed, &proposal.display().to_string())?;
    if !exists(&adaptation)? {
        let merged = compare(
            &head,
            &proposed,
            &format!("HEAD:{source_path}"),
            &proposal.display().to_string(),
        )?;
        create(&adaptation, &merged)?;
        return pending(&adaptation);
    }
    let final_content = fs::read(&adaptation)?;
    validate(&final_content, &adaptation.display().to_string())?;
    let final_id = git_text(&[
        "hash-object",
        "--no-filters",
        "--",
        adaptation.to_str().ok_or("Non-UTF-8 adaptation path")?,
    ])?;
    // Keep the receipt until the next workflow; it makes cleanup retryable.
    create(&receipt, format!("{identity}{final_id}").as_bytes())?;
    if let Err(error) = fs::write(&target, &final_content) {
        fs::remove_file(&receipt)?;
        return Err(error.into());
    }
    for path in [&proposal, &adaptation, &state] {
        fs::remove_file(path)?;
    }
    println!("Adaptation written: {} (not committed)", target.display());
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
