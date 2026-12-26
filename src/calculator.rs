use gtk4::{Entry, ListBox, ListBoxRow, Label, prelude::*};
use std::{
    cell::RefCell,
    collections::VecDeque,
    fs,
    path::PathBuf,
    rc::Rc,
};

#[derive(Clone, Debug)]
pub struct HistoryItem {
    pub expression: String,
    pub result: f64,
}

#[derive(Default)]
pub struct CalculatorState {
    pub expression: String,
    pub history: VecDeque<HistoryItem>,
    pub reset_after_result: bool,
}

impl CalculatorState {
    fn history_path() -> Option<PathBuf> {
        let base = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("sgcalc").join("history.txt"))
    }

    pub fn load_history(&mut self) {
        let Some(path) = Self::history_path() else { return };
        let Ok(contents) = fs::read_to_string(path) else { return };

        for line in contents.lines().take(30) {
            let mut parts = line.splitn(2, '\t');
            let expression = parts.next().unwrap_or_default().trim().to_string();
            let result = parts.next().and_then(|value| value.parse().ok());
            if !expression.is_empty() {
                if let Some(result) = result {
                    self.history.push_back(HistoryItem { expression, result });
                }
            }
        }
    }

    pub fn save_history(&self) {
        let Some(path) = Self::history_path() else { return };
        let Some(parent) = path.parent() else { return };
        let _ = fs::create_dir_all(parent);

        let contents = self.history.iter()
            .take(30)
            .map(|item| format!("{}\t{}", item.expression, item.result))
            .collect::<Vec<_>>()
            .join("\n");
        let _ = fs::write(path, contents);
    }
}

struct Parser {
    input: String,
    pos: usize,
}

impl Parser {
    fn new(input: &str) -> Self {
        Self {
            input: input.replace('×', "*").replace('÷', "/"),
            pos: 0,
        }
    }

    fn parse(mut self) -> Result<f64, String> {
        let result = self.parse_add_sub()?;
        self.skip_whitespace();
        if self.pos != self.input.len() {
            return Err(format!("Unexpected character at position {}", self.pos + 1));
        }
        if result.is_finite() {
            Ok(result)
        } else {
            Err("Result is not a finite number".to_string())
        }
    }

    fn skip_whitespace(&mut self) {
        while self.pos < self.input.len() {
            let ch = self.input[self.pos..].chars().next().unwrap();
            if ch.is_whitespace() { self.pos += ch.len_utf8(); } else { break; }
        }
    }

    fn parse_add_sub(&mut self) -> Result<f64, String> {
        let mut value = self.parse_mul_div()?;
        loop {
            self.skip_whitespace();
            if self.consume('+') { value += self.parse_mul_div()?; }
            else if self.consume('-') { value -= self.parse_mul_div()?; }
            else { break; }
        }
        Ok(value)
    }

    fn parse_mul_div(&mut self) -> Result<f64, String> {
        let mut value = self.parse_unary()?;
        loop {
            self.skip_whitespace();
            if self.consume('*') { value *= self.parse_unary()?; }
            else if self.consume('/') {
                let divisor = self.parse_unary()?;
                if divisor == 0.0 { return Err("Cannot divide by zero".to_string()); }
                value /= divisor;
            } else { break; }
        }
        Ok(value)
    }

    fn parse_unary(&mut self) -> Result<f64, String> {
        self.skip_whitespace();
        if self.consume('+') { self.parse_unary() }
        else if self.consume('-') { Ok(-self.parse_unary()?) }
        else { self.parse_power() }
    }

    fn parse_power(&mut self) -> Result<f64, String> {
        let mut value = self.parse_postfix()?;
        self.skip_whitespace();
        if self.consume('^') { value = value.powf(self.parse_unary()?); }
        Ok(value)
    }

    fn parse_postfix(&mut self) -> Result<f64, String> {
        let mut value = self.parse_primary()?;
        loop {
            self.skip_whitespace();
            if self.consume('%') { value /= 100.0; }
            else if self.consume('!') {
                if value < 0.0 || value.fract() != 0.0 || value > 170.0 {
                    return Err("Factorial requires an integer from 0 to 170".to_string());
                }
                let mut factorial = 1.0;
                for number in 2..=value as u64 { factorial *= number as f64; }
                value = factorial;
            } else if self.consume('√') {
                let radicand = self.parse_unary()?;
                if value <= 0.0 || value.fract() != 0.0 {
                    return Err("Root degree must be a positive integer".to_string());
                }
                if radicand < 0.0 && value as u64 % 2 == 0 {
                    return Err("Even roots require a non-negative value".to_string());
                }
                value = if radicand < 0.0 { -((-radicand).powf(1.0 / value)) }
                else { radicand.powf(1.0 / value) };
            } else { break; }
        }
        Ok(value)
    }

    fn parse_primary(&mut self) -> Result<f64, String> {
        self.skip_whitespace();

        if self.consume('(') {
            let value = self.parse_add_sub()?;
            self.skip_whitespace();
            if !self.consume(')') { return Err("Missing closing parenthesis".to_string()); }
            return Ok(value);
        }

        if self.consume('√') {
            let radicand = self.parse_unary()?;
            if radicand < 0.0 { return Err("Cannot take the square root of a negative number".to_string()); }
            return Ok(radicand.sqrt());
        }

        if self.input[self.pos..].starts_with("pi") {
            self.pos += 2;
            return Ok(std::f64::consts::PI);
        }

        let start = self.pos;
        while self.pos < self.input.len() {
            let ch = self.input[self.pos..].chars().next().unwrap();
            if ch.is_ascii_alphabetic() { self.pos += ch.len_utf8(); } else { break; }
        }
        if self.pos > start {
            let name = self.input[start..self.pos].to_string();
            self.skip_whitespace();
            if !self.consume('(') { return Err(format!("Expected '(' after {name}")); }
            let value = self.parse_add_sub()?;
            self.skip_whitespace();
            if !self.consume(')') { return Err("Missing closing parenthesis".to_string()); }

            return match name.as_str() {
                "sqrt" => if value >= 0.0 { Ok(value.sqrt()) } else { Err("Cannot take the square root of a negative number".to_string()) },
                "ln" => if value > 0.0 { Ok(value.ln()) } else { Err("Logarithm requires a positive number".to_string()) },
                "log" => if value > 0.0 { Ok(value.log10()) } else { Err("Logarithm requires a positive number".to_string()) },
                "log2" => if value > 0.0 { Ok(value.log2()) } else { Err("Logarithm requires a positive number".to_string()) },
                "abs" => Ok(value.abs()),
                _ => Err(format!("Unknown function: {name}")),
            };
        }

        let start = self.pos;
        let mut saw_digit = false;
        let mut saw_dot = false;
        while self.pos < self.input.len() {
            let ch = self.input[self.pos..].chars().next().unwrap();
            if ch.is_ascii_digit() { saw_digit = true; self.pos += 1; }
            else if ch == '.' && !saw_dot { saw_dot = true; self.pos += 1; }
            else { break; }
        }
        if !saw_digit { return Err("Expected a number, function, or opening parenthesis".to_string()); }
        self.input[start..self.pos].parse::<f64>().map_err(|_| "Invalid number".to_string())
    }

    fn consume(&mut self, expected: char) -> bool {
        self.skip_whitespace();
        if self.pos < self.input.len() && self.input[self.pos..].starts_with(expected) {
            self.pos += expected.len_utf8(); true
        } else { false }
    }
}

pub fn evaluate(expression: &str) -> Result<f64, String> {
    let normalized = expression.trim();
    if normalized.is_empty() { return Err("Enter an expression".to_string()); }
    Parser::new(normalized).parse()
}

pub fn format_result(value: f64) -> String {
    if value == 0.0 { return "0".to_string(); }
    let text = format!("{value:.12}");
    text.trim_end_matches('0').trim_end_matches('.').to_string()
}

pub fn refresh_history(history_list: &ListBox, state: &CalculatorState) {
    while let Some(child) = history_list.first_child() { history_list.remove(&child); }
    for item in &state.history {
        let row = ListBoxRow::new();
        row.set_selectable(false);
        let label = Label::new(Some(&format!("{} = {}", item.expression, format_result(item.result))));
        label.set_xalign(0.0);
        label.set_margin_start(12);
        label.set_margin_end(12);
        label.set_margin_top(7);
        label.set_margin_bottom(7);
        row.set_child(Some(&label));
        history_list.append(&row);
    }
}

pub fn activate_button(state: &Rc<RefCell<CalculatorState>>, entry: &Entry, history_list: &ListBox, key: &str) {
    let mut state_ref = state.borrow_mut();
    if !state_ref.reset_after_result { state_ref.expression = entry.text().to_string(); }

    match key {
        "C" => { state_ref.expression.clear(); state_ref.reset_after_result = false; entry.set_text("0"); }
        "back" => {
            if state_ref.reset_after_result { state_ref.expression.clear(); state_ref.reset_after_result = false; }
            state_ref.expression.pop();
            entry.set_text(if state_ref.expression.is_empty() { "0" } else { &state_ref.expression });
        }
        "±" => {
            if state_ref.reset_after_result { state_ref.expression = entry.text().to_string(); state_ref.reset_after_result = false; }
            if state_ref.expression.starts_with('-') { state_ref.expression.remove(0); }
            else if !state_ref.expression.is_empty() && state_ref.expression != "0" { state_ref.expression.insert(0, '-'); }
            entry.set_text(&state_ref.expression);
        }
        "=" => {
            let expression = entry.text().to_string();
            match evaluate(&expression) {
                Ok(result) => {
                    let formatted = format_result(result);
                    state_ref.history.push_front(HistoryItem { expression, result });
                    state_ref.history.truncate(30);
                    state_ref.save_history();
                    refresh_history(history_list, &state_ref);
                    entry.set_text(&formatted);
                    state_ref.expression = formatted;
                    state_ref.reset_after_result = true;
                }
                Err(error) => entry.set_text(&format!("Error: {error}")),
            }
        }
        "x²" => { let value = entry.text().to_string(); state_ref.expression = format!("({value})^2"); state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); }
        "pi" => { if state_ref.reset_after_result { state_ref.expression.clear(); state_ref.reset_after_result = false; } if state_ref.expression == "0" { state_ref.expression.clear(); } state_ref.expression.push_str("pi"); entry.set_text(&state_ref.expression); }
        "." => {
            if state_ref.reset_after_result {
                state_ref.expression.clear();
                state_ref.reset_after_result = false;
            }
            if !state_ref.expression.is_empty() {
                let segment = state_ref.expression.rsplit(|ch| "+-*/^(".contains(ch)).next().unwrap_or("");
                if segment.contains('.') { return; }
            }
            if state_ref.expression.is_empty()
                || matches!(state_ref.expression.chars().last(), Some('+') | Some('-') | Some('*') | Some('/') | Some('^') | Some('('))
            { state_ref.expression.push('0'); }
            state_ref.expression.push('.');
            entry.set_text(&state_ref.expression);
        }
        "n√x" => { let value = entry.text().to_string(); state_ref.expression = if value.is_empty() || value == "0" { "2√".to_string() } else { format!("2√{value}") }; state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); entry.select_region(0, 1); entry.grab_focus(); }
        "1/x" => { let value = entry.text().to_string(); state_ref.expression = format!("1/({value})"); state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); }
        "ln" | "log" | "log2" | "abs" => { let value = entry.text().to_string(); state_ref.expression = format!("{key}({value})"); state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); }
        "!" => { let value = entry.text().to_string(); state_ref.expression = format!("{value}!"); state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); }
        "^" => { state_ref.expression.push('^'); state_ref.reset_after_result = false; entry.set_text(&state_ref.expression); }
        other => {
            if state_ref.reset_after_result && matches!(other, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "(" | ".") { state_ref.expression.clear(); state_ref.reset_after_result = false; }
            else if state_ref.reset_after_result { state_ref.reset_after_result = false; }
            if state_ref.expression == "0" && matches!(other, "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9") { state_ref.expression.clear(); }
            state_ref.expression.push_str(other); entry.set_text(&state_ref.expression);
        }
    }
}
