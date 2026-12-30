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

### `src/list/batch.rs` (Role: general, Lines: 143)
- **Responsibility**: Core general logic in src/list/batch.rs
- **Imports**: use super :: AppState , use crate :: restore :: { has_conflict , prompt_conflict_in_tui , restore_with_action , ConflictAction , RestoreOutcome , } , use crate :: trash :: TrashEntry , use crate :: ui :: FeedbackKind , use anyhow :: Result , use ratatui :: { backend :: CrosstermBackend , Terminal } , use std :: fs , use std :: io 

### `src/list/view.rs` (Role: general, Lines: 172)
- **Responsibility**: Core general logic in src/list/view.rs
- **Imports**: use crate :: trash :: TrashEntry , use crate :: ui :: { self , FeedbackKind } , use humansize :: { format_size , BINARY } , use ratatui :: { layout :: { Constraint , Direction , Layout , Rect } , style :: { Color , Modifier , Style } , text :: { Line , Span } , widgets :: { Block , Borders , Clear , Paragraph , Row , Table , TableState } , Frame , } , use std :: collections :: HashSet , use std :: time :: Instant 

### `src/list.rs` (Role: general, Lines: 271)
- **Responsibility**: Core general logic in src/list.rs
- **Imports**: use crate :: trash :: { self , TrashEntry } , use crate :: ui :: FeedbackKind , use anyhow :: Result , use batch :: { apply_batch_delete , apply_batch_restore } , use crossterm :: { event :: { self , Event , KeyCode , KeyEvent , KeyModifiers } , execute , terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen } , } , use ratatui :: { backend :: CrosstermBackend , widgets :: TableState , Terminal } , use std :: collections :: HashSet , use std :: io , use std :: time :: { Duration , Instant } , use view :: { draw_list_ui , ListViewData } 
- **Public Functions & Signatures**:
  ```rust
  fn run () -> Result < () >
  ```

### `src/main.rs` (Role: general, Lines: 105)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: Result , use clap :: { CommandFactory , Parser , Subcommand } , use clap_complete :: { generate , Shell } , use std :: io 

### `src/remove.rs` (Role: general, Lines: 47)
- **Responsibility**: Core general logic in src/remove.rs
- **Imports**: use crate :: trash , use anyhow :: Result , use glob :: Pattern , use std :: fs 
- **Public Functions & Signatures**:
  ```rust
  fn run (pattern_str : & str) -> Result < () >
  ```

### `src/restore/conflict.rs` (Role: general, Lines: 298)
- **Responsibility**: Core general logic in src/restore/conflict.rs
- **Imports**: use crate :: trash :: TrashEntry , use crate :: ui , use anyhow :: { Context , Result } , use crossterm :: event :: { self , Event , KeyCode , KeyEvent , KeyModifiers } , use ratatui :: { backend :: CrosstermBackend , layout :: { Constraint , Direction , Layout , Rect } , text :: { Line , Span } , widgets :: { Block , Borders , Clear , Paragraph , Wrap } , Frame , Terminal , } , use std :: fs , use std :: io , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub enum ConflictAction
  pub enum RestoreOutcome
  ```
- **Public Functions & Signatures**:
  ```rust
  fn has_conflict (target : & Path) -> bool
  fn unique_restore_path (target : & Path) -> PathBuf
  fn restore_with_action (entry : & TrashEntry , action : ConflictAction) -> Result < RestoreOutcome >
  fn conflict_key_action (key : KeyEvent) -> Option < ConflictAction >
  fn prompt_conflict_in_tui (terminal : & mut Terminal < CrosstermBackend < io :: Stdout > > , target : & Path ,) -> Result < ConflictAction >
  ```

### `src/restore.rs` (Role: general, Lines: 203)
- **Responsibility**: Core general logic in src/restore.rs
- **Imports**: pub use conflict :: { has_conflict , prompt_conflict_in_tui , restore_with_action , ConflictAction , RestoreOutcome , } , use crate :: trash :: { self , TrashEntry } , use crate :: ui , use anyhow :: Result , use crossterm :: { event :: { self , Event , KeyCode , KeyModifiers } , execute , terminal :: { disable_raw_mode , enable_raw_mode , EnterAlternateScreen , LeaveAlternateScreen } , } , use humansize :: { format_size , BINARY } , use ratatui :: { backend :: CrosstermBackend , layout :: { Constraint , Direction , Layout } , widgets :: { Block , Borders , Paragraph , Row , Table , TableState } , Terminal , } , use std :: collections :: HashSet , use std :: io 
- **Public Functions & Signatures**:
  ```rust
  fn run (overwrite : bool) -> Result < () >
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
