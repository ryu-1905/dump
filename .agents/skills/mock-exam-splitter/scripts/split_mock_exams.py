#!/usr/bin/env python3
"""
Split an exam's PostgreSQL question bank into N non-overlapping mock exams
balanced across intact Case Studies, question_type, and topic_id.

Read-only against PostgreSQL: reads .env and runs SELECT queries via psql.exe.
"""

from __future__ import annotations

import argparse
import collections
import hashlib
import json
import math
import os
import pathlib
import random
import re
import subprocess
import sys
from typing import Any


DEFAULT_PSQL = r"C:\Program Files\PostgreSQL\19\bin\psql.exe"


def find_repo_root(start: pathlib.Path) -> pathlib.Path:
    for candidate in [start, *start.parents]:
        if (candidate / ".env").is_file():
            return candidate
    return pathlib.Path.cwd()


def load_dotenv(env_path: pathlib.Path) -> None:
    if not env_path.is_file():
        return
    for raw_line in env_path.read_text(encoding="utf-8-sig").splitlines():
        line = raw_line.strip()
        if not line or line.startswith("#") or "=" not in line:
            continue
        key, value = line.split("=", 1)
        key = key.strip()
        value = value.strip().strip('"').strip("'")
        if key and not os.environ.get(key):
            os.environ[key] = value


def run_psql_json(psql_path: str, sql: str) -> Any:
    required = ["PGHOST", "PGPORT", "PGUSER", "PGPASSWORD", "PGDATABASE"]
    missing = [k for k in required if not os.environ.get(k)]
    if missing:
        raise RuntimeError(f"Missing required PostgreSQL env vars: {', '.join(missing)}")

    cmd = [
        psql_path,
        "-h",
        os.environ["PGHOST"],
        "-p",
        os.environ["PGPORT"],
        "-U",
        os.environ["PGUSER"],
        "-d",
        os.environ["PGDATABASE"],
        "-X",
        "-t",
        "-A",
        "-v",
        "ON_ERROR_STOP=1",
        "-c",
        sql,
    ]
    proc = subprocess.run(
        cmd,
        capture_output=True,
        text=True,
        encoding="utf-8",
        env=os.environ.copy(),
    )
    if proc.returncode != 0:
        raise RuntimeError(f"psql failed (exit {proc.returncode}): {proc.stderr.strip()}")
    output = proc.stdout.strip()
    if not output:
        return None
    return json.loads(output)


SERIES_PREAMBLE_RE = re.compile(
    r"^\s*Note:\s*This question is part of a series of questions[\s\S]*?review screen\.\s*",
    re.IGNORECASE,
)


def detect_series_key(prompt: str | dict[str, Any] | None) -> str | None:
    if isinstance(prompt, dict):
        prompt = prompt.get("en", "")
    match = SERIES_PREAMBLE_RE.match(prompt or "")
    if not match:
        return None
    body = prompt[match.end() :]
    scenario = re.split(r"\bSolution\s*:", body, maxsplit=1, flags=re.IGNORECASE)[0]
    scenario = re.sub(r"\[\[img:[^\]]+\]\]", " ", scenario)
    lines = [line for line in scenario.splitlines() if not line.lstrip().startswith("|")]
    normalized = re.sub(r"\s+", " ", " ".join(lines)).strip().lower()
    prefix = normalized[:120]
    return hashlib.md5(prefix.encode("utf-8")).hexdigest()[:12]


def sql_literal(value: str) -> str:
    return "'" + value.replace("'", "''") + "'"


def fetch_exam_data(psql_path: str, exam_id: str) -> tuple[dict[str, Any], list[dict[str, Any]], list[dict[str, Any]]]:
    eid = sql_literal(exam_id)

    exam_sql = (
        f"SELECT row_to_json(t) FROM ("
        f"SELECT id, code, title, vendor FROM exams WHERE id = {eid}"
        f") t;"
    )
    exam = run_psql_json(psql_path, exam_sql)
    if not exam:
        raise ValueError(f"Exam '{exam_id}' not found in database.")

    cs_sql = (
        f"SELECT COALESCE(json_agg(t ORDER BY t.id), '[]'::json) FROM ("
        f"SELECT id, title FROM case_studies WHERE exam_id = {eid}"
        f") t;"
    )
    case_studies = run_psql_json(psql_path, cs_sql) or []

    q_sql = (
        f"SELECT COALESCE(json_agg(t ORDER BY t.question_index), '[]'::json) FROM ("
        f"SELECT id, topic_id, case_study_id, series_id, question_index, question_type::text AS question_type, max_points, prompt "
        f"FROM questions WHERE exam_id = {eid}"
        f") t;"
    )
    questions = run_psql_json(psql_path, q_sql) or []
    if not questions:
        raise ValueError(f"Exam '{exam_id}' has 0 questions.")

    return exam, case_studies, questions


def choose_num_exams(
    total_questions: int,
    num_case_studies: int,
    min_q: int,
    max_q: int,
    requested: int | None,
) -> int:
    if requested is not None:
        if requested < 1:
            raise ValueError("--num-exams must be >= 1")
        return requested

    if num_case_studies > 0:
        avg = total_questions / num_case_studies
        if min_q <= avg <= max_q:
            return num_case_studies

    ideal_mid = (min_q + max_q) / 2.0
    return max(1, round(total_questions / ideal_mid))


def split_mock_exams(
    exam: dict[str, Any],
    case_studies: list[dict[str, Any]],
    questions: list[dict[str, Any]],
    num_exams: int,
    duration_minutes: int,
    passing_score: int,
    seed: int,
    total_questions_in_db: int | None = None,
    excluded_questions: int = 0,
    excluded_types: list[str] | None = None,
    case_studies_per_exam: int = 1,
    series_per_exam: int = 2,
) -> dict[str, Any]:
    rng = random.Random(seed)
    total_questions = len(questions)
    db_total = total_questions_in_db if total_questions_in_db is not None else total_questions + excluded_questions
    excl_types = excluded_types or []

    cs_map = {cs["id"]: cs for cs in case_studies}
    cs_groups: dict[str, list[dict[str, Any]]] = collections.defaultdict(list)
    series_groups: dict[str, list[dict[str, Any]]] = collections.defaultdict(list)
    standalone_questions: list[dict[str, Any]] = []

    for q in questions:
        if q["case_study_id"]:
            cs_groups[q["case_study_id"]].append(q)
        else:
            skey = q.get("series_id") or detect_series_key(q.get("prompt", ""))
            if skey:
                series_groups[skey].append(q)
            else:
                standalone_questions.append(q)

    for cs_id in cs_groups:
        cs_groups[cs_id].sort(key=lambda x: x["question_index"])
    for skey in series_groups:
        series_groups[skey].sort(key=lambda x: x["question_index"])

    buckets: list[dict[str, Any]] = [
        {
            "mock_number": i + 1,
            "target_size": 0,
            "case_studies": [],
            "series": [],
            "standalone": [],
            "topic_counts": collections.Counter(),
            "type_counts": collections.Counter(),
            "count": 0,
        }
        for i in range(num_exams)
    ]

    # 1. Assign intact Case Studies round-robin (100% of CS used, spread <= 1)
    cs_usage: collections.Counter[str] = collections.Counter()
    if cs_groups and case_studies_per_exam > 0:
        sorted_cs_ids = sorted(cs_groups.keys(), key=lambda cid: (-len(cs_groups[cid]), cid))
        cs_per_exam = min(case_studies_per_exam, len(sorted_cs_ids))
        total_cs_slots = num_exams * cs_per_exam
        cs_pool = [sorted_cs_ids[i % len(sorted_cs_ids)] for i in range(total_cs_slots)]

        for slot_idx, cid in enumerate(cs_pool):
            qs = cs_groups[cid]
            candidates = [
                b
                for b in buckets
                if len(b["case_studies"]) < cs_per_exam
                and not any(c["id"] == cid for c in b["case_studies"])
            ]
            chosen = min(candidates, key=lambda b: (b["count"], len(b["case_studies"]), b["mock_number"]))
            chosen["case_studies"].append(
                {
                    "id": cid,
                    "title": cs_map.get(cid, {}).get("title", cid),
                    "question_count": len(qs),
                    "questions": qs,
                }
            )
            for q in qs:
                chosen["topic_counts"][q["topic_id"]] += 1
                chosen["type_counts"][q["question_type"]] += 1
            chosen["count"] += len(qs)
            cs_usage[cid] += 1

    # 2. Assign intact Yes/No Series round-robin (100% of Series used, spread <= 1)
    series_usage: collections.Counter[str] = collections.Counter()
    if series_groups and series_per_exam > 0:
        sorted_series_ids = sorted(series_groups.keys(), key=lambda sid: (-len(series_groups[sid]), sid))
        ser_per_exam = min(series_per_exam, len(sorted_series_ids))
        total_series_slots = num_exams * ser_per_exam
        series_pool = [sorted_series_ids[i % len(sorted_series_ids)] for i in range(total_series_slots)]

        for sid in series_pool:
            qs = series_groups[sid]
            candidates = [
                b
                for b in buckets
                if len(b["series"]) < ser_per_exam
                and not any(s["id"] == sid for s in b["series"])
            ]
            chosen = min(candidates, key=lambda b: (b["count"], len(b["series"]), b["mock_number"]))
            chosen["series"].append(
                {
                    "id": sid,
                    "question_count": len(qs),
                    "questions": qs,
                }
            )
            for q in qs:
                chosen["topic_counts"][q["topic_id"]] += 1
                chosen["type_counts"][q["question_type"]] += 1
            chosen["count"] += len(qs)
            series_usage[sid] += 1

    # 3. Equalize target sizes across all buckets & compute 2D topic/type targets
    total_slots = sum(b["count"] for b in buckets) + len(standalone_questions)
    base_cap, extra = divmod(total_slots, num_exams)
    for i, b in enumerate(buckets):
        b["target_size"] = base_cap + (1 if i < extra else 0)

    expected_topic_total = collections.Counter()
    expected_type_total = collections.Counter()
    for b in buckets:
        expected_topic_total.update(b["topic_counts"])
        expected_type_total.update(b["type_counts"])
    for q in standalone_questions:
        expected_topic_total[q["topic_id"]] += 1
        expected_type_total[q["question_type"]] += 1

    target_topic = {t: cnt / num_exams for t, cnt in expected_topic_total.items()}
    target_type = {qt: cnt / num_exams for qt, cnt in expected_type_total.items()}

    # Group standalone questions by (question_type, topic_id), rarest groups first
    grouped_standalone: dict[tuple[str, str], list[dict[str, Any]]] = collections.defaultdict(list)
    for q in standalone_questions:
        grouped_standalone[(q["question_type"], q["topic_id"])].append(q)

    for key in grouped_standalone:
        rng.shuffle(grouped_standalone[key])

    sorted_groups = sorted(
        grouped_standalone.items(),
        key=lambda kv: (len(kv[1]), kv[0][0], kv[0][1]),
    )

    # 4. Assign standalone questions using 2D cost minimization (0 overlap, 100% coverage)
    for (qt, t), qs in sorted_groups:
        t_ceil = math.ceil(target_topic[t])
        qt_ceil = math.ceil(target_type[qt])

        for q in qs:
            candidates = [b for b in buckets if b["count"] < b["target_size"]]
            if not candidates:
                candidates = buckets

            def cost(b: dict[str, Any]) -> tuple[float, float, float, int]:
                t_cur = b["topic_counts"][t]
                qt_cur = b["type_counts"][qt]
                t_over = 10.0 if t_cur >= t_ceil else 0.0
                qt_over = 10.0 if qt_cur >= qt_ceil else 0.0
                t_dev = (t_cur + 1) - target_topic[t]
                qt_dev = (qt_cur + 1) - target_type[qt]
                fill_ratio = b["count"] / max(1, b["target_size"])
                total_cost = t_over + qt_over + t_dev + qt_dev + fill_ratio * 0.25
                return (total_cost, t_dev, qt_dev, b["mock_number"])

            chosen = min(candidates, key=cost)
            chosen["standalone"].append(q)
            chosen["topic_counts"][t] += 1
            chosen["type_counts"][qt] += 1
            chosen["count"] += 1

    # 5. Build final sections (Standalone -> Yes/No Series -> Case Study) & verify invariants
    assigned_standalone_ids: list[str] = []
    all_assigned_qids: set[str] = set()
    mock_exams: list[dict[str, Any]] = []

    for b in buckets:
        exam_rng = random.Random(seed + b["mock_number"])
        standalone_sorted = list(b["standalone"])
        exam_rng.shuffle(standalone_sorted)

        sections: list[dict[str, Any]] = [
            {
                "section_type": "standalone",
                "title": "Standalone Questions",
                "allow_back_navigation": True,
                "question_ids": [q["id"] for q in standalone_sorted],
            }
        ]
        all_q_objs = list(standalone_sorted)
        assigned_standalone_ids.extend(q["id"] for q in standalone_sorted)

        for ser in b["series"]:
            sections.append(
                {
                    "section_type": "series",
                    "series_id": ser["id"],
                    "title": f"Yes/No Series ({ser['question_count']} Qs)",
                    "allow_back_navigation": False,
                    "question_ids": [q["id"] for q in ser["questions"]],
                }
            )
            all_q_objs.extend(ser["questions"])

        for cs in b["case_studies"]:
            sections.append(
                {
                    "section_type": "case_study",
                    "case_study_id": cs["id"],
                    "title": cs["title"],
                    "allow_back_navigation_within_section": True,
                    "locked_after_submit": True,
                    "question_ids": [q["id"] for q in cs["questions"]],
                }
            )
            all_q_objs.extend(cs["questions"])

        qids = [q["id"] for q in all_q_objs]
        assert len(qids) == len(set(qids)), f"Duplicate question inside mock #{b['mock_number']}"
        all_assigned_qids.update(qids)

        mock_exams.append(
            {
                "mock_number": b["mock_number"],
                "title": f"{exam['code']} Mock Exam {b['mock_number']}",
                "duration_minutes": duration_minutes,
                "passing_score": passing_score,
                "total_questions": len(all_q_objs),
                "total_max_points": sum(int(q["max_points"]) for q in all_q_objs),
                "series_count": len(b["series"]),
                "series_question_count": sum(s["question_count"] for s in b["series"]),
                "case_studies": [
                    {
                        "id": cs["id"],
                        "title": cs["title"],
                        "question_count": cs["question_count"],
                    }
                    for cs in b["case_studies"]
                ],
                "sections": sections,
                "question_ids": qids,
                "type_counts": dict(sorted(b["type_counts"].items())),
                "topic_counts": dict(sorted(b["topic_counts"].items())),
            }
        )

    standalone_overlap = len(assigned_standalone_ids) - len(set(assigned_standalone_ids))
    assert standalone_overlap == 0, f"Standalone overlap detected: {standalone_overlap}"
    assert len(set(assigned_standalone_ids)) == len(standalone_questions), (
        f"Standalone coverage mismatch: {len(set(assigned_standalone_ids))} != {len(standalone_questions)}"
    )
    assert len(all_assigned_qids) == total_questions, (
        f"Eligible DB coverage mismatch: {len(all_assigned_qids)} != {total_questions}"
    )

    if cs_groups and case_studies_per_exam > 0:
        cs_uses = [cs_usage[cid] for cid in cs_groups]
        assert min(cs_uses) >= 1, f"Unused Case Studies: {[c for c in cs_groups if cs_usage[c] == 0]}"
        assert max(cs_uses) - min(cs_uses) <= 1, f"Unbalanced Case Study reuse: {dict(cs_usage)}"

    if series_groups and series_per_exam > 0:
        ser_uses = [series_usage[sid] for sid in series_groups]
        assert min(ser_uses) >= 1, f"Unused Series groups: {[s for s in series_groups if series_usage[s] == 0]}"
        assert max(ser_uses) - min(ser_uses) <= 1, f"Unbalanced Series reuse: {dict(series_usage)}"

    return {
        "exam_id": exam["id"],
        "exam_code": exam["code"],
        "exam_title": exam["title"],
        "vendor": exam["vendor"],
        "generated_with": {
            "seed": seed,
            "num_exams": num_exams,
            "duration_minutes": duration_minutes,
            "passing_score": passing_score,
            "case_studies_per_exam": case_studies_per_exam,
            "series_per_exam": series_per_exam,
        },
        "verification": {
            "total_questions_in_db": db_total,
            "excluded_questions": excluded_questions,
            "excluded_types": excl_types,
            "eligible_questions": total_questions,
            "assigned_unique_questions": len(all_assigned_qids),
            "standalone_overlap": standalone_overlap,
            "coverage_percent": 100.0,
            "total_case_studies": len(cs_groups),
            "used_case_studies": sum(1 for cid in cs_groups if cs_usage[cid] > 0),
            "case_study_usage_range": [min(cs_usage.values()), max(cs_usage.values())] if cs_usage else [0, 0],
            "total_series_groups": len(series_groups),
            "used_series_groups": sum(1 for sid in series_groups if series_usage[sid] > 0),
            "series_usage_range": [min(series_usage.values()), max(series_usage.values())] if series_usage else [0, 0],
            "status": "PASS",
        },
        "all_types": sorted(expected_type_total.keys()),
        "all_topics": sorted(expected_topic_total.keys()),
        "mock_exams": mock_exams,
    }


def print_matrix(title: str, keys: list[str], mock_exams: list[dict[str, Any]], field: str) -> None:
    print(f"\n=== {title} ===")
    header = f"{'Key':<18} | " + " | ".join(f"M{m['mock_number']:<2}" for m in mock_exams) + " | Min..Max (Spread)"
    print(header)
    print("-" * len(header))
    for k in keys:
        vals = [m[field].get(k, 0) for m in mock_exams]
        mn, mx = min(vals), max(vals)
        row = f"{k:<18} | " + " | ".join(f"{v:>3}" for v in vals) + f" | {mn}..{mx} ({mx - mn})"
        print(row)


def print_report(result: dict[str, Any]) -> None:
    v = result["verification"]
    g = result["generated_with"]
    exams = result["mock_exams"]

    print(f"Exam: {result['exam_code']} ({result['exam_id']}) - {result['exam_title']}")
    print(
        f"Config: {g['num_exams']} mock exams | {g['duration_minutes']} min | "
        f"Passing {g['passing_score']}/1000 | Seed={g['seed']}"
    )
    excluded_note = (
        f", excluded {v['excluded_questions']} [{', '.join(v['excluded_types'])}] of {v['total_questions_in_db']} total"
        if v.get("excluded_questions", 0) > 0
        else ""
    )
    print(
        f"Verification [{v['status']}]: {v['assigned_unique_questions']}/{v['eligible_questions']} "
        f"eligible questions ({v['coverage_percent']:.1f}%{excluded_note}), standalone_overlap={v['standalone_overlap']}, "
        f"case_studies={v['used_case_studies']}/{v['total_case_studies']} (uses {v['case_study_usage_range'][0]}..{v['case_study_usage_range'][1]}), "
        f"series={v['used_series_groups']}/{v['total_series_groups']} (uses {v['series_usage_range'][0]}..{v['series_usage_range'][1]})"
    )

    print("\n=== Mock Exams Summary ===")
    print(f"{'Mock':<6} | {'Qs':>3} | {'Pts':>3} | {'Series':<10} | {'Case Studies'}")
    print("-" * 82)
    for m in exams:
        cs_str = ", ".join(f"{c['title']} ({c['question_count']})" for c in m["case_studies"]) or "None"
        ser_str = f"{m['series_count']} ({m['series_question_count']} Qs)"
        print(f"#{m['mock_number']:<5} | {m['total_questions']:>3} | {m['total_max_points']:>3} | {ser_str:<10} | {cs_str}")

    print_matrix("Question Type Distribution", result["all_types"], exams, "type_counts")
    print_matrix("Topic Distribution", result["all_topics"], exams, "topic_counts")


def render_sql_seed(result: dict[str, Any]) -> str:
    exam_id = result["exam_id"]
    exam_code = result["exam_code"]
    v = result["verification"]
    excl_comment = (
        f", Excluded={v['excluded_questions']} ({', '.join(v['excluded_types'])})"
        if v.get("excluded_questions", 0) > 0
        else ""
    )
    lines: list[str] = [
        f"-- Auto-generated mock exams seed for {exam_code} ({exam_id})",
        f"-- Seed={result['generated_with']['seed']}, Mock Exams={len(result['mock_exams'])}, "
        f"Questions={v['assigned_unique_questions']}{excl_comment}",
        "",
        "BEGIN;",
        "",
    ]

    for m in result["mock_exams"]:
        num = m["mock_number"]
        mock_id = f"mock-{num}"
        title = m["title"]
        title_vi = f"Đề thi thử {exam_code} số {num}"
        lines.append(
            "INSERT INTO mock_exams (exam_id, id, title, title_vi, duration_minutes, passing_score, sort_order)\n"
            f"VALUES ({sql_literal(exam_id)}, {sql_literal(mock_id)}, {sql_literal(title)}, "
            f"{sql_literal(title_vi)}, {int(m['duration_minutes'])}, {int(m['passing_score'])}, {num})\n"
            "ON CONFLICT (exam_id, id) DO UPDATE SET\n"
            "    title = EXCLUDED.title,\n"
            "    title_vi = EXCLUDED.title_vi,\n"
            "    duration_minutes = EXCLUDED.duration_minutes,\n"
            "    passing_score = EXCLUDED.passing_score,\n"
            "    sort_order = EXCLUDED.sort_order;"
        )
        lines.append("")
        lines.append(
            f"DELETE FROM mock_exam_questions WHERE exam_id = {sql_literal(exam_id)} "
            f"AND mock_exam_id = {sql_literal(mock_id)};"
        )
        lines.append(
            "INSERT INTO mock_exam_questions (exam_id, mock_exam_id, question_id, sort_order) VALUES"
        )
        value_rows = [
            f"    ({sql_literal(exam_id)}, {sql_literal(mock_id)}, {sql_literal(qid)}, {idx})"
            for idx, qid in enumerate(m["question_ids"], start=1)
        ]
        lines.append(",\n".join(value_rows) + ";")
        lines.append("")

    lines.append("COMMIT;")
    lines.append("")
    return "\n".join(lines)


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Split an exam question bank into balanced, non-overlapping mock exams."
    )
    parser.add_argument("--exam-id", required=True, help="Exam ID in PostgreSQL (e.g., mb-330)")
    parser.add_argument("--num-exams", type=int, default=None, help="Number of mock exams to split into")
    parser.add_argument("--min-questions", type=int, default=40, help="Min questions per exam (default: 40)")
    parser.add_argument("--max-questions", type=int, default=60, help="Max questions per exam (default: 60)")
    parser.add_argument("--duration-minutes", type=int, default=100, help="Mock exam duration in minutes")
    parser.add_argument("--passing-score", type=int, default=700, help="Passing score on 1-1000 scale")
    parser.add_argument("--seed", type=int, default=42, help="Deterministic random seed (default: 42)")
    parser.add_argument(
        "--exclude-types",
        default="simulation",
        help="Comma-separated question_type values to exclude from mock exams (default: simulation)",
    )
    parser.add_argument(
        "--include-simulation",
        action="store_true",
        help="Include simulation questions in mock exams (overrides --exclude-types)",
    )
    parser.add_argument(
        "--case-studies-per-exam",
        type=int,
        default=1,
        help="Intact Case Studies per mock exam, reused round-robin if needed (default: 1)",
    )
    parser.add_argument(
        "--series-per-exam",
        type=int,
        default=2,
        help="Intact Yes/No Series groups per mock exam, reused round-robin if needed (default: 2)",
    )
    parser.add_argument("--output-json", default=None, help="Optional path to write JSON output")
    parser.add_argument("--output-sql", default=None, help="Optional path to write idempotent PostgreSQL seed SQL")
    return parser.parse_args()


def main() -> int:
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")

    args = parse_args()
    repo_root = find_repo_root(pathlib.Path(__file__).resolve())
    load_dotenv(repo_root / ".env")
    psql_path = os.environ.get("PG_PSQL", DEFAULT_PSQL)

    exam, case_studies, questions = fetch_exam_data(psql_path, args.exam_id)
    exclude_types = (
        set()
        if args.include_simulation
        else {t.strip() for t in args.exclude_types.split(",") if t.strip()}
    )
    eligible_questions = [q for q in questions if q["question_type"] not in exclude_types]
    excluded_count = len(questions) - len(eligible_questions)
    if not eligible_questions:
        raise ValueError(
            f"Exam '{args.exam_id}' has 0 eligible questions after excluding {sorted(exclude_types)}."
        )

    num_exams = choose_num_exams(
        total_questions=len(eligible_questions),
        num_case_studies=len(case_studies),
        min_q=args.min_questions,
        max_q=args.max_questions,
        requested=args.num_exams,
    )

    result = split_mock_exams(
        exam=exam,
        case_studies=case_studies,
        questions=eligible_questions,
        num_exams=num_exams,
        duration_minutes=args.duration_minutes,
        passing_score=args.passing_score,
        seed=args.seed,
        total_questions_in_db=len(questions),
        excluded_questions=excluded_count,
        excluded_types=sorted(exclude_types),
        case_studies_per_exam=args.case_studies_per_exam,
        series_per_exam=args.series_per_exam,
    )

    print_report(result)

    if args.output_json:
        out_path = pathlib.Path(args.output_json)
        out_path.parent.mkdir(parents=True, exist_ok=True)
        out_path.write_text(json.dumps(result, ensure_ascii=False, indent=2), encoding="utf-8")
        print(f"\nSaved JSON output to: {out_path}")

    if args.output_sql:
        sql_path = pathlib.Path(args.output_sql)
        sql_path.parent.mkdir(parents=True, exist_ok=True)
        sql_path.write_text(render_sql_seed(result), encoding="utf-8")
        print(f"Saved SQL seed to: {sql_path}")

    return 0


if __name__ == "__main__":
    raise SystemExit(main())
