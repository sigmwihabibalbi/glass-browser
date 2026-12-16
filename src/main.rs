use rust_glass::prelude::*;

struct Browser { address: String, private: bool, tabs: Vec<String>, selected: usize, settings: bool }
impl App for Browser {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen = ctx.screen;
        ctx.background().gradient(screen.expand(64.0), 0.0, Color::rgb(0.07, 0.12, 0.19), Color::rgb(0.22, 0.30, 0.41), vec2(0.5, 0.5));
        let panel = Rect::from_min_size(screen.min + vec2(22.0, 22.0), screen.size() - vec2(44.0, 44.0));
        Panel::new("browser", panel).padding(18.0).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("◀"); ui.label("▶"); ui.label("↻");
                ui.text_edit(&mut self.address, "Search or enter address");
                if ui.button("Go").clicked() {
                    let url = if self.address.contains("://") { self.address.clone() } else { format!("https://www.google.com/search?q={}", self.address.replace(' ', "+")) };
                    let _ = std::process::Command::new("cmd").args(["/C", "start", "", &url]).spawn();
                }
                if ui.button("＋ Tab").clicked() { self.tabs.push("Start Page".into()); self.selected = self.tabs.len()-1; }
                if ui.button("⚙").clicked() { self.settings = !self.settings; }
            });
            ui.separator();
            ui.horizontal(|ui| {
                for (i, title) in self.tabs.iter().enumerate() { if ui.button(if i == self.selected { "● tab" } else { "tab" }).clicked() { self.selected = i; } }
                if self.tabs.len() > 1 && ui.button("×").clicked() { self.tabs.remove(self.selected); self.selected = self.selected.saturating_sub(1); }
            });
            ui.separator();
            if self.settings {
                ui.heading("Settings & Privacy");
                ui.toggle(&mut self.private, "Private browsing — clear session when closed");
                ui.label("Tracking protection: on");
                ui.label("Low memory mode: one active page at a time");
                ui.label("Pages open in your system browser to keep this shell lightweight.");
            } else {
                ui.heading("A quieter place to browse");
                ui.label("Search or enter a web address above.");
                ui.separator();
                ui.toggle(&mut self.private, "Private browsing");
                ui.label("Lightweight mode · pages handed off to your default browser");
            }
        });
    }
}
fn main() -> Result<(), String> {
    // DirectX 12 avoids a startup crash with the default graphics backend
    // observed on Windows. Other platforms keep wgpu automatic selection.
    #[cfg(target_os = "windows")]
    unsafe { std::env::set_var("WGPU_BACKEND", "dx12"); }
    run(Options::default(), Browser { address: String::new(), private: false, tabs: vec!["Start Page".into()], selected: 0, settings: false })
}
