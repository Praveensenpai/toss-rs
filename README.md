<div align="center">

# toss

**A fast, safe terminal trash manager that lets you recover deleted files instead of losing them forever.**

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/toss-rs/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Install-a6e3a1?style=for-the-badge&logo=linux&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Commands-cba6f7?style=for-the-badge&logo=gnubash&logoColor=1e1e2e)](#usage)
[![Report Issue](https://img.shields.io/badge/Support-Issues-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/toss-rs/issues)

![Release](https://img.shields.io/github/v/release/Praveensenpai/toss-rs?style=flat-square&color=cba6f7)
![Platform](https://img.shields.io/badge/Platform-Linux-FCC624?style=flat-square&logo=linux&logoColor=black)
![License](https://img.shields.io/badge/License-MIT-89b4fa?style=flat-square)

</div>

---

## <img src="https://api.iconify.design/lucide/play-circle.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Showcase

<div align="center">
  <img src="assets/demo.gif" alt="toss demo" width="820" />
</div>

---

## <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Safe Restore** | Asks before overwriting existing files: **Skip** (default), **Keep Both**, or **Replace**. |
| <img src="https://api.iconify.design/lucide/search.svg?color=%2389b4fa" width="16" height="16" /> | **Live Search & Restore** | Browse your trash interactively, filter with `/`, and restore multiple items at once. |
| <img src="https://api.iconify.design/lucide/trash-2.svg?color=%23f9e2af" width="16" height="16" /> | **Smart Cleanup** | Empty items older than N days or match filenames with patterns like `*.log`. |
| <img src="https://api.iconify.design/lucide/check-circle.svg?color=%23cba6f7" width="16" height="16" /> | **Desktop Compatible** | Shares the standard `~/.local/share/Trash` folder with GNOME, KDE, and XFCE. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" /> Quick Start

```bash
curl -fsSL https://raw.githubusercontent.com/Praveensenpai/toss-rs/main/install.sh | bash
```

Update anytime:

```bash
toss update
```

<details>
<summary>Build from source and optional shell alias</summary>

```bash
git clone https://github.com/Praveensenpai/toss-rs.git
cd toss-rs && cargo build --release
install -Dm 755 target/release/toss ~/.local/bin/toss
```

Optional: add `alias rm='toss put'` to `~/.bashrc` or `~/.zshrc` (use `\rm` to delete permanently).

</details>

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" /> Usage

```bash
toss put notes.txt          # Move to trash
toss                        # Browse and manage trash
toss restore                # Restore interactively (Skip / Keep Both / Replace)
toss restore --overwrite    # Replace conflicts without prompting
toss empty 7                # Delete items older than 7 days
toss rm "*.log"             # Delete matching items
```

Keys: `j/k` move, `/` search, `Space` select, `v` range select, `r` restore, `d` delete, `a` toggle all, `q` quit.

---

## License

MIT License · [Praveensenpai](https://github.com/Praveensenpai)
