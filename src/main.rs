// Dale
// Copyright (C) 2026  bjacotg@gmail.com

// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.

// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
// GNU General Public License for more details.

// You should have received a copy of the GNU General Public License
// along with this program.  If not, see <http://www.gnu.org/licenses/>.

#[allow(dead_code)]
mod components;
mod config;
mod dates;
mod db;
mod models;
mod pages;
mod ui;

use clap::Parser;
use tokio::net::TcpListener;
use topcoat::{
    asset::{AssetBundle, RouterBuilderAssetExt},
    router::{Router, RouterBuilderDiscoverExt},
    runtime::RouterBuilderRuntimeExt,
};

use crate::config::{Cli, Config};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    let (config, use_config_bind) = match cli.config {
        Some(path) => (Config::load_from_file(&path)?, true),
        None => (Config::dev_defaults(), false),
    };

    let db = db::connect_with_config(&config.database).await?;

    let router = Router::builder()
        .discover()
        .runtime()
        .app_context(db)
        .app_context(config.clone())
        .assets(AssetBundle::load()?)
        .build();

    if use_config_bind {
        let listener = TcpListener::bind((config.server.host.as_str(), config.server.port)).await?;
        topcoat::serve(listener, router).await?;
    } else {
        topcoat::start(router).await?;
    }

    Ok(())
}
