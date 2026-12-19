import unittest
from unittest.mock import patch

from nexus_sdk import NexusClient


class GenerationTests(unittest.TestCase):
    def setUp(self):
        self.client = NexusClient("http://localhost:8020", "test-key")

    def test_generate_returns_completion_summary(self):
        summary = {
            "type": "complete",
            "project_id": "project-1",
            "project_name": "Todo",
            "taste_score": 84,
            "files_count": 3,
            "duration_ms": 1234,
            "app_url": None,
        }
        with patch.object(self.client, "_do_request", return_value={
            "summary": summary,
            "events": [{"type": "progress"}, summary],
        }) as request:
            result = self.client.generate("Build a todo app")

        self.assertEqual(result.project_id, "project-1")
        self.assertEqual(result.project_name, "Todo")
        self.assertEqual(result.taste_score, 84)
        self.assertEqual(result.files_count, 3)
        self.assertEqual(result.duration_ms, 1234)
        self.assertIsNone(result.app_url)
        self.assertEqual(request.call_args.args[0].full_url, "http://localhost:8020/oneshot/sync")

    def test_generate_reports_fatal_error(self):
        summary = {"type": "error", "phase": "build", "message": "Build failed", "fatal": True}
        with patch.object(self.client, "_do_request", return_value={"summary": summary, "events": [summary]}):
            with self.assertRaisesRegex(RuntimeError, "Build failed"):
                self.client.generate("Build a todo app")

    def test_generate_rejects_unknown_summary(self):
        with patch.object(self.client, "_do_request", return_value={"summary": {"type": "unknown"}, "events": []}):
            with self.assertRaisesRegex(RuntimeError, "Generation did not complete"):
                self.client.generate("Build a todo app")


if __name__ == "__main__":
    unittest.main()
