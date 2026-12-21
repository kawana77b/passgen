# passgen

A cross-platform CLI tool for generating cryptographically secure random passwords, passphrases and unique IDs.

- Passwords are generated using the OS-provided CSPRNG
- Each character group (lowercase, uppercase, digits, symbols) is guaranteed to appear at least once, at unpredictable positions
- Strength estimated by entropy (bits), with rule-of-thumb levels
- Single binary, no runtime dependencies
- Supports Windows (x86_64) / macOS (Apple Silicon) / Linux (x86_64, arm64)

## Why did you create this?

It's for personal use. There are plenty of tools like this out there.

## Installation

### Download

Download the latest binary from the [Releases](../../releases) page.

### Build from source

Requires a [Rust](https://www.rust-lang.org/tools/install) toolchain.

```sh
cargo install --locked --git https://github.com/kawana77b/passgen.git
```

## Usage

### Password generation

Passwords are sorted by entropy (strongest first).

```sh
# Default: 10 passwords, 16 characters, letters + digits + common symbols
passgen

# Specify length
passgen -l 24

# Specify count
passgen -n 5

# Letters and digits only
passgen -r alnum

# With symbols — safe set (-_.)
passgen -r full -s safe

# With symbols — full set, 32 characters
passgen -r full -s full -l 32

# Show entropy-based strength level next to each password
passgen --show-strength
passgen -S

# Copy the strongest password to the clipboard
passgen --clip
passgen -c
```

> [!NOTE]
> On Linux, `wl-clipboard` (Wayland), `xclip` or `xsel` must be installed for clipboard support.

#### Flags

| Flag              | Short | Default  | Description                                             |
| ----------------- | ----- | -------- | ------------------------------------------------------- |
| `--length`        | `-l`  | `16`     | Password length (1-1024)                                |
| `--rule`          | `-r`  | `full`   | Generation rule (see below)                             |
| `--symbol-set`    | `-s`  | `common` | Symbol set when using `--rule=full`                     |
| `--count`         | `-n`  | `10`     | Number of passwords to generate (1-100000)              |
| `--show-strength` | `-S`  | `false`  | Show entropy-based strength level next to each password |
| `--clip`          | `-c`  | `false`  | Copy the strongest password to the clipboard            |

#### Rules (`--rule`)

| Value   | Characters             | Description                              |
| ------- | ---------------------- | ---------------------------------------- |
| `lower` | a-z                    | Lowercase letters only                   |
| `mixed` | a-z, A-Z               | Upper and lowercase letters              |
| `alnum` | a-z, A-Z, 0-9          | Letters and digits                       |
| `full`  | a-z, A-Z, 0-9, symbols | Letters, digits, and symbols _(default)_ |

#### Symbol sets (`--symbol-set`, used with `--rule=full`)

| Value    | Characters                  | Description                                |
| -------- | --------------------------- | ------------------------------------------ |
| `safe`   | `-_.`                       | Safe — unlikely to be rejected by websites |
| `common` | `!@#$%^&*`                  | Common _(default)_                         |
| `full`   | `!@#$%^&*()-_=+[]{};:,./?'` | Full — all supported symbols               |

> [!TIP]
> Run `passgen list-rules` to display this information in the terminal.

---

### Passphrase generation

Passphrases are easier to remember and type than random characters, for example for a master password or an OS login. Words are picked at random from the [EFF large wordlist](https://www.eff.org/dice) (7776 words, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)).

```sh
# Default: 10 passphrases, 7 words separated by hyphens
passgen phrase

# Specify the number of words and the separator
passgen phrase -w 8 --sep _

# Separate words with spaces
passgen phrase --space
passgen phrase -s

# For sites requiring uppercase letters and digits
passgen phrase --capitalize --number
```

#### Flags

| Flag              | Short | Default | Description                                               |
| ----------------- | ----- | ------- | --------------------------------------------------------- |
| `--words`         | `-w`  | `7`     | Number of words (1-100)                                   |
| `--sep`           |       | `-`     | Text placed between words                                 |
| `--space`         | `-s`  | `false` | Separate words with spaces, same as `--sep " "`           |
| `--capitalize`    |       | `false` | Capitalize the first letter of each word                  |
| `--number`        |       | `false` | Append a random digit                                     |
| `--count`         | `-n`  | `10`    | Number of passphrases to generate (1-100000)              |
| `--show-strength` | `-S`  | `false` | Show entropy-based strength level next to each passphrase |
| `--clip`          | `-c`  | `false` | Copy the first passphrase to the clipboard                |

Each word adds about 12.9 bits of entropy and `--number` adds about 3.3 bits. The default of 7 words gives about 90.5 bits (`very strong`), and 6 words give about 77.5 bits (`strong`).

---

### Password strength check

Check the entropy and strength level of any password string. Output is JSON and does not include the password itself.

```sh
passgen check "myPassword123!"
```

```json
{
  "length": 14,
  "entropy_bits": 88.49,
  "level": "very strong"
}
```

A password given as an argument can remain in the shell history and is visible in the process list. Omit the argument to read the first line of standard input instead:

```sh
passgen check < password.txt
```

Strength levels are based on entropy (bits):

| Level       | Entropy      |
| ----------- | ------------ |
| weak        | < 40 bits    |
| fair        | 40 – 59 bits |
| strong      | 60 – 79 bits |
| very strong | ≥ 80 bits    |

Please note that this is a kind of score and is not strictly based on professional information engineering.

> [!WARNING]
> The score only considers the kinds and number of characters. It does not detect dictionary words, sequences or leaked passwords, so guessable passwords such as `Password123!` can still be rated `strong`. Passphrases are overrated too. For passwords and passphrases generated by this tool, use `--show-strength` instead, which calculates the entropy from the generation settings.

---

### Unique ID generation

This tool includes a feature for generating unique IDs.

```sh
# UUID v4 (random)
passgen uid v4

# UUID v7 (time-sortable)
passgen uid v7

# NanoID
passgen uid nanoid

# Specify count
passgen uid v4 -n 5
```

#### Flags

| Flag      | Short | Default | Description                          |
| --------- | ----- | ------- | ------------------------------------ |
| `--count` | `-n`  | `10`    | Number of IDs to generate (1-100000) |

---

### Shell completion

```sh
# bash, elvish, fish, powershell, zsh
passgen completion bash
```

---

## Development

Open the repository in the Dev Container, which provides Rust and [just](https://just.systems/).

```sh
just          # list available recipes
just build    # build the debug binary
just test     # run tests
just lint     # check formatting and run clippy
just release  # build the size-optimized release binary
```

After changing dependencies, regenerate `CREDITS` with `just credits` (run `just setup` once to install the required tool).

### Release

1. Update `version` in `Cargo.toml` and run `just build` to update `Cargo.lock`.
2. Commit, then push a matching tag such as `v0.0.3`.
3. GitHub Actions builds the binaries and creates a draft release. Review and publish it.
