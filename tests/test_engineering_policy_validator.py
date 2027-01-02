from __future__ import annotations

import importlib.util
import unittest
from pathlib import Path


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "validate-engineering-policy.py"
SPEC = importlib.util.spec_from_file_location("engineering_policy_validator", SCRIPT)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class EngineeringPolicyValidatorTests(unittest.TestCase):
    def test_rejects_protected_changed_path(self) -> None:
        protected = MODULE.classify(
            ["src/main.py", ".github/workflows/build.yml", "deployment/prod.yaml"],
            [".github/workflows/**", "deployment/**"],
        )
        self.assertEqual(
            protected,
            [".github/workflows/build.yml", "deployment/prod.yaml"],
        )

    def test_allows_normal_source_change(self) -> None:
        protected = MODULE.classify(
            ["src/main.py", "tests/test_main.py"],
            [".github/workflows/**", "deployment/**"],
        )
        self.assertEqual(protected, [])


if __name__ == "__main__":
    unittest.main()
