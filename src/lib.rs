//! League AI Shield for Zed: runs the League AI Shield language server (the `league-ai-shield` npm package,
//! command `lsp`). Uses a copy already on your PATH if there is one; otherwise installs the package for Zed.
use std::{env, fs};
use zed_extension_api::{self as zed, LanguageServerId, LanguageServerInstallationStatus, Result};

const PACKAGE: &str = "league-ai-shield";
const SCRIPT: &str = "node_modules/league-ai-shield/dist/cli.mjs";

struct LeagueShield {
    checked: bool,
}

impl LeagueShield {
    fn script(&mut self, id: &LanguageServerId) -> Result<String> {
        let present = fs::metadata(SCRIPT).map(|m| m.is_file()).unwrap_or(false);
        if !self.checked || !present {
            zed::set_language_server_installation_status(id, &LanguageServerInstallationStatus::CheckingForUpdate);
            let latest = zed::npm_package_latest_version(PACKAGE);
            match latest {
                Ok(latest) => {
                    if !present || zed::npm_package_installed_version(PACKAGE)?.as_deref() != Some(latest.as_str()) {
                        zed::set_language_server_installation_status(id, &LanguageServerInstallationStatus::Downloading);
                        if let Err(e) = zed::npm_install_package(PACKAGE, &latest) {
                            if !present {
                                return Err(e);
                            }
                        }
                    }
                }
                Err(e) if !present => return Err(e),
                Err(_) => {}
            }
            zed::set_language_server_installation_status(id, &LanguageServerInstallationStatus::None);
            self.checked = true;
        }
        Ok(env::current_dir().map_err(|e| e.to_string())?.join(SCRIPT).to_string_lossy().into_owned())
    }
}

impl zed::Extension for LeagueShield {
    fn new() -> Self {
        LeagueShield { checked: false }
    }

    fn language_server_command(&mut self, id: &LanguageServerId, worktree: &zed::Worktree) -> Result<zed::Command> {
        if let Some(path) = worktree.which(PACKAGE) {
            return Ok(zed::Command { command: path, args: vec!["lsp".into()], env: Default::default() });
        }
        let script = self.script(id)?;
        Ok(zed::Command { command: zed::node_binary_path()?, args: vec![script, "lsp".into()], env: Default::default() })
    }
}

zed::register_extension!(LeagueShield);
