// Runs in the generated project.

// build.sh passes `--locked` everywhere, which fails without a Cargo.lock.
system::command("cargo", ["generate-lockfile", "--quiet"]);

// Fetch the current Pragmatic Rust Guidelines. Offline, the copy bundled with the template stays.
const GUIDELINES_URL = "https://microsoft.github.io/rust-guidelines/agents/all.txt";
try {
    system::command("curl", ["-fsSL", "--max-time", "20", "-o", "docs/rust-guidelines.txt.new", GUIDELINES_URL]);
    file::rename("docs/rust-guidelines.txt.new", "docs/rust-guidelines.txt");
} catch {
    print("Could not download the Rust guidelines; keeping the copy bundled with the template.");
    if file::exists("docs/rust-guidelines.txt.new") {
        file::delete("docs/rust-guidelines.txt.new");
    }
}

// cargo-generate deletes the hook scripts but leaves their (then empty) directory behind.
file::delete("hooks");
