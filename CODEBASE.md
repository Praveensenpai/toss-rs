# CODEBASE.md: toss Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/empty.rs` (Role: general, Lines: 42)
- **Responsibility**: Core general logic in src/empty.rs
- **Imports**: use crate :: trash , use anyhow :: Result , use chrono :: { Duration , Local } , use std :: fs 
- **Public Functions & Signatures**:
  ```rust
  fn run (days : Option < u64 >) -> Result < () >
  ```

### `src/list/view.rs` (Role: general, Lines: 172)
- **Responsibility**: Core general logic in src/list/view.rs
- **Imports**: use crate :: trash :: TrashEntry , use crate :: ui :: { self , FeedbackKind } , use humansize :: { format_size , BINARY } , use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { Block , Borders , Clear , Paragraph , Row , Table , TableState } , Frame , } , use std :: collections :: HashSet , use std :: time :: Instant 

### `src/list.rs` (Role: general, Lines: 342)
- **Responsibility**: Core general logic in src/list.rs
- **Imports**: use crate :: trash :: { self , TrashEntry } , use crate :: ui :: FeedbackKind , use anyhow :: { Context , Result } , use crossterm :: { event :: { self , Event , KeyCode , KeyEvent , KeyModifiers } , execute , terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen } , } , use ratatui :: { backend :: CrosstermBackend , widgets :: TableState , Terminal } , use std :: collections :: HashSet , use std :: fs , use std :: io , use std :: time :: { Duration , Instant } , use view :: { draw_list_ui , ListViewData } 
- **Public Functions & Signatures**:
  ```rust
  fn run () -> Result < () >
  ```

### `src/main.rs` (Role: general, Lines: 97)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: Result , use clap :: { CommandFactory , Parser , Subcommand } , use clap_complete :: { generate , Shell } , use std :: io 

### `src/remove.rs` (Role: general, Lines: 47)
- **Responsibility**: Core general logic in src/remove.rs
- **Imports**: use crate :: trash , use anyhow :: Result , use glob :: Pattern , use std :: fs 
- **Public Functions & Signatures**:
  ```rust
  fn run (pattern_str : & str) -> Result < () >
  ```

### `src/restore.rs` (Role: general, Lines: 191)
- **Responsibility**: Core general logic in src/restore.rs
- **Imports**: use crate :: trash :: { self , TrashEntry } , use crate :: ui , use anyhow :: { Context , Result } , use crossterm :: { event :: { self , Event , KeyCode , KeyModifiers } , execute , terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen } , } , use humansize :: { format_size , BINARY } , use ratatui :: { backend :: CrosstermBackend , layout :: { Constraint , Direction , Layout } , widgets :: { Block , Borders , Paragraph , Row , Table , TableState } , Terminal , } , use std :: collections :: HashSet , use std :: fs , use std :: io 
- **Public Functions & Signatures**:
  ```rust
  fn run (overwrite : bool) -> Result < () >
  ```

### `src/self_update/json.rs` (Role: general, Lines: 108)
- **Responsibility**: Core general logic in src/self_update/json.rs

### `src/self_update/tests.rs` (Role: general, Lines: 82)
- **Responsibility**: Core general logic in src/self_update/tests.rs
- **Imports**: use super :: * 

### `src/self_update.rs` (Role: general, Lines: 370)
- **Responsibility**: Core general logic in src/self_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: { self , IsTerminal , Write } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: sync :: mpsc :: { self , Receiver } , use std :: thread , use std :: time :: { SystemTime , UNIX_EPOCH } , use json :: { extract_assets , extract_json_bool , extract_json_string , extract_json_u64 } 
- **Types & Enums**:
  ```rust
  pub struct UpdateState
  pub struct ReleaseInfo
  ```
- **Public Functions & Signatures**:
  ```rust
  fn current_version () -> & 'static str
  fn parse_semver (raw : & str) -> Option < (u64 , u64 , u64) >
  fn is_newer_version (current : & str , candidate : & str) -> bool
  fn update_state_path () -> PathBuf
  fn load_update_state (path : & Path) -> UpdateState
  fn save_update_state (path : & Path , state : & UpdateState) -> Result < () , String >
  fn should_check_for_update (state : & UpdateState , now : u64) -> bool
  fn parse_release_json (raw : & str , os : & str , arch : & str) -> Result < ReleaseInfo , String >
  fn fetch_latest_release () -> Result < ReleaseInfo , String >
  fn check_update_if_due () -> Option < ReleaseInfo >
  fn spawn_background_check () -> Option < Receiver < ReleaseInfo > >
  fn report_if_ready (rx : Option < Receiver < ReleaseInfo > >)
  fn install_release_to (release : & ReleaseInfo , target_exe : & Path) -> Result < () , String >
  fn run_update_cli (auto_yes : bool) -> Result < () , String >
  ```

### `src/trash.rs` (Role: general, Lines: 194)
- **Responsibility**: Core general logic in src/trash.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use chrono :: Local , use std :: fs , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct TrashEntry
  ```
- **Public Functions & Signatures**:
  ```rust
  fn trash_dir () -> Result < PathBuf >
  fn files_dir () -> Result < PathBuf >
  fn info_dir () -> Result < PathBuf >
  fn put (files : & [String]) -> Result < () >
  fn list_entries () -> Result < Vec < TrashEntry > >
  ```

### `src/ui.rs` (Role: tui, Lines: 48)
- **Responsibility**: Core tui logic in src/ui.rs
- **Imports**: use ratatui :: style :: { Color , Modifier , Style } 
- **Types & Enums**:
  ```rust
  pub enum FeedbackKind
  ```
- **Public Functions & Signatures**:
  ```rust
  fn style_header () -> Style
  fn style_selected () -> Style
  fn style_dimmed () -> Style
  fn style_success () -> Style
  fn style_warn () -> Style
  fn style_alert () -> Style
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
