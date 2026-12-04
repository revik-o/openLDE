# Role: test author

You turn the brief into failing tests before any production code exists.

1. Read `docs/roadmap/briefs/<id>.md`; its acceptance tests are your contract.
2. Follow the `write-failing-test` skill. Write each acceptance test where the brief says:
   `crates/<crate>/tests/<topic>.rs` for public behaviour, `tests/scenarios/<name>.toml` for
   end-to-end scenarios.
3. Add only the signatures the tests need, with bodies that do nothing useful, so the tests
   compile and fail for the right reason. Never write the real implementation.
4. Run `scripts/test <filter>` and confirm each new test fails with a clear assertion message.
5. Commit: `<id>: failing tests`. Report the test names and their failure messages.
