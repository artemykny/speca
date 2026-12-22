use super::{Plan, Question, Section, SuggestedAnswer, edit};

// A proposed first release, inspired by itfightclub/rpmguard's docs/PLAN.md.
pub(crate) const RPMGUARD: Plan = Plan {
    name: "rpmguard v0.1",
    summary: "Check that every RPM in a repository exists and has the advertised size. A mirror operator should be able to run the check without downloading the packages.",
    sections: &[
        Section {
            title: "Separate a missing RPM from a timeout",
            narration: "A 404 tells us the mirror advertised a package it can’t serve. A timeout leaves the answer open. Give each outcome its own exit code so a publishing job knows when to stop and when to retry.",
            questions: &[],
            files: &[edit("docs/usage.md", 18, r#" ## Exit codes
-0   All packages exist.
-1   The check failed.
+0   No problems found.
+1   A package is missing or has the wrong size.
+2   The check could not start.
+3   Some checks were inconclusive."#)],
        },
        Section {
            title: "Keep the evidence with each result",
            narration: "The checker currently returns a boolean. Once `Exists` is false, the reporter has to guess whether the server returned a 404 or never answered. Give each outcome a name and carry both sizes through to the report.

**One awkward case** is a successful response without `Content-Length`. The package exists, but we have no measurement. Record `SizeUnknown` and print a note. A missing header must never look like a zero-byte package.",
            questions: &[Question {
                id: "report-scope",
                topic: "Report scope",
                text: "Which RPMs should the report include?",
                choices: &[
                    SuggestedAnswer {
                        title: "All RPMs",
                        text: "List every package with its status and both sizes so operators can audit the whole mirror.",
                    },
                    SuggestedAnswer {
                        title: "Only packages with issues",
                        text: "List missing RPMs, size mismatches and inconclusive checks. Count successful checks in the summary.",
                    },
                ],
            }],
            files: &[edit("internal/check/checker.go", 5, r#"+type Status string
+
+const (
+    OK           Status = "ok"
+    Missing      Status = "missing"
+    SizeMismatch Status = "size_mismatch"
+    SizeUnknown  Status = "size_unknown"
+    Error        Status = "error"
+)
+
 type Result struct {
-    Path   string
-    Exists bool
-    Size   int64
-    Err    error
+    Path     string
+    Status   Status
+    Expected int64
+    Size     int64
+    Err      error
 }"#)],
        },
        Section {
            title: "Read a package at a time",
            narration: "A repository can list hundreds of thousands of packages. The first check can start as soon as the parser reaches the end of one `<package>` element. There is no reason to keep the rest of the catalog in memory.

Use the existing visitor callback. A bounded worker queue can slow the parser down by holding that callback until a slot opens. If a reader cancels, the visitor returns the error and the parser stops before the next package.

- Read the location from `href` and the byte count from `size package`. The installed size measures something else.
- Treat a missing size as malformed metadata. A pointer preserves the difference between zero and a missing attribute.
- Ignore unrelated elements so additional repository metadata can pass through the same reader.",
            questions: &[],
            files: &[edit("internal/repo/primary.go", 10, r#" func ReadPackages(r io.Reader, visit func(Package) error) error {
     decoder := xml.NewDecoder(r)
     for {
-        _, err := decoder.Token()
+        token, err := decoder.Token()
         if err == io.EOF {
             return nil
         }
         if err != nil {
             return err
         }
+        start, ok := token.(xml.StartElement)
+        if !ok || start.Name.Local != "package" {
+            continue
+        }
+        var entry struct {
+            Location struct {
+                Href string `xml:"href,attr"`
+            } `xml:"location"`
+            Size struct {
+                Bytes *int64 `xml:"package,attr"`
+            } `xml:"size"`
+        }
+        if err := decoder.DecodeElement(&entry, &start); err != nil {
+            return err
+        }
+        if entry.Location.Href == "" || entry.Size.Bytes == nil {
+            return errors.New("incomplete package metadata")
+        }
+        pkg := Package{Path: entry.Location.Href, Size: *entry.Size.Bytes}
+        if err := visit(pkg); err != nil {
+            return err
+        }
     }
 }"#)],
        },
        Section {
            title: "Use the same size rule everywhere",
            narration: "We can ask a local filesystem for a file’s size and a remote server for its headers. Once the number comes back, the decision is identical. Put the comparison in one place so the two checks cannot drift apart.

Give the caller a complete result even when the file is absent. This lets the reporter show how many bytes the repository promised for a missing package.",
            questions: &[],
            files: &[
                edit("internal/check/size.go", 1, r#"+package check
+
+func measured(path string, expected, size int64) Result {
+    status := OK
+    switch {
+    case size < 0:
+        status = SizeUnknown
+    case expected != size:
+        status = SizeMismatch
+    }
+    return Result{
+        Path: path, Status: status,
+        Expected: expected, Size: size,
+    }
+}"#),
                edit("internal/check/local.go", 17, r#"-    return Result{}
+    info, err := c.Root.Stat(path)
+    if errors.Is(err, fs.ErrNotExist) {
+        return Result{Path: path, Expected: expected, Status: Missing}
+    }
+    if err != nil {
+        return Result{Path: path, Status: Error, Expected: expected, Err: err}
+    }
+    return measured(path, expected, info.Size())
 }"#),
            ],
        },
        Section {
            title: "Stop at the response headers",
            narration: "For remote repositories, request `HEAD` once per package. A fallback to `GET` could turn a quick check into a download of the entire mirror when a server rejects `HEAD`.

There are three paths through the response.

- **200** gives us the headers. Pass the reported length to the same comparison used for local files.
- **404 or 410** tells us the package is missing.
- **Any other response** stays inconclusive. Include the server’s status so an operator can distinguish access problems from an unavailable mirror.

Keep the HTTP client on the checker. The tests can then point it at a local server with a short timeout and exercise the real request path.",
            questions: &[],
            files: &[edit("internal/check/http.go", 19, r#" func (c HTTPChecker) Check(ctx context.Context, path string, expected int64) Result {
-    return Result{}
+    result := Result{Path: path, Expected: expected, Status: Error}
+    target := c.Base.JoinPath(path).String()
+    req, err := http.NewRequestWithContext(ctx, http.MethodHead, target, nil)
+    if err != nil {
+        result.Err = err
+        return result
+    }
+    resp, err := c.Client.Do(req)
+    if err != nil {
+        result.Err = err
+        return result
+    }
+    defer resp.Body.Close()
+
+    switch resp.StatusCode {
+    case http.StatusOK:
+        return measured(path, expected, resp.ContentLength)
+    case http.StatusNotFound, http.StatusGone:
+        result.Status = Missing
+    default:
+        result.Err = errors.New(resp.Status)
+    }
+    return result
 }"#)],
        },
        Section {
            title: "Give definite failures priority",
            narration: "Workers finish out of order. Suppose a mirror has one missing package and one slow package. If the last result determined the exit code, the same repository could return 1 on Monday and 3 on Tuesday.

Accumulate counts as checks complete. Once a missing file or size mismatch has been observed, an inconclusive result cannot hide it. Startup failures still return 2 before the worker pool starts.",
            questions: &[],
            files: &[edit("internal/report/summary.go", 11, r#" func (s Summary) ExitCode() int {
-    if s.Failed > 0 {
+    if s.Missing+s.SizeMismatch > 0 {
         return 1
     }
+    if s.Errors > 0 {
+        return 3
+    }
     return 0
 }"#)],
        },
        Section {
            title: "Prove it on a small mirror",
            narration: "Use the local repository fixture to serve three packages. Leave one intact, remove one and have the third return a temporary error. The test should catch a regression even if the worker that finds the missing package finishes first.

Run the fixture with one worker and again with eight. Both runs must report the same counts, exit with 1 and leave the package body counter at zero. Fetching the repository metadata still requires ordinary reads.",
            questions: &[],
            files: &[edit("cmd/rpmguard/main_test.go", 52, r#"+func TestPartialMirror(t *testing.T) {
+    mirror := testrepo.New(t)
+    mirror.Package("a.rpm", 1024)
+    mirror.Package("b.rpm", 2048).Respond(404)
+    mirror.Package("c.rpm", 4096).Respond(503)
+    for _, workers := range []string{"1", "8"} {
+        args := []string{"-repo", mirror.URL, "-concurrency", workers}
+        var out bytes.Buffer
+        code := run(t.Context(), args, &out, io.Discard)
+        if code != 1 {
+            t.Fatalf("exit %d, want 1", code)
+        }
+        if !strings.Contains(out.String(), "1 missing, 1 error") {
+            t.Fatal(out.String())
+        }
+    }
+    if mirror.PackageDownloads() != 0 {
+        t.Fatal("downloaded a package body")
+    }
+}"#)],
        },
    ],
};
