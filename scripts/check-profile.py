"""Inspect an already closed, disposable Windows QA profile, without writing to it."""
from pathlib import Path
import sqlite3
import sys


def verify(path: Path):
    path = path.resolve(strict=True)
    db = sqlite3.connect(path.as_uri() + "?mode=ro", uri=True)
    try:
        db.execute("PRAGMA trusted_schema=OFF")
        db.execute("PRAGMA query_only=ON")
        if db.execute("PRAGMA user_version").fetchone() != (8,):
            raise ValueError("Unexpected schema")
        if db.execute("PRAGMA integrity_check").fetchall() != [("ok",)]:
            raise ValueError("Database integrity failed")
        if db.execute("PRAGMA foreign_key_check").fetchone() is not None:
            raise ValueError("Broken reference")
        indexes = {row[1]: row[2] for row in db.execute("PRAGMA index_list('problem_records')")}
        if indexes.get("problem_attempts_by_key") != 0 or "problem_records_key" in indexes:
            raise ValueError("Incorrect exercise index")
        for table in ("plan_versions", "tasks", "study_sessions", "mastery_evidence", "assessments"):
            if db.execute(f"SELECT 1 FROM {table} LIMIT 1").fetchone() is not None:
                raise ValueError("Unexpected records in clean installation")
    finally:
        db.close()


if __name__ == "__main__":
    verify(Path(sys.argv[1]))
