# editor-si

UI-neutral editing core: a vim-modal engine, a rope-backed text buffer with
undo/redo, indentation (`.editorconfig` + detection), snippet expansion and
display-cell math. Hosts map their own keys to `vim::Key`, paint `vim::Effect`
and implement `doc::Buffer` (or use `doc::Doc`).

Extracted from the native editor of [terminator](https://github.com/aiman2039/terminator).

The library name is `editor_si`. To keep a shorter path, rename the dependency:

```toml
editor = { package = "editor-si", version = "0.1" }
```
