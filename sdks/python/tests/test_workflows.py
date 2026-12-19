import json
import unittest
from unittest.mock import patch

from nexus_sdk import NexusClient


class WorkflowTests(unittest.TestCase):
    def setUp(self):
        self.client = NexusClient("http://localhost:8020", "test-key")

    def test_run_workflow_posts_pipeline_and_context(self):
        response = {"run_id": "run-1", "status": "running"}
        payload = {"description": "Build a todo app"}
        with patch.object(self.client, "_do_request", return_value=response) as send:
            self.assertEqual(self.client.run_workflow("project-1", "app-build", payload), response)

        request = send.call_args.args[0]
        self.assertEqual(request.full_url, "http://localhost:8020/projects/project-1/workflows")
        self.assertEqual(request.method, "POST")
        self.assertEqual(json.loads(request.data), {"pipeline": "app-build", "context": payload})

    def test_run_workflow_without_context(self):
        with patch.object(self.client, "_do_request", return_value={}) as send:
            self.client.run_workflow("project-1", "app-build")

        request = send.call_args.args[0]
        self.assertEqual(json.loads(request.data), {"pipeline": "app-build", "context": None})


if __name__ == "__main__":
    unittest.main()
