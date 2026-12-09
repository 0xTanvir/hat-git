# hat-git

A [hat](https://github.com/0xTanvir/hatrack) tool that gives each context its own git identity.
When your shell enters a context, git commits with that context's name and email and connects
with its SSH key. When the shell leaves, git is back to what `~/.gitconfig` says.

`hat-git` never edits `~/.gitconfig`.

## Install

You need Rust 1.100.1 and `hat` with its shell hook loaded.

```sh
cargo install --path .
```

`hat` finds the tool by its name, `hat-git`, on `PATH`. `hat doctor` tells you if it cannot.

## Configure

Add a `[tools.git]` section to a context file in `~/.config/hat/contexts/`:

```toml
[tools.git]
user_name = "Your Name"
user_email = "you@acme.com"
ssh_key = "~/.ssh/acme_ed25519"
```

| Key | Git setting | Notes |
| --- | --- | --- |
| `user_name` | `user.name` | |
| `user_email` | `user.email` | |
| `ssh_key` | `core.sshCommand` | Git uses this key and no other, so a host where you have two accounts sees the right one. |
| `[tools.git.config]` | Anything | See below. |

Every key is optional. A key that is not in this table is an error, so a typo cannot silently
leave you with the wrong identity.

### Any other git setting

`[tools.git.config]` takes git config keys spelled the way git spells them:

```toml
[tools.git.config]
commit.gpgsign = true
gpg.format = "ssh"
user.signingkey = "~/.ssh/acme_ed25519.pub"
url."ssh://git@github.com/".insteadOf = "https://github.com/"
```

- A subsection goes in quotes, as in the `url` line.
- A list sets a key more than once: `insteadOf = ["https://a/", "git://a/"]`.
- These settings are written after the keys in the table above, so they win if both set the
  same thing.
- `hat` expands a leading `~` in every string before `hat-git` sees it.

## How it works

On `activate`, `hat-git` writes one file, `gitconfig`, into the context's state directory
(`~/.local/state/hat/contexts/<id>/`) and asks `hat` to export `GIT_CONFIG_GLOBAL` pointing at
it. The file looks like this:

```ini
[include]
	path = "~/.config/git/config"
	path = "~/.gitconfig"
[user]
	name = "Your Name"
	email = "you@acme.com"
[core]
	sshCommand = "ssh -i '/home/you/.ssh/acme_ed25519' -o IdentitiesOnly=yes"
```

`GIT_CONFIG_GLOBAL` replaces your global config, so the file includes it first. Your aliases and
other settings keep working, and the context's settings override them because git lets the last
value win. This also overrides an `includeIf` in `~/.gitconfig`.

`deactivate` does nothing. `hat` unsets `GIT_CONFIG_GLOBAL`, and the file stays for other shells
that are in the same context.

## Things to know

- **A repository's own config still wins.** `git config user.email ...` inside a repository
  overrides the context, as it overrides `~/.gitconfig`.
- **`git config --global` writes to the generated file while a context is active,** and the next
  activation overwrites it. Edit `~/.gitconfig` directly, or run the command in a shell with no
  context.
- **A `GIT_CONFIG_GLOBAL` you set yourself is not included.** The generated file includes the two
  standard locations only.
- **If `hat-git` fails, `hat` skips it with a warning** and git uses your default identity. Read
  the warning before you commit.

## Without hat

The tool is an ordinary executable. Send it the context as JSON:

```sh
echo '{
  "version": 1,
  "context": {"id": "acme", "name": "Acme Corp"},
  "config": {"user_email": "you@acme.com"},
  "state_dir": "/tmp/acme"
}' | hat-git activate
```

It prints the environment change it wants:

```json
{"env":{"set":{"GIT_CONFIG_GLOBAL":"/tmp/acme/gitconfig"},"unset":[]},"summary":"git identity you@acme.com"}
```

The contract is described in the
[hatrack spec](https://github.com/0xTanvir/hatrack/blob/main/docs/spec/context-schema-and-tool-contract.md).

## Develop

```sh
cargo build
cargo fmt
cargo clippy --all-targets
```

| File | Holds |
| --- | --- |
| `src/main.rs` | Parses arguments, calls `hat_git::run` and maps the result to an exit code |
| `src/lib.rs` | `run`, and reading the input from stdin |
| `src/args.rs` | clap definitions only |
| `src/contract.rs` | The JSON types of the hat tool contract |
| `src/settings.rs` | The `[tools.git]` section and how it becomes git config entries |
| `src/gitconfig.rs` | Rendering and writing the git config file |
| `src/activate.rs` | The `activate` call |

## License

Apache-2.0. See [LICENSE](LICENSE).
