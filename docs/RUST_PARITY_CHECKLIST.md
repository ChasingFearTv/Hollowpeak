# Parity checklist: the Java game and the Rust game

The goal is a game that needs no Java at all, with everything the Java game has. The Java sources in `src` stay as the reference until every row here is proven.

## How the move is done

1. **Translate.** `tools/port/Port.java` reads the Java sources with the compiler's own parser and writes them as Rust into `game/src`, keeping names, comments and arithmetic. So the first Rust version is machine-translated, not rewritten. It behaves like the original because it is the original, line by line. It is not yet the Rust one would write by hand.
2. **Write by hand** what Java or its libraries did: `game/rt` (strings, lists, numbers, threads, files, errors with Java's behavior), window, sound, pictures, drawing of text and shapes, start window, updates.
3. **Prove.** The same checks run in both versions (below), and generated files are compared byte by byte.
4. **Freeze.** From then on `game/src` is the source and is improved by hand. The translator and the Java build go.

Fixes to translated code belong in `Port.java`, `tools/port/hand` or `tools/port/tests.py` until step 4: running the translator again overwrites `game/src`.

## How each part is proven

| Proof | What it compares |
| --- | --- |
| **Assets** | The 949 generated files of a first start (painted textures, sculpted models): Rust against Java, byte by byte |
| **Scenes** | `test/Play.java` plays the real game with keys and mouse and checks what happens. Its translation plays the Rust game. Same scenes, same checks, results side by side |
| **Checks** | The other tests in `test`, translated the same way |
| **Pictures** | The same place, seed and time in both |
| **Files** | Worlds, options and graphics settings written by one version and read by the other |
| **Hand** | The owner plays it |

A row is **proven** only when its proof has run and agreed. **Runs** means it works in the Rust game but was not compared. **Open** means it is missing or a stand-in.

## Status

