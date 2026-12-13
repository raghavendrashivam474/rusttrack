use eframe::egui::{self, Color32, CornerRadius, Stroke};

#[derive(Default)]
struct RustTrackApp;

impl RustTrackApp {
    fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self::default()
    }
}

impl eframe::App for RustTrackApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::default().fill(Color32::from_rgb(16, 17, 20)))
            .show(ui, |ui| {
                // Top App Header Bar
                egui::Frame::default()
                    .fill(Color32::from_rgb(22, 24, 28))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(36, 38, 46)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("RustTrack")
                                    .size(17.0)
                                    .strong()
                                    .color(Color32::from_rgb(240, 242, 248)),
                            );

                            ui.label(
                                egui::RichText::new("v0.1.0")
                                    .size(12.0)
                                    .color(Color32::from_rgb(115, 120, 135)),
                            );

                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                egui::Frame::default()
                                    .fill(Color32::from_rgb(28, 42, 34))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(46, 98, 62)))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(10, 4))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new("S1 Native Shell Ready")
                                                .size(11.0)
                                                .color(Color32::from_rgb(100, 220, 135))
                                                .strong(),
                                        );
                                    });
                            });
                        });
                    });

                // Main Center Card
                ui.vertical_centered(|ui| {
                    ui.add_space(ui.available_height() * 0.10);

                    egui::Frame::default()
                        .fill(Color32::from_rgb(24, 26, 32))
                        .stroke(Stroke::new(1.0, Color32::from_rgb(40, 43, 54)))
                        .corner_radius(CornerRadius::same(12))
                        .inner_margin(egui::Margin::symmetric(44, 34))
                        .show(ui, |ui| {
                            ui.set_max_width(640.0);

                            ui.vertical_centered(|ui| {
                                // Orange category pill
                                egui::Frame::default()
                                    .fill(Color32::from_rgb(45, 26, 18))
                                    .stroke(Stroke::new(1.0, Color32::from_rgb(140, 65, 30)))
                                    .corner_radius(CornerRadius::same(16))
                                    .inner_margin(egui::Margin::symmetric(12, 4))
                                    .show(ui, |ui| {
                                        ui.label(
                                            egui::RichText::new("WORKSPACE")
                                                .size(11.0)
                                                .strong()
                                                .color(Color32::from_rgb(245, 135, 75)),
                                        );
                                    });

                                ui.add_space(14.0);

                                ui.label(
                                    egui::RichText::new("Welcome to RustTrack")
                                        .size(28.0)
                                        .strong()
                                        .color(Color32::from_rgb(245, 247, 252)),
                                );

                                ui.add_space(6.0);

                                ui.label(
                                    egui::RichText::new(
                                        "A clean, lightweight desktop companion to track your\nlearning milestones, daily tasks, and progress.",
                                    )
                                    .size(14.0)
                                    .color(Color32::from_rgb(160, 164, 178)),
                                );

                                ui.add_space(24.0);
                                ui.separator();
                                ui.add_space(20.0);

                                // Roadmap Pills
                                ui.label(
                                    egui::RichText::new("SPRINT ROADMAP")
                                        .size(11.0)
                                        .strong()
                                        .color(Color32::from_rgb(115, 120, 138)),
                                );

                                ui.add_space(10.0);

                                ui.horizontal(|ui| {
                                    let items = [
                                        ("S1", "Native Shell", true),
                                        ("S2", "Dashboard", false),
                                        ("S3", "Tasks", false),
                                        ("S4", "Checklist", false),
                                        ("S5", "Persistence", false),
                                    ];

                                    let spacing = 8.0;
                                    let total_width = ui.available_width();
                                    let item_width = (total_width - (spacing * 4.0)) / 5.0;

                                    for (tag, title, active) in items {
                                        let bg = if active {
                                            Color32::from_rgb(28, 44, 34)
                                        } else {
                                            Color32::from_rgb(20, 21, 26)
                                        };
                                        let border = if active {
                                            Color32::from_rgb(50, 105, 68)
                                        } else {
                                            Color32::from_rgb(34, 36, 44)
                                        };
                                        let text_col = if active {
                                            Color32::from_rgb(105, 220, 140)
                                        } else {
                                            Color32::from_rgb(125, 128, 142)
                                        };

                                        egui::Frame::default()
                                            .fill(bg)
                                            .stroke(Stroke::new(1.0, border))
                                            .corner_radius(CornerRadius::same(8))
                                            .inner_margin(egui::Margin::symmetric(6, 10))
                                            .show(ui, |ui| {
                                                ui.set_width(item_width);
                                                ui.vertical_centered(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(tag)
                                                            .size(11.0)
                                                            .color(text_col)
                                                            .strong(),
                                                    );
                                                    ui.add_space(2.0);
                                                    ui.label(
                                                        egui::RichText::new(title)
                                                            .size(11.0)
                                                            .color(Color32::from_rgb(215, 218, 228)),
                                                    );
                                                });
                                            });
                                    }
                                });

                                ui.add_space(22.0);

                                ui.label(
                                    egui::RichText::new("Your journey starts here.")
                                        .size(13.0)
                                        .italics()
                                        .color(Color32::from_rgb(140, 145, 160)),
                                );
                            });
                        });
                });

                // Bottom Status Footer
                ui.with_layout(egui::Layout::bottom_up(egui::Align::Center), |ui| {
                    ui.add_space(10.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("Desktop Native Glow Engine • Windows x86_64")
                                .size(11.0)
                                .color(Color32::from_rgb(95, 100, 115)),
                        );
                    });
                });
            });
    }
}

fn main() -> eframe::Result {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("RustTrack")
            .with_inner_size([1000.0, 700.0])
            .with_min_inner_size([750.0, 520.0])
            .with_resizable(true),
        ..Default::default()
    };

    eframe::run_native(
        "RustTrack",
        native_options,
        Box::new(|cc| Ok(Box::new(RustTrackApp::new(cc)))),
    )
}
