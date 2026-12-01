#!/usr/bin/env python3
"""CLI-parameterized PDF splitter for exam dump PDFs (Phases 1-3).

Performs:
  1. Inspection (--dry-run) to locate question boundaries, case studies, and repeated watermarks.
  2. Trimming non-question head/tail pages (preserving any Case Study before Q1).
  3. Splitting each question into qNNN.pdf (duplicating shared boundary pages
     into both adjacent question PDFs), separating Case Studies into
     case_study/, classifying questions into text_only/ vs has_image/,
     optionally extracting non-watermark images as WebP, and writing manifest.json.
"""

from __future__ import annotations

import argparse
import hashlib
import io
import json
import math
import re
import sys
from collections import Counter
from pathlib import Path
from typing import Any


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Inspect, trim, split, and classify an exam dump PDF for AI extraction."
    )
    parser.add_argument("--input", required=True, help="Path to source exam PDF.")
    parser.add_argument(
        "--output",
        default=None,
        help="Output directory for split PDFs and manifest.json (defaults to <pdf_dir>/<pdf_stem>/prep alongside --input).",
    )
    parser.add_argument("--exam-id", required=True, help="Exam identifier slug (e.g., mb-330).")
    parser.add_argument(
        "--question-regex",
        default=r"(?m)^\s*(?:Question|QUESTION)\s*(?::|#)?\s*(\d+)\b",
        help="Regex with 1 capture group for question number.",
    )
    parser.add_argument(
        "--case-study-regex",
        default=r"(?im)^\s*(?:Topic\s+\d+\s*,\s*.*Case\s+Study.*|Case\s+[Ss]tudy\s*(?:[:\-].*)?|This\s+is\s+a\s+case\s+study\.)",
        help="Regex matching Case Study header or intro lines.",
    )
    parser.add_argument("--start-page", type=int, default=None, help="1-based first page to include (override).")
    parser.add_argument("--end-page", type=int, default=None, help="1-based last page to include (override).")
    parser.add_argument(
        "--max-questions",
        type=int,
        default=None,
        help="Optional cap on number of questions to export (useful for test runs).",
    )
    parser.add_argument(
        "--question-range",
        default=None,
        help="Optional inclusive question number range START-END (e.g., 1-20).",
    )
    parser.add_argument(
        "--watermark-min-pages",
        type=int,
        default=None,
        help="Minimum page appearances for an image hash to be treated as watermark/logo.",
    )
    parser.add_argument(
        "--min-image-px",
        type=int,
        default=40,
        help="Minimum width/height in pixels for an embedded image to count as content.",
    )
    parser.add_argument(
        "--extract-images",
        action="store_true",
        help="Extract non-watermark images into <output>/images/ as WebP files.",
    )
    parser.add_argument(
        "--webp-quality",
        type=int,
        default=85,
        help="WebP quality (1-100) when --extract-images is enabled.",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="Inspect PDF and print JSON summary to stdout without writing split files.",
    )
    return parser.parse_args()


def slugify(text: str) -> str:
    cleaned = re.sub(r"[^a-zA-Z0-9]+", "-", text.strip().lower()).strip("-")
    return cleaned[:48] or "case-study"


_CS_BOILERPLATE_MARKERS = (
    "case study",
    "not timed separately",
    "to answer the questions",
    "case studies might contain",
    "scenario that is described",
    "at the end of this",
    "make changes before you move",
    "to start the case",
    "to display the first question",
    "the content of the case",
    "as business requirements",
    "ready to answer a question",
    "deep dumps",
)


def extract_case_study_signature(
    page_records: list[dict[str, Any]], page_idx: int
) -> tuple[str, str]:
    """Return (label_slug, content_sig) from the Case Study body so identical headers with different content are never merged."""
    combined = "\n".join(
        page_records[idx]["visual_text"]
        for idx in range(page_idx, min(page_idx + 3, len(page_records)))
    )
    bg_match = re.search(
        r"(?im)^\s*(?:Background|Overview)\s*[-:]?\s*\n+([^\n]+(?:\n[^\n]+)?)",
        combined,
    )
    if bg_match:
        bg_text = " ".join(bg_match.group(1).split())
        norm = re.sub(r"[^a-z0-9]+", "", bg_text.lower())[:300]
        content_sig = hashlib.sha256(norm.encode("utf-8")).hexdigest()[:12]
        first_words = " ".join(bg_text.split()[:5])
        return slugify(first_words), content_sig

    body_lines: list[str] = []
    for p_off in range(0, 2):
        idx = page_idx + p_off
        if idx >= len(page_records):
            break
        for raw_line in page_records[idx]["visual_text"].splitlines():
            line = raw_line.strip()
            low = line.lower()
            if not line or len(line) < 20:
                continue
            if low.startswith(("http://", "https://", "question ", "answer:", "explanation:", "topic ")):
                continue
            if any(marker in low for marker in _CS_BOILERPLATE_MARKERS):
                continue
            body_lines.append(line)
            if sum(len(x) for x in body_lines) >= 450:
                break
        if sum(len(x) for x in body_lines) >= 450:
            break

    joined = " ".join(body_lines)
    norm = re.sub(r"[^a-z0-9]+", "", joined.lower())[:400]
    if not norm:
        norm = f"page-{page_idx + 1}"
    content_sig = hashlib.sha256(norm.encode("utf-8")).hexdigest()[:12]
    first_words = " ".join((body_lines[0] if body_lines else f"case-study-{page_idx + 1}").split()[:5])
    return slugify(first_words), content_sig


def parse_question_range(spec: str | None) -> tuple[int, int] | None:
    if not spec:
        return None
    m = re.match(r"^\s*(\d+)\s*-\s*(\d+)\s*$", spec)
    if not m:
        raise ValueError(f"Invalid --question-range '{spec}'. Expected START-END, e.g. 1-20.")
    lo, hi = int(m.group(1)), int(m.group(2))
    if lo > hi:
        raise ValueError(f"Invalid --question-range '{spec}': start > end.")
    return lo, hi


def visual_page_text(page: Any) -> str:
    """Extract page text sorted top-to-bottom, left-to-right so floating headers stay in reading order."""
    blocks = page.get_text("blocks") or []
    text_blocks = [b for b in blocks if len(b) >= 5 and isinstance(b[4], str) and b[4].strip()]
    text_blocks.sort(key=lambda b: (round(float(b[1]), 1), round(float(b[0]), 1)))
    return "\n".join(b[4].rstrip() for b in text_blocks)


def is_decorative_card_bg(raw_bytes: bytes, width: int, height: int, bbox_w: float) -> bool:
    """Detect solid-fill or thin-bordered decorative card/box background images."""
    if width <= 0 or height <= 0:
        return False
    try:
        from PIL import Image, ImageStat

        im = Image.open(io.BytesIO(raw_bytes)).convert("RGB")
        margin = min(8, width // 6, height // 6)
        inner = (
            im.crop((margin, margin, width - margin, height - margin))
            if width > 2 * margin and height > 2 * margin
            else im
        )
        max_inner_stddev = max(math.sqrt(max(0.0, v)) for v in ImageStat.Stat(inner).var)
        if max_inner_stddev < 2.0:
            return True

        if bbox_w >= 480 and abs(width - bbox_w) <= 3.0:
            max_full_stddev = max(math.sqrt(max(0.0, v)) for v in ImageStat.Stat(im).var)
            return max_full_stddev < 25.0
        return False
    except Exception:
        return False


def detect_watermark_hashes(doc: Any, min_pages: int) -> set[str]:
    """Identify image SHA-256 hashes repeated across many pages (logos/watermarks)."""
    appearances: Counter[str] = Counter()
    for page in doc:
        seen_on_page: set[str] = set()
        for img_info in page.get_images(full=True):
            xref = img_info[0]
            try:
                base_img = doc.extract_image(xref)
                digest = hashlib.sha256(base_img["image"]).hexdigest()
                seen_on_page.add(digest)
            except Exception:
                continue
        for digest in seen_on_page:
            appearances[digest] += 1
    return {h for h, count in appearances.items() if count >= min_pages}


def scan_pages(
    doc: Any,
    q_pattern: re.Pattern[str],
    cs_pattern: re.Pattern[str],
    watermark_hashes: set[str],
    min_px: int,
) -> list[dict[str, Any]]:
    """Scan all pages in visual reading order for question markers, case study headers, and real content images."""
    page_records: list[dict[str, Any]] = []

    for idx, page in enumerate(doc):
        text = visual_page_text(page)
        q_matches = [
            {"number": int(m.group(1)), "pos": m.start()}
            for m in q_pattern.finditer(text)
        ]
        cs_matches = [m.group(0).strip() for m in cs_pattern.finditer(text)]

        bbox_by_xref: dict[int, float] = {}
        try:
            for info in page.get_image_info(xrefs=True):
                xr = info.get("xref")
                bb = info.get("bbox")
                if xr and bb:
                    bbox_by_xref[xr] = float(bb[2]) - float(bb[0])
        except Exception:
            pass

        content_xrefs: list[dict[str, Any]] = []
        seen_xrefs: set[int] = set()
        for img_info in page.get_images(full=True):
            xref = img_info[0]
            if xref in seen_xrefs:
                continue
            seen_xrefs.add(xref)
            try:
                base_img = doc.extract_image(xref)
                w, h = base_img.get("width", 0), base_img.get("height", 0)
                if w < min_px or h < min_px:
                    continue
                digest = hashlib.sha256(base_img["image"]).hexdigest()
                if digest in watermark_hashes:
                    continue
                bbox_w = bbox_by_xref.get(xref, 0.0)
                if is_decorative_card_bg(base_img["image"], w, h, bbox_w):
                    continue
                content_xrefs.append(
                    {"xref": xref, "width": w, "height": h, "sha256": digest}
                )
            except Exception:
                continue

        page_records.append(
            {
                "page_index": idx,
                "page_number": idx + 1,
                "char_count": len(text),
                "visual_text": text,
                "question_numbers": [q["number"] for q in q_matches],
                "case_study_headers": cs_matches,
                "content_images": content_xrefs,
            }
        )

    return page_records


def build_question_spans(
    page_records: list[dict[str, Any]],
    start_idx: int,
    end_idx: int,
    q_pattern: re.Pattern[str],
) -> list[dict[str, Any]]:
    """Build inclusive page spans [p_start..p_end] for each detected question."""
    occurrences: list[tuple[int, int]] = []
    for idx in range(start_idx, end_idx + 1):
        for q_num in page_records[idx]["question_numbers"]:
            if not occurrences or occurrences[-1][0] != q_num:
                occurrences.append((q_num, idx))

    spans: list[dict[str, Any]] = []
    for i, (q_num, q_start) in enumerate(occurrences):
        if i + 1 < len(occurrences):
            next_start = occurrences[i + 1][1]
            if next_start == q_start:
                q_end = q_start
            else:
                q_end = next_start - 1
                # Include next_start if substantive text precedes the next question marker on next_start
                next_text = page_records[next_start]["visual_text"]
                first_match = q_pattern.search(next_text)
                if first_match:
                    prefix = re.sub(r"(?im)\bDeep\s+Dumps\b", "", next_text[: first_match.start()]).strip()
                    if len(prefix) > 60:
                        q_end = next_start
        else:
            q_end = end_idx

        q_end = max(q_start, min(q_end, end_idx))
        spans.append(
            {
                "question_number": q_num,
                "start_page_idx": q_start,
                "end_page_idx": q_end,
            }
        )
    return spans


def export_slice_pdf(pymupdf_mod: Any, src_doc: Any, start_idx: int, end_idx: int, dest: Path) -> None:
    dest.parent.mkdir(parents=True, exist_ok=True)
    out_doc = pymupdf_mod.open()
    out_doc.insert_pdf(src_doc, from_page=start_idx, to_page=end_idx)
    out_doc.save(str(dest))
    out_doc.close()


def main() -> int:
    args = parse_args()
    input_path = Path(args.input).resolve()
    safe_stem = input_path.stem.strip() or "exam_output"
    output_dir = Path(args.output).resolve() if args.output else (input_path.parent / safe_stem / "prep")

    if not input_path.is_file():
        print(f"ERROR: Input PDF not found: {input_path}", file=sys.stderr)
        return 2

    try:
        q_range = parse_question_range(args.question_range)
    except ValueError as exc:
        print(f"ERROR: {exc}", file=sys.stderr)
        return 2

    try:
        import pymupdf
    except ImportError:
        print(
            "MISSING_DEPENDENCY: PyMuPDF (pymupdf) is not installed. "
            "Ask user before running: pip install pymupdf Pillow",
            file=sys.stderr,
        )
        return 3

    if args.extract_images:
        try:
            from PIL import Image
        except ImportError:
            print(
                "MISSING_DEPENDENCY: Pillow is not installed. "
                "Ask user before running: pip install Pillow",
                file=sys.stderr,
            )
            return 3
    else:
        Image = None  # type: ignore[assignment]

    q_pattern = re.compile(args.question_regex)
    cs_pattern = re.compile(args.case_study_regex)

    doc = pymupdf.open(str(input_path))
    total_pages = len(doc)
    wm_min = args.watermark_min_pages or max(5, int(total_pages * 0.15))
    watermark_hashes = detect_watermark_hashes(doc, wm_min)
    page_records = scan_pages(doc, q_pattern, cs_pattern, watermark_hashes, args.min_image_px)

    q_pages = [p["page_index"] for p in page_records if p["question_numbers"]]
    if not q_pages:
        print("ERROR: No question markers matched --question-regex.", file=sys.stderr)
        doc.close()
        return 4

    cs_pages = [p["page_index"] for p in page_records if p["case_study_headers"]]
    earliest_content_page = min([q_pages[0]] + ([cs_pages[0]] if cs_pages else []))

    start_idx = (args.start_page - 1) if args.start_page else earliest_content_page
    end_idx = (args.end_page - 1) if args.end_page else (total_pages - 1)
    start_idx = max(0, min(start_idx, total_pages - 1))
    end_idx = max(start_idx, min(end_idx, total_pages - 1))

    all_spans = build_question_spans(page_records, start_idx, end_idx, q_pattern)
    selected_spans = all_spans
    if q_range is not None:
        lo, hi = q_range
        selected_spans = [sp for sp in selected_spans if lo <= sp["question_number"] <= hi]
    if args.max_questions is not None and args.max_questions > 0:
        selected_spans = selected_spans[: args.max_questions]

    if not selected_spans:
        print("ERROR: No questions remain after applying --question-range / --max-questions.", file=sys.stderr)
        doc.close()
        return 4

    max_exported_end_idx = max(sp["end_page_idx"] for sp in selected_spans)

    # Detect unique Case Study blocks within the exported page range (deduplicated by content signature)
    cs_seen: dict[str, dict[str, Any]] = {}
    cs_entries: list[dict[str, Any]] = []
    cs_by_page: dict[int, str] = {}
    active_cs_id: str | None = None

    for p in page_records[start_idx : max_exported_end_idx + 1]:
        if p["case_study_headers"]:
            title = p["case_study_headers"][0]
            label_slug, content_sig = extract_case_study_signature(page_records, p["page_index"])
            if content_sig not in cs_seen:
                idx_num = len(cs_entries) + 1
                cs_id = f"cs_{idx_num:02d}_{label_slug}"
                cs_obj = {
                    "id": cs_id,
                    "title": title,
                    "content_sig": content_sig,
                    "start_page": p["page_number"],
                    "end_page": p["page_number"],
                }
                cs_seen[content_sig] = cs_obj
                cs_entries.append(cs_obj)
            active_cs_id = cs_seen[content_sig]["id"]
        if active_cs_id:
            cs_by_page[p["page_index"]] = active_cs_id

    summary = {
        "exam_id": args.exam_id,
        "input_pdf": str(input_path),
        "output_dir": str(output_dir),
        "total_pages": total_pages,
        "trimmed_start_page": start_idx + 1,
        "trimmed_end_page": max_exported_end_idx + 1,
        "watermark_hashes_filtered": len(watermark_hashes),
        "total_detected_questions": len(all_spans),
        "exported_questions": len(selected_spans),
        "detected_case_studies": len(cs_entries),
        "text_only_estimate": sum(
            1
            for sp in selected_spans
            if not any(
                page_records[pi]["content_images"]
                for pi in range(sp["start_page_idx"], sp["end_page_idx"] + 1)
            )
        ),
        "has_image_estimate": sum(
            1
            for sp in selected_spans
            if any(
                page_records[pi]["content_images"]
                for pi in range(sp["start_page_idx"], sp["end_page_idx"] + 1)
            )
        ),
    }

    if args.dry_run:
        print(json.dumps(summary, indent=2, ensure_ascii=False))
        doc.close()
        return 0

    output_dir.mkdir(parents=True, exist_ok=True)
    cs_dir = output_dir / "case_study"
    text_dir = output_dir / "text_only"
    img_pdf_dir = output_dir / "has_image"
    images_dir = output_dir / "images"

    # Export Case Study PDFs
    for cs in cs_entries:
        p0 = cs["start_page"] - 1
        p1 = p0
        while p1 + 1 <= max_exported_end_idx and not page_records[p1 + 1]["question_numbers"] and (p1 - p0) < 15:
            p1 += 1
        cs["end_page"] = p1 + 1
        cs_pdf = cs_dir / f"{cs['id']}.pdf"
        export_slice_pdf(pymupdf, doc, p0, p1, cs_pdf)
        cs["pdf_path"] = str(cs_pdf)
        cs["page_count"] = p1 - p0 + 1

    # Export per-question PDFs and optional WebP images
    question_entries: list[dict[str, Any]] = []
    exported_hashes: dict[str, str] = {}

    for sp in selected_spans:
        q_num = sp["question_number"]
        p0, p1 = sp["start_page_idx"], sp["end_page_idx"]
        span_pages = page_records[p0 : p1 + 1]
        char_count = sum(p["char_count"] for p in span_pages)
        img_items = [im for p in span_pages for im in p["content_images"]]
        has_img = len(img_items) > 0
        category = "has_image" if has_img else "text_only"
        target_pdf = (img_pdf_dir if has_img else text_dir) / f"q{q_num:03d}.pdf"
        export_slice_pdf(pymupdf, doc, p0, p1, target_pdf)

        extracted_imgs: list[str] = []
        if args.extract_images and has_img and Image is not None:
            images_dir.mkdir(parents=True, exist_ok=True)
            for idx_img, im in enumerate(img_items, start=1):
                digest = im["sha256"]
                if digest in exported_hashes:
                    extracted_imgs.append(exported_hashes[digest])
                    continue
                base = doc.extract_image(im["xref"])
                pil_img = Image.open(io.BytesIO(base["image"]))
                webp_name = f"q{q_num:03d}_img{idx_img}.webp"
                webp_path = images_dir / webp_name
                pil_img.save(str(webp_path), format="WEBP", quality=args.webp_quality)
                exported_hashes[digest] = str(webp_path)
                extracted_imgs.append(str(webp_path))

        question_entries.append(
            {
                "question_number": q_num,
                "category": category,
                "case_study_hint": cs_by_page.get(p0),
                "pdf_path": str(target_pdf),
                "source_pages": list(range(p0 + 1, p1 + 2)),
                "page_count": p1 - p0 + 1,
                "char_count": char_count,
                "image_count": len(img_items),
                "extracted_images": extracted_imgs,
            }
        )

    manifest = {
        "summary": summary,
        "case_studies": cs_entries,
        "questions": question_entries,
    }
    manifest_path = output_dir / "manifest.json"
    manifest_path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False), encoding="utf-8")
    doc.close()

    print(json.dumps({"status": "ok", "manifest_path": str(manifest_path), **summary}, indent=2, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
