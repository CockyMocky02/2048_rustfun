use eframe::egui;
use rust_2048::{board::Direction, game::Game};

pub struct GameApp<const ROWS: usize, const COLUMNS: usize> {
    game: Game<ROWS, COLUMNS>,
}

impl<const ROWS: usize, const COLUMNS: usize> GameApp<ROWS, COLUMNS> {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut game = Game::<ROWS, COLUMNS>::standard_2048();
        game.init();
        GameApp { game: game }
    }
}

fn get_dir_name(dir: Direction) -> &'static str {
    match dir {
        Direction::Left => "Left",
        Direction::Right => "Right",
        Direction::Up => "Up",
        Direction::Down => "Down",
    }
}

impl<const ROWS: usize, const COLUMNS: usize> eframe::App for GameApp<ROWS, COLUMNS> {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        for r in 0..ROWS {
            ui.horizontal(|ui| {
                for c in 0..COLUMNS {
                    let value = self.game.get_board().get_position_value((r, c));
                    let displayvalue = if *value == 0 { 0 } else { 1u32 << value };
                    ui.label(format!("{}", displayvalue));
                }
            });
        }

        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];
        
        ui.horizontal(|ui| {
            for dir in directions {
                if ui.button(get_dir_name(dir)).clicked() {
                    self.game.step(dir);
                }
            }
        });

        ui.label(format!("Score: {}", self.game.get_score()));
        if ui.button("Reset").clicked() {
            self.game.init();
        }
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "MyApp",
        native_options,
        Box::new(|cc| Ok(Box::new(GameApp::<4, 4>::new(cc)))),
    )
}
