# RustTool
A general purpose command line tool, with a growing set of commands.

If you like this, :star: star this project!

## Getting Started

### Commands

| Command | Description |
| --- | --- |
| `process` | Gather files from common inbox folders into one place |

### process

The `process` command moves the contents of these folders in the user's
profile:

- `Documents`
- `Downloads`
- `OneDrive/Documents`
- `OneDrive/Pictures`

into `Data/Inbox` in the user's profile. The profile is `USERPROFILE` on
Windows and `HOME` on Unix.

Items that already exist in `Data/Inbox` are skipped, as are symbolic links
and junctions.

**Caution:** This moves real files. Review the folders above before running
it.

## Installation

### Git
git clone https://github.com/jamesjohnmcguire/RustTool

### Prerequisites
- [Rust](https://www.rust-lang.org/tools/install) (stable)
- On Windows, the Visual Studio C++ build tools

### Building
From the repository root:

```
DevelopmentTools\build.cmd          (Windows)
DevelopmentTools/build.sh           (Unix, Git Bash)
```

Pass `clean` to either script to remove the build output.

The Cargo workspace is in `SourceCode`, so `cargo build` and `cargo test` can
also be run from there.

On Windows, Git Bash's `/usr/bin/link` can hide the Visual Studio `link.exe`,
causing link errors. If that happens, build from cmd or PowerShell instead.

## Usage

```
rusttool process [-s | --strict] [-d | --dry-run]
```

| Option | Description |
| --- | --- |
| `-s`, `--strict` | Stop at the first error and exit with code 1. Without it, errors are reported as warnings and processing continues. |
| `-d`, `--dry-run` | Show what would be moved, and what would be skipped, without moving anything. |

Running `rusttool` with no command prints usage and exits with code 1.

## Project Layout

| Folder | Description |
| --- | --- |
| `SourceCode/rusttool` | The command line program |
| `SourceCode/commands` | Command line argument parsing library |
| `SourceCode/inboxes` | Inbox processing library |
| `DevelopmentTools` | Build scripts |
| `Support` | Notes and task list |

## Contributing

If you have a suggestion that would make this better, please fork the repo and create a pull request. You can also simply open an issue with the tag "enhancement".

### Process:

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingFeature`)
3. Commit your Changes (`git commit -m 'Add some AmazingFeature'`)
4. Push to the Branch (`git push origin feature/AmazingFeature`)
5. Open a Pull Request

### Coding style
Please match the current coding style.  Most notably:
1. One operation per line
2. Use complete English words in variable and method names
3. Attempt to declare variable and method names in a self-documenting manner


## License

Distributed under the MIT License. See `LICENSE` for more information.

## Contact

James John McGuire - jamesjohnmcguire@gmail.com

Project Link: [https://github.com/jamesjohnmcguire/RustTool](https://github.com/jamesjohnmcguire/RustTool)
