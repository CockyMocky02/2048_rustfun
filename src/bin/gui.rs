#![allow(unused)]

use std::cmp::min;

use eframe::egui;
use rust_2048::{board::Direction, game::Game};

pub struct GameApp<const ROWS: usize, const COLUMNS: usize> {
    game: Game<ROWS, COLUMNS>,
}

impl<const ROWS: usize, const COLUMNS: usize> GameApp<ROWS, COLUMNS> {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut game = Game::<ROWS, COLUMNS>::standard_2048();
        game.init();
        cc.egui_ctx.set_visuals(egui::Visuals::dark());
        GameApp { game: game }
    }
    fn board_ui(&mut self, ui: &mut egui::Ui) {
        let layout =
            egui::Layout::top_down(egui::Align::Center).with_main_align(egui::Align::Center);

        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        let tile_spacing_x = ui.spacing().item_spacing.x;
        let tile_spacing_y = ui.spacing().item_spacing.y;
        let av_size = ui.available_size();
        let desired_width = (av_size.x - (COLUMNS - 1) as f32 * tile_spacing_x) / COLUMNS as f32;
        let desired_height = (av_size.y - (ROWS - 1) as f32 * tile_spacing_y) / ROWS as f32;

        let square_side_length = f32::min(desired_height, desired_width);
        let board_size = egui::vec2(
            square_side_length * COLUMNS as f32 + (COLUMNS - 1) as f32 * tile_spacing_x,
            square_side_length * ROWS as f32 + (ROWS - 1) as f32 * tile_spacing_y,
        );

        // Tell it's centered!
        ui.with_layout(layout, |ui| {
            // Request a smaller region, because ui.horizontal consumes the entire width
            ui.allocate_ui_with_layout(
                board_size,
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    for r in 0..ROWS {
                        ui.horizontal(|ui| {
                            for c in 0..COLUMNS {
                                let value = self.game.get_board().get_position_value((r, c));

                                draw_tile(ui, *value, square_side_length);
                            }
                        });
                    }
                },
            );
        });
    }

    fn bottom_ui(&mut self, ui: &mut egui::Ui) {
        let directions = [
            Direction::Up,
            Direction::Down,
            Direction::Left,
            Direction::Right,
        ];

        let spacing_x = ui.spacing().item_spacing.x;
        let btn_count = directions.len() + 1;

        let button_width =
            (ui.available_width() - (btn_count - 1) as f32 * spacing_x) / btn_count as f32;
        let button_height = ui.available_height();

        ui.horizontal(|ui| {
            for dir in directions {
                let response = draw_hover_button(
                    ui,
                    egui::vec2(button_width, button_height),
                    get_dir_name(dir),
                );
                if response.clicked() {
                    self.game.step(dir);
                }
            }

            let response = draw_hover_button(ui, egui::vec2(button_width, button_height), "Reset");
            if response.clicked() {
                self.game.init();
            }

            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(button_width, button_height),
                egui::Sense::click(),
            );
        });
    }

    fn top_ui(&self, ui: &mut egui::Ui) {
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), ui.available_height()),
            egui::Sense::empty(),
        );

        let painter = ui.painter();

        painter.text(
            rect.left_top(),
            egui::Align2::LEFT_TOP,
            "2048 in Rust!",
            egui::FontId::proportional(rect.height() / 2.0),
            egui::Color32::from_rgb(100, 100, 100),
        );

        let mut job = egui::text::LayoutJob::default();
        job.halign = egui::Align::Center;

        job.append(
            "SCORE\n",
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(rect.height() / 5.0),
                color: egui::Color32::LIGHT_GRAY,
                ..Default::default()
            },
        );

        job.append(
            &self.game.get_score().to_string(),
            0.0,
            egui::TextFormat {
                font_id: egui::FontId::proportional(rect.height() / 3.0),
                color: egui::Color32::LIGHT_GRAY,
                ..Default::default()
            },
        );

        let galley = painter.layout_job(job);
        let padding = egui::vec2(12.0, 6.0);
        let background_size = galley.size() + padding * 2.0;
        let square_pos = rect.right_bottom() - background_size;

        let score_rect = egui::Rect::from_min_max(square_pos, rect.right_bottom());
        let score_pos = score_rect.center_top() + egui::vec2(0.0, padding.y);

        painter.rect_filled(score_rect, 2.0, egui::Color32::from_rgb(125, 125, 125));
        painter.galley(score_pos, galley, egui::Color32::WHITE);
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

fn draw_tile(ui: &mut egui::Ui, value: u8, tile_size: f32) {
    // Your implementation
    let displayvalue = if value == 0 { 0 } else { 1u32 << value };

    let (rect, _) = ui.allocate_exact_size(egui::vec2(tile_size, tile_size), egui::Sense::hover());
    let painter = ui.painter();

    painter.rect_filled(rect, 8, egui::Color32::from_rgb(237, 194, 46));
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        format!("{}", displayvalue),
        egui::FontId::proportional((24.0 / 80.0) * tile_size),
        egui::Color32::from_rgb(255, 255, 255),
    );
}

fn draw_hover_button(ui: &mut egui::Ui, desired_size: egui::Vec2, text: &str) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());
    let painter = ui.painter();
    let mut color = egui::Color32::DARK_GRAY;
    if response.hovered() {
        color = egui::Color32::LIGHT_GRAY;
    }

    painter.rect_filled(rect, 2.0, color);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        text,
        egui::FontId::proportional(rect.height() * 0.7),
        egui::Color32::from_rgb(255, 255, 255),
    );
    response
}

impl<const ROWS: usize, const COLUMNS: usize> eframe::App for GameApp<ROWS, COLUMNS> {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        /**/
        let side_panel_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(250, 248, 239))
            .inner_margin(10);
        let header_height = ui.available_height() * 0.1;
        egui::Panel::top("Header")
            .frame(side_panel_frame)
            .show_separator_line(false)
            .exact_size(header_height)
            .show(ui, |ui| self.top_ui(ui));

        let footer_height = ui.available_height() * 0.1;
        egui::Panel::bottom("Footer")
            .show_separator_line(false)
            .exact_size(footer_height)
            .frame(side_panel_frame)
            .show(ui, |ui| self.bottom_ui(ui));

        let center_panel_frame = egui::Frame::new()
            .fill(egui::Color32::from_rgb(250, 248, 239))
            .inner_margin(16);
        egui::CentralPanel::default()
            .frame(center_panel_frame)
            .show(ui, |ui| self.board_ui(ui));
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([500.0, 600.0])
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "MyApp",
        native_options,
        Box::new(|cc| Ok(Box::new(GameApp::<4, 4>::new(cc)))),
    )
}
