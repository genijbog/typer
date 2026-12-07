use crate::config::{Config, Mode, load_config};
use crate::textarea::{AppWidget, AppWidgetTheme};
use crossterm::event::{Event, KeyCode, KeyEvent, read};
use rand::{self, RngExt};
use ratatui::crossterm;
use std::fs;
use std::path::Path;
mod config;
mod textarea;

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

fn load_words(file_name: &Path) -> Vec<String> {
    fs::read_to_string(file_name)
        .unwrap()
        .split_whitespace()
        .map(String::from)
        .collect()
}

fn main() -> anyhow::Result<()> {
    let config_path = Path::new("config.json");

    let cfg: Config = load_config(&config_path).unwrap_or_default();

    let words = load_words(&Path::new(&cfg.dictionary));
    // let mut stdout = io::stdout().lock();

    // crossterm::execute!(stdout, EnterAlternateScreen)?;

    // let backend = CrosstermBackend::new(stdout);
    // let mut term = ratatui::Terminal::new(backend).unwrap();

    let mut term = ratatui::init();

    let gues = get_gues(&words, cfg.word_count, &cfg.mode);
    let mut textarea = AppWidget::new(&gues, AppWidgetTheme::default());

    term.draw(|frame| frame.render_widget(&textarea, frame.area()))?;
    let start_time = std::time::Instant::now();
    loop {
        if textarea.is_finished() {
            break;
        }
        match read()? {
            Event::Key(key) => {
                if key.code == KeyCode::Esc {
                    break;
                } else {
                    textarea.handle_key(key);
                }
            }

            _ => (),
        };
        term.draw(|frame| frame.render_widget(&textarea, frame.area()))?;
    }

    let time = std::time::Instant::now() - start_time;
    let wpm: f32 = gues.len() as f32 / time.as_millis() as f32 * 60_000f32 / 5.0;

    // let words: Vec<String> = fs::read_to_string(file)
    //     .unwrap()
    //     .split_whitespace()
    //     .map(String::from)
    //     .collect();
    ratatui::restore();

    println!("your wpm is: {wpm}");
    Ok(())
}
