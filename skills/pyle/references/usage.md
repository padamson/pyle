# pyle usage

Each component gets an entry here when it lands: its signature, one line
of intent, and the mistake a first use makes.

## Styles and theme

- `<PyleStyles theme=Theme />`: puts pyle's stylesheet in the page.
  Mount it once, above the first component. `theme` is optional; the
  default is a plain look that follows the system's light or dark. It
  also takes a `Signal<Theme>`, for a page that changes its look while
  open: a change writes the stylesheet again and redraws nothing else.
- `Theme { palette, dark, radius, font }`, `Palette { page, surface,
  surface_strong, border, text, text_muted, accent, accent_hover,
  on_accent, link, code, planned, in_progress, done, syntax }`, and
  `Syntax { keyword, string,
  comment, constant, function, type_name }`:
  each color is a `&'static str` of CSS, written to `:root` as `--pyle-*`
  (`syntax`'s as `--pyle-syntax-*`, `type_name`'s as
  `--pyle-syntax-type-name`, `in_progress`'s as `--pyle-in-progress`).
  `radius` rounds a control's corners; a box, such as a code block's, has
  corners twice as round.
  `Palette` grows a field when a component needs a new color (the
  message of the commit that adds one says so), so a site that writes its
  palette out in full adds the field when it moves its pin.
  `dark: None` is a site that looks the same either way. To set one
  variable from CSS instead, write it outside any layer (or in a layer
  ranked above `pyle`); in `@layer base` or Tailwind's `@theme` it loses
  to the theme's value.
- First-use mistake: leaving the layer order out of the site's stylesheet.
  pyle's rules sit in `@layer pyle`, which is declared when `PyleStyles`
  runs, after the site's sheet, so it outranks the site's utilities unless
  the sheet names the order first. Tailwind v4: `@layer theme, base,
  components, pyle, utilities;` above `@import "tailwindcss";`. Hand-written
  layers: `@layer base, pyle, utilities;`.
- First-use mistake: a reset outside any layer, which outranks every rule
  of pyle's. Put it in a layer below `pyle`. One that zeroes padding takes
  the room the version menu keeps for its arrow, and the version runs under
  it.

## Page and sections

- `<LandingPage current>{sections}</LandingPage>`: the page, in the
  theme's page color, text color, and font, with the sections stacked top
  to bottom in the order given. `current` is the build the page is, the
  `Snapshot` the site parses from `SITE_VERSION`, the same one the version
  switcher takes; the sections read it from the page. Optional: `class`. It lays out nothing inside a
  section; each section sets its own width. On the `<body>` that holds it,
  it zeroes the margin and sets the page's color, and with a `dark` palette
  it sets `color-scheme: light dark` on the root.
- `<Hero title brand badges>{slots and links}</Hero>`: the opening
  section and the page's `<header>`, every part centered: the
  `Brand` as its lockup, the `title` (the `<h1>`), then the slots
  `<HeroTagline slot>` and `<HeroNote slot>` (prose: text, `<code>`, and
  links), the badges, and the children (links or buttons) in a row. Only
  `title` is required; a part not given is not drawn. Under a `brand`,
  which names the project, the title says what the project does in a few
  words; with no brand, the title is the name. Also takes `id`
  (default `hero`; the parts are `<id>-brand`, `<id>-title`,
  `<id>-tagline`, `<id>-note`, and `<id>-badges`) and `class`. A plain link
  in the row is underlined in the `accent`; a `ButtonLink` keeps its own
  look. The title is in `text`; a site that wants another color writes a
  rule for `#hero-title` in its own stylesheet, which outranks pyle's
  layer.
- `Badge { src, alt, href, shows }`: one badge image, in its link when
  `href` is `Some`. `shows` is `Shows::Always`, `Shows::OnDev`, or
  `Shows::OnRelease`: the hero draws the badges for the page's `current`,
  in the order given, and outside a `LandingPage` only the `Always` ones.
  A site writes its badges as a `const &[Badge]`, with the URLs as
  literals (`concat!` with `env!` builds one from a version the build
  knows).
- First-use mistake: checking `SITE_VERSION` in the site to pick a
  badge. Give both badges, each with its `shows`, and the page picks.
- `<ButtonLink href>{icon and words}</ButtonLink>`: a link drawn as a
  button, outlined (words in `text`, a border of the `accent` faded to
  half, the full `accent` under the pointer). `filled=true` is the call to
  action: words in `on_accent` on the `accent`, which turns `accent_hover`
  under the pointer. An `Icon` before the words sits 0.5rem from them.
  Optional: `class`. Anything else on the `<a>` (an `id` for a site's
  tests, `aria-label`, `title`) is spread with `attr:`, as in
  `attr:id="cta-docs"`.
- First-use mistake: more than one filled button in a row. The call to
  action is the one link a visitor should follow first; the rest are
  outlined.
- `<Section id title>{children}</Section>`: a titled part of the page
  below the hero, such as Install. `id` is what a link to it and a site's
  tests find it by; the heading's id is `<id>-title`, which names the
  section for assistive technology. The children follow the `<h2>` heading in a column
  64rem wide, 1rem apart (0.5rem under the heading). The section sets the
  margin of each part: respace one with a utility class or a rule outside
  any layer, since a margin in a layer below `pyle` loses to the section's. Optional:
  `narrow=true` (a 48rem column, for one column of text and code) and
  `class`.
- `<Prose>{text, <code>, <a>}</Prose>`: a paragraph of the site's words
  in `text_muted`, as wide as the column it is in. A code span is set in a
  monospace font and the `accent`; a link is underlined in the palette's `link`.
  Optional: `note=true` (0.875rem, in `text_muted` at 80%, for a detail under
  the part above it, such as the features under an install snippet) and
  `class`. Rich text is children, never an HTML string.
- `<CodeBlock code />`: code in a box on the palette's `code` color, in a
  monospace font, with its `<pre>` inside a `<figure>` (so a site's tests
  find `#install pre`). `code` is a `Code`: a string (or `Code::text(..)`)
  is plain text, drawn as written, and `Code::html(..)` is highlighted
  HTML (token spans, no `<pre>` around them), put in the page as
  written. Optional: `caption` (a label above
  the box, in capitals and the `accent`; empty draws none) and `class`. A
  line too long for the box scrolls inside it, and the box is a stop for
  the Tab key so the line can be scrolled from the keyboard.
- `<Figure caption>{drawing}</Figure>`: a `<figure>` with the children in a
  box on `surface`, then the caption, a sentence or two in `text_muted`
  that names the figure for assistive technology. Optional: `class`; an
  `id` goes on with `attr:id`. An `<img>` or `<svg>`, straight inside
  the box or in one element there, is centered, and drawn smaller when it
  is wider than the box; an SVG needs a `viewBox` for that, and one with
  no `width` fills the box. An SVG kept in a file is inlined with
  `<div inner_html=include_str!("..")></div>`. First-use mistake: an
  `<img>` of an SVG that reads `var(--pyle-text)`. An image cannot see the
  page's variables, so inline it, or give it colors of its own.
- `<StepPanel steps=vec![Step { label, code, image, alt }, ..] />`: a
  walkthrough, one step shown at a time. The labels are a numbered list
  of buttons (the panel writes the numbers), and the step picked shows its
  `code` (a `Code`, as in a `CodeBlock`) beside its `image`, or above it
  where the panel (not the window) has no room for two columns of 20rem. Previous and Next go through them in
  order. `alt` says what the image shows. The code and the image are
  18rem tall whatever they hold: longer code scrolls, and the whole image
  is drawn to fit. Every step is in the page, with `hidden` on all but the
  one shown, so a test finds a step by its button's name ("2. Pick the
  Python tab") and scopes to the section when a page has two panels.
  Optional: `class`. pyle does not check that the images exist; the site's
  Pages workflow puts them there. First-use mistake: a panel with no
  heading. It has none of its own, so put it in a `Section`.
- `<Callout id title>{parts}</Callout>`: a section whose `<h2>` and parts
  sit centered in a box with a border and a tint of the `accent`, for the
  one claim a page wants noticed. `id` names it as a `Section`'s does.
  Optional: `class`, which goes on the section and not on the box. Code in
  it, and the words inside a card, are not centered. First-use mistake: a callout
  inside a `Section`. It is a section itself, so write it beside them.
- `<Receipt title href>{words}</Receipt>`: a file a test run left, in a
  `Card` whose foot is a link that downloads it. The link's words come
  from the end of `href`: "Download .zip", or "Download" for a name with
  no extension. Put several in a `CardGrid`, in a `Callout`. Optional:
  `class`, and `attr:id`. The site's Pages workflow puts the files there;
  pyle does not check that they exist. First-use mistake: an `href` with a
  leading slash, which points every version at one folder. Write
  `receipts/trace.zip`, read against the page's own folder.
- `<CodeTabs tabs=vec![("Rust", Code::html(..)), ("Shell", "cargo
  run".into())] />`: several blocks of code behind a row of tabs, the
  first shown. Each tab is a `<button role="tab">` carrying its label as
  `data-lang` and `aria-selected`; the code is in a `<pre role="tabpanel">`
  named by the tab it shows. The arrow keys, Home, and End pick a tab and
  move the focus to it, and only the tab shown is a stop for the Tab key.
  Optional: `class`. With no tabs it draws nothing.
- First-use mistake: passing highlighted HTML as a bare string, which
  draws the markup as text. Wrap it in `Code::html`. The reverse, text
  from anywhere but the site's own build in `Code::html`, puts that text
  in the page as markup.
- `<Install repository packages=vec![Package::Library { name, releases, version }] />`:
  the line a visitor installs each package with, for the page's build:
  main's from the repository's main, under the caption "Unreleased:
  installs from main", and a release its own version, from crates.io
  (`Releases::CratesIo`) or from its tag (`Releases::GitTags`, `v0.1.0`).
  `Package` is `Library { name, releases, version }` (a `Cargo.toml`
  line, which from a tag carries the release's `version` too, so cargo
  deny does not read it as a wildcard; `version` is the crate's version on
  main, `env!("CARGO_PKG_VERSION")` in its own workspace, which main's
  line names the same way, or `""` to leave it out), `Tool { name, releases, binstall }` (`cargo install
  --locked`; `binstall` adds a `cargo binstall` line on a crates.io
  release), or `Action { path }` (the step that uses it; `path` is the
  folder of its `action.yml`, empty for the repository's root). It is
  `#[non_exhaustive]`: a `match` on one needs an arm for the rest. One
  package is drawn as a `CodeBlock`, several as `CodeTabs` labelled
  `Cargo.toml`, `Shell`, and `GitHub Actions`. Each line is highlighted
  as `pyle-highlight` highlights a snippet, in the theme's `syntax` colors.
  It draws no heading, so it goes in a `Section` (`#install pre` finds
  it). Optional: `commit`, a `Commit` (the page's
  `env!("SITE_COMMIT").parse().ok()`, which `pyle_build::emit()` sets in
  the site's `build.rs`; see Deploying), which main's lines then pin (`rev`,
  `--rev`, `@<commit>`); left out, they install from main. A release's
  lines pin their tag whatever the commit. And `class`.
- `InstallLine::new(repository, package).at(commit).then(example)`, then
  `.into()` a `Code`: the same line in a site's own `CodeBlock` or
  `CodeTabs` tab, for the page's build, with an example after it (a
  command after a tool, a step's `with:` inputs after an Action) that the
  site highlights in its build in the line's language. `at` and `then`
  are optional, and `package.label()` names the tab as `Install` would.
- First-use mistake: an `Install` outside the `LandingPage`, which knows
  no build, so every snapshot shows main's line.
- `pyle-highlight`, a site's build-dependency at the same commit as
  `pyle`: `pyle_highlight::snippets("snippets") -> Result<String, Error>` in
  `build.rs` turns each file in the folder into a constant of highlighted
  HTML (`install-dev.sh` is `INSTALL_DEV_SH`; a hidden file is left out,
  and a name that starts with a digit, or two files that make one name,
  is a `pyle_highlight::Error` naming the files), for the site to write to
  `OUT_DIR` and `include!`; `pyle_highlight::highlight(code, "rs")` does
  one string. Each token is a span of its kind's class
  (`pyle-token-keyword`, `pyle-token-type-name`), colored from
  `Palette.syntax`; the language is the file's extension, from bat's
  syntaxes (TOML among them), and one with no syntax there (Turtle) comes
  out as escaped text.
- First-use mistake: HTML from another highlighter, or from syntect's own
  `html` module, in `Code::html`. Its spans carry that theme's colors
  inline, which ignore the site's `Theme`. Highlight with `pyle-highlight`
  and set `Palette.syntax` instead.
- `<CardGrid columns>{cards}</CardGrid>`: `Card`s in rows, 1.25rem
  apart, each row as tall as its tallest card. `columns` is
  `Columns::Two` (the default: two to a row from 40rem wide, for cards
  that hold code), `Columns::Three` (three from 40rem), or `Columns::Four`
  (two from 37rem, four from 56rem); a narrower grid has one to a row.
  The widths are the grid's, not the window's: four columns in a narrow
  section are two. The cards are in an element inside the grid's own, so a
  test finds them with `#rules .pyle-card`, not `#rules > .pyle-card`, and a
  `class` places the grid (a margin, a width) but does not set its columns
  or gap. A
  card is no wider than its column: a long line of code scrolls inside
  it. In a `Section` the grid sits 1.5rem under the part above it.
  Optional: `class`, and anything else (`attr:id="rules"`) spread with
  `attr:`.
- `<Card title>{parts}</Card>`: one item of a grid, a box on the
  `surface` with corners three times the theme's radius and a border of
  the `accent` at 30%. `title` is an `<h3>` in the `accent`, 1rem and
  semibold; the parts follow it 1rem apart (0.25rem under the title), in
  0.875rem text, their own margins zeroed. `<CardFoot slot>{..}</CardFoot>`
  among the parts is drawn last, at the card's bottom, so the feet of a
  row end on one line (a foot of more lines starts higher). Optional: `class`, and `attr:id` for a site's tests.
- First-use mistake: passing a signal to a foot without a closure.
  Leptos calls a slot's children in the card's untracked body, as it does
  a component's children, so the foot reads `{move || ..}` to follow it.
- `<FeatureCard title>{words}</FeatureCard>`: one feature, in a `Card`'s
  box with a 1.125rem title. The words (`Prose`) come first, then
  `<FeatureLinks slot>{links}</FeatureLinks>`, a row of `<a>`s in 0.75rem
  semibold in the palette's `link`, then a `<CardFoot slot>` with the
  feature's code. `unreleased=true` marks a feature on main's build and
  in no release yet: an Unreleased `Pill` (`data-unreleased-badge`) on
  the title's baseline, and a release's page (the `LandingPage`'s
  `current`) leaves the card out; main's page and a card outside a page
  draw it. Optional: `class`, and `attr:id="feature-..."` for a site's
  tests. A features section is `<Section id="features" title="What you
  get">` around a `CardGrid` of them, with no component of its own.
- `<Pill>{words}</Pill>`: a word or two in a `<span>` with round ends, in
  capitals in the `accent` on the accent at 10%, inside a border of it at
  50%, sitting in the line of text around it. Its ends follow the theme's
  radius: round for any radius above zero, square for zero. Optional:
  `class`, and a data attribute for a site's tests
  (`attr:data-unreleased-badge=""`).
- `Brand { name, mark, small_mark, mark_size, class, wordmark, gap }`: a site's
  brand, as a `const`. `mark`, and the optional `small_mark` for a
  favicon's size, are SVG path data on a 24-unit square;
  `wordmark` is `&[WordmarkPart { text, class, axes, accent }]`, each part's
  letters with the class the brand's stylesheet sets its face on, in the
  `accent` or in `text`; `axes` sets a variable font's axes, as in
  `&[("wght", 700.0)]`, replacing the
  stylesheet's `font-variation-settings` whole (`&[]` leaves them); `class` goes on the wordmark's outer element;
  `mark_size` (the mark's height beside the letters) and `gap` (between
  the two) are `em` lengths. The faces are the brand's: the site loads
  its `brand/wordmark.css` and fonts in `index.html` and in
  `theoria.toml`, and outside pyle's layer they outrank pyle's colors.
- `<Mark brand />`: the mark alone, in the color of the text around it,
  an image named by `brand.name`. Optional: `small` (draws the brand's
  `small_mark`, a simpler mark for a favicon's size, where it has one),
  `size` (1.25em when unset)
  and `class`.
- `<Wordmark brand />`: the wordmark's parts in a `<span>` with
  `pyle-wordmark`, the brand's `class`, then the site's `class`; an
  accent part carries `pyle-wordmark-accent` before its own class. One
  image named by `brand.name`.
- `<Lockup brand />`: the mark, in the `accent` and `mark_size` tall,
  then the wordmark, `gap` apart, as one image named by `brand.name`
  (both parts hidden from assistive technology). Optional: `size` (the
  letters' size; unset, the text around it) and `class`.
  "Brand/Shape the lockup" (in `pyle::playgrounds()`) sets a brand's wordmark, spacing,
  and colors by hand, with a Copy button for the result as Rust.
- Designing a mark: keep the design in the project's repo, not in the
  `Brand`. Write a function that draws the mark as path data from its
  settings, a theoria story that puts them on sliders (with
  `pyle::in_each_palette`, under pyle's `stories` feature, for light and
  dark side by side), and a script that writes the chosen mark's path data
  for the `const` to `include_str!`, then calls `pyle_brand::draw` with
  the new mark (`Brand { mark, ..BRAND }`: the `const` still holds the one
  the script was built with). The
  user shapes the mark in the story and Copy gives the settings to keep.
  pyle's own is the example: `gate.rs` and `gate.stories.rs` in
  `crates/pyle/src/components/`, and `crates/pyle-brand/examples/pyle.rs`.
- `pyle_brand::draw(&brand, &theme, &[font], dir)` (the `pyle-brand` crate,
  for that script): writes `mark.svg` (the mark in the light accent),
  `favicon.svg` (the `small_mark`, or else the mark, in the light accent,
  and in the dark one under `prefers-color-scheme: dark`), and
  `lockup-light.svg` and `lockup-dark.svg` (the lockup with its letters as
  outlines) into `dir`, and returns their paths. Give one font per
  wordmark part, a TrueType or OpenType file; a woff2 is refused, so
  point at the font it was made from. A part with no `axes` is drawn at
  its font's defaults, whatever the stylesheet says. Parts side by side in one font at
  the same axes are shaped together, so a pair is kerned across them. A
  blank name, a mark that is not path data, a length not from 0 to 100
  `em`, no parts, a color that is not hex, an axis the font lacks or sets
  out of range, or a letter the font lacks or has no outline for is
  refused, and nothing is written. The site's `index.html` links
  `favicon.svg`.
- `<Icon path />`: one glyph from SVG path data on a 24-unit square,
  filled in the color of the text around it. `pyle::icons` holds the ones
  pyle's sections use (`GITHUB`, `DOCS_RS`, `TICK`, `BOX`, `CLOSE`, `CHEVRON_DOWN`); a
  site's own mark is its path data. Optional: `size` (a CSS length; 1.25em
  when unset), `label` (unset, the icon is decoration and hidden from
  assistive technology; set, it is an image with that name), and `class`.
  A `size` outranks a class, so an icon sized from `class` leaves `size`
  unset. An icon has no margin: the space beside it is its container's,
  and a hero's link sets a gap between an icon and its words.
  "Icon/Playground" in pyle's gallery tries path data before it goes in.
- A page is pyle's sections and nothing else. A section the site needs and
  pyle lacks is built in pyle first, with stories and tests.
- First-use mistake: wrapping sections in the site's own `<div>`s for
  spacing or width. Each section owns its spacing; a site that needs
  different spacing asks for a setting on the component.

## Designing a theme

- By hand: add `pyle::playgrounds()` to the site's gallery,
  `theoria serve`, then the story
  "Theme/Playground" at http://localhost:8081. One control per field (a
  color picker per palette field, the radius as a slider in rem, the font
  as CSS text, and `dark` as a group with a switch, off at the start, whose
  fields start at the default theme's dark palette); under the
  controls the panel shows the `Theme` as Rust, with a Copy button.
- As an agent: write the `Theme` in the site, then check it where the site
  shows it, in the site's theoria gallery (below) or the built site. The
  fields and what draws with each: `page` behind the whole page, with the
  hero's lockup (mark and accented wordmark parts in `accent`, the rest
  in `text`), title (`text`), tagline (`text_muted`), note (`text_muted`
  at 60%), and links (`accent`) on it; `surface` behind a bar and a figure, `surface_strong` behind a control on it,
  `border` around both and above the footer, `text` and `text_muted` (labels) on `surface`,
  `text_muted` for prose, a figure's caption, the footer's links, and (at 80%) a note,
  `accent` for a notice and its link, a section's heading, code in
  prose, the step shown, a step panel's Previous and Next, and a filled
  button (faded, an outlined one's border, a callout's border and tint,
  and the tint behind the step shown),
  `accent_hover` for a notice's or the hero's link, Previous and Next, and
  a filled button under the pointer, `on_accent` for a filled button's words, `link`
  for a link in prose or a receipt, which turns `text` under the pointer (as a link in
  the footer's row does), and `code`
  behind a code block, whose plain text is in `text`, with its border
  (faded), its caption, and the tab shown in `accent`, and the other tabs
  and the box's scroll bar in `text_muted`. Highlighted code's tokens are
  in `syntax`: `keyword` (also `pub`, `let`, `and`, Rust's `u32`, and a
  YAML key), `string` (a JSON key too), `comment`, `constant` (a number,
  `true`, an escape), `function`, and `type_name`. Check the contrast of `text`, `text_muted`, `accent`, and
  `link` against both `page` and `surface`, of `text` and each `syntax`
  color against `code`, of `text` against `surface_strong`, and of
  `on_accent` against `accent` and `accent_hover`. A roadmap's
  statuses are in `planned`, `in_progress`, and `done` (its words, its
  border, and a tint of it), `done` also fills Now's bar and colors a met
  criterion's tick, and its criteria open on `surface`: check each status
  color against `surface`. A site that wants a status to match another
  color writes the same value.
  Nothing in pyle checks it.
- `pyle::playgrounds()`: "Theme/Playground" and "Brand/Shape the lockup",
  which a new site chains onto `stories_for` in its gallery to design its
  `Theme` and `Brand`. They start on pyle's, Copy gives each as Rust for a
  `const` (import `Brand`, `Palette`, `Syntax`, and `WordmarkPart`), and the
  site takes them out once it has both. Replace or turn off `small_mark`
  too, and turn `dark` on for a dark palette: Copy otherwise keeps pyle's
  small mark and drops the dark look. The README's
  "Starting a site" has a new site's files.
- `StorySite { prefix, theme, brand, ..StorySite::default() }` and
  `pyle::stories_for(site) -> theoria::Stories` (the
  `stories` feature): every component in each state, under the site's
  theme, for the site's own gallery. Pass the same `Theme` the site hands
  to `PyleStyles`, and the same `Brand` the site draws, so the gallery
  cannot drift from the site. The brand's stories draw it in each of the
  theme's palettes side by side.
- First-use mistake: copying the site's palette into a second `Theme` for
  the gallery. Make it one `const` and use it in both.

## Footer

- `<Footer license links>{words}</Footer>`: the page's `<footer>`, last in
  a `LandingPage`. In order: the links in a row (a `<nav>`), the children
  (`Prose`: credits, or a disclaimer), and "Licensed under {license}.",
  so `license` takes no period. Only `license` is required; a part not
  given is not drawn. It adds nothing else to the license's line: a site
  that says what it is built with says so in its words. Also takes `id`
  (default `footer`; the parts are `<id>-links` and `<id>-license`) and
  `class`. On a page shorter than the window it sits at the window's
  bottom. The links are in `text_muted` with no underline, and in `text`
  under the pointer.
- `FooterLink { label, href, shows }`: one link, drawn on the builds
  `shows` names, as a `Badge` is, and outside a `LandingPage` only when
  it is `Shows::Always`. A site writes them as a `const &[FooterLink]`.
- First-use mistake: checking `SITE_VERSION` to leave out a link to
  crates.io or docs.rs. Give the link `Shows::OnRelease`.

## Roadmap

- `<Roadmap built=roadmap::Roadmap prefix=Prefix repository />`: the
  roadmap section, with `built` the site's own `roadmap.json` (read with
  `pyle::roadmap::Roadmap::from_json`) and `repository`
  `https://github.com/<owner>/<repo>`, which an item's issue
  (`/issues/<n>`), a met criterion's test (`/blob/main/<path>`), and the
  changelog (`/blob/main/CHANGELOG.md`) are linked under. Optional: `id`
  (default `roadmap`), `title` (default `Roadmap`), and `class`. Inside a
  `LandingPage` on a release it reads main's roadmap from
  `<prefix>/dev/roadmap.json` and says it is main's; on main's build, and
  outside a page, it shows `built`. It draws nothing under its heading on
  a release until that read settles.
- `<RoadmapBoard roadmap=Signal<Option<roadmap::Roadmap>> repository />`:
  the same section with the roadmap passed in. Also takes `from_main`,
  which adds the words saying it is main's.
- `roadmap.json`: `milestone`, `next_milestone`, optional `themes` (a few
  words per version; Now and Next show their milestone's), and `items`,
  each with `id` (`roadmap-<now|next|later>-<slug>`), `title`, `blurb`,
  `horizon` (`now`, `next`, `later`), and optional `status` (`planned`,
  the default and left out, `in-progress`, `done`; only a Now item is
  started), `issue` (a number), and `acceptance`, a list of `{criterion,
  test, done}`, `test` as `<path>.rs::<function>` from the repository's
  root and `done` left out when false. Tick a criterion in the commit
  that adds its test. An item in progress shows "x of y criteria met"
  from the ticks.
- `pyle::roadmap::check(text) -> Result<Vec<Problem>, NotARoadmap>`:
  what is wrong with the site's own file, empty when it is right. Run it
  in the site's `build.rs` (pyle's own site does) or a test. It reads no
  other file, so it cannot see whether a ticked criterion's test exists.
  `pyle::roadmap::read(text)` is the same check, and gives the roadmap it
  read with the problems.
- `pyle roadmap check <roadmap.json> [--root DIR] [--lane DIR]...
  [--skip DIR]...`: the shape check, plus the repository, from `--root`
  (default `.`).
  - A ticked criterion's test must be a test function in the file it
    names: one with an attribute whose last name holds `test` (`test`,
    `tokio::test`, `wasm_bindgen_test`, `rstest`, `test_case`), directly
    or under a `cfg_attr`, or one written that way inside a macro call
    (`proptest! { #[test] fn ... }`). `quickcheck` and other names
    without `test` are not seen.
  - It must not be `#[ignore]`d (a `cfg_attr` ignore counts, whatever its
    condition) unless it is in a lane: a folder whose ignored tests a
    workflow step in `.github/workflows` runs. A step runs a lane when
    one of its lines holds `--run-ignored` (with any value but
    `default`), `--include-ignored`, or `--ignored`, and either names the
    folder or a file directly in it (`--manifest-path
    crates/site-e2e/Cargo.toml`), or the step's `working-directory` or a
    `cd` in it is the folder. A `-p <package>`, a name filter, a script,
    or a reusable workflow does not name one, and neither does a folder
    above the one the step runs, or the root.
  - A `--lane` no workflow runs is a problem, and so is an ignored test
    outside every lane with no `#[ignore = "reason"]`.
  - It reads every `.rs` file except under a `--skip` folder (vendored
    crates, a submodule), a hidden folder, or cargo's build folder (a
    `target` beside a `Cargo.toml`), and follows no symlink. A file that
    does not parse, or is not UTF-8, holds no test: it is a problem only
    when a ticked criterion names it.
  - It exits 1 with each problem on stderr, and 1 when it cannot read a
    file. Run it in a test or a CI step; passing plus green CI means
    every ticked test passed.
- The section keeps the ids and attributes the sites' tests read:
  `roadmap-now`, `roadmap-next`, `roadmap-later`, each item's `id`,
  `roadmap-progress`, `roadmap-current`, `data-status`,
  `data-criterion`, `data-criteria-button`, and `data-roadmap-theme`.
- First-use mistake: ticking an item `done` with a criterion still open,
  or writing `"done": false` or `"status": "planned"` out; `check` names
  each.

## Version switcher

- `<VersionSwitcher current=Snapshot prefix=Prefix />`: the version bar,
  with the site's `versions.json` fetched from under `prefix`. Optional:
  `dev_notice` (what it says on main's build) and `class`.
- `<VersionBar current prefix manifest=Signal<Option<Manifest>> />`: the
  same bar with the manifest passed in, for a story, a test, or a site that
  reads the manifest itself. Also takes `on_select`, called with the
  picked `Snapshot` in place of opening it; the menu then stays on the
  build being viewed.
- `version_options(current, manifest)` and `notice(current, manifest)`:
  what the bar lists and says, as plain values, for a site that wants its
  own markup.
- `current` is the build's `SITE_VERSION` parsed as a `Snapshot`: `dev`, or
  a version with no `v`.
- The bar keeps the ids `version-switcher` and `version-select`, so a page
  holds one.
- The menu is pyle's own box with a chevron, not the platform's control,
  so it looks the same in every browser and takes the theme's radius in
  Safari too.
- A page the browser restores from its back/forward cache shows its own
  build in the menu again, so the site needs no `pageshow` handler.
- First-use mistake: mounting the bar without `PyleStyles`, which leaves it
  unstyled.

## Deploying

- `pyle_build::emit()` in the site's `build.rs`, from `pyle-build`, a
  build-dependency at the same commit as `pyle`: checks `SITE_VERSION`
  (`dev` when unset) and `SITE_COMMIT` (the checkout's `HEAD` when unset or
  empty) and passes both to the page, which reads
  `env!("SITE_VERSION").parse::<Snapshot>()` and
  `env!("SITE_COMMIT").parse::<Commit>().ok()` (empty, so `None`, in a copy
  of the site outside git, or before its first commit). A value that is not a snapshot or a full commit
  fails the build. A `build.rs` that also reads files of its own prints
  `cargo:rerun-if-changed` for each, since this call prints some and cargo
  then watches only what is named.
- `uses: padamson/pyle/snapshot@<sha>` in the build job, before the
  build: names the snapshot from the ref the workflow runs on, a release
  from its `vX.Y.Z` tag and `dev` from anything else. Its outputs are
  `version` (the build's `SITE_VERSION`), `public-url` (Trunk's
  `--public-url`), `folder` (the deploy action's `snapshot`), and `deploy`
  (`false` on a pull request, or any branch but `main` or the one its
  `branch` input names, which is built and not deployed). Test it as
  `if: steps.<id>.outputs.deploy == 'true'`, since the string `'false'` is
  truthy. A tag that is not a release fails. A site on its own
  domain gives both actions `prefix: /`.
- `uses: padamson/pyle/deploy@<sha>` with `build` and `snapshot` (`dev`,
  or a release with or without its `v`): puts the build in `dev/` or
  `v<version>/` on `gh-pages`, rewrites `versions.json` and the root
  redirect, and pushes. The header of `deploy/action.yml` at that commit
  says what the job needs (permissions, a per-ref concurrency group); its
  inputs say the rest. Pin it to the same commit as the site's `pyle`
  dependency.
- Without GitHub Actions: `pyle add <build> --as <dev|X.Y.Z> --site <dir>
  --prefix /<repo> --title <name>` on a checkout of the branch, then
  commit and push it yourself. `pyle --help` has the rest.
- First-use mistake: building the site for the wrong URL. Each snapshot is
  served from its own folder, so the build's public URL is that folder
  (`trunk build --public-url /<repo>/dev/`, or `/<repo>/v1.2.0/`), with
  `SITE_VERSION` set to the same snapshot. A build made for `/` deploys
  and then loads none of its assets.
- First-use mistake: one `concurrency` group for every deploy, which can
  cancel a release's pending deploy without a failure to show for it.

## Terms

The design terms pyle uses, defined in each type's rustdoc and in the
README's Terms list. A component that brings in a new one adds it to both
and here.

- **acceptance criterion**: one thing that must be true for a roadmap
  item to be done, and the test that proves it (`roadmap::Criterion`).
- **accent**: the one color used for emphasis (`Palette::accent`).
- **badge**: a small image that states one fact about the project, such
  as its version on crates.io or whether its CI passes (`Badge`).
- **brand**: how a project is drawn where it is named: its mark, its
  wordmark, and the lockup of the two (`Brand`).
- **button link**: a link drawn as a button, outlined, or filled for the
  call to action (`ButtonLink`).
- **call to action**: the one link on a page a visitor should follow
  first, drawn as a filled button (`ButtonLink`, with `filled`).
- **callout**: a section set off from the others in a tinted box, for the
  one claim a page wants noticed (`Callout`).
- **caption**: a short label above a block of code that says what the
  code is (`CodeBlock`, with `caption`).
- **card**: one item of a grid, in a box set off from the page (`Card`).
- **card grid**: cards in rows, a set number to a row once the grid is
  wide enough (`CardGrid`).
- **chevron**: a V-shaped arrow (`icons::CHEVRON_DOWN`).
- **code block**: lines of code set apart from the words around them, in
  a box and a monospace font (`CodeBlock`).
- **column**: one of a roadmap's three lists: Now, what the next release
  holds; Next, the one after; and Later, what is under consideration
  (`roadmap::Horizon`).
- **favicon**: the small image a browser shows for a site in its tab
  and its bookmarks: the brand's mark, drawn by `pyle_brand::draw`.
- **feature card**: one feature of a project in a card, with its code,
  marked when it is unreleased (`FeatureCard`).
- **figure**: a drawing or an image in a box, over a caption that says
  what it shows (`Figure`).
- **foot**: what a card holds at its bottom, ending on one line with the
  feet of the cards beside it (`CardFoot`).
- **footer**: the last part of a landing page: links, what the site says
  about itself, and the project's license (`Footer`).
- **glyph**: a small drawn symbol, such as an arrow or a project's logo; a
  brand's is SVG path data (`Brand::mark`).
- **hero**: the opening section of a landing page (`Hero`).
- **highlighted code**: code drawn with each token in its own color, set
  by the site's build before the page loads (`Syntax`).
- **icon**: a glyph drawn in the color of the text around it (`Icon`).
- **install line**: the line a visitor installs a package with, for the
  build the page is: main's from main, at the build's commit where the
  site gives it, and a release its own version (`Install`,
  `InstallLine`).
- **lockup**: a brand's mark and wordmark side by side, as one image
  (`Lockup`; `pyle_brand::draw` writes it as SVG).
- **mark**: a brand's glyph, drawn alone or beside its wordmark (`Mark`).
- **milestone**: the release a roadmap column is building toward
  (`roadmap::Roadmap::milestone`).
- **note**: a paragraph of prose that adds a detail to the part above it
  (`Prose`, with `note`).
- **package**: one thing a project ships for a visitor to install: a
  library, a tool, or a GitHub Action (`Package`).
- **palette**: the named colors a theme gives a site (`Palette`).
- **pill**: a word or two in a small label with round ends (`Pill`).
- **popover**: a box drawn over the page, which Escape, a click outside
  it, or its close button closes (`RoadmapBoard`'s criteria).
- **prose**: running text, as opposed to a heading, a list, or a block of
  code (`Prose`).
- **receipt**: a file a run of the project's tests left, such as a trace,
  in a card with a link to download it (`Receipt`).
- **roadmap**: what a project is building now, next, and later, from its
  `roadmap.json` (`Roadmap`, `pyle::roadmap`).
- **section**: one titled part of a landing page (`Section`).
- **status**: where a Now item stands: planned, in progress, or done
  (`roadmap::Status`, `Palette::done` and its siblings).
- **step panel**: a walkthrough shown one step at a time, each step's code
  beside an image of what it saw (`StepPanel`).
- **surface**: a background a bar or a panel sits on (`Palette::surface`).
- **tab**: one of a row of labels above a box; picking it shows its
  content there (`CodeTabs`).
- **tagline**: what a project does, in a sentence or two under the
  hero's title (`HeroTagline`).
- **theme**: a site's whole look (`Theme`). In a roadmap, a milestone's
  theme is instead the few words on what that release is about
  (`roadmap::Roadmap::themes`).
- **token**: one piece of highlighted code that takes a color of its own:
  a keyword, a string, a comment, a constant, or a function's or a type's
  name (`Syntax`).
- **unreleased**: on main's build and in no release yet; a release's page
  leaves an unreleased feature out (`FeatureCard`).
- **wordmark**: a project's name set in its brand's faces, in parts, each
  in the `accent` or in `text` (`Wordmark`).
