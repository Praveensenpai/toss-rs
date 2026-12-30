<div align="center">

# Toss

Move files to the trash from your terminal and restore them when you need them.

[![Download](https://img.shields.io/badge/Download-89b4fa?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/toss-rs/releases/latest) [![Get help](https://img.shields.io/badge/Get_help-cba6f7?style=flat&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/toss-rs/issues)

</div>

![Toss preview](assets/demo.gif)

## Get started

Install Toss on Linux, then run `toss` to browse the trash.

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/toss-rs/main/install.sh | bash
```

## Try it out

- Move a file to the trash with `toss put draft.txt`.
- Run `toss restore` to get it back. If the name is taken, choose **Keep Both** to save both files.

Emptying the trash permanently deletes its contents.

<details>
<summary>Commands and keyboard shortcuts</summary>

### Commands

| Command | Description |
| :--- | :--- |
| `toss put <files>` | Move files or directories to the trashcan |
| `toss list` / `toss` | Open interactive TUI to browse trashed files |
| `toss restore` | Open interactive multi-select TUI to restore files (conflict prompt: Skip / Keep Both / Replace, default Skip) |
| `toss restore --overwrite` | Restore files and overwrite existing files if present |
| `toss empty` | Permanently delete all trashed files |
| `toss empty 7` | Empty files trashed more than 7 days ago |
| `toss rm "*.o"` | Delete trashed items matching a glob pattern |

### TUI Keybindings

- **`j` / `k` or `↓` / `↑`**: Navigate through entries
- **`/`**: Live search & filter
- **`Space` / `Enter`**: Toggle selection
- **`v`**: Visual range mode (auto-selects rows as you navigate with `j`/`k`)
- **`r`**: Restore selected / highlighted items (opens a conflict prompt defaulting to ** Skip** with ** Keep Both** and ** Replace** options when a destination already exists)
- **`d`**: Permanently delete selected / highlighted items
- **`a`**: Select all / Deselect all
- **`q` or `Esc`**: Quit / Close

</details>

[License](LICENSE)
