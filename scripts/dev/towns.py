"""Makes src-tauri/src/here/towns.txt anew from GeoNames. Run it in a folder with cities15000.zip, countryInfo.txt and timeZones.txt of
https://download.geonames.org/export/dump/:  python towns.py <path of towns.txt>"""
import sys, zipfile

THE = {"GB", "US", "NL", "AE", "PH", "BS", "GM", "MV"}  # "in the United Kingdom"
PARTS = ("PPLX", "PPLH", "PPLQ", "PPLW")  # a part of a town, or one that is gone
towns = [l.split("\t") for l in zipfile.ZipFile("cities15000.zip").read("cities15000.txt").decode().split("\n") if l]
towns = [t for t in towns if t[7] not in PARTS and (int(t[14]) >= 25000 or t[7] == "PPLC")]
lands = [l.split("\t") for l in open("countryInfo.txt", encoding="utf8") if not l.startswith("#")]
zones = [l.split("\t") for l in open("timeZones.txt", encoding="utf8") if "/" in l]
out = ["# Towns, countries and time zones from GeoNames (geonames.org), CC BY 4.0. Towns with 25,000 people or more, and every capital. Made by scripts/dev/towns.py."]
out += [f"C|{c[0]}|{'the ' if c[0] in THE else ''}{'Netherlands' if c[0] == 'NL' else c[4]}" for c in lands]
out += [f"Z|{z[1]}|{z[0]}" for z in zones]
out += [f"{t[1].replace('|', ' ')}|{t[8]}|{float(t[4]):.2f}|{float(t[5]):.2f}" for t in sorted(towns, key=lambda t: (t[8], t[1]))]
open(sys.argv[1], "w", encoding="utf8", newline="\n").write("\n".join(out) + "\n")
