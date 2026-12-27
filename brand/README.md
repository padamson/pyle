# pyle's brand

`wordmark.css` sets the wordmark's face, Commissioner. pyle's gallery
loads it (`theoria.toml`). The rest of the brand, its mark included, is the
`PYLE` `const` in `crates/pyle/src/components/brand.stories.rs`.

Commissioner is from google/fonts
(`ofl/commissioner/Commissioner[FLAR,VOLM,slnt,wght].ttf`), under the SIL
Open Font License (`fonts/OFL.txt`), cut down to ASCII and the letters of
πύλη, with its `wght` (100 to 900) and `FLAR` (0 to 100) axes:

- `fonts/commissioner.woff2`: what a page loads.
- `fonts-src/Commissioner.ttf`: the same font as `pyle brand` reads it.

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
