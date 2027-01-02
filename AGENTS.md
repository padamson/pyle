# pyle

A library of the Leptos components my project landing pages are built
from, entirely: section components (the version switcher, a hero, code
tabs, the roadmap, and the rest) and a page component that frames them, so
a fix lands once for every site. A site supplies content, a theme, an
arrangement, and settings on each component; a section a site needs and
pyle lacks is built here. Each component gets theoria stories and leptotes
tests, and each design term it brings in (hero, palette, chevron) is
defined in its type's rustdoc, in the README's Terms list, and in the
skill's. Sites take pyle through git, pinned to a commit or a release's
tag, and it is not published to crates.io.

The workspace has one crate per job:

- `crates/pyle-core`: what a version is, which one is newest,
  the `versions.json` shape, and the `roadmap.json` shape with the checks
  on it that read no file. No Leptos and no filesystem, so it builds
  for the browser and for the CLI alike. It holds only what the
  components share with a build-time tool: the CLI, or a site's
  `build.rs`.
- `crates/pyle`: the components, each in `src/components/` as
  `<name>.rs` beside its rules (`<name>.css`), its theoria stories
  (`<name>.stories.rs`), and its leptotes tests (`<name>.tests.rs`).
  `tests/browser.rs` holds what a component does with an event or a change
  to its inputs, run in a
  browser by leptotes.
  `gallery.stories.rs` holds what the stories share and gathers them,
  for pyle's gallery and for a site's. `versions.rs` decides what the
  version bar shows, without Leptos, and `theme.rs` holds `Theme` and the
  one stylesheet, all of it in `@layer pyle`.
- `crates/pyle-highlight`: highlights a site's code snippets at build
  time, a site's build-dependency, so syntect never reaches a site's page.
  It wraps each token in a `pyle-token-*` class that pyle's stylesheet
  colors from the theme's `Syntax`. pyle takes it under `stories`, so the
  gallery highlights its stories' code in the browser, as a site's build
  would (a browser test in `gallery.rs` holds the two equal), and as a
  dev-dependency, to test that every class it gives has a rule.
- `crates/pyle-build`: `emit`, which a site's `build.rs` calls to check
  `SITE_VERSION` and `SITE_COMMIT` and pass them to the page, a site's
  build-dependency. It runs git, so it is not in pyle-core. What it prints
  is a plain function of the environment and a folder, which its tests call.
- `crates/pyle-cli`: the `pyle` binary, which copies a build into a
  static site one folder per version and writes `versions.json` and the
  root redirect, and checks a roadmap against the tests it names (`pyle
  roadmap check`, which a test in `tests/cli.rs` runs over pyle's own).
  Two composite actions sit beside the crates for a site's workflow:
  `snapshot/` names the snapshot a run builds from its ref, and `deploy/`
  puts the build on the branch that serves it with this binary. Each is a
  script, which this crate's `tests/snapshot.rs` and `tests/deploy.rs`
  test, and an `action.yml`, which `test.yml`'s `Deploy action` job runs.
  Building the site and its tests stay in each site's workflow.
- `crates/site`: pyle's own landing page, built with Trunk from pyle's
  components and nothing else, its highlighted code from `snippets/`
  through `pyle-highlight` in its `build.rs`, its drawing from `figures/`, its roadmap from
  `roadmap.json`, which `build.rs` checks, its example's code from its own
  `src/main.rs`, which `src/example.rs` cuts, and its walkthrough's code from
  the walk in `crates/pyle-e2e/tests/site.rs`, which `src/walk.rs` cuts at
  each `// Step:` line. `pyle-build` passes it `SITE_VERSION`, the
  snapshot it is (`dev` when unset), and `SITE_COMMIT` (else `HEAD`), the
  commit main's install lines pin. Its `csr`
  feature is on in Trunk's build and off in a plain workspace build, so
  `cargo nextest run` tests pyle with no Leptos runtime turned on.
- `crates/pyle-brand`: `draw`, which writes a brand's mark, favicon, and
  lockups as SVG from a site's `Brand`, `Theme`, and fonts, for the script
  a project keeps its design in.
  `examples/pyle.rs` is pyle's own script, which writes `brand/`.
- `brand/`: the wordmark's stylesheet and font, which `theoria.toml` loads
  into the gallery and `crates/site/index.html` into the page, and the
  files the script draws, whose `.path` files `pyle::PYLE` includes (tests
  fail when any is out of date). The design itself is in `crates/pyle`,
  under `stories`: `gate.rs` draws the mark from settings, its `MARK` holds
  the ones chosen, and `gate.stories.rs` puts them on sliders. `Brand`
  takes only finished path data, so a design setting never goes in it. `brand/README.md` has the steps.
- `tools/gallery`: the theoria CLI, built in the workspace so it comes
  from the theoria commit `Cargo.lock` holds for the stories. `cargo
  theoria` (an alias in `.cargo/config.toml`) runs it.

`crates/pyle-e2e` sits outside the workspace with its own `Cargo.lock`:
the browser tests, which drive Chromium with playwright-rs. `site.rs`
deploys the site's snapshots with pyle-cli and tests them, and its walk
through main's page and v0.1.0's leaves receipts (a screenshot per step,
a trace, a HAR, the accessibility tree) in each build's `receipts/`,
until `scripts/site.sh` builds it again, for the page's walkthrough and
callout to show, `ship.rs` (behind the `ship` feature) tests the one build
`.github/workflows/pages.yml` is about to deploy, `layers.rs`
tests the cascade between a site's stylesheet and pyle's on static pages
(two of them built by Tailwind and committed under `tests/fixtures/`), and
`gallery.rs` checks that every story renders with pyle's styles, that
the code the gallery highlights is what a site's build would hand over
(against pyle's `code_block.sample.html`, which a test in
`code_block.stories.rs` holds to `pyle-highlight` on every OS, so both
come from the workspace's lock), that
the version bar's stories stub its navigation (they say where a visitor
would land and stay in the gallery), that a step panel's
Next keeps the keyboard's focus on the last step, and, for each playground whose edit
must leave the rest of its story as it was (the theme, the icon, the
code tab or the step picked), what
the edit redraws. Every other playground draws its component again on
each edit and needs no browser test. Its leptotes tests hold which
control feeds which input, and theoria's control sweep
(`every_control_redraws_its_story`, in `gallery.stories.rs`) checks that
an edit to each control, a group's fields and a list's items with
them, reaches the stage, which a leptotes
test, rendering once, cannot see. The sweep catches words passed as
children with no closure around them: Leptos calls a component's
children, and a slot's (the card's foot), in its untracked body, so a
playground passes them as `{move || words.get()}`. It checks that the stage was drawn again, not
what it drew, so a signal read once tracked and once untracked passes
it.

## Development

```bash
cargo build              # build
cargo nextest run        # run tests
cargo test --doc --workspace --all-features  # doc tests, with the ones behind `stories`
cargo clippy             # lint
cargo fmt                # format
cargo deny --workspace check bans licenses sources  # licenses, bans, sources
prek run cargo-deny-e2e --all-files  # the same for crates/pyle-e2e, outside the workspace
prek run cargo-lockpatrol --all-files  # advisories in every tracked Cargo.lock (ignore list: deny.toml)
cargo vet                # supply chain review
cargo theoria serve      # the component gallery, http://localhost:8081
cargo run -p pyle-brand --example pyle  # draw pyle's brand's files from its settings
(cd crates/site && trunk serve)  # pyle's landing page, http://localhost:8080
```

The browser tests need the built gallery, the built site, and Chromium:

```bash
cargo run --manifest-path crates/pyle-e2e/Cargo.toml --example install-browsers  # once
cargo theoria build
./scripts/site.sh        # target/site/dev, v0.1.0, and v0.2.0
cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all
```

The site tests compare the page's pinned commit with `HEAD`, so run
`scripts/site.sh` again after a commit. The build the Pages workflow deploys
has tests of its own, which need the receipts the run above leaves:

```bash
./scripts/site.sh ship dev  # target/site/ship/dev; a version for a release's
cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all --features ship -E 'binary(ship)'
```

The tests of what a component does with an event need Chrome and Firefox
installed, and run from a plain terminal:

```bash
./scripts/browser-tests.sh -p pyle
```

## Claude Code sandbox

The sandbox is on for every repo, set by the machine's managed settings,
and a session never writes outside its own working tree. The managed file
alone says which commands run outside the sandbox (`git fetch`, `git push`,
and the `gh` commands that read, among a few others).

The browser tests run inside it. Chromium registers a Mach port at launch
that the sandbox refuses, unless it runs as one process, so a session sets
`PYLE_E2E_SINGLE_PROCESS`:

```bash
PYLE_E2E_SINGLE_PROCESS=1 cargo nextest run --manifest-path crates/pyle-e2e/Cargo.toml --config-file .config/nextest.toml --run-ignored all -j 8
```

CI leaves it unset. Chromium does not support that mode for real use, so
CI's run is the one that counts.

## Pre-commit hooks

```bash
cargo install prek
prek install --overwrite   # --overwrite replaces any legacy pre-commit hook
```

Hooks mirror CI checks: fmt, clippy, check, nextest, doctest, deny, vet,
and, from `padamson/rust-ci-workflows`, the sibling-requirement check
(`sibling-reqs`, which needs `jq`) and the skill version guard
(`skill-version-bumped`).

Before a session's first commit in a clone, it checks that
`.git/hooks/pre-commit` exists and that its second line reads
`# File generated by prek`. If either fails, the session stops and asks
the user to run `prek install --overwrite` from a plain terminal: the
install writes `.git/hooks`, which the sandbox protects. A commit made
without the hook goes in unchecked and nothing reports it, so a session
never says hooks ran on a commit it has not checked this way.

## Manual checks

What a session cannot check and the person reviewing the work can. A
hand-off before a commit names each one that applies, as its command and
what a pass looks like; CI is the backstop, not the plan.

**From a plain terminal** (the sandbox blocks these):

- The pre-commit hook, once per clone: `prek install --overwrite`. A pass
  is `.git/hooks/pre-commit` with `# File generated by prek` as its second
  line.
- A new consumed skill: `npx skills add <owner>/<repo>` (Agent skills,
  below). A pass is one entry per skill in `ls -l .claude/skills/`.
- `./scripts/browser-tests.sh -p pyle`, for a change to
  `crates/pyle/tests/browser.rs` or to how a component handles an event.
  A pass is `test result: ok` twice, for Chrome and then Firefox. The
  sandbox refuses both browsers what they need to start.
- A new public API's rustdoc: `cargo doc --open`, since `open` is blocked
  in the sandbox.
- The GitHub settings, until the release ceremony deletes the script:
  `./scripts/github-settings.sh` (`--apply` to set what is off), after
  setup and after any change to the required checks or release tags
  (SETUP.md, "GitHub settings", lists what it sets). A pass is exit 0
  with only `ok` and `manual` lines. A session never runs it: these are admin
  changes, and its `gh` calls fail in the sandbox on purpose.
- The gallery, for a new or restyled component: `cargo theoria serve`, then
  each of its stories at http://localhost:8081. A session can start the
  server but cannot look at the page.
- pyle's landing page, for a change to it or to a component on it:
  `(cd crates/site && trunk serve)`, then http://localhost:8080. A pass
  is the page as you meant it, in light and in dark. The walkthrough's
  pictures and the receipts are missing there: the walk leaves them only in
  `scripts/site.sh`'s builds.
- The Tailwind fixtures, when the sites move to a new Tailwind release:
  change the version in `scripts/tailwind-fixtures.sh` and run it. It
  runs the Tailwind CLI Trunk downloaded for a site (or `TAILWINDCSS`),
  which a session may not reach. A pass is both `tailwind-*.css` under
  `crates/pyle-e2e/tests/fixtures/` opening with the new version's banner.

**Not from a session at all**, changed on github.com: creating the merge
App, installing it on the repo and generating its key, and Dependabot
malware alerts.

**By eye:**

- Prose a reader will act on: the CHANGELOG entry, README, the setup
  checklist while there is one, and the shipped skill under `skills/`.
  The skill version guard checks the bump, not that the prose is still
  true.
- A workflow change: the first run of the changed job on GitHub, since
  nothing local runs it. A job that only fires on a tag, a schedule or a
  Dependabot PR waits for that event, or a `workflow_dispatch` where it
  has one.

## Agent skills

`skills/pyle/` is the skill this crate will ship to consumers. It stays
hidden from installers (`metadata.internal: true`) until the first
component's API settles. Edits to it must bump `metadata.version` in its
`SKILL.md`; the pre-commit hook and the `Skill version guard` CI job both
enforce that.

Skills of tools this crate depends on are managed installs, not vendored:
`skills-lock.json` (tracked) records each source and a content hash, and
`npx skills add <owner>/<repo>` fetches the content into `.agents/` and
links it from `.claude/skills/`. Both paths are gitignored, so run the
installs once after cloning, from a plain terminal (the sandbox denies
writes under `.claude/skills/`). Verify with `ls -l .claude/skills/`: one
entry per installed skill. Refresh with `npx skills update -p`: without
`-p` it prompts for a scope and defaults to Global. The refresh runs fine
inside the sandbox, since the real files live under `.agents/`; only
`add`, which creates the `.claude/skills/` symlink, needs a plain
terminal. Confirm by reading `metadata.version` out of the installed
`SKILL.md`.

## Mutation testing

```bash
./scripts/mutants.sh                 # diff HEAD~1..HEAD (default)
./scripts/mutants.sh main            # diff main..HEAD
./scripts/mutants.sh --working       # diff uncommitted edits against HEAD
./scripts/mutants.sh -- --jobs 4     # pass extra cargo-mutants args
```

`scripts/mutants.sh` wraps `cargo mutants --in-diff`, scoping mutation
testing to just the lines a commit touched. A full-codebase run grows
linearly with codebase size and routinely takes hours; `--in-diff`
keeps the loop fast enough to use while the test is still warm. Use
`--working` to gate edits before committing them (new files need
`git add -N <file>` first to show up in the diff). Don't reach for
`cargo mutants -f <file>` as the fast path: with `examine_globs` set it
ignores the filter and sweeps everything in scope.

Run one mutation job at a time; every run writes `mutants.out/`. A
stray run is stopped with `pkill -f cargo-mutants` (hyphen; the binary
is `cargo-mutants`).

CI runs the per-diff variant on every push and PR, and the full-codebase
sweep only on `workflow_dispatch` — use it for occasional audits or big
refactors, never on a schedule. Both come from `security.yml`'s
`mutation` job, which calls `mutation.yml` in `padamson/rust-ci-workflows`.
The CI diff job computes its own diff and runs `cargo mutants --in-diff`
directly, not this script.

Scope the baseline with `.cargo/mutants.toml`, which ships live (a
`.mutants.toml` at the repo root is ignored silently); `--in-diff`
narrows from there.

## Tests

A test is a claim about behavior, named as the claim, one claim per
test, asserting the value (`assert_eq!` on an enum, `matches!` on the
error variant and what it names) rather than prose. The crates show the
shapes: a decision returned as a value (`pyle::notice`), an error that
carries the offending input (`pyle_cli::Error`), a `TempDir` fixture
(`crates/pyle-cli/tests/cli.rs`), and `#[ignore = "reason; run with ..."]`
as the gate for anything a fresh clone may lack (every test in
`crates/pyle-e2e`). Never `return` from a test because a precondition is
missing.

A component's claims go to the cheapest test that can hold them. What
the component decides is a plain function with unit tests
(`versions.rs`). What its first render holds is a leptotes test
(`<name>.tests.rs`), and what a story helper or a playground draws first
is one in a `tests` module of its `.stories.rs` (the stories compile in
every test build, with theoria as a dev-dependency). Whether an edit to
a playground's control reaches its stage is theoria's control sweep, one
native test over every story (`every_control_redraws_its_story`), with
two limits. A control read in a keyed `<For>`'s children counts as
reached although the browser keeps the rows, so it needs a
`crates/pyle-e2e` test. A control that feeds only a `prop:` or `bind:`
attribute or an `Effect` never reaches the HTML, so it goes in the
test's expected list with a comment saying why. What
one component does with a click, a key press, typed text, or a change to
its inputs is a leptotes
browser test (`crates/pyle/tests/browser.rs`). What only the whole page
decides (the cascade, a fetch, a navigation, focus, visibility) is a test in `crates/pyle-e2e`: against pyle's own site when a
real deploy shows it, against a static page for the cascade, and against
a story for what the gallery itself does and for a step panel's focus. Every design decision about the components gets
its test here, not in a site. A test that only restates a CSS value is
not one: test what the browser decides (the cascade, wrapping, alignment,
hover), and judge sizes and spacing in the gallery. A site's theme is the
site's decision, so no story here copies one: the gallery shows the
default theme and the theme playground, and a site shows the components
under its own theme with `pyle::stories_for`.

`.config/nextest.toml` bounds every test with a slow-timeout; the hook
runs the default profile (no retries) and CI runs `--profile ci` (one
retry, reported FLAKY). nextest does not run doctests, so `cargo test
--doc` is its own step, and the workspace keeps at least one doctest so
that step is not a no-op (`pyle-core` has one at the top of its
`lib.rs`).

## Releases

pyle releases in git and not on crates.io (`publish = false`): a `vX.Y.Z`
tag, and a GitHub Release whose notes are the CHANGELOG's section for that
version. A site pins a commit SHA or a release's tag. There are no
releases yet. `v0.1.0`, the first, waits for pyle to take theoria and
leptotes from crates.io, since `pyle::stories_for` returns a theoria type.

To release X.Y.Z:

1. Set the version in the root `Cargo.toml` (every crate inherits it), and
   bring both lockfiles along, since CI builds with `--locked`:
   `cargo update --workspace && cargo update --workspace --manifest-path
   crates/pyle-e2e/Cargo.toml`.
2. In `CHANGELOG.md`, rename `## [Unreleased]` to `## [X.Y.Z] - YYYY-MM-DD`
   under a fresh `## [Unreleased]`, and update the links at the bottom.
3. Commit, push, and wait for `main`'s CI.
4. Tag that commit and push the tag:
   `git tag vX.Y.Z && git push origin vX.Y.Z`. The repo's releases are
   immutable, so once the release exists its tag can't move.

`release.yml` runs on the tag. It fails at once if the tag is not pyle's
version, the version has a suffix (`0.2.0-rc.1`), or the CHANGELOG has no
notes for it, then runs all of `test.yml`
and the supply-chain checks, creates the release, and then calls
`pages.yml`, which deploys pyle's page as `v<version>/` on `gh-pages`. A
deploy that fails is run again with `gh workflow run pages.yml --ref
vX.Y.Z`. A push to `main` deploys `dev/`, but only once `gh-pages` exists,
so the first release is what puts the page online. After that one, once:
run `gh workflow run pages.yml --ref main` for `dev/`, and turn Pages on
(**Settings > Pages > Deploy from a branch**, `gh-pages`, `/ (root)`).

Publishing any part of pyle to crates.io (the version switcher is the
likely one) is a separate decision. It starts by removing `publish =
false`, and rust-project-template's `release.yml` has the jobs for it.
