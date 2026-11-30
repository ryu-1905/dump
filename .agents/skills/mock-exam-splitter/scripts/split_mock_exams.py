#!/usr/bin/env python3
"""
Split an exam's PostgreSQL question bank into N non-overlapping mock exams
balanced across intact Case Studies, question_type, and topic_id.

Read-only against PostgreSQL: reads .env and runs SELECT queries via psql.exe.
"""

from __future__ import annotations

import argparse
import collections
import json
import math
import os
import pathlib
import random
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
        f"SELECT id, topic_id, case_study_id, question_index, question_type::text AS question_type, max_points "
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
) -> dict[str, Any]:
    rng = random.Random(seed)
    total_questions = len(questions)

    base_cap, extra = divmod(total_questions, num_exams)
    target_sizes = [base_cap + (1 if i < extra else 0) for i in range(num_exams)]

    cs_map = {cs["id"]: cs for cs in case_studies}
    cs_groups: dict[str, list[dict[str, Any]]] = collections.defaultdict(list)
    standalone_questions: list[dict[str, Any]] = []

    for q in questions:
        if q["case_study_id"]:
            cs_groups[q["case_study_id"]].append(q)
        else:
            standalone_questions.append(q)

    # Sort each case study's questions by question_index
    for cs_id in cs_groups:
        cs_groups[cs_id].sort(key=lambda x: x["question_index"])

    buckets: list[dict[str, Any]] = [
        {
            "mock_number": i + 1,
            "target_size": target_sizes[i],
            "case_studies": [],
            "standalone": [],
            "topic_counts": collections.Counter(),
            "type_counts": collections.Counter(),
            "count": 0,
        }
        for i in range(num_exams)
    ]

    # 1. Assign intact Case Studies first (largest first) to least-filled bucket
    sorted_cs_ids = sorted(
        cs_groups.keys(),
        key=lambda cid: (-len(cs_groups[cid]), cid),
    )
    for cid in sorted_cs_ids:
        qs = cs_groups[cid]
        # Prefer buckets with enough remaining capacity; fall back to smallest count
        candidates = [
            b for b in buckets if b["count"] + len(qs) <= b["target_size"]
        ]
        if not candidates:
            candidates = buckets
        chosen = min(
            candidates,
            key=lambda b: (b["count"], len(b["case_studies"]), b["mock_number"]),
        )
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

    # 2. Compute 2D targets across all questions (Case Study + Standalone)
    total_topic = collections.Counter(q["topic_id"] for q in questions)
    total_type = collections.Counter(q["question_type"] for q in questions)

    target_topic = {t: cnt / num_exams for t, cnt in total_topic.items()}
    target_type = {qt: cnt / num_exams for qt, cnt in total_type.items()}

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

    # 3. Assign standalone questions using 2D cost minimization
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

    # 4. Build final sections & verify hard invariants
    seen_qids: list[str] = []
    cs_bucket_map: dict[str, set[int]] = collections.defaultdict(set)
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
            cs_bucket_map[cs["id"]].add(b["mock_number"])

        qids = [q["id"] for q in all_q_objs]
        seen_qids.extend(qids)

        mock_exams.append(
            {
                "mock_number": b["mock_number"],
                "title": f"{exam['code']} Mock Exam {b['mock_number']}",
                "duration_minutes": duration_minutes,
                "passing_score": passing_score,
                "total_questions": len(all_q_objs),
                "total_max_points": sum(int(q["max_points"]) for q in all_q_objs),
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

    overlap_count = len(seen_qids) - len(set(seen_qids))
    coverage_count = len(set(seen_qids))
    split_case_studies = [cid for cid, bset in cs_bucket_map.items() if len(bset) > 1]

    assert overlap_count == 0, f"Overlap detected: {overlap_count} duplicate questions!"
    assert coverage_count == total_questions, (
        f"Coverage mismatch: {coverage_count} != {total_questions}"
    )
    assert not split_case_studies, f"Case studies split across exams: {split_case_studies}"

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
        },
        "verification": {
            "total_questions_in_db": total_questions,
            "assigned_unique_questions": coverage_count,
            "overlap_count": overlap_count,
            "coverage_percent": 100.0,
            "intact_case_studies": len(cs_groups),
            "split_case_studies": split_case_studies,
            "status": "PASS",
        },
        "all_types": sorted(total_type.keys()),
        "all_topics": sorted(total_topic.keys()),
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
    print(
        f"Verification [{v['status']}]: {v['assigned_unique_questions']}/{v['total_questions_in_db']} "
        f"questions ({v['coverage_percent']:.1f}%), overlap={v['overlap_count']}, "
        f"intact_case_studies={v['intact_case_studies']}"
    )

    print("\n=== Mock Exams Summary ===")
    print(f"{'Mock':<6} | {'Qs':>3} | {'Pts':>3} | {'Case Studies'}")
    print("-" * 72)
    for m in exams:
        cs_str = ", ".join(f"{c['title']} ({c['question_count']})" for c in m["case_studies"]) or "None"
        print(f"#{m['mock_number']:<5} | {m['total_questions']:>3} | {m['total_max_points']:>3} | {cs_str}")

    print_matrix("Question Type Distribution", result["all_types"], exams, "type_counts")
    print_matrix("Topic Distribution", result["all_topics"], exams, "topic_counts")


def render_sql_seed(result: dict[str, Any]) -> str:
    exam_id = result["exam_id"]
    exam_code = result["exam_code"]
    lines: list[str] = [
        f"-- Auto-generated mock exams seed for {exam_code} ({exam_id})",
        f"-- Seed={result['generated_with']['seed']}, Mock Exams={len(result['mock_exams'])}, "
        f"Questions={result['verification']['assigned_unique_questions']}",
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
    num_exams = choose_num_exams(
        total_questions=len(questions),
        num_case_studies=len(case_studies),
        min_q=args.min_questions,
        max_q=args.max_questions,
        requested=args.num_exams,
    )

    result = split_mock_exams(
        exam=exam,
        case_studies=case_studies,
        questions=questions,
        num_exams=num_exams,
        duration_minutes=args.duration_minutes,
        passing_score=args.passing_score,
        seed=args.seed,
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
