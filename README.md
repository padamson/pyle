<h1>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="brand/lockup-dark.svg" />
    <img src="brand/lockup-light.svg" alt="pyle" height="72" />
  </picture>
</h1>

**Landing pages from Leptos components.** pyle holds the components my
project landing pages are built from, so a fix lands once for every site.
A site's landing page is made of pyle components and nothing else, and so
is pyle's own ([`crates/site`](crates/site/src/main.rs)).

pyle has no release yet and is not on crates.io: a site takes it from git,
pinned to a commit ([Installation](#installation)). To build a page of your
own, begin at [Starting a site](#starting-a-site).

## What you get

- **A switcher for every version.** Each release is a folder of its own,
  and a bar at the top of the page lists every one
  ([Using the version switcher](#using-the-version-switcher)). The `pyle`
  binary, or the GitHub Action that runs it, deploys them
  ([Deploying a versioned site](#deploying-a-versioned-site)).
- **One theme, every section.** A theme is the site's palettes, a corner
  radius, and a font. pyle's rules sit in one cascade layer, so a site's own
  stylesheet can outrank them ([Choosing a theme](#choosing-a-theme)).
- **Code highlighted in the build.** `pyle-highlight` colors a site's
  snippets in its `build.rs`, so the page ships no highlighter
  ([Highlighting code](#highlighting-code)).
- **A roadmap that names its tests.** Each ticked criterion names the test
  that proves it, and a check fails when that test is missing
  ([Showing the roadmap](#showing-the-roadmap)).
- **Your theme in a gallery.** A site can have a gallery, built with
  [theoria](https://github.com/padamson/theoria), that shows every
  component under its own theme and brand. A new site adds pyle's
  playgrounds to it, to design them in
  ([A theme and a brand](#2-a-theme-and-a-brand)).
- **A brand shaped by hand.** Write a function that draws your mark and a
  story that puts its settings on sliders. Then a short script of yours
  calls `pyle-brand`, which draws the favicon and the lockups as SVG
  ([Designing a brand](#designing-a-brand)).

## Why one library

The sites that use pyle each started as a copy of another, and the copies
drifted: the version switcher's fix for sending a visitor back to an older
release had to land three times. Now each section is a component here: the
version switcher, the hero, install lines, code blocks and tabs, cards,
figures, walkthroughs, callouts, the roadmap, and the footer. A page
component frames them. A site supplies its content, its `Theme`, and the
order of its sections. When a site needs a section pyle does not have, the
section is built in pyle, even if only one site uses it.

Sites still look different. Each picks its own sections and their order,
its own theme, and its own settings on each component: square or rounded
corners, shadows or none, motion or none.

Each component is built with a [theoria](https://github.com/padamson/theoria)
story, for viewing it in the gallery, and
[leptotes](https://github.com/padamson/leptotes) tests, which render it to
HTML in a plain `cargo test`.

## Installation

Take it from git, pinned to a commit:

```toml
[dependencies]
pyle = { version = "0.1", git = "https://github.com/padamson/pyle", rev = "<sha>" }
```

`version` keeps cargo deny from reading the git dependency as a wildcard.
`Palette` grows a field when a component needs a new color, so a site
that writes its palette out in full adds the field when it moves the pin;
the message of the commit that adds one says so.

pyle's `stories` feature takes theoria from its `main` branch, and a
site's `Cargo.lock` keeps the theoria commit it already has when the pin
moves. So a site that builds the `stories` feature runs `cargo update -p
theoria` when it moves the pin: pyle's stories may use a part of theoria
newer than the commit its lockfile records. A site without the feature has
no theoria to update.

## Starting a site

From an empty folder to a page with its own look. The design words used
here, such as hero and lockup, are defined under [Terms](#terms). A site is
written in
Rust and runs in the browser as WebAssembly, so besides
[Rust](https://rustup.rs) you need three things, installed once:

```bash
# Lets Rust compile for the browser.
rustup target add wasm32-unknown-unknown
# Trunk, which builds the page and serves it while you work.
cargo install --locked trunk
# theoria, which shows the components and playgrounds in a gallery.
cargo install --locked --git https://github.com/padamson/theoria theoria-cli
```

[theoria](https://github.com/padamson/theoria) is not on crates.io yet, so
it comes from git here and in the site's `Cargo.toml`. The two have to
match: when you update the site's (`cargo update -p theoria`), run the
install again. Its README has the rest of what a gallery can do.

### 1. A page

A site is a small crate of five files. The first is `Cargo.toml`. Replace
`<sha>` with the id of the newest commit on
[pyle's main](https://github.com/padamson/pyle/commits/main), so your site
changes only when you move it to a newer one:

```toml
[package]
name = "my-site"
version = "0.1.0"
edition = "2024"

[dependencies]
leptos = "0.8"
pyle = { version = "0.1", git = "https://github.com/padamson/pyle", rev = "<sha>" }
theoria = { git = "https://github.com/padamson/theoria", branch = "main", optional = true }

[features]
csr = ["leptos/csr", "pyle/csr", "theoria?/csr"]
stories = ["dep:theoria", "pyle/stories"]
```

`index.html`:

```html
<!DOCTYPE html>
<html lang="en">
  <head>
    <meta charset="utf-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1" />
    <title>my-project</title>
    <link data-trunk rel="rust" data-bin="my-site" data-cargo-features="csr" />
  </head>
  <body></body>
</html>
```

`src/main.rs`:

```rust
fn main() {
    leptos::mount::mount_to_body(my_site::App);
}
```

`src/lib.rs`, the page and the site's gallery:

```rust
use leptos::prelude::*;
use pyle::{
    ButtonLink, Hero, HeroTagline, LandingPage, Prose, PyleStyles, Section, Snapshot, Theme,
};

#[component]
pub fn App() -> impl IntoView {
    view! {
        <PyleStyles theme=Theme::default() />
        <LandingPage current=Snapshot::Dev>
            <Hero title="my-project">
                <HeroTagline slot>"What it does, in a line."</HeroTagline>
                <ButtonLink href="https://github.com/me/my-project" filled=true>"Source"</ButtonLink>
            </Hero>
            <Section id="why" title="Why" narrow=true>
                <Prose>"What a visitor gets from it."</Prose>
            </Section>
        </LandingPage>
    }
}

#[cfg(feature = "stories")]
pub fn all_stories() -> theoria::Stories {
    pyle::stories_for(pyle::StorySite::default())
        .into_iter()
        .chain(pyle::playgrounds())
        .collect()
}
```

And `theoria.toml`:

```toml
[gallery]
crate = "my-site"
path = "."
aggregator = "my_site::all_stories"
features = ["stories"]
```

`trunk serve` shows the page at http://localhost:8080, in pyle's default
theme. To call the crate something else, change `my-site` and `my_site`
(the same name as Rust code spells it) in all five files.

### 2. A theme and a brand

`theoria serve` shows the site's gallery at http://localhost:8081: every
component, and two playgrounds to design a look in. They start on pyle's
own, for you to change.

**The theme.** In "Theme/Playground", set the colors, the corners, and the
font. Turn `dark` on to design the colors for visitors whose system is set
to dark; left off, everyone gets the light ones.

**The brand.** In "Brand/Shape the lockup", set the project's name and its
wordmark (the name as it is drawn), and draw your mark (the symbol beside
it):

- `mark` is SVG path data, the text in the `d="…"` of an SVG file's
  `<path>`. Draw it in an SVG editor on a square 24 units wide, as one
  filled path (convert strokes and shapes to a path, and combine them),
  and paste that text in. To put a shape of your own on sliders instead, as
  pyle does with its gate, see Designing a brand, below.
- `small_mark` is a simpler mark for small sizes. Turn it off or draw your
  own, or your site keeps pyle's.
- The wordmark starts with the class and the `axes` (weight and flare) of
  pyle's font, which your site does not load. Clear `class` and remove the
  axes, or load a font (below).

Copy gives each one as Rust. Keep them in `src/lib.rs`, and add the types
they name to its imports:

```rust
use pyle::{Brand, Palette, Syntax, WordmarkPart};

const THEME: Theme = /* what "Theme/Playground" copied */;
const BRAND: Brand = /* what "Brand/Shape the lockup" copied */;
```

Then give them to the page:

```rust
<PyleStyles theme=THEME />
<Hero title="What it does, in a few words" brand=BRAND>
```

and to the gallery, which no longer needs the playgrounds and now shows
every component in your look:

```rust
#[cfg(feature = "stories")]
pub fn all_stories() -> theoria::Stories {
    pyle::stories_for(pyle::StorySite {
        theme: THEME,
        brand: BRAND,
        ..pyle::StorySite::default()
    })
}
```

For a wordmark in a font of its own, write a stylesheet that declares the
font and sets it on the wordmark's `class`, with the font files in a
folder beside it (pyle's is [`brand/wordmark.css`](brand/wordmark.css)).
Load both in the `<head>` of `index.html`:

```html
<link data-trunk rel="css" href="brand/wordmark.css" />
<link data-trunk rel="copy-dir" href="brand/fonts" />
```

and in `theoria.toml`:

```toml
stylesheets = ["brand/wordmark.css"]
copy-dirs = ["brand/fonts"]
```

### 3. The rest of the page

Add sections in the order you want them. The parts below say what there
is, the gallery shows each one, and pyle's own page
([`crates/site`](crates/site/src/main.rs)) uses most of them. To serve
several versions with a switcher between them, see Deploying a versioned
site.

## Building a page

Mount `PyleStyles` once with the site's theme, then a `LandingPage` with
the site's sections in the order it wants them:

```rust
use leptos::prelude::*;
use pyle::{
    ButtonLink, Hero, HeroTagline, Install, LandingPage, Package, Prefix, Prose, PyleStyles,
    Releases, Section, Snapshot, Theme, VersionSwitcher,
};

#[component]
fn App() -> impl IntoView {
    let current: Snapshot = env!("SITE_VERSION").parse().expect("dev or X.Y.Z");
    view! {
        <PyleStyles theme=Theme::default() />
        <LandingPage current>
            <VersionSwitcher current prefix=Prefix::new("/cqa-grader") />
            <Hero title="cqa-grader">
                <HeroTagline slot>"What it does, in a line."</HeroTagline>
                <ButtonLink href="https://github.com/padamson/cqa-grader" filled=true>
                    "Source"
                </ButtonLink>
            </Hero>
            <Section id="install" title="Install" narrow=true>
                <Prose>"One binary, with nothing else to install."</Prose>
                <Install
                    repository="https://github.com/padamson/cqa-grader"
                    packages=vec![Package::Tool {
                        name: "cqa-grader",
                        releases: Releases::CratesIo,
                        binstall: false,
                    }]
                />
            </Section>
        </LandingPage>
    }
}
```

`LandingPage` paints the page in the theme's colors and stacks the
sections; each section sets its own width. It also takes over the
`<body>` that holds it: no margin, and the page's color behind the page.
`current` is the build the page is (`dev` or a release, from the site's
`SITE_VERSION`), and the sections read it from the page: the hero draws
the badges for that build, the footer the links for it, and `Install` the
line that installs it.
pyle's own landing page (`crates/site`) is built this way.

The hero is the page's `<header>`, centered: the site's `Brand` as a lockup
(`brand`), the `title`, a tagline and a note under it (the slots
`<HeroTagline slot>` and `<HeroNote slot>`, which hold text, `<code>`, and
links), a row of badges, and a row of links. Each part but the title is
optional. A brand names the project, so under one the title says what
the project does ("Architecture models that cannot drift"); a hero with
no brand gives the name as its title. A `Badge` says on which builds it shows (`Shows::Always`,
`OnDev`, or `OnRelease`), so main's build can say the crate is unreleased
where a release shows its version on crates.io. The hero and its parts
carry the ids the sites' tests read (`hero`, `hero-brand`, `hero-title`,
`hero-tagline`, `hero-note`, and `hero-badges`); `id` renames them all.

A hero's row holds links, or a `ButtonLink`, a link drawn as a button.
A button is outlined, its words in `text` inside a faded `accent` border.
`filled=true` makes it the call to action, the one link a visitor should
follow first: its words in the palette's `on_accent` on the `accent`. An
attribute the button does not take, such as `aria-label`, goes on its
link with `attr:`.

A `Section` is a heading and whatever the site puts under it, in a
column 64rem wide (48rem with `narrow`). The section spaces its parts: it
sets the margin of each, 1rem apart and 0.5rem under the heading. To
respace one, give it a utility class or a rule outside any layer; a
margin set in a layer below `pyle` loses to the section's. Its words go
in `Prose`, a paragraph of text, `<code>`, and `<a>`, which pyle styles:
the words in `text_muted`, code in a monospace font and the `accent`,
links underlined in the palette's `link` color. `<Prose note=true>` is a
note, smaller and fainter, for a detail under the part above it.

Code goes in a `CodeBlock`, a box on the palette's `code` color with an
optional caption above it, or in `CodeTabs`, several blocks behind a row
of tabs, the first one shown:

```rust
view! {
    <CodeBlock code="cargo add cqa-grader" caption="Shell" />
    <CodeTabs tabs=vec![
        ("Rust", Code::html(snippets::EXAMPLE_RS)),
        ("Output", "3 of 3 graded".into()),
    ] />
}
```

A string, or `Code::text`, is plain text, drawn as written. `Code::html`
takes highlighted HTML (token spans, with no `<pre>` around them) and puts
it in the page as written. A line too long for the box scrolls inside it.
Each tab carries its label as `data-lang`, for a site's tests to find it
by.

`Install` draws the line a visitor installs each of the project's
packages with, for the build the page is. A `Package` is a library (its
`Cargo.toml` line), a tool (`cargo install`), or a GitHub Action (the step
that uses it), and a library or a tool says where its releases come from,
`Releases::CratesIo` or `Releases::GitTags`. Main's build installs from
the repository's main, under the caption "Unreleased: installs from
main", and a release installs its own version, from crates.io or from
its tag (`v0.1.0`). One package is drawn as a `CodeBlock`, and several
as `CodeTabs`, a tab each. Each line is colored from the theme's
`syntax`, as `pyle-highlight` colors a site's snippets. `Install` draws no
heading, so a site puts it in its `Section` with the words around it:

```rust
view! {
    <Section id="install" title="Install" narrow=true>
        <Install
            repository="https://github.com/padamson/asbuilt"
            packages=vec![
                Package::Tool { name: "asbuilt", releases: Releases::CratesIo, binstall: true },
                Package::Action { path: "" },
            ]
        />
    </Section>
}
```

`binstall` adds a `cargo binstall` line under a crates.io release that
ships prebuilt binaries, and an Action's `path` is the folder that holds
its `action.yml`, empty for the repository's root. A library's `version`
is the crate's version on main (`env!("CARGO_PKG_VERSION")` in its own
workspace), which main's line names beside its `git`, as a tag's line
names the release's, so cargo deny does not read either as a wildcard.
Empty leaves it out. More kinds of package
(a reusable workflow, an agent skill, a template) are on the roadmap, so
`Package` is `#[non_exhaustive]`.

A site that gives `Install` the commit its build is made from
(`commit`, a `Commit`) gets main's lines pinned to it: `rev = "…"` for a
library, `--rev …` for a tool, and `@…` for an Action. Left out, main's
lines install from main as it is when the visitor installs. A release's
lines are pinned by their tag either way. A site's build finds the commit
with `pyle-build` ([Deploying a versioned site](#deploying-a-versioned-site)),
and the page reads it:

```rust
let commit: Option<Commit> = env!("SITE_COMMIT").parse().ok();
```

The same line can go in a site's own `CodeBlock` or `CodeTabs`, with an
example of the package in use after it, as an `InstallLine`. pyle's
Deploy section is two of these, the CLI with the command that deploys
and the Action with the step's inputs:

```rust
let cli = Package::Tool { name: "pyle-cli", releases: Releases::GitTags, binstall: false };
let action = Package::Action { path: "deploy" };
let tabs = vec![
    (
        cli.label(),
        InstallLine::new(REPOSITORY, cli)
            .at(commit.clone())
            .then(Code::html(snippets::DEPLOY_SH))
            .into(),
    ),
    (
        action.label(),
        InstallLine::new(REPOSITORY, action)
            .at(commit)
            .then(Code::html(snippets::DEPLOY_YML))
            .into(),
    ),
];
view! { <CodeTabs tabs /> }
```

The example is the site's own snippet, highlighted in its build like
any other, in the line's language (`sh` after a tool, `yaml` after an
Action). Line and example are colored as the whole block would be.

### Highlighting code

The highlighted HTML comes from `pyle-highlight`, at build time, so the
site's page gets none of the highlighter. It wraps each token in a class of
its kind (`pyle-token-keyword`), which pyle's stylesheet colors from the
theme's `syntax` palette. A site keeps its snippets as files in
`snippets/` and takes the crate as a build-dependency, at the same commit
as `pyle`:

```toml
[build-dependencies]
pyle-highlight = { version = "0.1", git = "https://github.com/padamson/pyle", rev = "<sha>" }
```

and turns the folder into a module of constants in its `build.rs`:

```rust
use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=snippets");
    let module = pyle_highlight::snippets("snippets").expect("the snippets folder");
    let out = Path::new(&env::var("OUT_DIR").expect("OUT_DIR")).join("snippets.rs");
    fs::write(out, module).expect("write snippets.rs");
}
```

Each constant is named for its file (`install-dev.sh` is
`INSTALL_DEV_SH`), and the site includes them with
`include!(concat!(env!("OUT_DIR"), "/snippets.rs"))`. The language comes
from the file's extension, from bat's syntaxes (TOML among them); a file
in one with no syntax there (Turtle) comes out as plain text, escaped.

### Cards, figures, and walkthroughs

A row of rules goes in a `CardGrid` of `Card`s: two
cards to a row where the grid is wide enough unless `columns` says three
or four, and one to a row in a narrow grid (its own width, not the window's). A
card is a box on the `surface` with a heading and the parts under it in
smaller text. A `<CardFoot slot>` among them is drawn at the card's
bottom, so the feet of a row end on one line however long the words above
them are:

```rust
view! {
    <CardGrid>
        <Card title="Same trace, same grade" attr:id="same-grade">
            <Prose>"The same pair always gets the same report."</Prose>
            <CardFoot slot>
                <Prose><a href="#example">"See a report"</a></Prose>
            </CardFoot>
        </Card>
    </CardGrid>
}
```

A `Pill` is a word or two in a small rounded label in the `accent`, such
as "Unreleased" beside a heading.

A feature goes in a `FeatureCard`: a card with a larger title, its code in
the foot, and a `<FeatureLinks slot>` row of links under the words, where
to read more. A feature on main's build and in no release yet is
`unreleased=true`. Its title then carries an Unreleased pill, and a
release's page leaves the card out, so a release shows only what it
ships. A site's features section is a `Section` around a `CardGrid` of
them:

```rust
view! {
    <Section id="features" title="What you get">
        <CardGrid>
            <FeatureCard title="Serve your app from the test" attr:id="feature-serve">
                <Prose>"An axum router answers the browser, with no socket."</Prose>
                <FeatureLinks slot>
                    <a href="#serve-walkthrough">"Step through it"</a>
                </FeatureLinks>
                <CardFoot slot>
                    <CodeBlock code=Code::html(snippets::SERVE_RS) />
                </CardFoot>
            </FeatureCard>
            <FeatureCard title="WebAuthn passkeys" unreleased=true attr:id="feature-passkeys">
                <Prose>"A virtual authenticator signs in without a key."</Prose>
            </FeatureCard>
        </CardGrid>
    </Section>
}
```

A drawing or an image goes in a `Figure`: a box on the `surface` with a
caption under it, which says what the figure shows and names it for
assistive technology. An image wider than the box is drawn smaller to
fit, and so is an SVG with a `viewBox`. An SVG inlined in the page can read the theme's variables
(`fill="var(--pyle-text)"`), so it turns dark with the page, as the one on
pyle's own page does:

```rust
view! {
    <Figure caption="The three crates, and what each one runs.">
        <img src="views/context.svg" alt="The command line calls the core." />
    </Figure>
    <Figure caption="Where two rules set the same property, the higher row wins.">
        <div inner_html=include_str!("../figures/cascade.svg")></div>
    </Figure>
}
```

Something that happens in steps, such as a test driving the page, goes in
a `StepPanel`: a numbered list of the steps, with Previous and Next, and
the step picked shows its code beside an image of what it saw. The first
step shows when the page opens:

```rust
view! {
    <Section id="walkthrough" title="Watch the test drive the page">
        <Prose>"Every deploy runs this test. Step through what it did and saw."</Prose>
        <StepPanel steps=vec![
            Step {
                label: "Wait for the page",
                code: Code::html(snippets::WALK_01_RS),
                image: "receipts/steps/01.png",
                alt: "The page's hero",
            },
            Step {
                label: "Pick the Python tab",
                code: Code::html(snippets::WALK_02_RS),
                image: "receipts/steps/02.png",
                alt: "The code tabs, on Python",
            },
        ] />
    </Section>
}
```

The site's build puts the images where the steps point. Every step's box
is the same height, so the page does not move from one to the next.

The one claim a page wants noticed goes in a `Callout`: a section whose
heading and parts sit centered in a box tinted with the `accent`. When the
claim is that the project tests itself, the files a test run left are its
`Receipt`s, each a card with a link that downloads the file and says which
kind it is ("Download .zip"):

```rust
view! {
    <Callout id="tested" title="Tested by the binding it advertises">
        <Prose>"playwright-rs drives this page in CI. Every run leaves these receipts:"</Prose>
        <CardGrid>
            <Receipt title="Trace" href="receipts/trace.zip">
                <Prose>"Every step of the run."</Prose>
            </Receipt>
            <Receipt title="Network HAR" href="receipts/run.har">
                <Prose>"Every request the run made."</Prose>
            </Receipt>
        </CardGrid>
    </Callout>
}
```

The site's build puts the files where the links point. An `href` with no
leading slash is read against the page's own folder, so each version links
the receipts deployed with it.

A site's brand is a `Brand` `const`: its mark (SVG path data on a
24-unit square), its wordmark as parts (each a run of letters with the
class the brand's stylesheet sets its face on, in the `accent` or in
`text`), and how the two sit together in a lockup. `Mark` draws the mark
alone, `Wordmark` the wordmark, and `Lockup` the two side by side, the
mark in the `accent`. Each is one image named by the brand's `name`. The
faces stay the brand's: the site loads its `brand/wordmark.css` and fonts
in `index.html` (and in `theoria.toml` for its gallery), and pyle sets
only the colors, and a part's `axes` where its face is a variable font
(its weight, `wght`, say). They replace the stylesheet's
`font-variation-settings` whole, so a part gives every axis it needs.

```rust
const BRAND: Brand = Brand {
    name: "asbuilt",
    mark: include_str!("../../../brand/mark.path").trim_ascii(),
    small_mark: None, // or a simpler mark for a favicon's size
    mark_size: "1.25em", // the mark's height beside the letters
    class: "wordmark",
    wordmark: &[
        WordmarkPart { text: "AS", class: "wordmark-as", axes: &[], accent: true },
        WordmarkPart { text: "BUILT", class: "wordmark-built", axes: &[("wght", 700.0)], accent: false },
    ],
    gap: "0.33em",
};

view! { <Lockup brand=BRAND size="3rem" /> }
```

Fine detail blurs at a favicon's size, so a brand can give a simpler
`small_mark` too. `<Mark brand small=true />` draws it, and so does
`favicon.svg` (below).

### Designing a brand

A mark is shaped by eye, so pyle's workflow puts it on sliders, and a
script turns the settings into files. The script, its settings, and the
sliders stay in the project's repo, so the brand can be adjusted later.
What a site ships is only the finished `Brand` and the drawings. pyle's
own brand is the worked example ([`brand/`](brand/README.md) has its
steps):

1. Sketch options, on your own or with an AI agent, and pick one.
2. Write a function that draws the mark as path data from its settings.
   pyle's is [`Gate`](crates/pyle/src/components/gate.rs).
3. Write a theoria story that puts each setting on a slider and draws the
   mark in a `Lockup` and at a favicon's size, in light and in dark
   (`pyle::in_each_palette`, under the `stories` feature). pyle's is
   [`gate.stories.rs`](crates/pyle/src/components/gate.stories.rs). `theoria serve`
   (`cargo theoria serve` in pyle's clone)
   shows it, with a Copy button for the settings. Keep both behind the
   feature your stories are, so the page ships neither.
4. Shape the mark there, and paste the settings into a `const`.
5. Run a script that writes the files. pyle's is
   [`examples/pyle.rs`](crates/pyle-brand/examples/pyle.rs): it writes the
   mark's path data, which the `Brand` takes with `include_str!`, and calls
   `pyle_brand::draw` for the SVG files. The `include_str!` is read when
   the script is built, before it draws, so the script gives `draw` the new
   mark itself, and the path file has to exist (any path data will do)
   before the first run.

For the wordmark, the space beside the mark, and the colors, open
"Brand/Shape the lockup", one of `pyle::playgrounds()`. It starts on pyle's own brand, has a
slider for each of a part's axes, and gives the brand as Rust, with a Copy
button.

`pyle_brand::draw`, in the `pyle-brand` crate, takes the site's `Brand`
and `Theme`, the font each part of the wordmark is set in, and a folder,
and writes four files there:

- `mark.svg`, the mark in the light accent;
- `favicon.svg`, the small mark if the brand gives one and the mark if
  not, in the dark accent when the browser prefers a dark scheme;
- `lockup-light.svg` and `lockup-dark.svg`, the lockup in each palette's
  colors with its letters as outlines, for a page that loads no fonts
  (a GitHub README, say).

```rust
let mark: &'static str = MARK.path().leak(); // from the settings, not the old file
fs::write("brand/mark.path", mark)?;
let brand = Brand { mark, ..BRAND };
let font = Path::new("brand/fonts-src/Display.ttf");
pyle_brand::draw(&brand, &Theme::default(), &[font], Path::new("brand"))?;
```

Take `pyle-brand` from git at the same `rev` as `pyle`. Each font is a
TrueType or OpenType file (not a woff2, so give the font the woff2 was made
from). A part with no `axes` is drawn at its font's defaults, since `draw`
does not read the stylesheet: a weight set only there goes in `axes` too.
Parts side by side in one font at the same axes
are shaped together, as the browser shapes them, so a pair is kerned
across the join, and the mark is centred on the middle of the first part's
capitals.

A brand with a blank name, a mark that is not path data, a `mark_size` or
a `gap` not from 0 to 100 `em`, or no wordmark is refused, and so are a
color that is not `#rgb` or `#rrggbb`, a count of fonts that is not the
count of parts, and a font that cannot be read, that lacks an axis a part
sets (or a part sets it outside its range), or that lacks a letter of its
part or an outline for one. Where anything is refused, nothing is written.

The site's `index.html` links the favicon, and Trunk copies it into the
build:

```html
<link data-trunk rel="icon" href="brand/favicon.svg" />
```

## Using the version switcher

The switcher takes the snapshot this build is and the path the site is
served under. It reads `versions.json` from under the prefix and lists `dev`
and every release, newest first. On main's build it says so (`dev_notice`
sets the words), and on an older release it links to the newest.
`VersionBar` is the same bar with the manifest passed in.

## Showing the roadmap

A site's roadmap is a `roadmap.json` its build copies into every snapshot:
Now (the next release, with each item's status), Next, and Later, each
item with the acceptance criteria that say what done means, and each
criterion with the test that proves it, as `<path>::<function>` from the
repository's root. A criterion is ticked with `"done": true` once its test
is in the tree, so an item in progress shows how many are met.

```json
{
  "milestone": "0.4.0",
  "next_milestone": "0.5.0",
  "themes": { "0.4.0": "Checks you can run in CI" },
  "items": [
    {
      "id": "roadmap-now-rules",
      "title": "Rules",
      "blurb": "Rules a project is checked against.",
      "horizon": "now",
      "status": "in-progress",
      "issue": 42,
      "acceptance": [
        { "criterion": "A layer may not reach above itself", "test": "tests/rules.rs::layers", "done": true },
        { "criterion": "A cycle is reported", "test": "tests/rules.rs::cycles" }
      ]
    }
  ]
}
```

`Roadmap` draws it, with the copy compiled into the build, the site's
prefix, and its repository, which an item's issue and a met criterion's
test are linked into:

```rust
<Roadmap
    built=roadmap::Roadmap::from_json(include_str!("../roadmap.json")).expect("checked")
    prefix=Prefix::new("/my-site")
    repository="https://github.com/padamson/my-site"
/>
```

Main's build shows its own roadmap. A release build reads main's from
`dev/roadmap.json`, so a visitor to an older release sees what is planned
now, and says so; it shows its own copy only if that read fails.
`RoadmapBoard` is the same section with the roadmap passed in.

`pyle::roadmap::check` holds the file to its shape: ids that start with
their column's (`roadmap-now-`), criteria on every Now and Next item,
tests named as a path and a function, only Now items started or done,
every criterion ticked on a done item, and nothing the types would drop.
A site runs it in its `build.rs` or a test, so a problem fails there and
not in a visitor's browser.

`pyle roadmap check` holds the file to the repository too, from its root:

```sh
pyle roadmap check crates/site/roadmap.json --lane crates/site-e2e
```

Each ticked criterion's test must be a test in the file it names, and
not `#[ignore]`d unless it is in a lane: a folder, named with `--lane`,
that a step of a workflow under `.github/workflows` runs ignored tests
in (with `--run-ignored all` or `only`, `--include-ignored`, or
`--ignored`, naming the folder, its `Cargo.toml`, or running there by
`working-directory` or `cd`). Every lane must be one a workflow runs,
and every ignored test outside a lane must say why, as
`#[ignore = "reason"]`. `--skip DIR` leaves a folder unread, such as
vendored crates. The check reads source, not results, so the check
passing and CI green together mean every ticked criterion's test has
passed. It exits 1 and names each
problem on stderr. pyle runs it over its own roadmap in a test
(`pyle_s_own_roadmap_passes_its_check` in `crates/pyle-cli/tests/cli.rs`).

## Ending the page

`Footer` is the page's `<footer>`: a row of links, what the site says
about itself (credits or a disclaimer, as `Prose`), and a line naming the
project's license. Only `license` is required:

```rust
const LINKS: &[FooterLink] = &[
    FooterLink { label: "GitHub", href: "https://github.com/padamson/my-site", shows: Shows::Always },
    FooterLink { label: "crates.io", href: "https://crates.io/crates/my-site", shows: Shows::OnRelease },
];

view! {
    <Footer license="MIT or Apache-2.0" links=LINKS>
        <Prose attr:id="credits">"Built with Leptos and Trunk."</Prose>
    </Footer>
}
```

A `FooterLink` says on which builds it shows, as a `Badge` does, so a
link to a crate's page can wait for the release that puts it there.

## Choosing a theme

A site's look is a `Theme`: a palette (the page's color among them, and
the `syntax` colors of highlighted code), an optional second palette for
visitors whose system asks for dark, a corner radius, and a font stack.
Each field is CSS, so `"#f2d16b"` and `"rgb(36 56 50 / 0.8)"` both work.

To design one, add `pyle::playgrounds()` to the site's gallery (Starting a
site, above) and open "Theme/Playground". Each control is one
field: a color for each part of the palette, the radius as a slider in
rem, and the font stack as CSS text. `dark` starts off; turn it on to
design the second palette, which starts at the default theme's dark one,
and set your system to dark to see it. The stylesheet is written again as
you edit, and under the controls the panel shows the `Theme` as Rust, with
a Copy button, to paste into the site.

A site with its own theoria gallery shows pyle's components there, under
the theme it mounts. Turn on pyle's `stories` feature where the site's
stories are built (it brings `pyle-highlight`, since the stories highlight
their code in the browser, so keep it out of the site's own build), and
return this from the gallery's aggregator:

```rust
use pyle::{StorySite, Theme};

pub fn all_stories() -> theoria::Stories {
    pyle::stories_for(StorySite {
        prefix: "/cqa-grader",
        theme: Theme::default(), // the `Theme` the site hands to `PyleStyles`
        brand: BRAND,            // the site's `Brand`
        ..StorySite::default()
    })
}
```

pyle's own gallery holds no site's theme or brand, so a site that changes
its look changes one place. The brand's stories draw the site's mark at
the sizes a page and a browser draw it, its wordmark, and its lockup, in
each of its palettes side by side.

pyle's styles are its own CSS: classes named `pyle-*`, written against
`--pyle-*` variables that `Theme` sets on `:root`, all in the cascade
layer `pyle`. A site can set any of the variables in its own CSS, outside
any layer or in a layer it ranks above `pyle` (one set in a lower layer,
such as `base`, loses to the theme's), and can pass classes to a
component's `class`. For those classes to win, the
site's stylesheet has to rank the layer below its utilities, and above
its reset, before pyle's styles arrive. In a Tailwind v4 `input.css`
that is one line above the import:

```css
@layer theme, base, components, pyle, utilities;
@import "tailwindcss";
```

A site with its own `base` and `utilities` layers writes `@layer base,
pyle, utilities;`. Without the line, pyle's layer is declared last and
outranks the utilities.

A reset outside any layer outranks every rule of pyle's, so put it in a
layer below `pyle`. One that zeroes padding (`* { padding: 0 }`, or
Tailwind v3's) would otherwise take the room the version menu keeps for
its arrow, and the version would run under it.

## Deploying a versioned site

Each version of a site is a folder on the branch that serves it: `dev/`
for main's build and `v<version>/` for a release. The `pyle` binary copies
a build into its folder and rewrites the `versions.json` the switcher
reads and the root redirect (`pyle --help` for the rest):

```bash
cargo install --git https://github.com/padamson/pyle --rev <sha> --locked pyle-cli
pyle add dist --as 0.15.0 --site gh --prefix /cqa-grader --title cqa-grader
```

The site's build is told which version it is in `SITE_VERSION`: `dev`, or
a release such as `0.15.0`. One call in the site's `build.rs` checks it and
passes it to the page, with the commit the build is made from as
`SITE_COMMIT`:

```rust
fn main() {
    pyle_build::emit();
}
```

It comes from `pyle-build`, a build-dependency at the same commit as
`pyle`. Neither variable has to be set: the version is then `dev`, and the
commit is the checkout's `HEAD` (empty in a copy outside git). A value that is not a version or a commit
fails the build.

In a GitHub workflow, two actions do the deploying. The one in `snapshot/` names
the snapshot from the branch or tag the workflow runs on, so the site is
built for the folder it lands in:

```yaml
- uses: padamson/pyle/snapshot@<sha>
  id: snapshot
- working-directory: crates/site
  env:
    SITE_VERSION: ${{ steps.snapshot.outputs.version }}
    PUBLIC_URL: ${{ steps.snapshot.outputs.public-url }}
  run: trunk build --release --public-url "$PUBLIC_URL"
```

The one in `deploy/` puts the build on `gh-pages` and pushes:

```yaml
- if: steps.snapshot.outputs.deploy == 'true'
  uses: padamson/pyle/deploy@<sha>
  with:
    build: crates/site/dist
    snapshot: ${{ steps.snapshot.outputs.folder }}
```

The condition skips the deploy on a pull request, and on any branch but
`main` (or the one the `branch` input names). [`snapshot/action.yml`](snapshot/action.yml)
and [`deploy/action.yml`](deploy/action.yml) list their inputs and what
the job needs. Pin both to the same commit as the site's `pyle`
dependency.

## Terms

The design terms pyle's docs use, each linked to the type that draws it.

| Term | Meaning |
|---|---|
| acceptance criterion | One thing that must be true for a roadmap item to be done, and the test that proves it; ticked once the test is in the tree ([`Criterion`](crates/pyle-core/src/roadmap.rs)) |
| accent | The one color used for emphasis: a notice, the hero's links, a section's heading, code in prose, a filled button ([`Palette::accent`](crates/pyle/src/theme.rs)) |
| badge | A small image that states one fact about the project, such as its version on crates.io or whether its CI passes ([`Badge`](crates/pyle/src/components/hero.rs)) |
| brand | How a project is drawn where it is named: its mark, its wordmark, and the lockup of the two ([`Brand`](crates/pyle/src/components/brand.rs)) |
| button link | A link drawn as a button, outlined, or filled for the call to action ([`ButtonLink`](crates/pyle/src/components/button_link.rs)) |
| call to action | The one link on a page a visitor should follow first, drawn as a filled button ([`ButtonLink`](crates/pyle/src/components/button_link.rs), with `filled`) |
| callout | A section set off from the others in a tinted box, for the one claim a page wants noticed ([`Callout`](crates/pyle/src/components/callout.rs)) |
| caption | A short label above a block of code that says what the code is, such as the file it goes in ([`CodeBlock`](crates/pyle/src/components/code_block.rs)) |
| card | One item of a grid, such as a rule, in a box set off from the page ([`Card`](crates/pyle/src/components/card.rs)) |
| card grid | Cards in rows, a set number to a row once the grid is wide enough ([`CardGrid`](crates/pyle/src/components/card_grid.rs)) |
| chevron | A V-shaped arrow; pyle's points down, for a menu that opens ([`icons::CHEVRON_DOWN`](crates/pyle/src/components/icon.rs)) |
| code block | Lines of code set apart from the words around them, in a box and a monospace font ([`CodeBlock`](crates/pyle/src/components/code_block.rs)) |
| column | One of a roadmap's three lists: Now, what the next release holds; Next, the one after; and Later, what is under consideration ([`Horizon`](crates/pyle-core/src/roadmap.rs)) |
| favicon | The small image a browser shows for a site in its tab and its bookmarks: the brand's mark, drawn by `pyle_brand::draw` ([`draw`](crates/pyle-brand/src/lib.rs)) |
| feature card | One feature of a project in a card, with its code, marked when it is unreleased ([`FeatureCard`](crates/pyle/src/components/feature_card.rs)) |
| figure | A drawing or an image in a box, over a caption that says what it shows ([`Figure`](crates/pyle/src/components/figure.rs)) |
| foot | What a card holds at its bottom, ending on one line with the feet of the cards beside it ([`CardFoot`](crates/pyle/src/components/card.rs)) |
| footer | The last part of a landing page: links, what the site says about itself, and the project's license ([`Footer`](crates/pyle/src/components/footer.rs)) |
| glyph | A small drawn symbol, such as an arrow or a project's logo, given as SVG path data on a 24-unit square ([`Icon`](crates/pyle/src/components/icon.rs)) |
| highlighted code | Code drawn with each token in its own color, set by the site's build before the page loads ([`Syntax`](crates/pyle/src/theme.rs)) |
| hero | The opening section of a landing page: the brand, the name, what it does, its badges, and the main links ([`Hero`](crates/pyle/src/components/hero.rs)) |
| icon | A glyph drawn in the color of the text around it ([`Icon`](crates/pyle/src/components/icon.rs)) |
| install line | The line a visitor installs a package with, for the build the page is: main's from the repository's main, at the build's commit where the site gives it, and a release its own version ([`Install`](crates/pyle/src/components/install.rs), [`InstallLine`](crates/pyle/src/components/install.rs)) |
| lockup | A brand's mark and wordmark side by side, as one image ([`Lockup`](crates/pyle/src/components/brand.rs)); `pyle_brand::draw` writes it as SVG ([`draw`](crates/pyle-brand/src/lib.rs)) |
| mark | A brand's glyph, drawn alone or beside its wordmark ([`Mark`](crates/pyle/src/components/brand.rs)) |
| milestone | The release a roadmap column is building toward: Now's, then Next's ([`Roadmap::milestone`](crates/pyle-core/src/roadmap.rs)) |
| note | A paragraph of prose that adds a detail to the part above it, set smaller and fainter ([`Prose`](crates/pyle/src/components/prose.rs)) |
| package | One thing a project ships for a visitor to install: a library, a tool, or a GitHub Action ([`Package`](crates/pyle/src/components/install.rs)) |
| palette | The named colors a theme gives a site: `page`, `surface`, `accent`, and the rest ([`Palette`](crates/pyle/src/theme.rs)) |
| pill | A word or two in a small label with round ends, such as Unreleased ([`Pill`](crates/pyle/src/components/pill.rs)) |
| popover | A box drawn over the page, which Escape, a click outside it, or its close button closes; a roadmap item's criteria open in one ([`RoadmapBoard`](crates/pyle/src/components/roadmap.rs)) |
| prose | Running text, as opposed to a heading, a list, or a block of code ([`Prose`](crates/pyle/src/components/prose.rs)) |
| receipt | A file a run of the project's tests left, such as a trace, in a card with a link to download it ([`Receipt`](crates/pyle/src/components/callout.rs)) |
| roadmap | What a project is building now, next, and later, from its `roadmap.json` ([`Roadmap`](crates/pyle/src/components/roadmap.rs), [`roadmap`](crates/pyle-core/src/roadmap.rs)) |
| section | One titled part of a landing page, such as Install ([`Section`](crates/pyle/src/components/section.rs)) |
| status | Where a Now item stands: planned, in progress, or done, each in its palette color ([`Status`](crates/pyle-core/src/roadmap.rs), [`Palette::done`](crates/pyle/src/theme.rs)) |
| step panel | A walkthrough shown one step at a time, each step's code beside an image of what it saw ([`StepPanel`](crates/pyle/src/components/step_panel.rs)) |
| surface | A background a bar or a panel sits on, set off from the page's ([`Palette::surface`](crates/pyle/src/theme.rs)) |
| tab | One of a row of labels above a box; picking it shows its content there ([`CodeTabs`](crates/pyle/src/components/code_tabs.rs)) |
| tagline | What a project does, in a sentence or two under the hero's title ([`HeroTagline`](crates/pyle/src/components/hero.rs)) |
| theme | A site's whole look: its palettes, corner radius, and font ([`Theme`](crates/pyle/src/theme.rs)). In a roadmap, a milestone's theme is instead the few words on what that release is about ([`Roadmap::themes`](crates/pyle-core/src/roadmap.rs)) |
| token | One piece of highlighted code that takes a color of its own: a keyword, a string, a comment, a constant, or a function's or a type's name ([`Syntax`](crates/pyle/src/theme.rs)) |
| unreleased | On main's build and in no release yet; a release's page leaves an unreleased feature out ([`FeatureCard`](crates/pyle/src/components/feature_card.rs)) |
| wordmark | A project's name set in its brand's faces, in parts, each in the `accent` or in `text` ([`Wordmark`](crates/pyle/src/components/brand.rs)) |

A component that brings in a new term defines it in its rustdoc and adds
it here.

## Development

See [AGENTS.md](AGENTS.md) for development commands.

### Prerequisites

- [Rust toolchain](https://rustup.rs/) (MSRV: 1.95)
- [prek](https://github.com/j178/prek) for pre-commit hooks: `cargo install prek && prek install --overwrite`

### Build and test

```bash
cargo build
cargo nextest run
cargo theoria serve   # the component gallery, http://localhost:8081
(cd crates/site && trunk serve)  # pyle's own landing page, http://localhost:8080
```

`cargo theoria` builds the [theoria](https://github.com/padamson/theoria)
CLI in the workspace (`tools/gallery`), from the theoria commit
`Cargo.lock` pins, and runs it. Run it from the repository's root, where
`theoria.toml` is. The gallery also needs the `wasm32-unknown-unknown`
target and [Trunk](https://trunkrs.dev). The browser tests in
`crates/pyle-e2e` drive the gallery and pyle's own landing page in
Chromium, each built first; [AGENTS.md](AGENTS.md) has the commands.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or
  <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or
  <http://opensource.org/licenses/MIT>)

at your option.
