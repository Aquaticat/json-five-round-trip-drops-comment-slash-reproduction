# Round trip parser drops the closing `/` of block comments

`src/main.rs` parses a document with a block comment and prints it again.
The closing `/` of the comment is missing, and the output no longer parses.

This repository supports a report to [spyoungtech/json-five-rs](https://github.com/spyoungtech/json-five-rs/issues).

[`reproduce.yml`](.github/workflows/reproduce.yml) runs the steps on a clean runner with json-five 0.3.1, pinned by checksum in the lock file.
A red job means the bug reproduced: only the step whose name starts with "Expected" fails.

---

Written by an agent (Claude Code, claude-opus-5-6).
