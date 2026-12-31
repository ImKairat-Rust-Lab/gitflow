// Copyright (C) 2026 Kairat Kubanychbek uulu <https://github.com/ImKairat>
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.
//
// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <https://www.gnu.org/licenses/>.

use crate::cli::Execute;
use crate::error::AppError;
use crate::git;
use clap::Args;

#[derive(Args, Debug)]
pub struct LogArgs {
    /// Additional arguments forwarded to `git log`
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

impl Execute for LogArgs {
    fn execute(self) -> Result<(), AppError> {
        let ctx = git::RepoContext::discover()?;
        let current_branch = ctx.current_branch()?;
        let key = format!("gitflow.branch.{}.base", current_branch);

        let base_branch = ctx
            .config_get(&key)
            .filter(|val| !val.is_empty())
            .or_else(|| {
                ctx.config_get("gitflow.branch.main")
                    .filter(|val| !val.is_empty())
            })
            .or_else(|| {
                ctx.config_get("gitflow.branch.master")
                    .filter(|val| !val.is_empty())
            })
            .unwrap_or_else(|| "master".to_string());

        let range = format!("{}..HEAD", base_branch);
        let mut cmd_args: Vec<&str> = vec!["log"];
        if self.args.is_empty() {
            cmd_args.extend(["--no-merges", "--stat", "--reverse"]);
        } else {
            cmd_args.extend(self.args.iter().map(String::as_str));
        }
        cmd_args.push(&range);

        git::run_git_interactive(&cmd_args, false)?;

        Ok(())
    }
}
