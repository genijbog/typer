use ratatui::{
    buffer::Buffer,
    crossterm::event::{KeyCode, KeyEvent, KeyModifiers},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{self, Paragraph, StatefulWidget, Widget},
};

//TODO Serialize, Deserialize
// надо сделать а в рататуй ебаном сами стайлы трейта
//  для сериализпации не имеют самим писать придется
// в долгий ящик короче
#[derive(Debug, Clone)]
pub struct AppWidgetTheme {
    pub untyped: Style,
    pub correct: Style,
    pub cursor: Style,
    pub error_char: Style,
}

impl Default for AppWidgetTheme {
    fn default() -> Self {
        Self {
            untyped: Style::new().fg(Color::DarkGray),
            correct: Style::new().fg(Color::Green),
            cursor: Style::new().bg(Color::White).fg(Color::Black),
            error_char: Style::new()
                .fg(Color::Red)
                .add_modifier(Modifier::UNDERLINED),
        }
    }
}

pub struct AppWidget<'a> {
    target: Vec<char>,
    cursor: usize,
    spans: Vec<Span<'a>>,
    errors: Vec<usize>,
    theme: AppWidgetTheme,
    finished: bool,
    // line_start: cell::Cell<usize>,
}

pub struct AppWidgetState {
    lines: Vec<usize>,
    _area_width: u16,
}

impl Default for AppWidgetState {
    fn default() -> Self {
        AppWidgetState {
            lines: Vec::new(),
            _area_width: 0,
        }
    }
}

impl AppWidgetState {
    fn update_lines(&mut self, target: &Vec<char>, area_width: u16) {
        if self._area_width == area_width {
            return;
        } else {
            self.lines.clear();

            let mut start_view: usize = 0;

            loop {
                if target.len() < start_view + area_width as usize {
                    break;
                }

                let current_view = &target[start_view..=start_view + area_width as usize];

                match current_view.iter().rposition(|&ch| ch == ' ') {
                    Some(x) => {
                        start_view += x + 1;
                        self.lines.push(start_view);
                    }
                    None => {
                        self.lines.push(target.len());
                        break;
                    }
                }
            }

            self._area_width = area_width;
        }
    }
}

impl<'a> AppWidget<'a> {
    pub fn new(gues: &str, theme: AppWidgetTheme) -> Self {
        let target: Vec<char> = gues.chars().collect();
        let spans = target
            .iter()
            .map(|c| Span::styled(c.to_string(), theme.untyped))
            .collect();

        Self {
            target,
            spans,
            cursor: 0,
            errors: Vec::new(),
            theme,
            finished: false,
            // line_start: Cell::new(0),
        }
    }

    fn enter_key(&mut self, c: char) {
        if self.cursor == self.target.len() - 1 {
            self.finish();
            return;
        }
        if self.target[self.cursor] == c {
            self.spans[self.cursor].style = self.theme.correct;
        } else {
            self.spans[self.cursor].style = self.theme.error_char;
        }
        self.cursor += 1;

        if self.cursor < self.spans.len() {
            self.spans[self.cursor].style = self.theme.cursor;
        }
    }

    fn backspace(&mut self, modifiers: KeyModifiers) {
        if self.cursor == 0 {
            return;
        }
        if self.cursor < self.spans.len() {
            if modifiers.contains(KeyModifiers::CONTROL) {
                // TODO
            } else {
                self.spans[self.cursor].style = self.theme.untyped;
            }
            self.cursor -= 1;

            self.spans[self.cursor].style = self.theme.cursor;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.finished
    }

    pub fn error_cout(&self) -> usize {
        self.errors.len()
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Backspace => {
                self.backspace(key.modifiers);
            }
            KeyCode::Char(c) => {
                self.enter_key(c);
            }
            KeyCode::Esc => {
                self.is_finished();
            }
            _ => (),
        }
    }

    fn finish(&mut self) {
        self.finished = true;
    }
}

impl StatefulWidget for AppWidget<'_> {
    type State = AppWidgetState;
    fn render(self, area: ratatui::prelude::Rect, buf: &mut Buffer, state: &mut Self::State)
    where
        Self: Sized,
    {
        (&self).render(area, buf, state);
    }
}

impl StatefulWidget for &AppWidget<'_> {
    type State = AppWidgetState;

    fn render(self, area: ratatui::prelude::Rect, buf: &mut Buffer, state: &mut Self::State)
    where
        Self: Sized,
    {
        if area.is_empty() {
            return;
        }

        state.update_lines(&self.target, area.width);

        let view_start = match state.lines.iter().rfind(|index| **index < self.cursor) {
            Some(x) => *x,
            None => 0,
        };

        let view_end: usize = view_start + area.area() as usize;
        let view: &[Span] = &self.spans[view_start..=view_end];

        Paragraph::new(Line::from(view))
            .centered()
            .wrap(widgets::Wrap { trim: false })
            .render(area, buf);
    }
}
