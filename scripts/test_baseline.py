import unittest

from check_baseline import LOCKS, validate


class BaselineTests(unittest.TestCase):
    def test_allowed(self):
        validate(LOCKS | {".env.example", "src-tauri/migrations/999_new.sql"}, ["1"] * 3, [])

    def test_reject_local_files(self):
        for path in ("dir/.env", ".env.production", "local.db", "dist/app.js", "a/b.key"):
            with self.subTest(path=path), self.assertRaisesRegex(ValueError, "Local files"):
                validate(LOCKS | {path}, ["1"] * 3, [])

    def test_mismatched_versions(self):
        with self.assertRaisesRegex(ValueError, "version mismatch"):
            validate(LOCKS, ["1", "2", "1"], [])

    def test_missing_lock(self):
        with self.assertRaisesRegex(ValueError, "Missing locks"):
            validate({"pnpm-lock.yaml"}, ["1"] * 3, [])

    def test_published_sql_change(self):
        with self.assertRaisesRegex(ValueError, "Published migrations"):
            validate(LOCKS, ["1"] * 3, ["src-tauri/migrations/001_init.sql"])
