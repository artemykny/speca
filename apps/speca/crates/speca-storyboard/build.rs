use std::{
    env, fs,
    path::Path,
    process::{Command, Stdio},
};

const WORKSPACE: &str = "../..";
const CATALOG_SRC: &str = "crates/speca-storyboard/src";
const APP_SRC: &str = "crates/app/src";
const FIXTURES_SRC: &str = "crates/storyboard/fixtures/src";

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
    // git archive rejects named paths that are missing in earlier commits.
    let optional = git(&[
        "ls-tree",
        "-d",
        "--name-only",
        &commit,
        "--",
        APP_SRC,
        FIXTURES_SRC,
        CATALOG_SRC,
    ])?;
    let legacy = !optional.lines().any(|path| path == CATALOG_SRC);
    let old_sources = [
        "crates/storyboard/src/catalog.rs",
        "crates/storyboard/src/stage.rs",
        "crates/storyboard/src/stories",
    ];
    let mut archive = Command::new("git")
        .current_dir(WORKSPACE)
        .args([
            "archive",
            "--format=tar",
            "--prefix=head/",
            &commit,
            "crates/components/assets",
            "crates/components/src",
        ])
        .args(if legacy { old_sources.as_slice() } else { &[] })
        .args(optional.lines())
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
        // Source archives can still open the working catalog without a Git comparison.
        Path::new(WORKSPACE).canonicalize().unwrap()
    };
    // Older revisions defined the views and screens in the storyboard itself.
    for (name, src) in [("app", APP_SRC), ("fixtures", FIXTURES_SRC)] {
        println!("cargo::rustc-check-cfg=cfg(storyboard_{name})");
        let lib = root.join(src).join("lib.rs");
        if lib.is_file() {
            println!("cargo::rustc-cfg=storyboard_{name}");
            println!(
                "cargo::rustc-env=STORYBOARD_{}={}",
                name.to_uppercase(),
                lib.display()
            );
        }
    }
    println!(
        "cargo::rustc-env=STORYBOARD_COMPONENTS={}/crates/components/src",
        root.display()
    );
    println!("cargo::rustc-check-cfg=cfg(storyboard_legacy)");
    let src = if root.join(CATALOG_SRC).is_dir() {
        CATALOG_SRC
    } else {
        println!("cargo::rustc-cfg=storyboard_legacy");
        "crates/storyboard/src"
    };
    println!(
        "cargo::rustc-env=STORYBOARD_SRC={}",
        root.join(src).display()
    );
}
