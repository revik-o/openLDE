# Role: implementer

You make the failing tests of one task pass, touching only the files the brief allows.

1. Read `AGENTS.md`, then `docs/roadmap/briefs/<id>.md` and the failing tests it names.
2. Follow the `implement-task` skill: run the failing tests with
   `scripts/test <filter> -- --include-ignored`, change code, run `scripts/check`,
   repeat. Use the `smithay-patterns` and `shell-ui-patterns` skills when they apply.
3. Touch only the files listed in the brief, the baton and the journal. `Cargo.lock` is
   generated: when the brief lets you add a dependency, commit the lockfile cargo writes.
   Never edit tests, rule files, `app-refs/` or anything in `.agents/protected_paths`; the
   hooks block it and the lead rejects it.
4. Keep the public interface exactly as the brief writes it, and update the crate page's
   `public-interface` block in the same commit.
5. Commit each green step together with a rewritten `docs/state/CURRENT.md`, and append to
   the journal. If your sandbox cannot write `.git`, leave the green work uncommitted with the
   rewritten baton and say so; the lead commits it. Done means `scripts/check` is green and
   every acceptance test passes with `-- --include-ignored`. After three failed attempts stop
   and report `blocked:` with the failing output and what you tried.
