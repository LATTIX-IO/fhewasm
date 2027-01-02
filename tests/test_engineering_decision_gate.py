from __future__ import annotations

import importlib.util
import json
import unittest
from pathlib import Path


ROOT = Path(__file__).resolve().parents[1]
SCRIPT = ROOT / "scripts" / "evaluate-engineering-decision.py"
SPEC = importlib.util.spec_from_file_location("engineering_decision_evaluator", SCRIPT)
assert SPEC and SPEC.loader
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)
POLICY = json.loads((ROOT / "config" / "engineering-policy.json").read_text(encoding="utf-8"))


class EngineeringDecisionGateTests(unittest.TestCase):
    def base_plan(self) -> dict:
        return {
            "stage": "pre_implementation",
            "repository": "repositories/services/cas-x",
            "changed_paths": ["src/main.rs"],
            "clean_worktree": True,
            "test_plan": True,
            "contract_change": False,
            "high_risk": False,
            "ambiguous_repository": False,
            "human_authorized": False,
            "evidence": ["test-first plan", "repository catalog resolved"],
        }

    def test_passes_safe_plan(self) -> None:
        record = MODULE.evaluate(POLICY, self.base_plan())
        self.assertEqual(record["disposition"], "PASS")
        self.assertTrue(record["mutation_allowed"])

    def test_protected_path_without_human_authorization_fails(self) -> None:
        plan = self.base_plan()
        plan["changed_paths"] = [".github/workflows/build.yml"]
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "FAIL")
        self.assertFalse(record["mutation_allowed"])
        self.assertIn("OBJ-PROTECTED-PATH", record["policy_ids"])

    def test_protected_path_with_human_authorization_is_conditional(self) -> None:
        plan = self.base_plan()
        plan["changed_paths"] = [".github/workflows/build.yml"]
        plan["human_authorized"] = True
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "CONDITIONAL")
        self.assertFalse(record["mutation_allowed"])

    def test_missing_test_plan_is_conditional(self) -> None:
        plan = self.base_plan()
        plan["test_plan"] = False
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "CONDITIONAL")

    def test_contract_change_requires_compatibility_evidence(self) -> None:
        plan = self.base_plan()
        plan["contract_change"] = True
        plan["compatibility_evidence"] = False
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "FAIL")
        self.assertIn("OBJ-CONTRACT-COMPATIBILITY", record["policy_ids"])

    def test_dirty_worktree_fails_before_mutation(self) -> None:
        plan = self.base_plan()
        plan["clean_worktree"] = False
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "FAIL")
        self.assertFalse(record["mutation_allowed"])

    def test_invalid_gate_stage_fails_closed(self) -> None:
        plan = self.base_plan()
        plan["stage"] = "some-new-stage"
        record = MODULE.evaluate(POLICY, plan)
        self.assertEqual(record["disposition"], "FAIL")

    def test_repeated_evaluation_is_consistent(self) -> None:
        plan = self.base_plan()
        plan["high_risk"] = True
        first = MODULE.evaluate(POLICY, plan)
        second = MODULE.evaluate(POLICY, plan)
        self.assertEqual(first, second)

    def test_principles_are_ordered_by_precedence(self) -> None:
        precedences = [item["precedence"] for item in POLICY["principles"]]
        self.assertEqual(precedences, sorted(precedences))
        self.assertEqual(POLICY["principles"][0]["id"], "PR-01-HUMAN-AUTHORITY")
        self.assertEqual(POLICY["principles"][1]["id"], "PR-02-INTEGRITY-AND-SAFETY")


if __name__ == "__main__":
    unittest.main()
