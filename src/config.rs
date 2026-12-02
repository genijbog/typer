use anyhow::{self, Context};
use clap::{Parser, ValueEnum};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

#[derive(Deserialize, Serialize, ValueEnum, Clone)]
pub enum Mode {
    Default,
    Random,
}

#[derive(Serialize, Deserialize, Parser)]
pub struct Config {
    pub dictionary: String,
    pub word_count: u32,
    pub mode: Mode,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            dictionary: "config.js".into(),
            word_count: 20,
            mode: Mode::Default,
        }
    }
}

pub fn load_config(cfg_file: &Path) -> anyhow::Result<Config> {
    let file: String = fs::read_to_string(cfg_file).context("не удалось прочитать файл")?;
    let cfg: Config = serde_json::from_str(&file).context("не удалось спарсить файл конфига")?;
    Ok(cfg)
}

pub fn save_config(cfg: &Config, path: &Path) -> anyhow::Result<()> {
    let file = fs::File::create(path)?;
    serde_json::to_writer_pretty(file, &cfg)?;
    Ok(())
}
