# Feron in short

Feron is a programming language whose keywords are in French, with its own
interpreter written in Rust. The core has no dependency and forbids `unsafe`.
Python libraries can be imported when a program needs them.

New in 0.15: a value can carry its reason (`parce que`), `pourquoi x en clair` answers in
plain words, `toujours` recomputes only what changed, and `tout ou rien` follows the
transactions of SQLite, PostgreSQL, MariaDB and MySQL. Experimental.

New in 0.14: [Atlas](https://github.com/fwinflo2-maker/atlas), a web framework with
live components and 3D scenes, served by a Rust engine without Node; a second edition
of Feron IDE built on the open VS Code base; libraries from JavaScript, Java, PHP,
Ruby, C# and C (`importer lodash depuis javascript`); and a frozen syntax.

French is the language of the project: keywords, messages and documentation. This
page is a courtesy, not a translation.

- `toujours x = …` keeps a formula up to date, like a spreadsheet cell.
- `tout ou rien:` restores memory if the block fails.
- `pourquoi x` explains where a value came from.
- Experimental, new in 0.5: a revised French vocabulary, a full object model
  (declared attributes, checked visibility, interfaces), and Feron UI, a graphical
  toolkit with its own renderer (Windows only; exposed to screen readers, not yet
  tried with their users), exact decimals (`exact("12.50")`) and a module for
  business data. Source files now end in `.fe`; `.feron` still works.
- Experimental: contracts (`exige`, `garantit`), budgeted execution
  (`--isolé --tours`), record and replay.

Tools: `feron verifier` (static checks), `formater` (formatter), `tester` (test
runner), `serveur` (language server), and a VS Code extension in
`editeurs/vscode`. All but
`verifier` arrived in version 0.5.0.

`--isolé` is a rule of the language, **not** an operating system sandbox.

Contributions are welcome, and an issue may be written in English.
