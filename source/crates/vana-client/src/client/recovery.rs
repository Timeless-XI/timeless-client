//! Optional one-session troubleshooting. Never change saved credentials, mods or position.
use super::modern::pewter;
use std::sync::OnceLock;

pub(super) fn startup_safe() -> bool {
    #[cfg(windows)]
    { super::launch_guard::safe() }
    #[cfg(not(windows))]
    { false }
}

pub(super) fn limited() -> bool {
    #[cfg(windows)]
    { super::launch_guard::limited() }
    #[cfg(not(windows))]
    { false }
}

/// Apply the override to new samplers without touching the persisted preference.
pub(super) fn anisotropy(configured: u16) -> u16 {
    if limited() { 1 } else { configured.clamp(1, 16) }
}

pub(super) fn active() -> bool {
    if startup_safe() { return true; }
    static FLAG: OnceLock<bool> = OnceLock::new();
    *FLAG.get_or_init(|| std::env::var_os("TIMELESS_RECOVERY").as_deref() == Some(std::ffi::OsStr::new("1")))
}

fn restart(safe: bool, diagnostics:bool) -> std::io::Result<()> {
    // Only inherit the local config context. Never replay login credentials, creation,
    // automation, update or debugging command-line arguments.
    let mut cmd = std::process::Command::new(std::env::current_exe()?);
    cmd.arg("play");
    cmd.env_remove("TIMELESS_STARTUP_HELP");
    if diagnostics {cmd.env("TIMELESS_STARTUP_HELP","1");}
    if safe {
        cmd.env("TIMELESS_RECOVERY", "1");
    } else {
        cmd.env_remove("TIMELESS_RECOVERY");
    }
    cmd.spawn()?;
    Ok(())
}

#[derive(Default)]
pub(super) struct Help {
    pub open: bool,
    confirm: bool,
    diagnostics: bool,
    failed: bool,
}
impl Help {
    pub fn show(&mut self, ctx: &egui::Context, skin: pewter::Skin<'_>, official: bool) -> bool {
        let safe = active();
        let mut exit = false;
        if !self.open {
            egui::Area::new(egui::Id::unique("login assistance"))
                .anchor(egui::Align2::RIGHT_TOP, [-18., 18.])
                .movable(false)
                .order(egui::Order::Foreground)
                .show(ctx, |ui| {
                    if ui.button(if safe { "Recovery mode · F8" } else if limited() { "Compatibility Mode · F8" } else { "Login help · F8" }).clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::F8))
                    {
                        self.open = true;
                    }
                });
            return false;
        }
        pewter::dialog(ctx,egui::Id::unique("recovery options")).show(ctx,|ui|{
   pewter::panel(ui,skin,egui::Frame::popup(ui.style()),16,|ui|{
    ui.set_width((ctx.content_rect().width()-70.).clamp(185.,392.));
    pewter::grip(ui,16.,true);
    if let Some(m)=skin {
     if pewter::header(ui,m,"login_recovery","Login help",true){self.open=false;}
    }else{ui.heading("Login help");}
    ui.add_space(8.);
    if limited() && !startup_safe() {
        ui.label("Compatibility Mode is on. Hold F8 while launching and choose Start normally to restore your usual graphics.");
    }
    if safe{
     if startup_safe() {
        ui.label("Safe mode uses 30 FPS with VSync and reduced graphics. Controllers and the opening movie are off until you restart.");
     }
     ui.label("Recovery mode is on. This session skips optional mods and automatic sign-in. Your settings are unchanged.");
    }else{
     ui.label("Crashing or stuck after an update?");
     ui.weak("Restart once without optional mods or automatic sign-in. Your settings and characters stay in place.");
    }
    ui.add_space(6.);
    let esc=ui.input(|i|i.key_pressed(egui::Key::Escape));
    let confirming=self.confirm;
    if self.confirm{
     ui.label(if self.diagnostics{"Restart to open the F8 graphics checks?"}else{"Restart the client now?"});
     ui.horizontal_wrapped(|ui|{
      if !esc && (ui.button("Restart").clicked()||ui.input(|i|i.key_pressed(egui::Key::Enter))){
       if restart(!safe && !self.diagnostics,self.diagnostics).is_ok(){exit=true;}else{self.failed=true;}
       self.confirm=false;
      }
      if esc || ui.button("Cancel").clicked(){self.confirm=false;}
     });
    }else if ui.button(if safe{"Restart normally"}else{"Start recovery mode"}).clicked(){
     self.diagnostics=false;self.confirm=true;
    }else if cfg!(windows) && ui.button("Restart for graphics checks…").clicked(){
     self.diagnostics=true;self.confirm=true;
    }
    if self.failed{ui.weak("Couldn’t open a new window. Close the game and use your usual shortcut.");}
    ui.separator();
    ui.label("Can’t enter the world?");
    ui.weak("Allow time for the last session to close. Try again once. If the character was created, select it instead of creating another.");
    if official{
     ui.weak("If you can enter but can’t move, use Unstuck in the Alpha Tester panel. Otherwise send support the reference from the error, never your password or login code.");
     if ui.button("Get help").clicked() && super::login_links::open(super::login_links::LINKS[2].1).is_err(){ui.label("Visit timelessxi.gg and open First Steps.");}
    }
    if ui.button("Back to login").clicked()||(esc && !confirming){self.open=false;}
   });
  });
        if !self.open {
            self.confirm = false;
            self.failed = false;
        }
        exit
    }
}
