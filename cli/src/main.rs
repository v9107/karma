// SPDX-License-Identifier: MIT
// Copyright © 2025 Venkatesh V.K.

use anyhow;
use base::domain::tasks::Task;
use base::repository::{BaseRepo, vec_db::VecDB};
use clap::Parser;
use cli::Cli;

mod cli;

fn main() -> anyhow::Result<()> {
    let mut db: VecDB<Task> = VecDB::new(None);
    add_init_task(&mut db);
    let cli = Cli::parse();

    if let Some(cmd) = cli.command {
        let _ = cmd
            .run(&mut db)
            .map_err(|op| println!("{:?}", op.to_string()));
    }

    Ok(())
}

fn add_init_task(conn: &mut impl BaseRepo<Item = Task>) {
    let task = Task::new("title1".into(), Some("description".into()));
    conn.save(task);
    let task = Task::new("title2".into(), None);
    conn.save(task);
}
