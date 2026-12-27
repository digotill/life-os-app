"""The fonts a person can pick in Settings > Wallpapers (src/lib/look/fonts.css), made from the free ones of Fontsource:
the Latin letters in two weights, and figures of one width behind `tabular-nums`, so that a clock moves nothing beside it.
    npm install @fontsource/grandstander ... (in any folder outside this one)
    pip install fonttools brotli
    python scripts/dev/fonts.py <folder with @fontsource/...> <output folder> comic-relief grandstander ...
All are under the SIL Open Font License 1.1 and reserve no font name. Their notices go to LICENSE-fonts beside them.
"""
import copy
import pathlib
import sys

from fontTools.ttLib import TTFont, newTable
from fontTools.ttLib.tables import otTables as ot

DIGITS = "0123456789"


def even_figures(font):
    """Adds a second set of figures, all as wide as the widest, reached by the feature tnum."""
    cmap, hmtx, glyf = font.getBestCmap(), font["hmtx"], font["glyf"]
    names = [cmap[ord(d)] for d in DIGITS]
    if len({hmtx[n][0] for n in names}) == 1:
        return
    gsub = font["GSUB"].table if "GSUB" in font else None
    if gsub and gsub.FeatureList and any(r.FeatureTag == "tnum" for r in gsub.FeatureList.FeatureRecord):
        return
    wide = max(hmtx[n][0] for n in names)
    order = list(font.getGlyphOrder())
    for n in names:
        glyph, (advance, left) = copy.deepcopy(glyf[n]), hmtx[n]
        by = (wide - advance) // 2
        if glyph.isComposite():
            for part in glyph.components:
                part.x += by
        else:
            glyph.coordinates.translate((by, 0))
        glyph.recalcBounds(glyf)
        glyf.glyphs[n + ".tnum"] = glyph
        hmtx[n + ".tnum"] = (wide, left + by)
        order.append(n + ".tnum")
    font.setGlyphOrder(order)
    glyf.glyphOrder = order

    if gsub is None:
        font["GSUB"] = newTable("GSUB")
        gsub = font["GSUB"].table = ot.GSUB()
        gsub.Version = 0x00010000
        gsub.ScriptList, gsub.FeatureList, gsub.LookupList = ot.ScriptList(), ot.FeatureList(), ot.LookupList()
        script = ot.ScriptRecord()
        script.ScriptTag, script.Script = "DFLT", ot.Script()
        script.Script.DefaultLangSys, script.Script.LangSysRecord = ot.DefaultLangSys(), []
        script.Script.DefaultLangSys.ReqFeatureIndex, script.Script.DefaultLangSys.FeatureIndex = 0xFFFF, []
        gsub.ScriptList.ScriptRecord, gsub.FeatureList.FeatureRecord, gsub.LookupList.Lookup = [script], [], []
    swap = ot.SingleSubst()
    swap.mapping = {n: n + ".tnum" for n in names}
    lookup = ot.Lookup()
    lookup.LookupType, lookup.LookupFlag, lookup.SubTable = 1, 0, [swap]
    gsub.LookupList.Lookup.append(lookup)
    record = ot.FeatureRecord()
    record.FeatureTag, record.Feature = "tnum", ot.Feature()
    record.Feature.LookupListIndex = [len(gsub.LookupList.Lookup) - 1]
    gsub.FeatureList.FeatureRecord.append(record)
    for s in gsub.ScriptList.ScriptRecord:
        for lang in [s.Script.DefaultLangSys, *(r.LangSys for r in s.Script.LangSysRecord)]:
            if lang:
                lang.FeatureIndex.append(len(gsub.FeatureList.FeatureRecord) - 1)


def main(source, out, names):
    out = pathlib.Path(out)
    notices = []
    for name in names:
        package = pathlib.Path(source) / "@fontsource" / name
        for weight in ("400", "700", "600"):
            file = package / f"files/{name}-latin-{weight}-normal.woff2"
            if not file.exists() or (weight == "600" and (out / f"{name}-700.woff2").exists()):
                continue
            font = TTFont(file)
            for upright in ("vhea", "vmtx"):  # for lines that run down the page: they do not know the new figures
                if upright in font:
                    del font[upright]
            even_figures(font)
            font.save(out / f"{name}-{'400' if weight == '400' else '700'}.woff2")
        notices.append((package / "LICENSE").read_text(encoding="utf-8").strip())
    (out / "LICENSE-fonts").write_text("\n\n\n".join(notices) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3:])
