# Fonts for `pyle brand`'s tests

Cabin, from google/fonts (`ofl/cabin/Cabin[wdth,wght].ttf`), under the SIL
Open Font License (`OFL.txt`), cut down to the letters `AVHTaedgrlpy`, the
space, and the combining acute (U+0301), and so with no `é`:

- `cabin.ttf`: the variable font, with its `wght` (400 to 700) and `wdth`
  (75 to 100) axes.
- `cabin-bold.ttf`: a static instance at `wght` 700 and `wdth` 100, with
  no axes.
- `cabin-bold-no-cap-height.ttf` and `cabin-bold-cap-height-1300.ttf`:
  `cabin-bold.ttf` with its OS/2 cap height set to 0 and to 1300.
- `cabin-bold-no-outlines.ttf`: `cabin-bold.ttf` without its `glyf` and
  `loca` tables, so it has glyphs but no outlines.

Each is 2000 units to the em with a cap height of 1400, and Cabin kerns
`AV`. To cut them again from `Cabin[wdth,wght].ttf`:

```bash
uv run --no-project --with fonttools==4.55.3 --with uharfbuzz==0.45.0 python - <<'EOF'
from fontTools.subset import Options, Subsetter
from fontTools.ttLib import TTFont
from fontTools.varLib.instancer import instantiateVariableFont

def cut(font, dest):
    o = Options(); o.layout_features = ["*"]; o.name_IDs = ["*"]
    o.notdef_outline = True; o.drop_tables += ["DSIG"]
    s = Subsetter(o); s.populate(text="AVHTaedgrlpy \u0301"); s.subset(font)
    font.recalcTimestamp = False
    font["head"].modified = font["head"].created
    font.save(dest)

cut(TTFont("Cabin[wdth,wght].ttf"), "cabin.ttf")
bold = instantiateVariableFont(TTFont("Cabin[wdth,wght].ttf"), {"wdth": 100, "wght": 700})
cut(bold, "cabin-bold.ttf")

for cap, name in [(0, "no-cap-height"), (1300, "cap-height-1300")]:
    font = TTFont("cabin-bold.ttf")
    font["OS/2"].sCapHeight = cap
    font.recalcTimestamp = False
    font.save(f"cabin-bold-{name}.ttf")

font = TTFont("cabin-bold.ttf")
del font["glyf"], font["loca"]
font.recalcTimestamp = False
font.save("cabin-bold-no-outlines.ttf")
EOF
```
