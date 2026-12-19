use std::{
    env, fs,
    path::Path,
    process::{Command, Stdio},
};

const WORKSPACE: &str = "../../..";

fn git(args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .current_dir(WORKSPACE)
        .args(args)
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn export(out: &Path) -> Option<String> {
    // HEAD moves on checkout. On commit only its branch ref may change.
    let branch = git(&["symbolic-ref", "-q", "HEAD"]);
    for name in ["HEAD", "packed-refs"].into_iter().chain(branch.as_deref()) {
        let path = git(&["rev-parse", "--path-format=absolute", "--git-path", name])?;
        let path = Path::new(&path);
        if name != "packed-refs" || path.exists() {
            // A packed branch gets its first loose ref on the next commit.
            let watch = path.ancestors().find(|p| p.exists())?;
            println!("cargo::rerun-if-changed={}", watch.display());
        }
    }

    let commit = git(&["rev-parse", "--verify", "HEAD"])?;
    let source = out.join("head");
    if source.is_dir() {
        fs::remove_dir_all(&source).ok()?;
    }
    let mut archive = Command::new("git")
        .current_dir(WORKSPACE)
        .args([
            "archive",
            "--format=tar",
            "--prefix=head/",
            &commit,
            "crates/components/assets",
            "crates/components/src",
            "crates/components/src/lib.rs",
            "crates/storyboard/src/catalog.rs",
            "crates/storyboard/src/stage.rs",
            "crates/storyboard/src/stories/mod.rs",
            "crates/storyboard/src/stories",
        ])
        .stdout(Stdio::piped())
        .spawn()
        .ok()?;
    let extracted = Command::new("tar")
        .current_dir(out)
        .args(["-xmf", "-"])
        .stdin(archive.stdout.take()?)
        .status();
    (archive.wait().ok()?.success() && extracted.ok()?.success()).then_some(commit)
}

fn main() {
    println!("cargo::rerun-if-env-changed=GIT_CEILING_DIRECTORIES");
    let out = env::var_os("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let root = if let Some(commit) = export(out) {
        println!("cargo::rustc-env=STORYBOARD_COMMIT={commit}");
        out.join("head")
    } else {
        // Keep source archives buildable. Gallery::new disables Before without a commit.
        Path::new(WORKSPACE).canonicalize().unwrap()
    };
    println!(
        "cargo::rustc-env=STORYBOARD_COMPONENTS={}/crates/components/src",
        root.display()
    );
    println!(
        "cargo::rustc-env=STORYBOARD_SRC={}/crates/storyboard/src",
        root.display()
    );
}
