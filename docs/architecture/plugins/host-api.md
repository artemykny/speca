# Host API

## Host methods

[`HostRef`](guest-api.md#view-and-entity-snapshot) uses the guest’s [`Call` and `Value` types](guest-api.md#operation-request-and-output) for `invoke`.

```rust
impl HostRef {
    /// Check the caller's permissions, run the operation on the target entity,
    /// and validate proposed changes before accepting them.
    fn invoke(&self, call: Call) -> Result<Value>;
}

/// How Speca connects one standard stream when launching the process.
struct StreamConfig;

struct Command {
    executable: PathBuf,
    arguments: Vec<OsString>,
    working_directory: PathBuf,
    environment: Map<OsString, OsString>,
    stdin: StreamConfig,
    stdout: StreamConfig,
    stderr: StreamConfig,
}

/// A handle to a process started by the plugin.
struct Process;

impl HostRef {
    /// Check permission to run the executable and validate the working
    /// directory and environment before starting the process.
    fn spawn(&self, command: Command) -> Result<Process>;
}

/// A handle to the branch's worktree.
struct WorktreeRef;

/// A handle to a temporary directory for the plugin.
struct TempDirRef;

impl HostRef {
    /// Return an error if the branch has no worktree.
    fn worktree(&self) -> Result<WorktreeRef>;

    /// Create a temporary directory outside the repository and its worktrees.
    fn temp_dir(&self) -> Result<TempDirRef>;
}
```

## Process handle methods

```rust
/// The plugin can use the configured streams while the process runs.
/// Each read returns up to `max_bytes` bytes or `None` at end of stream.
impl Process {
    /// Write to standard input and return the number of bytes written.
    async fn stdin_write(&self, bytes: &[u8]) -> Result<usize>;

    /// Close standard input to signal the end of input.
    async fn stdin_close(&self);

    /// Read from standard output.
    async fn stdout_read(&self, max_bytes: usize) -> Result<Option<Vec<u8>>>;

    /// Read from standard error.
    async fn stderr_read(&self, max_bytes: usize) -> Result<Option<Vec<u8>>>;

    /// Wait for the process to exit and return its status.
    async fn wait(&self) -> ExitStatus;

    /// Stop the process.
    fn terminate(&self);
}
```

## Filesystem methods

```rust
enum EntryKind {
    File,
    Directory,
}

struct FileInfo {
    kind: EntryKind,
    modified: SystemTime,
    /// `None` for directories.
    size_bytes: Option<u64>,
}

struct DirEntry {
    name: OsString,
    kind: EntryKind,
}

struct FileTree {
    entry: DirEntry,
    children: Vec<FileTree>,
}

/// Both `WorktreeRef` and `TempDirRef` implement `Directory`.
/// Speca resolves each path relative to the root and checks the caller's
/// permissions for that path.
trait Directory {
    /// Return the path to the top-level directory.
    fn root(&self) -> PathBuf;

    /// Inspect a file or directory.
    fn stat(&self, path: &Path) -> Result<FileInfo>;

    /// Read the saved bytes from disk.
    fn read_file(&self, path: &Path) -> Result<Vec<u8>>;

    /// Create a file or replace its contents on disk.
    fn save_file(&self, path: &Path, bytes: &[u8]) -> Result<()>;

    /// List only the directory's immediate entries.
    fn read_dir(&self, path: &Path) -> Result<Vec<DirEntry>>;

    /// Search recursively for file names matching a pattern such as `*_test.go`.
    fn find_files(&self, path: &Path, pattern: &str) -> Result<Vec<PathBuf>>;

    /// Return the full hierarchy of files and directories under the path.
    fn tree(&self, path: &Path) -> Result<FileTree>;

    /// Create a directory at the given path.
    fn create_dir(&self, path: &Path) -> Result<()>;

    /// Copy a file to a new path.
    fn copy_file(&self, source: &Path, destination: &Path) -> Result<()>;

    /// Move or rename a file or directory.
    fn r#move(&self, source: &Path, destination: &Path) -> Result<()>;

    /// Remove a file or directory.
    fn delete(&self, path: &Path) -> Result<()>;
}
```
