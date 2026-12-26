//! League AI Shield for Zed: runs the League AI Shield language server (`league-ai-shield lsp`) from the command line
//! tool on your PATH. The extension downloads nothing.
use std::path::Path;
use zed_extension_api::{self as zed, LanguageServerId, Result};

const PROGRAM: &str = "league-ai-shield";

struct LeagueShield;

impl zed::Extension for LeagueShield {
    fn new() -> Self {
        LeagueShield
    }

    fn language_server_command(&mut self, _id: &LanguageServerId, worktree: &zed::Worktree) -> Result<zed::Command> {
        // Never a copy inside the project: a project could bring its own program of that name.
        let path = worktree
            .which(PROGRAM)
            .filter(|p| Path::new(p).is_absolute() && !Path::new(p).starts_with(worktree.root_path()))
            .ok_or("League AI Shield needs its command line tool. Install league-ai-shield from League Softwares (https://shield.leaguesoftwares.ai/ide), make sure it is on your PATH and outside this project, then restart Zed.")?;
        Ok(zed::Command { command: path, args: vec!["lsp".into()], env: Default::default() })
    }
}

zed::register_extension!(LeagueShield);
