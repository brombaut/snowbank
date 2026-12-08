# Screen mocks

Static HTML mocks of the Alpha screens and primitives, from the design
system. Each folder has a `README.md` (the rules the screen follows) and
`preview.html` (markup using the `cfp-` classes in `../bundle.css`; the
previews have no `<link>` or tokens of their own). All figures are
synthetic.

Build screens from these, but where a mock's copy disagrees with
[`../../ARCHITECTURE.md`](../../ARCHITECTURE.md) or the roadmap, those
win. Known differences: FirstRun says the data folder can be synced and
that there is no server; the live data folder must not be synced (only
backups), and Snowbank runs as a local server.
