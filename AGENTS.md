Read the repository's existing instructions before editing.

This checkout participates in the Dark Factory autonomous engineering loop.

## Delivery contract

- Work only on the attached Linear issue and mapped repository.
- Never commit directly to a protected branch.
- Use an isolated worktree and a scoped branch.
- Write failing tests before implementation.
- Run the repository-native validation gate.
- Never weaken tests, CI, coverage, security, auth, policy, or protected paths.
- Never print, commit, or persist credentials or sensitive payloads.
- Stop and add human-review-required for protected, production, security,
  IaC/GitOps, migration, deployment, policy, or ambiguous decisions.
<!-- BEGIN LATTIX ENGINEERING GOVERNANCE -->
## Deterministic engineering governance

- Start from a clean worktree and scoped branch.
- Before implementation, produce a PASS/CONDITIONAL/FAIL record with python3 scripts/evaluate-engineering-decision.py --root . --plan <plan.json> --output <record.json>.
- Protected, production, security, infrastructure, migration, deployment, or policy changes require explicit human authorization.
- Never weaken tests, lint, type checks, coverage, security gates, or repository-native validation.
- Run python3 scripts/validate-engineering-policy.py --require-clean before handoff.
- CONDITIONAL requires the exact missing evidence or authorization; FAIL prohibits mutation.
<!-- END LATTIX ENGINEERING GOVERNANCE -->
