# rust-template

A [cargo-generate](https://cargo-generate.github.io/cargo-generate/) template for a single Rust crate, library or
binary, with strict tooling from day one:

- `build.sh` is both the local pre-push gate and the CI entry point: every CI job runs one of its steps.
- Clippy `pedantic` plus selected `restriction`/`nursery` lints, `unsafe_code = "forbid"`, unused dependencies as
  errors, all following Microsoft's [Pragmatic Rust Guidelines](https://microsoft.github.io/rust-guidelines/).
- nextest, llvm-cov branch coverage (Codecov), cargo-deny, MSRV and beta test runs, a bacon watch loop.
- Libraries: Divan benchmarks, run by CodSpeed in CI.
- A `CLAUDE.md` for [Claude Code](https://claude.com/claude-code).

## Use

```sh
cargo install cargo-generate
cargo generate ckmjreynolds/rust-template --name my-crate              # a library
cargo generate ckmjreynolds/rust-template --name my-tool -d kind=bin   # a binary
cd my-crate && ./build.sh
```

`CONTRIBUTING.md` in the generated project lists the toolchains and tools `build.sh` needs. CI expects
`CODECOV_TOKEN` and, for libraries, `CODSPEED_TOKEN` repository secrets; tag `v*` to publish with `CRATES_IO_TOKEN`.

The hooks run `rustc`, `git`, `date`, `cargo` and `curl` (see `hooks/`), so cargo-generate asks before running them;
`--allow-commands` (`-a`) skips the question.

To make it a favorite, and stop being asked for your GitHub user, add to `~/.cargo/cargo-generate.toml`:

```toml
[favorites.rust]
git = "https://github.com/ckmjreynolds/rust-template"

[values]
github_user = "your-github-user"
```

then `cargo generate rust --name my-crate`.

## Variables

Any of them can be given up front with `-d name=value`; the hooks leave those alone.

| Variable           | Source                                                                                     |
|--------------------|--------------------------------------------------------------------------------------------|
| `project-name`     | `--name`, or prompted                                                                      |
| `kind`             | `lib` or `bin`: prompted, default `lib`; `--lib` also answers it (see below)                |
| `description`      | prompted                                                                                   |
| `github_user`      | prompted                                                                                   |
| `category`         | libraries: prompted, default `algorithms`; binaries: `command-line-utilities`              |
| `msrv`             | `hooks/init.rhai`: this machine's stable `rustc`, minor version only (e.g. `1.100`)        |
| `generated`        | `hooks/init.rhai`: today's date, recorded in `CLAUDE.md`                                   |
| `year`             | `hooks/init.rhai`: this year, for `LICENSE-MIT`                                            |
| `copyright_holder` | `hooks/init.rhai`: `git config user.name`, for `LICENSE-MIT`                               |
| `email`            | `hooks/init.rhai`: `git config user.email`, the contact in `SECURITY.md` and `CODE_OF_CONDUCT.md` |

`--bin` does nothing: cargo-generate's built-in `crate_type` is always set and defaults to `bin`, so `--bin` and no
flag look the same. Use `-d kind=bin`.

## How it works

- Files GitHub would act on in this repository (workflows, dependabot, issue forms, `FUNDING.yml`, README,
  community files, licenses) end in `.liquid`, which cargo-generate strips. Without the suffix, GitHub would run the
  generated project's CI against this unrendered template, and show `{{project-name}}` on this repository's pages.
- This README lives in `.github/` and is ignored on generation, as are `LICENSE` and `workflows/template.yml`.
  (Ignore rules apply after the `.liquid` suffix is stripped, so a root `README.md` would take the generated one
  with it.)
- The generated `ci.yml` is wrapped in `{% raw %}` blocks: GitHub's `${{ … }}` is Liquid syntax too.
- `hooks/post.rhai` writes `Cargo.lock` (every `build.sh` step passes `--locked`), downloads the current
  `docs/rust-guidelines.txt` from <https://microsoft.github.io/rust-guidelines/agents/all.txt> (the bundled copy is
  the offline fallback, copied without rendering because it contains `{{`/`{%`), and removes the empty `hooks/`
  directory cargo-generate leaves behind.
- New projects start with proptest failure persistence off (`.cargo/config.toml`, and `proptest-regressions/` in
  `.gitignore`): tests come first, so early failures aren't worth keeping. Remove both once the code settles.
- `.github/workflows/template.yml` generates both variants and runs their full `./build.sh` on every push and weekly.
  To check locally:

  ```sh
  out=$(mktemp -d)
  for k in lib bin; do
    cargo generate -a --silent --path . --destination "$out" --name "smoke-$k" --vcs none \
      -d kind=$k -d description="Smoke test." -d github_user=example
    (cd "$out/smoke-$k" && CI=1 ./build.sh)
  done
  ```

## License

The template is licensed under [MIT-0](../LICENSE): generated projects owe it no attribution. They are
`MIT OR Apache-2.0` themselves. `docs/rust-guidelines.txt` is © Microsoft Corporation, MIT-licensed.
