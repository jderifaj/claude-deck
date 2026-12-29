# Claude Deck

A high-performance, VS Code-style desktop workspace built with Rust and [GPUI](https://gpui.rs) for running,
organizing and monitoring multiple Claude Code sessions side by side.

Designed for developers juggling multiple repositories, accounts and client projects, Claude Deck brings an
AI-assisted workflow into a single native interface: session management, live plan usage and developer tools
in one window.

## Core features
- **Multi-session management:** run and view several Claude Code sessions at once, in a grid or as tabs, in a
  fast native GPUI workspace. Each extra session in a repo gets its own git worktree, so sessions never edit
  the same files.
- **Account and repo mapping:** give each window its own Claude account, switch accounts mid-conversation, and
  link a GitHub identity to an account or a folder so commits and pushes go out as the right person. Reopen
  recent projects in one click.
- **Integrated developer tools:** start a project's local dev server (Astro, Next.js, Vite, Hugo, Jekyll,
  static HTML and more) on a free port, open its page in Chrome, Safari or Firefox, and test it on iPhone and
  iPad simulators when Xcode is installed.
- **Side panel:** keep your charge codes at hand for time tracking (drag sections and codes to reorder them), and see your open Asana tasks grouped by
  due date (optional; your Asana token is stored in the macOS Keychain).
- **Flexible theming:** use any VS Code theme for the whole app, or give a single window its own theme to tell
  sessions apart.
- **Live usage monitoring:** see each signed-in account's 5-hour and 7-day plan usage with reset countdowns.
- **Safety gates:** sessions that work on Claude Deck itself run in Claude Code's OS sandbox, with deny rules
  for secrets and system files that project settings can't loosen.

Built with Rust, GPUI, `alacritty_terminal` and `portable-pty`. Runs on macOS and needs the
Claude Code CLI (`claude`) installed and signed in.

## Design decisions

  ### Rust and GPUI

  Electron would have melted the CPU once you spin up eight or ten terminal instances
  streaming live text and UI—web views just start dragging. GPUI gives us GPU-accelerated
  rendering in Rust: near-zero latency, minimal RAM overhead, and no garbage collector
  stuttering while everything runs full throttle.

  ### Git worktrees

  A dedicated worktree per session prevents the agents from stepping on each other. If
  multiple Claude sessions touch the same local folder at once, you get instant state chaos
  with lock conflicts, half-baked commits, and messy git statuses. Giving each session its
  own worktree lets them work on isolated branches simultaneously while sharing one repo
  root.

  ### Sandboxed execution

  Sandboxing is pure self-preservation. You are giving autonomous agents real shell execution
  privileges; isolating each session keeps credentials contained, blocks accidental
  system-level damage, and lets you run different client accounts without leaking environment
  variables across instances.


## Getting started

### Download (no build needed)
Download `Claude-Deck-<version>.pkg` from [Releases](https://github.com/jderifaj/claude-deck/releases) and open
it. It installs Claude Deck in Applications and installs the Claude Code CLI if it's missing. Or, from a terminal:
```sh
curl -fsSL https://raw.githubusercontent.com/jderifaj/claude-deck/main/scripts/install-release.sh | sh
```
The app isn't signed with an Apple Developer ID, so the first time you open a downloaded `.pkg`, macOS says it
can't check it: open **System Settings ▸ Privacy & Security** and click **Open Anyway**. The `curl` command
skips that prompt.

### Build from source
```sh
./scripts/install.sh                # installs Xcode CLI tools, Rust and Claude Code if missing,
                                    # then builds the app into /Applications
./scripts/bundle.sh                 # just build dist/Claude Deck.app (--install copies it to Applications)
./scripts/package.sh                # build the installers: dist/Claude-Deck-<version>.pkg and .zip
cargo run --release -- ~/Sites/proj # or run directly, opening sessions for folders
```
Run from a terminal, Claude Deck quits when that terminal closes. Open the installed app for everyday use.

### Releasing
Bump `version` in `Cargo.toml`, then push a matching tag (`git tag v0.2.0 && git push origin v0.2.0`). The
Release workflow builds a universal (Apple silicon + Intel) `.pkg` and `.zip` and attaches them to a GitHub
release.

## Sessions
- **⌘T** new session in the current project · **⌘O** open folder · **⌘W** close
- Hover a project or session in the side bar to see its full path.
- Branch names follow the branch that's actually checked out, within about a second of a switch.
- Next to each window's branch badge, **↑N** is commits to push and **↓N** commits to pull (a check means
  up to date). Counts refresh every 15 seconds and the remote is fetched every 5 minutes; click to check now.
- At launch a loader covers the window until Claude Code, account logins, themes and app icons are found
  (at most 15 seconds, with a skip link after 4).
- **⌃`** or the terminal button in the far-left bar opens a terminal in the active session's folder. The first
  click asks which app to use (Ghostty, Terminal, iTerm2, Warp, WezTerm, kitty, Alacritty or Hyper, whichever are
  installed, or **Choose another app…** for any other); right-click the button to change it.
- The **Git** menu pushes or pulls the active session's branch (as its window's GitHub account; pulls only
  fast-forward), checks the remote, opens the branch on GitHub, picks the window's GitHub account, copies the
  branch name and reveals the folder in Finder.
- The **Claude** menu starts a session, restarts Claude in the active window, switches or adds accounts, runs
  `/resume`, `/compact`, `/clear` and `/model` in the active window, and updates Claude Code.
- **⌥⌘←/→** switch sessions · **⌘\\** grid ↔ tabs · **⌘B** side bar · **⇧⌘E / ⇧⌘T** sessions / themes
- Shift/Option+Enter inserts a newline in Claude's prompt; ⌘C / ⌘V copy and paste.

## Browsers
The Chrome, Safari and Firefox buttons in the far-left bar (shown for those installed) open the active session's
local page: a server listening on a local port that the session started or that runs in its folder (preferring
the session's own, then the lowest port), else the lowest web port its Docker Compose services publish, else
the folder's `index.html`. A notice shows which URL opened. If another project listens on the same port, the
URL uses the address that reaches this session's server (`127.0.0.1` or `[::1]` rather than `localhost`), and
the notice names the other process.

The webserver button starts the folder's dev server on a free port, or shows the one already running. For a
folder whose Docker Compose services are up, it lists every published port by service, with links for the ones
that answer as web pages; it doesn't start or stop Compose.

Below them, the Device Hub button (shown once Xcode is installed) lists the iPhone and iPad simulators
Xcode has (any you add in DeviceHub show up the next time the menu opens). Picking one opens the same page
in Safari on that device, booting it if needed. A device on several iOS versions is listed once: the
running copy, else the newest. The simulator window opens in DeviceHub.app (Xcode 27 on), or
Simulator.app on older Xcodes.

## Safety gates
Sessions working on Claude Deck itself (its repo, or one of its worktrees: a folder whose `Cargo.toml` names the
`claude-deck` package) start with Claude Deck's own `--settings` file (`~/.claude-deck/sessions/`, see
`src/guard.rs`). That file ranks above your user and project settings, and its deny/ask rules win over any allow rule:
- **Shell sandbox** (macOS Seatbelt): commands and anything they start can write only inside the session's
  folder and temp, can't read secrets (`~/.ssh`, cloud/`gh` credentials, Keychains, Mail, Messages, browser
  data, Photos…), and reach new network hosts only with approval. Running a command outside the sandbox always asks.
- **File tools**: can't read those secrets; can't edit system folders, `~/Library`, shell startup files,
  `~/.gitconfig`, Claude's settings or these gates; ask before reading Documents, Desktop, Downloads and other
  personal folders (except the one the session works in).
- **Commands**: `sudo`, `su`, `security` (Keychain), `csrutil` and `rm -rf` of `/` or `~` are refused;
  `osascript`, `launchctl`, `crontab`, `defaults write`, `diskutil`, `chown` and recursive `chmod` ask.
- Bypass-permissions mode is disabled. If the gates can't be written, the session doesn't start.

Sessions in any other folder run with your normal Claude Code settings (plus the status line and session-status
hooks), with none of these gates except one: the file tools can't edit `~/.claude-deck/state/`.

## File isolation
The first session in a git repo runs in the repo itself. Every additional session in the same repo gets its own
git worktree at `<parent>/<repo>.worktrees/deck-N` on branch `deck/N`, so sessions never write to the same files.
Merge those branches when you're done (`git merge deck/2`).

When a session closes (or the app quits), its worktree is removed only if it has no uncommitted changes and
no new commits; otherwise it's kept and you're told where it is. Non-git folders can only have one session.
Note that worktrees contain only tracked files: ignored files such as `.env` or `node_modules` aren't copied.

## Accounts
Every window shows which Claude account it runs as (colored chip in the pane header, tab avatar, side bar and
status bar). Click the chip to switch that window to another account, carrying the current conversation over or
starting fresh, or choose **Add another account…** and sign in inside the window.

Each account is a separate Claude Code profile: your normal login (`~/.claude`) is the default, and added
accounts live in `~/.claude-deck/accounts/<name>` (used as `CLAUDE_CONFIG_DIR`), each with its own login and
history. Login status is checked with `claude auth status` every 10 seconds.

## GitHub identities
A window's GitHub identity (`gitIdentities` in the settings) comes from its folder first, a login saved for the
repo or the owner of its `origin` remote, then from its Claude account. It sets the commit author, the SSH key
for SSH remotes, and the `gh` login used for HTTPS pushes to github.com (the token is asked from `gh` each time
and never stored). A repo that sets `user.name` or `user.email` in its own git config keeps that author.

## Themes
The Themes view (⇧⌘T) sets the default theme, which the app and every new window use. Themes come from
VS Code's built-in themes and theme extensions installed in VS Code. To tell windows apart, give a window its
own theme with the palette button in its header.

## Session status
Each pane header and tab shows what its session is doing: a spinner while Claude works, a pulsing orange dot
when it waits for you (a permission prompt or a question), and a green dot when a turn has finished, until you
look at that pane. The status bar counts the sessions waiting for you; click it to go to the next one. A thin
bar along the bottom of the header shows how full the context is, counted against the auto-compact limit
(orange from 80%, red from 90%).

Sessions started by Claude Deck get hooks (`claude-deck --hook <event>`, run alongside your own hooks) that write
the state to `~/.claude-deck/state/`, and the status line adds the context figures. Only the state and a time are
stored. No session's file tools can edit `~/.claude-deck/state/`, so Claude can't fake a status; in sessions on
Claude Deck itself the shell sandbox blocks it too. To see the raw input Claude Code sends, create `~/.claude-deck/debug/`: each hook and status line call
then saves its last input there, without prompt text. Delete the folder when done.

## Usage bar
The top bar shows the 5-hour and 7-day plan usage for each signed-in account, with reset countdowns.
Sessions started by Claude Deck use `claude-deck --statusline <account>` as Claude Code's status line, which
records the `rate_limits` Claude Code reports in `~/.claude-deck/usage/`. It fills in after Claude's first reply
in a session, and only reflects activity seen by Claude Deck sessions. No credentials are read.

## Settings
`~/.claude-deck/settings.json`: `claudeCommand` (e.g. `"claude --model opus"`), `alwaysIsolate`,
`fontFamily`, `fontSize`, `colorTheme`, `recentProjects`.

## License
MIT, see [LICENSE](LICENSE). GPUI is Apache-2.0.

Claude Deck is an independent project. It isn't made, endorsed or supported by Anthropic.
"Claude" and the Claude logo are trademarks of Anthropic.
