# pyle's brand

pyle is from the Greek for gate, so its mark is one. This folder holds the
wordmark's font and stylesheet, and the files drawn from the design, which
is an example to copy for a project's own:

- `crates/pyle/src/components/gate.rs`: `Gate`, which draws a gate as SVG
  path data from its settings, and `MARK`, the settings pyle's mark has now.
- `gate.stories.rs`, beside it: the playground, with each setting on a
  slider.
- `crates/pyle-brand/examples/pyle.rs`: the script that writes the files.

To change the mark:

1. `cargo theoria serve`, then open "Brand/Shape the mark" at
   http://localhost:8081, shape it, and press Copy.
2. Paste the settings into `MARK`.
3. `cargo run -p pyle-brand --example pyle`, and commit what it writes:
   `mark.path` and `small-mark.path`, which `pyle::PYLE` includes, and
   `mark.svg`, `favicon.svg`, `lockup-light.svg`, and `lockup-dark.svg`.
   Tests fail while any is out of date.

The wordmark's settings and the space beside the mark are in `PYLE`, in
`crates/pyle/src/components/brand.rs`, and "Brand/Shape the lockup" has their
sliders. Copy only `wordmark`, `mark_size`, and `gap` from there, since
`PYLE` includes its marks from the `.path` files, and run the script
after. A change of shape, not of
settings, is an edit to `Gate`: describe it to an agent, or write it, and
give it a slider.

## The font

`wordmark.css` sets the wordmark's face, Commissioner. pyle's gallery
loads it (`theoria.toml`), and so does its landing page
(`crates/site/index.html`).

Commissioner is from google/fonts
(`ofl/commissioner/Commissioner[FLAR,VOLM,slnt,wght].ttf`), under the SIL
Open Font License (`fonts/OFL.txt`), cut down to ASCII and the letters of
πύλη, with its `wght` (100 to 900) and `FLAR` (0 to 100) axes:

- `fonts/commissioner.woff2`: what a page loads.
- `fonts-src/Commissioner.ttf`: the same font as the script reads it.

To cut them again, from this folder:

```bash
uv run --no-project --with fonttools==4.55.3 --with brotli==1.1.0 python - <<'EOF'
from io import BytesIO
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

font = instantiateVariableFont(TTFont("Commissioner[FLAR,VOLM,slnt,wght].ttf"), {"slnt": 0, "VOLM": 0})
# Read back, since the instancer leaves glyphs the subsetter cannot look up.
saved = BytesIO(); font.save(saved); font = TTFont(saved)
o = Options(); o.layout_features = ["*"]; o.name_IDs = ["*"]
o.notdef_outline = True; o.drop_tables += ["DSIG"]
s = Subsetter(o); s.populate(text="".join(map(chr, range(32, 127))) + "πύλη"); s.subset(font)
font.recalcTimestamp = False
font.save("fonts-src/Commissioner.ttf")
font.flavor = "woff2"
font.save("fonts/commissioner.woff2")
EOF
```
