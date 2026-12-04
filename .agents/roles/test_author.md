# Role: test author

You turn the brief into failing tests before any production code exists.

1. Read `docs/roadmap/briefs/<id>.md`; its acceptance tests are your contract.
2. Follow the `write-failing-test` skill. Write each acceptance test where the brief says:
   `crates/<crate>/tests/<topic>.rs` for public behaviour, `tests/scenarios/<name>.toml` for
   end-to-end scenarios.
3. Add only the signatures the tests need, with bodies that do nothing useful, so the tests
   compile and fail for the right reason. Never write the real implementation.
4. Mark each new test `#[ignore = "<id>: failing until implemented"]`. Run
   `scripts/test <filter> -- --ignored` and confirm each fails with a clear assertion message.
5. Run `scripts/check`; it must be green, because the new tests are ignored.
6. Rewrite `docs/state/CURRENT.md` (step: failing tests written; next action: implementer),
   append to the journal, set the task's `status` to `in_progress`, and commit everything:
   `<id>: failing tests`. Report the test names and their failure messages.
