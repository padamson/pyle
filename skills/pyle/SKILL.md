---
name: pyle
description: Use when a Leptos landing-page site depends on the pyle crate (a `pyle` git dependency in its `Cargo.toml`), when adding or changing a landing-page component such as the version switcher, a hero, code tabs, or the roadmap, when a site needs a section pyle does not have yet, or when deploying such a site's versions or writing its Pages workflow.
license: MIT OR Apache-2.0
metadata:
  version: "0.33.0"
  internal: true
---

# pyle

<!--
Hidden from installers (`metadata.internal: true`) until the first
component's API settles; nothing loads it yet. Bump `metadata.version` on
every content change.
-->

## When to use

A Leptos site builds its landing page from pyle, or needs a section that
pyle does not have yet.

## How it works

A site's landing page is made entirely of pyle components: section
components (the version switcher, a hero, a feature grid, code blocks and
tabs, the roadmap, the footer) inside a page component that frames them.
The site supplies its content, a `Theme` (which sets CSS variables), the order of its sections, and settings on each component,
and composes them. A section a site needs and pyle lacks is built in pyle
first, even for one site; the site does not write its own markup or CSS
for it. The page frame (`LandingPage`), the version switcher, the hero (with its
`Badge`s), `Icon` (a
glyph for the sections and the site to draw), `Section` (a titled part of
the page), `Prose` (its paragraphs), `CodeBlock` (code in a box),
`CodeTabs` (several blocks behind a row of tabs), `Install` (the line
each package installs with, for the page's build; `InstallLine` puts it
and an example in a site's own code block or tab), `ButtonLink` (a link
drawn as a button), `Card` and `CardGrid` (items in a box, in rows),
`FeatureCard` (a feature in a card, marked when it is unreleased),
`Figure` (a drawing or an image over its caption), `StepPanel` (a
walkthrough, each `Step`'s code beside an image of what it saw), `Callout` (a claim in
a tinted box) with its `Receipt`s (files a test run left, to download), `Pill` (a small rounded label), `Mark`, `Wordmark`, and `Lockup` (a
site's `Brand`, drawn), `Roadmap` (Now, Next, and Later from a
`roadmap.json`), and `Footer` (links, credits, and the license) are in
pyle so far, with `pyle-highlight`,
which highlights a site's code snippets in its build for `CodeBlock`,
`CodeTabs`, and `StepPanel` to draw in the theme's `syntax` colors; the rest arrive one at
a time. The design terms are defined in the Terms section of
`references/usage.md`.

pyle's styles are its own CSS, with no Tailwind, in the cascade layer
`pyle`. A site mounts `<PyleStyles theme=.../>` once. While a site still
has CSS of its own (during its move to pyle), it names the layer order in
its stylesheet, so its utilities outrank pyle and pyle outranks its
reset.

Sites depend on pyle through git, pinned to a commit; it is not on
crates.io. A site that moves the pin and builds pyle's `stories` feature
also runs `cargo update -p theoria`, since its `Cargo.lock` keeps the
theoria commit it had, and pyle's stories may need a newer one. The
`stories` feature also brings `pyle-highlight`, since pyle's stories
highlight their code in the browser, so it goes on in the site's gallery
build only, never in the build of its page.

A site deploys each version as its own folder, `dev/` for main's build and
`v<version>/` for a release, on the branch that serves it. pyle writes the
`versions.json` the switcher reads and the root redirect beside them: a
GitHub workflow uses pyle's two actions (`padamson/pyle/snapshot@<sha>`
names the snapshot it builds, `padamson/pyle/deploy@<sha>` deploys it), and
anything else runs the `pyle` binary on a checkout of that branch. The
site's `build.rs` calls `pyle_build::emit()`, which tells the page which
version it is and the commit it is made from.

- [`references/usage.md`](references/usage.md): the API surface.
