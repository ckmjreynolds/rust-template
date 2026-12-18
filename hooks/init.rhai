// Runs before the prompts. A variable set here is not prompted for; pass `--define name=value` to override.

// Command output with the trailing newline removed (Rhai's `trim` works in place).
fn output(cmd, args) {
    let s = system::command(cmd, args);
    s.trim();
    s
}

// `--lib` is the one crate_type flag that can be told apart from the default, so it answers the `kind` prompt.
if variable::get("crate_type") == "lib" && !variable::is_set("kind") {
    variable::set("kind", "lib");
}

// MSRV: this machine's stable toolchain, minor version only ("rustc 1.100.1 (…)" -> "1.100").
if !variable::is_set("msrv") {
    let ver = output("rustc", ["+stable", "--version"]).split(" ")[1].split(".");
    variable::set("msrv", ver[0] + "." + ver[1]);
}

// Generation date, recorded in CLAUDE.md so drift from the template can be judged.
if !variable::is_set("generated") {
    variable::set("generated", output("date", ["+%Y-%m-%d"]));
}

// Copyright year for the license files.
if !variable::is_set("year") {
    variable::set("year", output("date", ["+%Y"]));
}

// Copyright holder and security contact, from git.
if !variable::is_set("copyright_holder") {
    variable::set("copyright_holder", output("git", ["config", "user.name"]));
}
if !variable::is_set("email") {
    variable::set("email", output("git", ["config", "user.email"]));
}
