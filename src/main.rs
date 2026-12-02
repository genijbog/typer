use crate::config::{load_config, save_config, Config, Mode};
// use clap::Parser;
use rand::{self, RngExt};
use ratatui::{widgets, DefaultTerminal, Frame};
use std::fs;
use std::path::Path;
mod config;
use tui_textarea::TextArea;

fn get_gues(words: &Vec<String>, words_number: u32, mode: &Mode) -> String {
    let mut gues = String::new();
    match mode {
        Mode::Random => {
            for _ in 0..words_number {
                gues += &words[rand::rng().random_range(0..words.len())];
                gues += " ";
            }
            gues.pop();
            gues
        }
        Mode::Default => {
            for i in 0..words_number {
                gues += &words[i as usize % words.len()];
                gues += " "
            }
            gues.pop();
            gues
        }
    }
}

fn load_words(file_name: String) -> Vec<String> {
    fs::read_to_string(file_name)
        .unwrap()
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn app(terminal: &mut ratatui::DefaultTerminal, cfg: Config) -> anyhow::Result<()> {
    let words = load_words(cfg.dictionary);

    loop {
        let gues = get_gues(&words, cfg.word_count, &cfg.mode);
        TextArea
    }

    // Ok(())
}

fn main() {
    let config_path = Path::new("config.json");

    let cfg: Config = load_config(&config_path).unwrap_or_default();

    // let words: Vec<String> = fs::read_to_string(file)
    //     .unwrap()
    //     .split_whitespace()
    //     .map(String::from)
    //     .collect();

    //mi
    //me

    // let _words: String =
    //     fs::read_to_string(cfg.dictionary).expect("The file must be accessible for reading.");
    // let words: Vec<&str> = _words.split_whitespace().collect();
    ratatui::run(|terminal| app(terminal, cfg));
}
