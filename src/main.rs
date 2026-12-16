use rust_glass::prelude::*;
use std::process::Command;

#[derive(Clone)]
struct Tab { title: String, url: Option<String>, history: Vec<String>, cursor: usize }
struct Browser { address: String, tabs: Vec<Tab>, selected: usize, settings: bool, private: bool }
impl Browser {
    fn active(&self) -> &Tab { &self.tabs[self.selected] }
    fn open(&mut self) {
        let input = self.address.trim();
        if input.is_empty() { return; }
        let url = if input.contains("://") { input.to_string() }
            else if input.contains('.') && !input.contains(' ') { format!("https://{input}") }
            else { format!("https://www.google.com/search?q={}", input.split_whitespace().collect::<Vec<_>>().join("+")) };
        let result = if cfg!(target_os = "windows") { Command::new("rundll32").args(["url.dll,FileProtocolHandler", &url]).spawn() }
            else if cfg!(target_os = "macos") { Command::new("open").arg(&url).spawn() }
            else { Command::new("xdg-open").arg(&url).spawn() };
        if result.is_ok() {
            let tab = &mut self.tabs[self.selected];
            tab.history.truncate(tab.cursor + 1);
            tab.history.push(url.clone()); tab.cursor = tab.history.len() - 1;
            tab.title = input.chars().take(24).collect(); tab.url = Some(url);
        }
    }
    fn new_tab(&mut self) { self.tabs.push(Tab { title: "Start Page".into(), url: None, history: vec![], cursor: 0 }); self.selected=self.tabs.len()-1; self.address.clear(); }
}
impl App for Browser {
    fn update(&mut self, ctx: &mut Context, _: &FrameInfo) {
        let screen=ctx.screen;
        ctx.background().gradient(screen.expand(64.0),0.0,Color::rgb(0.035,0.06,0.11),Color::rgb(0.13,0.21,0.32),vec2(0.45,0.55));
        let panel=Rect::from_min_size(screen.min+vec2(20.0,20.0),screen.size()-vec2(40.0,40.0));
        Panel::new("browser",panel).padding(22.0).show(ctx,|ui|{
            ui.heading("AUREL · browser");
            ui.label("Private by design. Light on resources.");
            ui.separator();
            ui.horizontal(|ui|{
                if ui.button("←").clicked() && self.tabs[self.selected].cursor>0 { self.tabs[self.selected].cursor-=1; }
                if ui.button("→").clicked() && self.tabs[self.selected].cursor+1<self.tabs[self.selected].history.len() { self.tabs[self.selected].cursor+=1; }
                ui.text_edit(&mut self.address,"Search or enter a website address");
                if ui.button("Open ↗").clicked(){self.open();}
                if ui.button("＋").clicked(){self.new_tab();}
                if ui.button("Settings").clicked(){self.settings=!self.settings;}
            });
            ui.separator();
            ui.horizontal(|ui|{
                for i in 0..self.tabs.len(){let label=format!("{}{}",if i==self.selected{"● "}else{"○ "},self.tabs[i].title);if ui.button(&label).clicked(){self.selected=i;self.address=self.active().url.clone().unwrap_or_default();}}
                if self.tabs.len()>1 && ui.button("Close tab").clicked(){self.tabs.remove(self.selected);self.selected=self.selected.saturating_sub(1);}
            });
            ui.separator();
            if self.settings {
                ui.heading("Settings & privacy");
                ui.toggle(&mut self.private,"Private session (history is not saved by this app)");
                ui.label("Page rendering uses your default browser.");
                ui.label("This shell does not clear that browser’s history, cookies, or cache.");
                ui.label("Low memory: this app keeps only lightweight tab metadata.");
            } else if let Some(url)=&self.active().url {
                ui.heading(&self.active().title); ui.label(url);
                ui.label("Opened in your system browser. This window keeps your lightweight tab list.");
            } else {
                ui.heading("The web, at your pace.");
                ui.label("Type a search or website address above, then choose Open.");
                ui.separator();
                ui.label("Your tabs");
                ui.label("Pages open in the system browser to keep this app small.");
                ui.label("Private mode limits history stored in this shell; it does not change browser privacy settings.");
            }
        });
    }
}
fn main()->Result<(),String>{
    #[cfg(target_os="windows")]
    unsafe{std::env::set_var("WGPU_BACKEND","dx12");}
    run(Options{title:"Aurel Browser".into(),..Options::default()},Browser{address:String::new(),tabs:vec![Tab{title:"Start Page".into(),url:None,history:vec![],cursor:0}],selected:0,settings:false,private:false})
}
