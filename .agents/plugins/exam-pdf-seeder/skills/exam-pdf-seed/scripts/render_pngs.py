import argparse, pathlib, fitz

ap = argparse.ArgumentParser()
ap.add_argument("--prep-dir", required=True)
ap.add_argument("--dpi", type=int, default=110)
a = ap.parse_args()
prep = pathlib.Path(a.prep_dir)
out = prep / "png"
out.mkdir(exist_ok=True)
n = 0
for sub in ("case_study", "text_only", "has_image"):
    for pdf in sorted((prep / sub).glob("*.pdf")):
        with fitz.open(pdf) as d:
            for i, p in enumerate(d, 1):
                p.get_pixmap(dpi=a.dpi).save(out / f"{pdf.stem}_p{i}.png")
                n += 1
print("rendered", n, "->", out)
