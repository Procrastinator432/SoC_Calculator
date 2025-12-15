//Sonst öffnet sich auch immer eine Konsole
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

const PAIR_NAMES: [&str; 5] = [
    "P.ATK",
    "M.ATK",
    "P.DEF",
    "M.DEF",
    "HP",
];

#[derive(Clone)]
struct NumberPair {
    input_number1: String,
    input_number2: String,
    input_percent: String,
}

impl Default for NumberPair {
    fn default() -> Self {
        Self {
            input_number1: String::new(),
            input_number2: String::new(),
            input_percent: "10".to_string(),
        }
    }
}

struct CalculatorApp {
    pairs: Vec<NumberPair>,
    show_help: bool,
}

impl Default for CalculatorApp {
    fn default() -> Self {
        Self {
            pairs: vec![NumberPair::default(); 5],
            show_help: false,
        }
    }
}

impl eframe::App for CalculatorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let scale: f32 = 2.0;
        let height: f32 = 300.0;
        let width: f32 = 330.0;

        ctx.set_pixels_per_point(scale);

        // --- HILFE FENSTER LOGIK ---
        if self.show_help {
            egui::Window::new("How to use")
                .open(&mut self.show_help)
                .collapsible(false)
                .resizable(false)
                .default_width(400.0)
                .show(ctx, |ui| {
                    ui.spacing_mut().item_spacing.y = 10.0;

                    ui.heading("SoC Base Stat Calculator Guide");

                    ui.label("This tool helps you reverse-calculate a character's Base Stats by comparing equipment.");

                    ui.separator();

                    ui.strong("Step 1: Choose a Stat");
                    ui.label("Pick the attribute you want to analyze (e.g., P.ATK).");

                    ui.strong("Step 2: Prepare Gear");
                    ui.label("Find two pieces of gear (e.g., Artifacts) that have identical flat stats but different percentage bonuses for that specific attribute.");

                    ui.strong("Step 3: Input Values");
                    ui.label("1. Equip the first item and note the total stat value.\n2. Equip the second item and note the total stat value.\n3. Enter these two numbers into 'Value 1' and 'Value 2'.");

                    ui.strong("Step 4: Percentage Difference");
                    ui.label("Enter the difference between the percentage bonuses of the two items into the 'Percentage' field.");

                    ui.label(
                        egui::RichText::new("Example: If Gear A has +0% and Gear B has +10%, enter '10'.")
                            .italics()
                            .weak()
                    );

                    ui.separator();

                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new("ℹ Tip:").color(egui::Color32::LIGHT_BLUE));
                        ui.label("A larger percentage difference between the two items yields more accurate results due to in-game rounding.");
                    });
                });
        }

        // --- HAUPTFENSTER ---
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                let spacer_h = (ui.available_height() - height) / 2.0;
                ui.add_space(spacer_h.max(0.0));
                ui.heading("SoC Base Stat Calculator v1");
                ui.add_space(10.0);

                // Button-Reihe
                ui.horizontal(|ui| {
                    let btn_width = (width / 2.0) - 15.0;
                    let spacer_w = (ui.available_width() - width) / 2.0;
                    ui.add_space(spacer_w.max(0.0));

                    if ui.add(egui::Button::new("🔄 Reset").min_size(egui::vec2(btn_width, 0.0))).clicked() {
                        self.pairs = vec![NumberPair::default(); 5];
                    }

                    if ui.add(egui::Button::new("❓ How to use").min_size(egui::vec2(btn_width, 0.0))).clicked() {
                        self.show_help = true;
                    }
                });

                ui.add_space(20.0);

                ui.horizontal(|ui| {
                    let spacer_w = (ui.available_width() - width) / 2.0;
                    ui.add_space(spacer_w.max(0.0));

                    egui::Grid::new("main_grid")
                        .num_columns(5)
                        .spacing([20.0, 15.0])
                        .striped(true)
                        .show(ui, |ui| {
                            ui.strong("Stat");
                            ui.strong("Value 1");
                            ui.strong("Value 2");
                            ui.strong("Diff %");
                            ui.strong("Base Value");
                            ui.end_row();

                            for (index, paar) in self.pairs.iter_mut().enumerate() {
                                let name = PAIR_NAMES.get(index).unwrap_or(&"Unbekannt");
                                ui.label(*name);

                                ui.add(
                                    egui::TextEdit::singleline(&mut paar.input_number1)
                                        .desired_width(80.0),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut paar.input_number2)
                                        .desired_width(80.0),
                                );
                                ui.add(
                                    egui::TextEdit::singleline(&mut paar.input_percent)
                                        .desired_width(50.0),
                                );

                                let z1 = paar.input_number1.parse::<f64>();
                                let z2 = paar.input_number2.parse::<f64>();
                                let p = paar.input_percent.parse::<f64>();

                                if let (Ok(zahl1), Ok(zahl2), Ok(prozent)) = (z1, z2, p) {
                                    if prozent != 0.0 {
                                        let differenz = (zahl1 - zahl2).abs();
                                        let ergebnis = differenz / (prozent / 100.0);

                                        ui.label(
                                            egui::RichText::new(format!("{:.2}", ergebnis))
                                                .strong()
                                                .color(egui::Color32::from_rgb(100, 255, 100)),
                                        );
                                    } else {
                                        ui.label("Err: 0%");
                                    }
                                } else {
                                    ui.label("-");
                                }

                                ui.end_row();
                            }
                        });
                });
            });
        });
    }
}

fn load_icon() -> egui::IconData {
    let (icon_rgba, icon_width, icon_height) = {
        let image = image::load_from_memory(include_bytes!("../resources/SoC_Calculator.png"))
            .expect("Bild nicht gefunden - Pfad überprüfen!")
            .into_rgba8();

        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        (rgba, width, height)
    };

    egui::IconData {
        rgba: icon_rgba,
        width: icon_width,
        height: icon_height,
    }
}

fn main() -> eframe::Result<()> {
    let icon = load_icon();

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1920.0, 1080.0])
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "SoC Base Stat Calculator",
        options,
        Box::new(|_cc| Ok(Box::new(CalculatorApp::default()))),
    )
}