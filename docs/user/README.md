# openLDE user guide

openLDE is not usable as a desktop yet. This guide grows with each milestone; see
`docs/roadmap/tasks.json` for what is planned.

The `openlde` and `xdg-desktop-portal-openlde` commands currently parse `--nested`,
`--headless`, `--drm`, `--socket <name>` and `--safe-mode`. Both also support `--help`
and `--version`. Successful parsing reports that session startup is not implemented yet.
Unknown options and a missing socket name produce an error with usage information.
