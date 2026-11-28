//! Terminal apps the activity bar's terminal button can open in a session's
//! folder. The user picks one on first use; it's saved as `terminalApp`.

use std::{
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Result, bail};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TerminalApp {
    Ghostty,
    Terminal,
    ITerm,
    Warp,
    WezTerm,
    Kitty,
    Alacritty,
    Hyper,
}

impl TerminalApp {
    pub const ALL: [TerminalApp; 8] = [
        TerminalApp::Ghostty,
        TerminalApp::Terminal,
        TerminalApp::ITerm,
        TerminalApp::Warp,
        TerminalApp::WezTerm,
        TerminalApp::Kitty,
        TerminalApp::Alacritty,
        TerminalApp::Hyper,
    ];

    /// The app bundle's name, without ".app". Also the value saved in settings.
    pub fn app_name(self) -> &'static str {
        match self {
            TerminalApp::Ghostty => "Ghostty",
            TerminalApp::Terminal => "Terminal",
            TerminalApp::ITerm => "iTerm",
            TerminalApp::Warp => "Warp",
            TerminalApp::WezTerm => "WezTerm",
            TerminalApp::Kitty => "kitty",
            TerminalApp::Alacritty => "Alacritty",
            TerminalApp::Hyper => "Hyper",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TerminalApp::ITerm => "iTerm2",
            other => other.app_name(),
        }
    }

    /// Open a new window of this terminal in `dir`.
    pub fn open(self, app: &Path, dir: &Path) -> Result<()> {
        let mut cmd = Command::new("open");
        match self {
            // These open a new window in a folder handed to them as a document.
            TerminalApp::Terminal | TerminalApp::ITerm | TerminalApp::Warp | TerminalApp::Hyper => {
                cmd.arg("-a").arg(app).arg(dir);
            }
            // These take the folder as a command-line flag on a new instance.
            TerminalApp::Ghostty => {
                cmd.arg("-na").arg(app).arg("--args").arg(format!("--working-directory={}", dir.display()));
            }
            TerminalApp::WezTerm => {
                cmd.arg("-na").arg(app).args(["--args", "start", "--cwd"]).arg(dir);
            }
            TerminalApp::Kitty => {
                cmd.arg("-na").arg(app).args(["--args", "--directory"]).arg(dir);
            }
            TerminalApp::Alacritty => {
                cmd.arg("-na").arg(app).args(["--args", "--working-directory"]).arg(dir);
            }
        }
        let status = cmd.status()?;
        if !status.success() {
            bail!("open exited with {status}");
        }
        Ok(())
    }
}

/// A terminal the button can open: one of the known apps, or any other app
/// the user picked (`terminal` is None), which is opened on the folder.
#[derive(Clone)]
pub struct InstalledTerminal {
    pub terminal: Option<TerminalApp>,
    pub app: PathBuf,
    pub icon: Option<PathBuf>,
}

impl InstalledTerminal {
    /// An app the user picked from disk; None if it isn't an app bundle.
    pub fn other(app: PathBuf) -> Option<Self> {
        if !app.is_dir() || app.extension().is_none_or(|e| e != "app") {
            return None;
        }
        if let Some(known) = TerminalApp::ALL.into_iter().find(|t| app.file_stem().is_some_and(|s| s == t.app_name())) {
            return Some(Self::known(known, app));
        }
        let stem = app.file_stem()?.to_string_lossy().to_lowercase().replace(' ', "-");
        let icon = crate::browser::app_icon(&app, &format!("terminal-{stem}-icon"));
        Some(Self { terminal: None, app, icon })
    }

    fn known(terminal: TerminalApp, app: PathBuf) -> Self {
        let icon = crate::browser::app_icon(&app, &format!("{}-icon", terminal.app_name().to_lowercase()));
        Self { terminal: Some(terminal), app, icon }
    }

    pub fn label(&self) -> String {
        match self.terminal {
            Some(t) => t.label().to_string(),
            None => self.app.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default(),
        }
    }

    /// What's saved in settings: the app name for known apps, else its path.
    pub fn setting(&self) -> String {
        match self.terminal {
            Some(t) => t.app_name().to_string(),
            None => self.app.display().to_string(),
        }
    }

    pub fn matches(&self, setting: &str) -> bool {
        self.setting() == setting
    }

    /// Open a new window of this app in `dir`.
    pub fn open(&self, dir: &Path) -> Result<()> {
        match self.terminal {
            Some(t) => t.open(&self.app, dir),
            None => {
                let status = Command::new("open").arg("-a").arg(&self.app).arg(dir).status()?;
                if !status.success() {
                    bail!("open exited with {status}");
                }
                Ok(())
            }
        }
    }
}

/// Terminals installed on this Mac, in menu order, plus the saved choice if
/// it's some other app.
pub fn installed(saved: Option<&str>) -> Vec<InstalledTerminal> {
    let mut list: Vec<InstalledTerminal> = TerminalApp::ALL
        .into_iter()
        .filter_map(|terminal| Some(InstalledTerminal::known(terminal, app_bundle(terminal.app_name())?)))
        .collect();
    if let Some(saved) = saved.filter(|s| !list.iter().any(|t| t.matches(s))) {
        list.extend(InstalledTerminal::other(PathBuf::from(saved)));
    }
    list
}

/// Find `<name>.app` in the application folders, including the Utilities
/// folders where macOS keeps Terminal.app.
fn app_bundle(name: &str) -> Option<PathBuf> {
    let mut dirs = vec![
        PathBuf::from("/Applications"),
        PathBuf::from("/Applications/Utilities"),
        PathBuf::from("/System/Applications/Utilities"),
    ];
    if let Some(home) = dirs::home_dir() {
        dirs.push(home.join("Applications"));
    }
    dirs.into_iter().map(|d| d.join(format!("{name}.app"))).find(|p| p.is_dir())
}
