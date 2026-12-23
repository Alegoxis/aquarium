use rand::RngExt;
use std::io::{self, Write};
use std::{thread, time::Duration};
use terminal_size::{Height, Width, terminal_size};
// --- ANSI Color Codes ---
// These codes tell the terminal emulator what color to use for the following text.

const RESET: &str = "\x1b[0m"; // Reset to default color
// const RED: &str = "\x1b[31m"; // Foreground Red
const GREEN: &str = "\x1b[32m"; // Foreground Green
// const YELLOW: &str = "\x1b[33m"; // Foreground Yellow
const BLUE: &str = "\x1b[34m"; // Foreground Blue
// const CYAN: &str = "\x1b[36m"; // Foreground Cyan
// const BOLD: &str = "\x1b[1m"; // Bold text

const FISHS: [[&str; 3]; 2] = [
    ["  /|", r"/0  \/|", r"\___/\|"],
    [r"   |\", r"|\/  0\", r"|/\___/"],
];
const FISHCOUNT: i32 = 30;
#[derive(Copy, Clone)]
struct Vector2 {
    x: u64,
    y: u64,
}

impl Vector2 {
    fn new(x: u64, y: u64) -> Vector2 {
        Self { x: x, y: y }
    }
}
struct Fish {
    position: Vector2,
    orientation: u64,
}

impl Fish {
    fn new() -> Fish {
        let pos = Vector2::new(
            rand::rng().random_range(1..get_terminal_size().x - 4),
            rand::rng().random_range(1..get_terminal_size().y),
        );
        Self {
            position: pos,
            orientation: 0,
        }
    }

    fn render(&self) {
        let mut pos = self.position;
        set_cursor_position(self.position);
        print!("{}", GREEN);
        for i in 0..3 {
            pos.y += 1;
            set_cursor_position(pos);
            print!("{}", FISHS[self.orientation as usize][i as usize]);
        }
        print!("{}", RESET);
        io::stdout().flush().unwrap();
    }

    fn update(&mut self) {
        let mut x: i64 = self.position.x as i64;
        let mut y: i64 = self.position.y as i64;
        let mut range = rand::rng();
        let oriant: u64;
        let terminal_size = get_terminal_size();

        let mut mv = range.random_range(0..10);
        let mut step = range.random_range(1..3);
        if mv > 5 {
            x += step;
            oriant = 1;
        } else {
            x -= step;
            oriant = 0;
        }

        mv = range.random_range(0..10);
        step = range.random_range(0..2);

        if mv > 5 {
            y += step;
        } else {
            y -= step;
        }

        if (y as u64) < (terminal_size.x - 4) && (y as u64) < terminal_size.y && x > 1 && y > 3 {
            self.position.x = x as u64;
            self.position.y = y as u64;
        } else if x <= 1 || y <= 3 {
            step = range.random_range(1..3);
            self.position.x += step as u64;
            step = range.random_range(1..3);
            self.position.y += step as u64;
        } else if x > (terminal_size.x - 4) as i64 || y > terminal_size.y as i64 {
            self.position.x = 0;
            self.position.y = 0;
        }
        self.orientation = oriant;
    }
}
// Set the cursor to a Vector2 position
fn set_cursor_position(pos: Vector2) {
    // This is the canonical ANSI sequence for cursor positioning
    print!("\x1b[{};{}H", pos.y, pos.x);
    io::stdout().flush().unwrap();
}

/// Clears the terminal screen using ANSI escape codes.
fn clear_screen() {
    // ANSI escape code for clearing the screen and moving the cursor to the top-left.
    // \x1b[2J clears the screen, \x1b[H moves the cursor to (1, 1).
    print!("\x1b[2J\x1b[H");
    io::stdout().flush().unwrap();
}

fn get_terminal_size() -> Vector2 {
    let size = terminal_size();

    if let Some((Width(w), Height(h))) = size {
        return Vector2::new(w as u64, h as u64);
    }
    return Vector2::new(120, 60);
}
fn wave(flaw: bool) {
    set_cursor_position(Vector2::new(1, 2));
    let size = get_terminal_size();
    print!("{}", BLUE);
    io::stdout().flush().unwrap();
    if flaw {
        for _ in 1..size.x / 2 {
            print!("^~")
        }
    } else {
        for _ in 1..size.x / 2 {
            print!("~^")
        }
    }
    print!("{}", RESET);
}
fn main() {
    let mut flaw: bool = true;
    let refresh_interval_ms: u64 = 500; // Refresh every half a second

    let mut super_fish = Fish::new();
    let mut many_fish = (0..FISHCOUNT).map(|_| Fish::new()).collect::<Vec<_>>();

    loop {
        // Clear the screen before drawing the new frame
        clear_screen();
        if flaw == true {
            flaw = false
        } else {
            flaw = true
        }
        for fish in many_fish.iter_mut() {
            fish.update();
            fish.render();
        }
        wave(flaw);
        super_fish.update();
        super_fish.render();
        set_cursor_position(Vector2 {
            x: 1,
            y: get_terminal_size().x,
        });
        thread::sleep(Duration::from_millis(refresh_interval_ms));
    }
}
