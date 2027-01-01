//! The modern UI (docs/modern-ui.md; Settings > Client > Interface): an egui layer over the world, drawn with the
//! modern asset pack (assets/modern) and the bundled fonts, switched on at run time. The retail windows it replaces
//! are not drawn while it is on; the rest of the retail UI stays.
//!
//! Each panel is an egui Area that a drag on its background moves (its contents keep their clicks), kept by character
//! as screen fractions. The chat window also resizes by its corner grip: more room for the lines, nothing scaled.

mod auction;
mod bluset;
mod borders;
pub(crate) mod pewter;
mod charlnk;
mod chat;
mod chatlook;
pub mod bubbles;
pub mod toasts;
mod chatsel;
mod combat;
mod command;
mod config;
mod craft;
mod ctxmenu;
mod equip;
mod extras;
mod favs;
mod gametext;
mod gmwin;
mod hud;
mod hudmods;
mod inspect;
mod items;
mod journal;
mod keyboard;
mod kit;
mod lists;
pub mod master;
pub mod tlmap;
pub(crate) mod field_journal;
mod lobby;
mod loot;
mod macros;
mod maze;
mod modmgr;
mod modwin;
mod padlive;
mod padwin;
mod pupset;
mod regioninfo;
pub use modwin::Click as ModClick;
mod minor;
mod modes;
mod hud_profiles;
mod paint;
mod pending;
pub mod plates;
mod points;
mod rows;
mod search;
pub use search::SEARCH_LISTS;
pub use tlselect::record_played;
pub use tlcreate::{
    next_step as tl_next_step, place_of as tl_place_of, prev_step as tl_prev_step, surprise as tl_surprise,
};
mod post;
mod shop;
pub mod shot;
mod social;
mod status;
mod storage;
mod tabs;
mod theme;
/// Timeless XI: the Timeless interface's hotbars and their Actions window.
mod tlbar;
mod tlguide;
mod tlwelcome;
// Timeless XI: the update gate over the title and the setup wizard (TimelessXI-Setup.exe).
mod tlgate;
mod tlsetup;
pub(super) use tlgate::{Gate, GateOut};
pub(super) use tlsetup::{SetupAction, SetupUi};
// Timeless XI: the Timeless title's logo and /titlecam's guide.
mod tltitle;
mod tlcreate;
mod tlselect;
mod tlbook;
// Timeless XI: the Timeless Fishing bar game on screen (every interface).
mod tlfish;
mod tlwater;
pub use tlwater::ELDER_ITEM;
mod tlfriends;
// Timeless XI: Timeless Angler's HUD and school banner (every interface).
mod tlangler;
pub(super) const ANGLER_PAGES: usize = tlangler::TABS.len();
mod tllooks;
mod tlmirror;
// Timeless XI: the Director window (timeless/director.rs).
mod tldirector;
mod tlhdlab;

/// The pack's names for mods (lua/skin.rs).
pub(in crate::client) mod pack {
    pub fn sprites() -> &'static std::collections::BTreeMap<String, [f32; 2]> {
        super::theme::pack_sprites()
    }
    pub fn colours() -> &'static Vec<String> {
        super::theme::pack_colours()
    }
    pub fn frames() -> &'static Vec<(String, f32, f32)> {
        super::theme::pack_frames()
    }
}
mod topbar;

use super::World;
use super::game_ui::GameUi;
pub use command::{BarFocus, CmdMenu, bar_focus, key as command_key};
pub use config::find_open as config_find_open;
pub use config::{
    find_events as config_find_events, finding as config_finding, key as config_key, lobby_key as lobby_config_key,
    lobby_settings as lobby_config_settings,
};
use egui::{Color32, Context, FontFamily, FontId, Id, LayerId, Order, Pos2, Rect, Sense, Shape, Ui, Vec2, pos2, vec2};
pub use gmwin::{events as gm_events, takes_keys as gm_takes_keys};
pub use journal::key as journal_key;
pub(super) use journal::inventory as inventory_tab;
pub use lists::key as magic_key;
pub use macros::key as macro_key;
pub use modmgr::{ModMgr, events as mods_events, open as open_mods, takes_keys as mods_takes_keys};
pub use master::{Master, events as master_events};
pub use padwin::{events as pad_events, takes_keys as pad_takes_keys};
pub use status::key as status_key;
pub use storage::key as storage_key;
use theme::{Art, LABEL, NAME, SERIF, STRONG};
pub use theme::{Theme, frame_image, sprite_pixels};
/// Timeless XI: the zone title's faces (client/zonetitle.rs).
pub use theme::{SERIF as TITLE_SERIF, ZONE_CAPS};

pub use crate::config::{ModernDock as Dock, ModernLayout as Layout, ModernPlace as Place};
use std::collections::HashMap;

/// The modern Wide Scan list's filtered rows depend on: the rows' build, the origin, the area, the kinds, the text.
type ScanViewKey = (Option<(u64, usize, u16)>, (f32, f32), Option<(f32, f32, f32)>, u8, String);

pub struct Modern {
    pub theme: Theme,
    art: Art,
    /// The chat window's tab and whether its settings are open.
    chat_tab: std::cell::Cell<u8>,
    /// Timeless XI: the party window slot under the pointer, and the pass it was seen (mouse-over casting).
    pub party_hover: std::cell::Cell<Option<(usize, u64)>>,
    chat_settings: std::cell::Cell<bool>,
    /// Where each chat tab was last seen (the log's length then; chat.rs unread).
    chat_seen: std::cell::RefCell<[Option<usize>; 11]>,
    /// The login form's text size (lobby.rs), for the lobby's popups.
    lobby_text: std::cell::Cell<f32>,
    /// The windows' background opacity (config `modern_opacity`).
    opacity: std::cell::Cell<f32>,
    /// How big mods' canvases are drawn (config `modern_mod_scale` / 100).
    mod_zoom: std::cell::Cell<f32>,
    /// The panel a drag has really moved (show): a press alone moves nothing.
    dragging: std::cell::RefCell<Option<String>>,
    /// How menu rows look (rows.rs), and window borders (borders.rs).
    row_style: std::cell::Cell<rows::Style>,
    border_style: std::cell::Cell<borders::Style>,
    /// Textures made from game files and mods (icons, maps, mod images), with when each was last drawn (egui's
    /// time): one unseen for IMAGE_KEEP seconds goes (Modern::texture).
    images: std::cell::RefCell<std::collections::HashMap<String, (Option<egui::TextureHandle>, f64)>>,
    /// Timeless XI: this frame's time (egui's) and the milliseconds spent upscaling icons in it (game_icon).
    hd_budget: std::cell::Cell<(f64, f32)>,
    /// Timeless XI: the fonts installed are the Timeless interface's (theme::install_fonts_for).
    fonts_timeless: std::cell::Cell<bool>,
    images_pruned: std::cell::Cell<f64>,
    /// The full log's find: its key (the log's span and edits, the text, the tab) and the lines it found.
    log_found: std::cell::RefCell<Option<((usize, usize, u64, String, u8, bool), std::rc::Rc<Vec<usize>>)>>,
    /// Status tooltips' name and description by (status id, small set), read once (hud.rs).
    pub status_tips: std::cell::RefCell<HashMap<(u16, bool), std::rc::Rc<(String, String)>>>,
    /// Macro lines and the spell or ability each names (textcmd::line_action), for greying the macro keys.
    macro_acts: std::cell::RefCell<HashMap<String, Option<(super::magic::Kind, u16)>>>,
    /// The grid text ("(E-8)") and when it was made: rebuilt every half second, as retail's every 30 ticks.
    grid: std::cell::RefCell<(Option<std::time::Instant>, String)>,
    marquee: std::cell::RefCell<topbar::Marquee>,
    /// Timeless XI: the panels whose close X was clicked this frame (close_x), and the window being closed by Escape
    /// presses: its id, the presses left, the frames to wait before the next.
    closing: std::cell::RefCell<Vec<String>>,
    /// Timeless XI: the panels shown with `Show::close` Some(true) whose X was clicked, until their owner takes it.
    dismiss_chain: std::cell::Cell<bool>,
    back_target: std::cell::RefCell<Option<String>>,
    closed: std::cell::RefCell<std::collections::HashSet<String>>,
    escaping: std::cell::RefCell<Option<(String, u8, u8)>>,
    /// Last frame's panel rects (what docked panels sit on before their target draws), a panel being moved or resized
    /// (the chat window then shows its full room, something to dock on), and the chat window's rect and fade for the
    /// game's stacked windows.
    rects: std::cell::RefCell<HashMap<String, Rect>>,
    arranging: std::cell::Cell<bool>,
    chat_edge: std::cell::Cell<Option<(Rect, bool)>>,
    /// Timeless XI (Chat Idle Fade): how far the chat window has gone quiet (0..1); the windows docked on it fade too.
    pub(super) chat_quiet: std::cell::Cell<f32>,
    /// Timeless XI: the pointer is over a window docked on chat, which wakes chat (and so it) as chat's own would.
    pub(super) chat_poke: std::cell::Cell<bool>,
    /// Timeless XI: an Interface Size slider being dragged (its row, its stop), set when let go.
    pub(super) size_drag: std::cell::Cell<Option<(usize, usize)>>,
    zoom: f32,
    /// When the Wide Scan tab last asked for a list (retail asks only as the map opens; the tab keeps it fresh).
    scan_at: std::cell::Cell<Option<std::time::Instant>>,
    /// The last complete Wide Scan list (shown while the next one streams in, then swapped at once) and where it was
    /// asked from; the row picked (its options open, ringed on the minimap); Narrow down range: waiting for a click on
    /// the minimap, then the area kept (world x, z, radius).
    scan_rows: std::cell::RefCell<Vec<(super::widescan::Entry, String)>>,
    /// What `scan_rows` was built from (scan generation, names, our index), and the filtered view drawn from it.
    scan_built: std::cell::Cell<Option<(u64, usize, u16)>>,
    scan_view: std::cell::RefCell<Option<(ScanViewKey, std::rc::Rc<Vec<(super::widescan::Entry, String)>>)>>,
    scan_origin: std::cell::Cell<(f32, f32)>,
    scan_pick: std::cell::Cell<Option<u16>>,
    scan_picking: std::cell::Cell<bool>,
    scan_area: std::cell::Cell<Option<(f32, f32, f32)>>,
    /// Captions read from the game's name sprites (skills, jobs, ranks), by library and index.
    captions: std::cell::RefCell<HashMap<(String, usize), Option<String>>>,
    /// The full log's wheel, in rows not yet scrolled.
    wheel: std::cell::Cell<f32>,
    /// Timeless XI: the chat window scrolled back this many lines by the wheel (0 = the newest), and the wheel's
    /// leftover part of a line.
    chat_back: std::cell::Cell<usize>,
    chat_mark: std::cell::Cell<Option<usize>>,
    chat_since: std::cell::Cell<usize>,
    chat_stamp: std::cell::Cell<u32>,
    stamp_override: std::cell::Cell<bool>,
    tell_read: std::cell::RefCell<Vec<usize>>,
    tell_threads: std::cell::RefCell<Vec<(String, usize)>>,
    tell_filter: std::cell::RefCell<Option<String>>,
    tell_reply: std::cell::RefCell<Option<String>>,
    chat_wheel: std::cell::Cell<f32>,
    /// Where charlnk opens (beside the full log at the clicked line).
    charlnk_at: std::cell::Cell<Option<Pos2>>,
    /// The Status page's currencies: only those held.
    held_only: std::cell::Cell<bool>,
    /// The Journal's tab and cursor last drawn (a moved cursor is scrolled into view), and the quest list's line of
    /// each quest (headings between them).
    journal_seen: std::cell::Cell<(u8, usize)>,
    journal_rows: std::cell::RefCell<Vec<usize>>,
    /// egui's text styles enlarged (put back when the layer goes off).
    styled: bool,
    /// The mods' look (ui.skin) as last applied, and the panels drawn scaled (their layers' transforms).
    skin_ver: std::cell::Cell<u64>,
    scaled: std::cell::RefCell<std::collections::HashSet<String>>,
    /// Where the panels a mod hid would stand this frame (their last size), for mods that replace them, and each
    /// panel's size as last drawn.
    ghosts: std::cell::RefCell<HashMap<String, Rect>>,
    sizes: std::cell::RefCell<HashMap<String, Vec2>>,
    /// An edge window's heading dragged (or let go) this frame.
    edge_grip: std::cell::Cell<Option<extras::EdgeDrag>>,
    /// The edge window being dragged and where the pointer holds it (its ghost follows the pointer).
    edge_ghost: std::cell::RefCell<Option<(String, Vec2)>>,
    /// The top bar this frame: the span its boxes take and how far faded in (the top edge's windows sit under it).
    top_bar: std::cell::Cell<Option<(Rect, f32)>>,
    /// The skillchain helper's chains shown with all their ways.
    /// Each keyboard list's cursor last frame (`moved`).
    cursors: std::cell::RefCell<HashMap<&'static str, usize>>,
    /// The chat window's mouse selection (chatsel.rs): over the lines and its text this frame, the chat line's caret /
    /// anchor asked, whether the line has a selection, and the right-click menu and its pick.
    log_sel: std::cell::RefCell<Option<chatsel::LogSel>>,
    log_text: std::cell::RefCell<Option<String>>,
    line_req: std::cell::Cell<Option<(usize, Option<usize>)>>,
    line_sel: std::cell::Cell<bool>,
    /// The chat line's caret this frame, for an IME's candidate window.
    pub ime_caret: std::cell::Cell<Option<egui::Rect>>,
    chat_menu: std::cell::RefCell<Option<chatsel::Menu>>,
    chat_act: std::cell::RefCell<Option<chatsel::Act>>,
    /// The open right-click menu on an item, a party row or an actor (ctxmenu.rs).
    ctx_menu: std::cell::RefCell<Option<ctxmenu::Menu>>,
    /// The retail windows drawn this frame: the edge windows give way to them (they draw under every panel).
    retail: std::cell::RefCell<Vec<Rect>>,
    /// A place changed during a drag: saved once the pointer is let go.
    dirty: bool,
    /// When we were last engaged (modes.rs holds Combat a little after).
    engaged_at: std::cell::Cell<Option<std::time::Instant>>,
    /// The display key drawn at and since when (a display shown the template for a while keeps it).
    display: Option<(String, std::time::Instant)>,
    /// The last name note broken (`name_lines`): the name, its room, the lines.
    name_split: std::cell::RefCell<Option<(String, u32, Vec<String>)>>,
}

impl Modern {
    pub fn new(ctx: &Context) -> Self {
        theme::install_fonts(ctx);
        Self {
            theme: Theme::load(),
            art: Art::load(ctx),
            chat_tab: Default::default(),
            party_hover: Default::default(),
            chat_settings: Default::default(),
            chat_seen: Default::default(),
            dragging: Default::default(),
            lobby_text: Default::default(),
            opacity: std::cell::Cell::new(0.85),
            mod_zoom: std::cell::Cell::new(1.0),
            row_style: Default::default(),
            border_style: Default::default(),
            images: Default::default(),
            hd_budget: Default::default(),
            fonts_timeless: Default::default(),
            images_pruned: Default::default(),
            log_found: Default::default(),
            status_tips: Default::default(),
            macro_acts: Default::default(),
            grid: Default::default(),
            marquee: Default::default(),
            closing: Default::default(),
            dismiss_chain: Default::default(),
            back_target: Default::default(),
            closed: Default::default(),
            escaping: Default::default(),
            scan_at: Default::default(),
            scan_rows: Default::default(),
            scan_built: Default::default(),
            scan_view: Default::default(),
            scan_origin: Default::default(),
            scan_pick: Default::default(),
            scan_picking: Default::default(),
            scan_area: Default::default(),
            rects: Default::default(),
            arranging: Default::default(),
            chat_edge: Default::default(),
            chat_quiet: Default::default(),
            chat_poke: Default::default(),
            size_drag: Default::default(),
            zoom: 0.0,
            captions: Default::default(),
            held_only: Default::default(),
            wheel: Default::default(),
            chat_back: Default::default(),
            chat_mark: Default::default(),
            chat_since: Default::default(),
            chat_stamp: Default::default(),
            stamp_override: Default::default(),
            tell_read: Default::default(),
            tell_threads: Default::default(),
            tell_filter: Default::default(),
            tell_reply: Default::default(),
            chat_wheel: Default::default(),
            charlnk_at: Default::default(),
            journal_seen: Default::default(),
            journal_rows: Default::default(),
            styled: false,
            skin_ver: Default::default(),
            scaled: Default::default(),
            ghosts: Default::default(),
            sizes: Default::default(),
            retail: Default::default(),
            edge_grip: Default::default(),
            edge_ghost: Default::default(),
            top_bar: Default::default(),
            cursors: Default::default(),
            log_sel: Default::default(),
            log_text: Default::default(),
            line_req: Default::default(),
            line_sel: Default::default(),
            ime_caret: Default::default(),
            chat_menu: Default::default(),
            chat_act: Default::default(),
            ctx_menu: Default::default(),
            dirty: false,
            engaged_at: Default::default(),
            display: None,
            name_split: Default::default(),
        }
    }

    /// The windows' background opacity from the config (Settings' Panel Opacity).
    pub fn set_mod_zoom(&self, percent: u32) {
        self.mod_zoom.set((percent as f32 / 100.0).clamp(0.5, 3.0));
    }

    /// How big mods' canvases are drawn: a canvas unit is this many points.
    pub(super) fn mod_zoom(&self) -> f32 {
        self.mod_zoom.get()
    }

    pub fn set_opacity(&self, o: f32) {
        self.opacity.set(o.clamp(0.1, 1.0));
    }

    /// A window background colour at the set opacity.
    pub(super) fn bg(&self, c: egui::Color32) -> egui::Color32 {
        c.gamma_multiply(self.opacity.get())
    }

    /// One frame: egui's zoom for the window height, the panels. True when the config (the layout, the chat font) is
    /// to be saved.
    pub fn ui(
        &mut self,
        ctx: &Context,
        gu: &GameUi,
        w: &mut World,
        window: [u32; 2],
        cfg: &mut crate::config::Config,
    ) -> bool {
        let text_scale = if self.theme.timeless() {cfg.timeless_text_percent.clamp(95,115) as f32 / 100.} else {1.};
        if self.theme.ui != 16. * text_scale {
            self.theme.ui = 16. * text_scale;
            self.theme.small = 14.5 * text_scale;
            self.theme.title = 18. * text_scale;
            self.styled = false;
        }
        TL_PADDING.with(|c| c.set(self.theme.timeless()));
        TIMELESS_NOW.store(self.theme.timeless(), std::sync::atomic::Ordering::Relaxed);
        // Timeless XI: Timeless View's Pewter Hairline icons and controls in place of the pack's.
        self.art.set_timeless(self.theme.timeless());
        // Timeless XI: the fonts follow the interface (the Timeless one sets labels and names in Fira Sans).
        if self.fonts_timeless.get() != self.theme.timeless() {
            self.fonts_timeless.set(self.theme.timeless());
            theme::install_fonts_for(ctx, self.theme.timeless());
        }
        let zoom = self.theme.zoom(window[1] as f32, cfg.modern_scale);
        if (zoom - self.zoom).abs() > 0.001 {
            ctx.set_zoom_factor(zoom);
            self.zoom = zoom;
        }
        // The mods' look (ui.skin), rebuilt when it changes.
        if let Some(s) = w.lua.skin_since(self.skin_ver.get()) {
            self.skin_ver.set(s.ver);
            let c = |c: [u8; 4]| egui::Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]);
            self.theme.set_skin(s.colours.iter().filter_map(|(k, v)| v.last().map(|e| (k.clone(), c(e.1)))).collect());
            let sprites: Vec<_> = s
                .sprites
                .iter()
                .filter_map(|(k, v)| v.last().map(|e| (k.clone(), (e.1.key.clone(), e.1.img.clone()))))
                .collect();
            let frames: Vec<_> = s
                .frames
                .iter()
                .filter_map(|(k, v)| {
                    v.last().map(|e| {
                        (
                            k.clone(),
                            e.1.border.as_ref().map(|b| (b.key.clone(), b.img.clone())),
                            e.1.top.map(c),
                            e.1.bottom.map(c),
                        )
                    })
                })
                .collect();
            self.art.set_skin(ctx, &sprites, &frames);
            // egui's widget colours come from the palette.
            self.styled = false;
        }
        // egui's text (tooltips, the few labels without a size) a little larger than its defaults.
        if !self.styled {
            let (bronze, gold, track) =
                (self.theme.color("bronze"), self.theme.color("gold"), self.theme.color("charcoal"));
            ctx.all_styles_mut(|s| {
                use egui::TextStyle as T;
                for (t, size) in [(T::Body, 14.5), (T::Button, 14.5), (T::Small, 12.5), (T::Monospace, 14.0)] {
                    if let Some(f) = s.text_styles.get_mut(&t) {
                        f.size = size * text_scale;
                    }
                }
                // Scroll bars always shown where a list is longer than its room (egui's float hidden until hovered),
                // in the pack's colours.
                s.spacing.scroll = egui::style::ScrollStyle {
                    bar_width: 8.0,
                    handle_min_length: 24.0,
                    foreground_color: false,
                    ..egui::style::ScrollStyle::solid()
                };
                s.visuals.widgets.inactive.bg_fill = bronze;
                s.visuals.widgets.hovered.bg_fill = gold;
                s.visuals.widgets.active.bg_fill = gold;
                s.visuals.extreme_bg_color = track;
            });
            self.styled = true;
        }
        // The game's keys are not egui's: Tab (targeting) must not walk egui's focus onto a widget for Enter or Space
        // (talking, a door) to press it (a chat tab switched by itself). The report modal owns its text fields until closed.
        if !w.report.open && !super::composing_macro(w) {
            ctx.memory_mut(|mem| {
                if let Some(id) = mem.focused() {
                    mem.surrender_focus(id);
                }
            });
        }
        *self.retail.borrow_mut() =
            w.retail_frames.iter().map(|r| Rect::from_min_size(pos2(r[0], r[1]), vec2(r[2], r[3]))).collect();
        // Ours (FFXI_FILM=plates, marketing takes): with the interface hidden only the minimap draws.
        let only = MINIMAP_ONLY.load(std::sync::atomic::Ordering::Relaxed);
        if !only {
            topbar::draw(self, ctx, &w.hud_top.view);
            pointers(self, ctx, w);
        }
        let focus = focus_panel(w);
        let mode = modes::current(w, &self.engaged_at, focus);
        let mod_windows = w.lua.mode_windows();
        let mut vis = modes::visibility(ctx, &cfg.modern_modes, mode, &mod_windows);
        // Timeless XI: a chat window closed with its X still opens while the chat line is open.
        if w.typing {
            vis.insert("chat".into(), 1.0);
        }
        // The Lua mods' HUD elements, under every panel, as the modern layer draws its elements (each HUD window faded by
        // the mode as a panel is).
        if !only {
            hudmods::draw(self, ctx, gu, w, &vis);
        }
        self.prune_images(ctx);
        // Places per display: this window size and UI scale's layout, else the character's last one (the
        // template); a change saves both. A display shown the template for 2 s keeps it as its layout, so a change on
        // another display doesn't move its panels; sizes passed through while resizing store nothing.
        let key = display_key(&w.name, window, cfg.modern_scale);
        let steady = match &self.display {
            Some((k, since)) if *k == key => since.elapsed().as_secs_f32() >= 2.0,
            _ => {
                self.display = Some((key.clone(), std::time::Instant::now()));
                false
            }
        };
        let own = cfg.modern_places.remove(&key);
        let had_own = own.is_some();
        let mut layout = own.or_else(|| cfg.modern_places.get(&w.name).cloned()).unwrap_or_default();
        let mut changed = false;
        let mut p = Panels {
            m: self,
            ctx,
            gu: Some(gu),
            layout: &mut layout,
            vis,
            changed: &mut changed,
            chat_font: &mut cfg.modern_chat_font,
            battle_in_all: &mut cfg.modern_battle_in_all,
            condense: &mut cfg.modern_condense,
            chat_profiles: &mut cfg.timeless_chat_profiles,
            chat_hidden: &mut cfg.modern_chat_hidden,
            folded: &mut cfg.modern_folded,
            scan_kinds: &mut cfg.modern_scan_kinds,
            this: HashMap::new(),
            rooms: HashMap::new(),
            retail: HashMap::new(),
            focus,
            hidden: modern_hidden(w),
            placed: w.lua.placed(),
            opacity: w.lua.window_opacities(&w.window_opacity),
        };
        if only {
            tlmap::update(&p, w);
            tlmap::draw_mini(&mut p, w);
        } else {
        // The chat window first: what sits on it places by this frame's height.
        self.chat_edge.set(None);
        chat::panel(&mut p, w);
        extras::draw(&mut p, w);
        hud::draw(&mut p, w);
        // Timeless XI: the hotbars and their picker (Interface = Timeless).
        tlbar::draw(&mut p, w);
        // Timeless XI: the friends list.
        tlfriends::draw(&mut p, w);
        tltitle::guide(&mut p, w);
        favs::draw(&mut p, w);
        command::draw(&mut p, w);
        combat::draw(&mut p, w);
        lists::draw(&mut p, w);
        // Timeless XI: the master inventory takes over the Items list and the storage view (Timeless interface).
        master::take_over(w);
        master::update(w);
        items::draw(&mut p, w);
        let inventory = w.master.is_some() && w.keyitems.is_none();
        if inventory { master::draw(&mut p, w); }
        // Timeless XI: the Timeless map (minimap and full map).
        super::timeless::mguide::tick(w);
        tlmap::update(&p, w);
        tlmap::draw_mini(&mut p, w);
        field_journal::sync(w);
        tlmap::draw_full(&mut p, w);
        let native = w.timeless && (w.missions.is_some() || w.quests.is_some() || w.keyitems.is_some());
        if !native { field_journal::draw(&mut p, w); }
        // Keep the welcome card pending until the opening event releases input.
        if w.event.is_none() {
            tlguide::draw(&mut p, w);
            tlwelcome::draw(&mut p, w);
        }
        equip::draw(&mut p, w);
        // Controller owns focus until Back. Keep Settings at its current row underneath.
        if !w.timeless || !padwin::shown(w) {
            config::draw(&mut p, w);
        }
        gmwin::draw(&mut p, w);
        padwin::draw(&mut p, w);
        modmgr::draw(&mut p, w);
        modwin::draw(&mut p, w);
        // A mod HUD element's tooltip, unless a panel is over it.
        if let Some((title, text, _)) = w.lua.hud_tip()
            && let Some(at) = ctx.input(|i| i.pointer.hover_pos())
            && ctx.layer_id_at(at).is_none_or(|l| l.order == Order::Background)
        {
            self.tip_at(ctx, at, &title, &text);
        }
        status::draw(&mut p, w);
        points::draw(&mut p, w);
        if (!w.timeless || native) && !(inventory && w.keyitems.is_some()) {
            journal::draw(&mut p, w);
        }
        social::draw(&mut p, w);
        regioninfo::draw(&mut p, w);
        craft::draw(&mut p, w);
        macros::draw(&mut p, w);
        storage::draw(&mut p, w);
        loot::draw(&mut p, w);
        shop::draw(&mut p, w);
        auction::draw(&mut p, w);
        post::draw(&mut p, w);
        inspect::draw(&mut p, w);
        inspect::dress(&mut p, w);
        minor::draw(&mut p, w);
        bluset::draw(&mut p, w);
        pupset::draw(&mut p, w);
        maze::draw(&mut p, w);
        // The game's windows that stack on the log (a dialogue's choices ...) go on top of what rides on the chat
        // window (the location panel, the combat window), as retail's stack over its compass and action menu.
        if let Some((r, faded)) = self.chat_edge.get() {
            let riders =
                p.this.iter().filter(|(id, _)| id.as_str() != "chat" && p.rests_on(id, "chat")).map(|(_, r)| r.min.y);
            let top = riders.chain((!faded).then_some(r.min.y)).reduce(f32::min);
            if let Some(t) = top {
                self.chat_edge.set(Some((Rect::from_min_max(pos2(r.min.x, t), r.max), false)));
            }
        }
        ko(&mut p, w);
        confirm(&mut p, w);
        choice(&mut p, w);
        gm_prompt(&mut p, w);
        charlnk::draw(&mut p, w);
        mogdoor(&mut p, w);
        event_input(&mut p, w);
        if let Some((slot,label))=w.hud_rename.take(){
            cfg.timeless_hud_names.insert(format!("{key}/{slot}"),label);
            *p.changed=true;
        }
        if modes::editor(&mut p, &mut w.uimodes_open, &mut cfg.modern_modes, mode, &mod_windows, if w.timeless {Some((&key,&mut cfg.timeless_hud_profiles,&mut cfg.timeless_hud_names))}else{None}) {
            *p.changed = true;
        }
        }
        // Timeless XI: the close X's clicked (close_x): a HUD panel closes until UI Modes (/uimodes) brings it back; a
        // window closes as Escape closes it, pressed for it a frame apart until no window is left up.
        if self.dismiss_chain.replace(false) {
            w.tour.cancel_return();
            w.tlmap.book.cancel_children();
        }
        self.back_target.borrow_mut().take();
        let closing: Vec<String> = self.closing.borrow_mut().drain(..).collect();
        for id in closing {
            if let Some(name) = modes::close(&mut cfg.modern_modes, &id, &mod_windows) {
                *p.changed = true;
                w.chat.push(format!("{name} closed. Reopen from System → UI Modes."));
            } else if id == "uimodes" {
                w.uimodes_open = false;
            } else {
                *self.escaping.borrow_mut() = Some((id, 12, 0));
            }
        }
        {
            let mut esc = self.escaping.borrow_mut();
            if let Some((id, left, wait)) = esc.as_mut() {
                let window_up = focus.is_some_and(|f| CLOSE_WINDOWS.contains(&f));
                if (!p.this.contains_key(id.as_str()) && !window_up) || *left == 0 {
                    *esc = None;
                } else if *wait > 0 {
                    *wait -= 1;
                } else {
                    w.synth_escape = true;
                    *left -= 1;
                    *wait = 2;
                }
            }
        }
        ctxmenu::draw(self, ctx, w);
        w.ctx_menu_open = self.ctx_menu.borrow().is_some()
            || self.chat_menu.borrow().is_some()
            || w.tl_friends.menu.is_some();
        keyboard::draw(&mut p, w);
        super::padnav::paint_pointer(ctx,w);
        let this = std::mem::take(&mut p.this);
        // Where each panel is, for mods (ui.native.rect, HUD anchors), in window pixels.
        let ppp = ctx.pixels_per_point();
        let px = |r: &Rect| [r.min.x * ppp, r.min.y * ppp, r.width() * ppp, r.height() * ppp];
        let ghosts = std::mem::take(&mut *self.ghosts.borrow_mut());
        let rooms = std::mem::take(&mut p.rooms);
        w.lua.set_native_rects(
            this.iter().map(|(k, r)| (k.clone(), px(r))).collect(),
            ghosts.iter().map(|(k, r)| (k.clone(), px(r))).collect(),
        );
        w.lua.set_native_rooms(rooms.iter().map(|(k, r)| (k.clone(), px(r))).collect());
        *self.rects.borrow_mut() = this;
        if changed {
            cfg.modern_places.insert(w.name.clone(), layout.clone());
        }
        let freeze = !had_own && !changed && steady && cfg.modern_places.contains_key(&w.name);
        if had_own || changed || freeze {
            cfg.modern_places.insert(key, layout);
        }
        self.dirty |= freeze;
        // The chat settings act at once (the world reads it as lines print).
        w.condense = cfg.modern_condense;
        w.chat.set_fold(cfg.modern_condense);
        self.dirty |= changed;
        let save = self.dirty && !ctx.input(|i| i.pointer.any_down());
        if save {
            self.dirty = false;
        }
        save
    }

    /// The chat window's rect this frame and whether it is fading (then only its bottom edge counts).
    pub fn chat_rect(&self) -> Option<(Rect, bool)> {
        self.chat_edge.get()
    }
}

/// The target cursors in the pack's arrows, under the panels: gold over the target (dimmed on a prompt's saved
/// target), the prompt's pick blue in range, gold at its edge, red past it (retail's range tint); turned to point
/// down at the point, bobbing.
fn pointers(m: &Modern, ctx: &Context, w: &World) {
    let painter = ctx.layer_painter(LayerId::new(Order::Background, Id::unique("modern pointers")));
    let s = ctx.content_rect();
    let bob = (ctx.input(|i| i.time) as f32 * 5.0).sin() * 3.0;
    for &(fx, fy, kind, tint) in &w.modern_pointers {
        let (name, colour) =
            if kind == 1 { ("indicators/target_arrow", Color32::from_gray(170)) } else { pointer_look(tint) };
        let Some(sp) = m.art.sprite(name) else { continue };
        let tip = pos2(s.min.x + fx * s.width(), s.min.y + fy * s.height() + bob);
        let size = 40.0;
        let r = Rect::from_min_max(pos2(tip.x - size / 2.0, tip.y - size), pos2(tip.x + size / 2.0, tip.y));
        painter.add(paint::turned(&sp, r, 2, colour));
    }
}

/// The pack's arrow for a retail cursor tint: the plain one gold, blue (in range) the subtarget arrow, yellow (its
/// edge) gold, red (out of range) gold turned red.
fn pointer_look(tint: u32) -> (&'static str, Color32) {
    match tint & 0x00ff_ffff {
        0x40_40d0 => ("indicators/subtarget", Color32::WHITE),
        0xd0_4040 => ("indicators/target_arrow", Color32::from_rgb(255, 110, 90)),
        _ => ("indicators/target_arrow", Color32::WHITE),
    }
}

/// With the layer off egui is back at its size (the F12 lines).
pub fn off(ctx: &Context, m: Option<&mut Modern>) {
    let Some(m) = m else { return };
    if m.zoom != 0.0 {
        ctx.set_zoom_factor(1.0);
        m.zoom = 0.0;
    }
    if m.styled {
        let defaults = egui::Style::default();
        ctx.all_styles_mut(|s| {
            s.text_styles = defaults.text_styles.clone();
            s.spacing.scroll = defaults.spacing.scroll;
        });
        // The visuals back as the theme had them (dark or light).
        ctx.set_visuals_of(egui::Theme::Dark, egui::Visuals::dark());
        ctx.set_visuals_of(egui::Theme::Light, egui::Visuals::light());
        m.styled = false;
    }
}

/// A retail list menu as the modern pages draw it (client/partymenu.rs and the others fill it): its layout, cursor,
/// disabled rows, windowps label sprites swapped in, rows marked, values at a row's right.
pub struct MenuWin {
    pub name: &'static str,
    pub sel: u16,
    pub off: Vec<u16>,
    pub labels: Vec<(u16, usize)>,
    pub marked: Vec<u16>,
    pub values: Vec<(u16, String)>,
}

/// A panel's title row: an optional icon, the title, an optional note at the right.
struct Title<'a> {
    icon: Option<&'a str>,
    text: &'a str,
    note: Option<&'a str>,
    /// The note is a name: broken as retail's target window breaks one (`name_lines`).
    name: bool,
}

/// What drawing needs besides the panel itself: the art, egui, the game's data.
#[derive(Clone, Copy)]
struct Look<'a> {
    m: &'a Modern,
    ctx: &'a Context,
    gu: Option<&'a GameUi>,
}

/// The panels Lua mods hid; the chat window stays while typed in or needed by an event.
fn modern_hidden(w: &World) -> Vec<&'static str> {
    let mut h = w.lua.hidden_panels();
    if w.typing || super::event::active(w) || super::event::prompt(w) {
        h.retain(|p| *p != "chat");
    }
    h
}

/// The config `modern_places` key of a character's layout for one display: the window's size in pixels and the UI
/// scale (the plain name holds the character's latest layout, the template for a display not yet shown).
pub fn display_key(name: &str, window: [u32; 2], scale: u32) -> String {
    format!("{name} @{}x{} {scale}%", window[0], window[1])
}

/// Whether config `modern_places` key `key` is one of `name`'s layouts (the plain one or a display's).
pub fn layout_of(key: &str, name: &str) -> bool {
    key == name || key.strip_prefix(name).is_some_and(|rest| rest.starts_with(" @"))
}

/// What a frame's panels share.
struct Panels<'a> {
    m: &'a Modern,
    ctx: &'a Context,
    /// The game's data (status icons and texts); none in the offscreen shot.
    gu: Option<&'a GameUi>,
    layout: &'a mut Layout,
    changed: &'a mut bool,
    chat_font: &'a mut f32,
    /// The chat's All tab shows the battle lines (config modern_battle_in_all).
    battle_in_all: &'a mut bool,
    /// An action's battle lines merge (config modern_condense).
    condense: &'a mut bool,
    /// The chat tabs hidden (config modern_chat_hidden).
    chat_profiles: &'a mut chat::Profiles,
    chat_hidden: &'a mut Vec<String>,
    folded: &'a mut std::collections::BTreeMap<String, bool>,
    scan_kinds: &'a mut u8,
    /// The panels drawn this frame, as others dock on them (the chat window while it fades: its bottom edge).
    this: HashMap<String, Rect>,
    /// The whole room of the panels drawn folded or growing this frame (Show::full).
    rooms: HashMap<String, Rect>,
    /// Places retail works out this frame (the minimap left of the windows at the edge): the default until moved.
    retail: HashMap<String, Place>,
    /// The panel with the keys (focus_panel): drawn in the focused frame.
    focus: Option<&'static str>,
    /// The mode presets' panels' opacity this frame (modes.rs): 0 not drawn; others always drawn.
    vis: HashMap<String, f32>,
    /// Panels a Lua mod hid (ui.native.hide).
    hidden: Vec<&'static str>,
    /// Panels a Lua mod placed, scaled or faded (ui.native.place).
    placed: HashMap<String, super::lua::Placed>,
    /// Each window's opacity that is not 1 (per-window opacity: the player's, else its mod's), by panel id.
    opacity: HashMap<String, f32>,
}

/// The panel that takes the keys now, as the key dispatch (client/mod.rs) routes them: the prompt, the chat line, an
/// event's choice or input, the lists, the windows the command menu opens, the main menu, the action menu.
// Timeless XI: also the Timeless hotbars' Escape order (timeless/hotbar.rs).
pub(super) fn focus_panel(w: &World) -> Option<&'static str> {
    use super::{event, searchmenu, treasure};
    Some(match () {
        _ if w.confirm.is_some() => "confirm",
        _ if w.typing => "chat",
        _ if w.voice.focused() => "voice",
        _ if w.palette.0 != 0 => "macro palette",
        _ if w.ko_offer == 2 && w.dead() => "raise",
        _ if w.ko_open && w.ko_offer != 2 => "ko",
        _ if w.concierge_ui.is_some() => "window",
        _ if super::ranking::is_open(w) => "window",
        _ if w.maze.screen.is_some() => "window",
        _ if event::choice(w).is_some() => "choice",
        _ if w.gmtell.open.is_some() => "gm prompt",
        _ if event::input(w).is_some() => "event input",
        _ if event::active(w) => return None,
        _ if w.charlnk.is_some() => "charlnk",
        _ if w.polmail.line.is_some() => "msgline",
        _ if w.polmail.list.is_some() => "msglist",
        _ if w.friendui.as_ref().is_some_and(|u| u.list.is_some() && u.stat.is_none()) => "friendlist",
        _ if w.friendui.is_some() => "window",
        _ if w.settings.is_some() || w.config.is_some() || w.bluset.is_some() || w.pupset.is_some() => "window",
        _ if gmwin::shown(w) => "window",
        _ if padwin::shown(w) => "window",
        _ if modmgr::shown(w) => "window",
        _ if w.magic.is_some() || w.ability.is_some() => "list",
        _ if w.cats.is_some() => "cats",
        _ if w.inspect.up() => "check",
        _ if w.seacom_edit.is_some() => "comment",
        _ if w.chatctrl.is_some() => "chatctrl",
        _ if treasure::active(w) => "loot",
        _ if w.levelsync.is_some() => "levelsync",
        _ if w.search.is_some() && !searchmenu::refining(w) && w.arealist.is_none() => "results",
        _ if w.arealist.is_some() && w.searchmenu.is_none() => "arealist",
        _ if w.linklist.is_some() => "linklist",
        _ if w.blklist.is_some() => "blklist",
        _ if w.mogdoor.is_some() => "mogdoor",
        _ if w.menu.is_none() && super::window_over_actions(w) => "window",
        _ if w.menu.is_some() && w.cmd.sub.is_some() => "command sub",
        _ if w.menu.is_some() => "command",
        _ if w.action_menu.is_some() => "combat",
        _ => return None,
    })
}

/// The panel margins inside the frame; the resizable one keeps a taller strip below for its glyph.
const MARGIN: egui::Margin = egui::Margin { left: 22, right: 22, top: 16, bottom: 18 };
const ROOM_MARGIN: egui::Margin = egui::Margin { bottom: 26, ..MARGIN };
/// Timeless XI: the Timeless interface's (style D) tighter padding: its glass frame has no ornament to clear.
const TL_MARGIN: egui::Margin = egui::Margin { left: 14, right: 14, top: 9, bottom: 12 };
const TL_ROOM_MARGIN: egui::Margin = egui::Margin { bottom: 24, ..TL_MARGIN };

/// Timeless XI: the rule under a Timeless window's title (Pewter Hairline): a hairline in the title colour that fades
/// out toward both sides of the window, and the room under it.
pub(super) fn title_rule(ui: &mut Ui, m: &Modern, margin: egui::Margin) {
    let y = ui.cursor().top() + 3.5;
    let r = ui.max_rect();
    let (x0, x1) = (r.left() - margin.left as f32 + 6.0, r.right() + margin.right as f32 - 6.0);
    borders::fade_rule(ui.painter(), x0, x1, y, m.theme.color("gold").gamma_multiply(0.45));
    ui.add_space(10.0);
}

/// Timeless XI: the face of menu rows and window titles: Timeless View's serif, else the pack's strong face.
pub(super) fn menu_family() -> FontFamily {
    FontFamily::Name(if timeless_now() { SERIF } else { STRONG }.into())
}

/// Timeless XI: the Timeless interface's (style D) soft drop shadow under every piece of interface text, added to the
/// frame's finished shapes before they are tessellated (egui has no text shadow of its own): a copy a point lower, in
/// translucent black, keeping the text's own fade. Text already black (an outline's copies) gets none.
pub fn text_shadows(shapes: Vec<egui::epaint::ClippedShape>) -> Vec<egui::epaint::ClippedShape> {
    let mut out = Vec::with_capacity(shapes.len() + shapes.len() / 2);
    for cs in shapes {
        if let Some(shadow) = shadow_of(&cs.shape) {
            out.push(egui::epaint::ClippedShape {
                clip_rect: cs.clip_rect,
                shape: shadow,
                transform_after_tessellation: cs.transform_after_tessellation,
            });
        }
        out.push(cs);
    }
    out
}

fn shadow_of(shape: &Shape) -> Option<Shape> {
    match shape {
        Shape::Text(t) => {
            if t.galley.is_empty() || t.override_text_color.is_some_and(|c| c.r() < 40 && c.g() < 40 && c.b() < 40) {
                return None;
            }
            let mut s = t.clone();
            let (sin, cos) = t.angle.sin_cos();
            s.pos += vec2(-sin, cos) * 1.0;
            s.override_text_color = Some(Color32::from_black_alpha(185));
            s.underline = egui::Stroke::NONE;
            Some(Shape::Text(s))
        }
        Shape::Vec(v) => {
            let v: Vec<Shape> = v.iter().filter_map(shadow_of).collect();
            (!v.is_empty()).then_some(Shape::Vec(v))
        }
        _ => None,
    }
}

/// Timeless XI: the slant of the Timeless interface's names (on screen and in the target and party windows): 4 degrees.
pub const SLANT: f32 = 0.0699;

/// Timeless XI: `galley` drawn at `at` in `colour`, slanted `SLANT` (each glyph's quad sheared about the row's
/// baseline, so the letters lean and stay on their line), over the interface's soft shadow. egui's own italics lean
/// about 14 degrees; this draws the galley's glyph meshes itself.
pub(super) fn slanted(p: &egui::Painter, at: Pos2, galley: &std::sync::Arc<egui::Galley>, colour: Color32) {
    // The glyph meshes' uvs are in font-atlas pixels (the tessellator normalizes them); so here too.
    let [tw, th] = p.ctx().fonts(|f| f.font_image_size());
    let norm = vec2(1.0 / tw.max(1) as f32, 1.0 / th.max(1) as f32);
    for (offset, c) in [(vec2(0.0, 1.0), Color32::from_black_alpha(185)), (Vec2::ZERO, colour)] {
        let mut mesh = egui::Mesh::default();
        for placed in &galley.rows {
            let row_at = at + placed.pos.to_vec2() + offset;
            let base = row_at.y + placed.row.size.y * 0.78;
            let src = &placed.row.visuals.mesh;
            mesh.texture_id = src.texture_id;
            let start = mesh.vertices.len() as u32;
            for v in &src.vertices {
                let mut q = row_at + v.pos.to_vec2();
                q.x += (base - q.y) * SLANT;
                let uv = pos2(v.uv.x * norm.x, v.uv.y * norm.y);
                mesh.vertices.push(egui::epaint::Vertex { pos: q, uv, color: c });
            }
            mesh.indices.extend(src.indices.iter().map(|i| i + start));
        }
        if !mesh.is_empty() {
            p.add(Shape::mesh(mesh));
        }
    }
}

/// Timeless XI: the margin a framed panel has (for drawing out to its frame).
pub(super) fn panel_margin(_m: &Modern) -> egui::Margin {
    margin()
}

/// Timeless XI: the Timeless interface is on this frame (for drawing outside the panels: the name plates).
static TIMELESS_NOW: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Timeless XI: the Timeless interface is on (set at the start of Modern::ui each frame).
pub fn timeless_now() -> bool {
    TIMELESS_NOW.load(std::sync::atomic::Ordering::Relaxed)
}

thread_local! {
    /// Timeless XI: this frame's panels have the Timeless interface's padding (set at the start of Modern::ui).
    static TL_PADDING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// A panel's margin this frame (the Timeless interface's tighter one, else the pack's); every height worked out from
/// the margin asks here, so it matches what `show` draws.
pub(super) fn margin() -> egui::Margin {
    if TL_PADDING.with(|c| c.get()) { TL_MARGIN } else { MARGIN }
}

/// A resizable panel's margin this frame (as `margin`).
pub(super) fn room_margin() -> egui::Margin {
    if TL_PADDING.with(|c| c.get()) { TL_ROOM_MARGIN } else { ROOM_MARGIN }
}

/// The title row's height with the room under it (title_row 28, egui's 3, then ours: 6, or the Timeless rule's 10).
pub(super) fn title_h() -> f32 {
    if TL_PADDING.with(|c| c.get()) { 41.0 } else { 37.0 }
}

/// The panels placed by their bottom, growing upward (the chat window, the party window).
const BOTTOM: [&str; 2] = ["chat", "party"];
/// The right edge's column (the main menu, its submenu and the windows it opens): the panels placed from the right
/// keep left of it; the edge windows stay put under it.
const COLUMN: [&str; 3] = ["command", "command sub", "window"];
/// Seconds a texture of Modern::images stays undrawn before it goes.
const IMAGE_KEEP: f64 = 60.0;
/// The windows on a screen edge (extras.rs edge_window): they slide along it, so nothing docks on them.
const EDGE: [&str; 8] =
    ["timers", "minimap", "widescan", "regime", "timers_recasts", "timers_buffs", "timers_debuffs", "tl_angler"];

impl Dock {
    /// The side of the panel it sits on that `dx` counts from.
    fn x(&self, t: Rect) -> f32 {
        if self.right { t.max.x } else { t.min.x }
    }
}

/// Where each panel starts (the user's arrangement, 2026-10-26): the chat and party windows on the screen's
/// bottom, the location panel on the chat window and the combat window on it (retail's compass and action menu ride
/// the log), the target on the party window (retail's targetwi, flag 0x2000), the status icons, the command window and
/// the Timers at the left under the top bar, the main menu and the minimap at the right.
fn default_place(id: &str) -> Place {
    let at = |x, y| Place { x, y, ..Default::default() };
    let on =
        |to: &str| Place { dock: Some(Dock { to: to.into(), gap: 4.0, dx: 0.0, right: false }), ..Default::default() };
    match id {
        "chat" => Place { x: 0.0121, b: 0.9998, ..Default::default() },
        "party" => Place { x: 0.8836, b: 0.9992, ..Default::default() },
        "where" => {
            Place { dock: Some(Dock { to: "chat".into(), gap: -0.5, dx: 1.25, right: false }), ..Default::default() }
        }
        "combat" => on("where"),
        "target" => on("party"),
        // Ours: the focus and last targets on the target panel.
        "focus" => on("target"),
        // The magic and ability windows ride on the combat window (retail's sit on the log), the list on its categories.
        "cats" => on("combat"),
        "list" => on("cats"),
        // Below zero x is from the right edge.
        "status" => at(0.0637, 0.0313),
        "command" => at(-0.0047, 0.034),
        // raid1 / raid2's places (y 48 and 150 of the 448 layout).
        "alliance1" => at(0.87, 0.107),
        "alliance2" => at(0.87, 0.335),
        // The cast bar at retail's (16, 94); the Timers on the left edge, the minimap on the right one.
        "cast" => at(0.02, 0.21),
        // The pending action's chip just over it (pending.rs).
        "pending" => at(0.02, 0.16),
        // The 0x075 countdown under it, the objective's bars under that.
        "countdown" => at(0.02, 0.28),
        "sand_clock" => at(0.32, 0.10),
        "objective" => at(0.02, 0.35),
        "timers" => at(0.0, 0.2187),
        // Timeless XI: the minimap at the top right, under the network meter; the full map left of centre.
        "tl_minimap" => at(-0.012, 0.06),
        "tl_field_journal" | "tl_fullmap" => at(0.2, 0.08),
        // The Timers' three windows down the same edge (the recasts where the one window was).
        "timers_recasts" => at(0.0, 0.2187),
        // The training regime lower on the same edge.
        "regime" => at(0.0, 0.6),
        // The skillchain helper on the right edge, under the minimap.
        "skillchains" => at(-0.001, 0.25),
        "minimap" => at(-0.001, 0.0353),
        // The command window: every window the command menu opens shows here. The item info rides the log as retail's
        // (mode 0, flag 0x1000).
        "window" => at(0.0047, 0.0347),
        // Ours: the Controller window over the Settings window it is opened from.
        "controller" => at(0.03, 0.06),
        "iteminfo" => on("combat"),
        // The treasure pool rides the action menu it is opened from, over the item info of its cursor's row.
        "loot" => on("iteminfo"),
        // /check beside the command window's place.
        "check" => at(0.2, 0.0347),
        // Ours: the command palette above the screen's middle.
        "palette" => at(0.38, 0.22),
        // Timeless XI: the hotbars at the bottom's middle, their picker over them.
        "tl_hotbar" => at(0.31, 0.79),
        "tl_hotbar2" => at(0.31, 0.86),
        "tl_hotbar3" => at(0.31, 0.92),
        "tl_petbar" => at(0.31, 0.72),
        "tl_picker" => at(0.38, 0.30),
        // Timeless XI: the minimized Angler HUD's tab on the right edge, halfway down.
        "tl_angler" => at(-0.001, 0.45),
        // Timeless XI: the mission tracker on the right edge, under the minimap.
        "tl_mission" => at(-0.012, 0.40),
        // Timeless XI: the Welcome Back card over the upper middle; the Alpha Tester window under the status bar at the
        // left (owner 2026-12-12).
        "tl_welcome" => at(0.30, 0.12),
        // Below the left edge's cast bar, refused chip, timers, countdown, objective and voice (0.16..0.42), above the
        // chat stack (owner 2026-12-13: the cast bar showed through it at 0.115; 0.415 keeps its Hide row clear of the area box).
        "tl_tester" => at(0.011, 0.415),
        // Timeless XI: the friends list at the right, clear of the minimap and the party.
        "tl_friends" => at(0.66, 0.18),
        "tl_layout" => at(0.40, 0.28),
        "tl_actions" => at(0.28, 0.16),
        "blklist" => at(0.2, 0.0347),
        // The chat mode window rides the action menu it is opened from.
        "chatctrl" => on("combat"),
        // The comment editor sits on the log as retail's (flag 0x1000).
        "comment" => on("combat"),
        // The favourites strip over the chat window's right end.
        "favourites" => at(0.42, 0.66),
        // The map's menu at the top right, as retail's map0; Markers and Change Map's list in its place.
        "map0" | "mapv3" | "maplist" | "mapscan" => at(-0.004, 0.1),
        // Wide Scan's list at retail's (16, 48).
        "scanlist" => at(0.0083, 0.1),
        // The voice chat window (ours) near the middle, its talking list on the left edge.
        "voice" => at(0.36, 0.16),
        "voice talk" => at(0.005, 0.42),
        _ => at(0.3, 0.3),
    }
}

/// The K.O. window (retail's "menu    dead", mp_dead in Monstrosity) and the raise prompt (resynus) in the kit's
/// buttons, with retail's captions; their keys stay the client's (client/mod.rs). The K.O. window sits above the
/// screen's middle, the raise prompt on the log as comyn.
fn ko(p: &mut Panels, w: &mut World) {
    use super::{Confirm, answer_raise, mon_dead_pick, monstrosity, vana_now};
    if !w.ko_open && w.ko_offer != 2 {
        return;
    }
    let (m, Some(gu)) = (p.m, p.gu) else { return };
    let screen = p.ctx.content_rect();
    let caption = |menu: &str, k: u16, d: &str| gu.child_caption(menu, k).unwrap_or_else(|| d.to_string());
    let size = m.theme.ui;
    let font = FontId::proportional(size);
    let width = (size * 7.5).max(120.0);
    if w.ko_open {
        const W: f32 = 340.0;
        let mon = monstrosity::active(w);
        let menu = if mon { "menu    mp_dead" } else { "menu    dead" };
        let title = gu.focus_text("menu    dead", 1)[1].clone().unwrap_or_else(|| "K.O.".into());
        let focused = w.confirm.is_none() && w.ko_offer != 2;
        let s = w.ko_deadline.saturating_sub(vana_now(w));
        let left = format!("Time left  {}:{:02}", s / 60, s % 60);
        let rows: Vec<(u16, String)> = if mon {
            vec![(1, caption(menu, 1, "Retry")), (2, caption(menu, 2, "Cancel"))]
        } else {
            vec![(1, caption(menu, 1, "Back to Home Point"))]
        };
        let mut pick = None;
        let at = pos2(screen.center().x - W / 2.0, screen.min.y + screen.height() * 0.3);
        p.panel_at(
            "ko",
            Some(Title { icon: Some("icons/warning"), text: &title, note: None, name: false }),
            W,
            at,
            |ui| {
                ui.label(egui::RichText::new(&left).size(size).color(m.theme.color("text")));
                ui.add_space(10.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    for (k, label) in &rows {
                        let on = focused && (!mon || *k == w.mon_dead_sel);
                        let wide = if mon { width } else { W - 44.0 };
                        let (r, resp) = ui.allocate_exact_size(vec2(wide, size + 16.0), Sense::click());
                        let s = kit::Btn { lit: on, cursor: on, off: !focused };
                        kit::paint_button(ui.painter(), m, r, label, &font, s, resp.hovered() && focused);
                        if kit::clicked(&resp, s) {
                            pick = Some(*k);
                        }
                    }
                });
            },
        );
        match pick {
            Some(k) if mon => {
                w.mon_dead_sel = k;
                mon_dead_pick(w);
            }
            Some(_) => {
                w.confirm = Some((Confirm::HomePoint, false));
                w.sounds.push(crate::audio::Ui::Select as u32);
            }
            None => {}
        }
    }
    if w.ko_offer == 2 && w.confirm.is_none() && w.dead() {
        const W: f32 = 380.0;
        let edge = m.chat_edge.get().filter(|c| !c.1).map_or(screen.max.y, |(r, _)| r.min.y).min(screen.max.y);
        let h = m.rects.borrow().get("raise").map_or(110.0, |r| r.height());
        let at = pos2(screen.width() * 0.0121, edge - h - 6.0);
        let title = gu.focus_text("menu    resynus", 1)[1].clone().unwrap_or_else(|| "Revival".into());
        let (yes, no) = (caption("menu    resynus", 1, "Accept"), caption("menu    resynus", 2, "Decline"));
        let mut click = None;
        p.panel_from(
            "raise",
            Some(Title { icon: Some("icons/raise"), text: &title, note: None, name: false }),
            W,
            at,
            |ui| click = kit::yes_no(ui, m, "", [&yes, &no], w.raise_yes, size),
        );
        if let Some(v) = click {
            w.raise_yes = v;
            answer_raise(w, v);
            w.sounds.push(crate::audio::Ui::Select as u32);
        }
    }
}

/// The yes / no prompt (retail's comyn, stacked on the log): the kit's prompt; its keys stay retail's (Left / Right,
/// Enter, Escape is No). A click answers.
fn confirm(p: &mut Panels, w: &mut World) {
    let Some((_, yes)) = w.confirm else { return };
    let m = p.m;
    let screen = p.ctx.content_rect();
    // On the chat window, else the screen's bottom (a faded chat window folds into the screen's edge).
    let edge = m.chat_edge.get().filter(|c| !c.1).map_or(screen.max.y, |(r, _)| r.min.y).min(screen.max.y);
    let caption =
        |k: u16, d: &str| p.gu.and_then(|g| g.child_caption("menu    comyn", k)).unwrap_or_else(|| d.to_string());
    let (y_label, n_label) = (caption(1, "Yes"), caption(2, "No"));
    let text = w.confirm_text.clone();
    let h = m.rects.borrow().get("confirm").map_or(110.0, |r| r.height());
    let at = pos2(screen.width() * 0.0121, edge - h - 6.0);
    let mut click = None;
    p.panel_from("confirm", None, 380.0, at, |ui| {
        click = kit::yes_no(ui, m, &text, [&y_label, &n_label], yes, m.theme.ui)
    });
    if let Some(v) = click {
        if let Some(c) = w.confirm.as_mut() {
            c.1 = v;
        }
        w.confirm_click = Some(v);
        w.sounds.push(crate::audio::Ui::Select as u32);
    }
}

/// A list stacked on the log as comyn is (an event's choice, the Mog House door menu): the question and every row in
/// its colour (in-line colour codes as the log's), the cursor's lit and kept in view; the row clicked.
fn log_list(
    p: &mut Panels,
    id: &str,
    question: &str,
    rows: &[(String, [u8; 4])],
    cursor: usize,
    free: bool,
) -> Option<usize> {
    const W: f32 = 460.0;
    const ROW: f32 = 28.0;
    let m = p.m;
    let screen = p.ctx.content_rect();
    let edge = m.chat_edge.get().filter(|c| !c.1).map_or(screen.max.y, |(r, _)| r.min.y).min(screen.max.y);
    let h = m.rects.borrow().get(id).map_or(160.0, |r| r.height());
    let at = pos2(screen.width() * 0.0121, edge - h - 6.0);
    let mut click = None;
    // Timeless XI: it starts on the chat window and can be dragged anywhere; it keeps the place you give it (owner 2026-12-11).
    p.panel_from(id, None, W, at, |ui| {
        let font = FontId::proportional(m.theme.ui);
        let job = |t: &str, base: [u8; 4], wrap: f32| chat::line_job(("", Color32::WHITE), t, base, &font, wrap);
        if !question.is_empty() {
            ui.label(job(question, [0x80; 4], W - 44.0));
            ui.add_space(6.0);
        }
        let seen = egui::Id::unique((id, "log list cursor seen"));
        let follow = ui.ctx().data(|d| d.get_temp::<usize>(seen)) != Some(cursor);
        ui.ctx().data_mut(|d| d.insert_temp(seen, cursor));
        egui::ScrollArea::vertical()
            .id_salt((id, "rows"))
            .max_height(8.0 * (ROW + 2.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for (k, (text, base)) in rows.iter().enumerate() {
                    let (r, resp) = ui.allocate_exact_size(vec2(W - 58.0, ROW), Sense::click());
                    let face = match () {
                        _ if k == cursor => "controls/list_row_selected",
                        _ if resp.hovered() => "controls/list_row_hover",
                        _ => "controls/list_row_normal",
                    };
                    rows::face(ui.painter(), m, r, face, Color32::WHITE);
                    let clip = Rect::from_min_max(r.min, pos2(r.max.x - 8.0, r.max.y));
                    let g = ui.painter().layout_job(job(text, *base, f32::INFINITY));
                    ui.painter().with_clip_rect(clip).galley(
                        pos2(r.min.x + 24.0, r.center().y - g.size().y / 2.0),
                        g,
                        Color32::WHITE,
                    );
                    if k == cursor && follow {
                        ui.scroll_to_rect(r, None);
                    }
                    if free && resp.clicked() {
                        click = Some(k);
                    }
                    ui.add_space(2.0);
                }
            });
    });
    click
}

/// An event's choice (retail's query): its keys stay retail's (event.rs); a click picks.
fn choice(p: &mut Panels, w: &mut World) {
    let Some(c) = super::event::choice(w) else { return };
    let rows: Vec<(String, [u8; 4])> = c.options.iter().map(|o| (o.1.clone(), [0x80; 4])).collect();
    let (question, cursor) = (c.question.clone(), c.cursor);
    if let Some(k) = log_list(p, "choice", &question, &rows, cursor, w.confirm.is_none()) {
        super::event::set_choice(w, k);
        super::event::key(w, egui::Key::Enter);
    }
}

/// A GM prompt (retail's gmtell, the query's class): its keys stay gmtell.rs's; a click picks.
fn gm_prompt(p: &mut Panels, w: &mut World) {
    if super::gmtell::page_line(w).is_some() {
        return;
    }
    let Some(g) = w.gmtell.open.as_ref() else { return };
    let rows: Vec<(String, [u8; 4])> = g.options.iter().map(|o| (o.clone(), [0x80; 4])).collect();
    let (mut question, cursor) = (g.question.clone(), g.cursor);
    if w.gmtell.sand_open() && let Some((1,label))=w.gmtell.sand_label(w.pos_zone) {
        question.push_str("  ·  ");
        question.push_str(&label);
    }
    if let Some(k) = log_list(p, "gm prompt", &question, &rows, cursor, w.confirm.is_none()) {
        super::gmtell::pointer(w, k, true);
    }
}

/// An event's text input (retail's passinpu over the message line): its title (group 0xb by kind) or "Password:",
/// the text as typed with a steady caret; the keys stay event.rs's.
fn event_input(p: &mut Panels, w: &World) {
    let Some(inp) = super::event::input(w) else { return };
    let Some(gu) = p.gu else { return };
    let m = p.m;
    let title = match inp.kind {
        1..=5 => gu.group_b([0xb9, 0xbe, 0xb9, 0xc8, 0xc9][inp.kind as usize - 1]).unwrap_or_default(),
        _ => gu.child_caption("menu    passinpu", 1).unwrap_or_else(|| "Password:".into()),
    };
    let text = String::from_utf8_lossy(&inp.text).into_owned();
    let caret = inp.caret.min(text.len());
    let screen = p.ctx.content_rect();
    let edge = m.chat_edge.get().filter(|c| !c.1).map_or(screen.max.y, |(r, _)| r.min.y).min(screen.max.y);
    let h = m.rects.borrow().get("event input").map_or(80.0, |r| r.height());
    let at = pos2(screen.width() * 0.0121, edge - h - 6.0);
    let caret = text[..caret].chars().count();
    p.panel_from("event input", None, 460.0, at, |ui| {
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(&title).size(m.theme.ui).color(m.theme.color("gold")));
            kit::field(ui, m, &text, Some(caret), ui.available_width(), FontId::monospace(m.theme.ui), None);
        });
    });
}

/// The Mog House door menu (FUN_101d62b0): its title and rows (the exit areas while choosing one).
fn mogdoor(p: &mut Panels, w: &mut World) {
    let Some(sel) = w.mogdoor.as_ref().map(|m| m.sel) else { return };
    let (title, rows) = super::mogdoor_rows(w);
    let rows: Vec<(String, [u8; 4])> = rows.into_iter().map(|r| (r.1, r.2)).collect();
    if let Some(k) = log_list(p, "mogdoor", &title, &rows, sel, w.confirm.is_none()) {
        if let Some(m) = w.mogdoor.as_mut() {
            m.sel = k;
        }
        super::mogdoor_pick(w);
    }
}

/// How a panel shows: its title, width (and the chat window's default room), resizable, at a fixed point (beside
/// another, not moved), its frame, its exact height when known (placing it by its bottom without a frame's lag), its
/// fade, and how much of its height shows from the bottom up (the chat window folds into its bottom edge as it fades).
/// The rect returned and docked on is the part showing. `cap` is room over the frame, in the panel (the party window's
/// experience bar), counted in `height`.
struct Show<'s> {
    title: Option<Title<'s>>,
    size: Vec2,
    resizable: bool,
    at: Option<Pos2>,
    frame: &'s str,
    height: Option<f32>,
    alpha: f32,
    fold: f32,
    cap: f32,
    /// The height it grows back to, when it folds or grows (the chat window): its whole room for ui.native.rect.
    full: Option<f32>,
    /// Timeless XI: its close X (close_x): None by its id (`closable`); Some(true) shown, its click left to the panel's
    /// owner (`Modern::take_closed`); Some(false) none.
    close: Option<bool>,
    hud_only: bool,
    /// Timeless XI: where it starts until the player moves it (then its saved place): still movable, unlike `at`.
    start: Option<Pos2>,
}

impl Default for Show<'_> {
    fn default() -> Self {
        Self {
            title: None,
            size: Vec2::ZERO,
            resizable: false,
            at: None,
            frame: "window_normal",
            height: None,
            alpha: 1.0,
            fold: 1.0,
            cap: 0.0,
            full: None,
            close: None,
            hud_only: false,
            start: None,
        }
    }
}

/// Timeless XI: how small and how large a window can be made from its corners (against its own size). The whole
/// window scales together, so its contents keep their layout at any size; below 0.85 its text gets hard to read.
const SIZES: (f32, f32) = (0.85, 1.75);

/// Which corner is held.
#[derive(Clone, Copy, Debug)]
struct Corner {
    left: bool,
    top: bool,
}

/// What a panel's grips did this frame: the room's corner (the chat window) or a sizing corner (the drag, or None:
/// double-clicked back to its own size).
enum Grip {
    Room(Vec2),
    Corner(Corner, Option<Vec2>),
}

/// The four sizing corners of a window drawn at `r`: a hairline bracket in each while the pointer is over the window,
/// lit on the one under it; the one dragged (or double-clicked) and how far.
fn corner_grips(ui: &Ui, m: &Modern, r: Rect, id: &str) -> Option<(Corner, Option<Vec2>)> {
    const G: f32 = 14.0;
    let over = ui.rect_contains_pointer(r.expand(6.0));
    let mut out = None;
    for (k, (left, top)) in [(false, false), (true, false), (false, true), (true, true)].into_iter().enumerate() {
        // The top right's narrower: the close X stands near it.
        let gw = if top && !left { 9.0 } else { G };
        let x = if left { r.min.x } else { r.max.x - gw };
        let y = if top { r.min.y } else { r.max.y - G };
        let g = ui.interact(Rect::from_min_size(pos2(x, y), vec2(gw, G)), Id::unique(("tl corner", id, k)), Sense::click_and_drag());
        let lit = g.hovered() || g.dragged();
        if lit {
            ui.ctx().set_cursor_icon(if left == top {
                egui::CursorIcon::ResizeNwSe
            } else {
                egui::CursorIcon::ResizeNeSw
            });
        }
        if over || lit {
            let c = if lit { m.theme.color("gold") } else { m.theme.color("bronze").gamma_multiply(0.6) };
            let stroke = egui::Stroke::new(if lit { 1.5 } else { 1.0 }, c);
            let (cx, cy) = (if left { r.min.x + 3.0 } else { r.max.x - 3.0 }, if top { r.min.y + 3.0 } else { r.max.y - 3.0 });
            let (dx, dy) = (if left { 8.0 } else { -8.0 }, if top { 8.0 } else { -8.0 });
            ui.painter().line_segment([pos2(cx, cy), pos2(cx + dx, cy)], stroke);
            ui.painter().line_segment([pos2(cx, cy), pos2(cx, cy + dy)], stroke);
        }
        let c = Corner { left, top };
        if g.double_clicked() {
            out = Some((c, None));
        } else if g.dragged() && g.drag_delta() != Vec2::ZERO {
            out = Some((c, Some(g.drag_delta())));
        }
    }
    out
}

/// Where `r` stands moved onto `screen` (as egui keeps an area on screen; one larger than the screen keeps its top left).
fn on_screen(r: Rect, screen: Rect) -> Pos2 {
    pos2(
        r.min.x.min(screen.max.x - r.width()).max(screen.min.x),
        r.min.y.min(screen.max.y - r.height()).max(screen.min.y),
    )
}

impl<'a> Panels<'a> {
    fn look(&self) -> Look<'a> {
        Look { m: self.m, ctx: self.ctx, gu: self.gu }
    }

    /// The mode's opacity for a panel (1 for every panel the modes don't list).
    fn vis(&self, id: &str) -> f32 {
        self.vis.get(id).copied().unwrap_or(1.0)
    }

    /// A panel `width` points wide.
    fn panel(&mut self, id: &str, title: Option<Title>, width: f32, add: impl FnOnce(&mut Ui)) -> Option<Rect> {
        self.framed(id, title, width, "window_normal", add)
    }

    /// A panel in one of the pack's other frames (window_alert ...).
    fn framed(
        &mut self,
        id: &str,
        title: Option<Title>,
        width: f32,
        frame: &str,
        add: impl FnOnce(&mut Ui),
    ) -> Option<Rect> {
        self.show(id, Show { title, size: vec2(width, 0.0), frame, ..Default::default() }, |ui, _| add(ui))
    }

    /// Timeless XI: a panel whose close X its owner acts on (`Modern::take_closed` after it is drawn).
    fn panel_closable(&mut self, id: &str, title: Option<Title>, width: f32, add: impl FnOnce(&mut Ui)) -> Option<Rect> {
        self.show(id, Show { title, size: vec2(width, 0.0), close: Some(true), ..Default::default() }, |ui, _| add(ui))
    }

    /// Timeless XI: a panel that starts at a screen point (beside another) and can be moved; once moved it keeps its
    /// own place (owner 2026-12-10: the search results couldn't be moved).
    fn panel_from(
        &mut self,
        id: &str,
        title: Option<Title>,
        width: f32,
        start: Pos2,
        add: impl FnOnce(&mut Ui),
    ) -> Option<Rect> {
        self.show(id, Show { title, size: vec2(width, 0.0), start: Some(start), ..Default::default() }, |ui, _| add(ui))
    }

    /// A panel shown beside another (the command submenu): at a screen point, not moved.
    fn panel_at(
        &mut self,
        id: &str,
        title: Option<Title>,
        width: f32,
        at: Pos2,
        add: impl FnOnce(&mut Ui),
    ) -> Option<Rect> {
        self.show(id, Show { title, size: vec2(width, 0.0), at: Some(at), ..Default::default() }, |ui, _| add(ui))
    }

    /// A painter over a panel drawn this frame, for marks around its frame.
    fn over(&self, id: &str) -> egui::Painter {
        self.ctx.layer_painter(egui::LayerId::new(Order::Middle, Id::unique(("modern panel", id))))
    }

    /// A panel's place: the saved one, else its default (a bottom-placed panel saved before it had one keeps the
    /// default bottom).
    fn place(&self, id: &str) -> Place {
        // The recasts' window takes the one Timers window's saved place, the buffs' and debuffs' windows steps under it
        // (its sections' order) until they are moved.
        let below = |k: f32| {
            let r = self.place("timers_recasts");
            Place { y: r.y + 0.12 * k, ..r }
        };
        let saved = self.layout.get(id).cloned().or_else(|| match id {
            "timers_recasts" => self.layout.get("timers").cloned(),
            "timers_buffs" => Some(below(1.0)),
            "timers_debuffs" => Some(below(2.0)),
            _ => None,
        });
        let mut p = saved.or_else(|| self.retail.get(id).cloned()).unwrap_or_else(|| default_place(id));
        // A dock on an edge window (saved before they refused them) gives way to the place itself.
        if p.dock.as_ref().is_some_and(|d| EDGE.contains(&d.to.as_str())) {
            p.dock = None;
        }
        if BOTTOM.contains(&id) && p.b <= 0.0 {
            p.b = default_place(id).b;
        }
        p
    }

    /// The resizable panel's room: its saved width and height, else `size`.
    fn room(&self, id: &str, size: Vec2) -> Vec2 {
        let p = self.place(id);
        vec2(if p.w > 0.0 { p.w } else { size.x }, if p.h > 0.0 { p.h } else { size.y })
    }

    /// A panel's top left for its height `h`: on the panel it is docked on, else from its place.
    fn resolve(&self, id: &str, place: &Place, h: f32) -> Pos2 {
        if let Some(d) = &place.dock
            && let Some(t) = self.target(&d.to, 0)
        {
            return pos2(d.x(t) + d.dx, t.min.y - d.gap - h);
        }
        let s = self.ctx.content_rect();
        // A bottom-placed panel's bottom on a whole pixel (its height changing must not move it).
        let ppp = self.ctx.pixels_per_point();
        let y =
            if BOTTOM.contains(&id) { (s.height() * place.b * ppp).round() / ppp - h } else { s.height() * place.y };
        if place.x >= 0.0 {
            return pos2(s.width() * place.x, y);
        }
        // From the right edge (its width as last drawn), and left of the command column there while it is open, as
        // retail's minimap keeps left of the windows at the edge.
        let rects = self.m.rects.borrow();
        let w = rects.get(id).map_or(0.0, |r| r.width());
        let mut right = s.width() * (1.0 + place.x);
        // The Timeless Menu's 44 point button sits under the minimap, behind native panels.
        // Reserve its lane, even while the current step wraps or the minimap is hidden.
        // An explicit drag or dock always takes precedence over our default.
        if id == "tl_mission" && !self.layout.contains_key(id) {
            right = (s.width() - (s.width() * 0.012).max(24.0 / ppp) - 44.0 - 8.0).max(w);
            // Keep a stable lane for the target even between pulls. A saved
            // Journal position takes precedence over this automatic clearance.
            let bottom = y + rects.get(id).map_or(h, |r| r.height().max(h));
            for (panel, reserve) in [("party", 84.0), ("target", 0.0)] {
                if let Some(r) = self.this.get(panel).or_else(|| rects.get(panel))
                    && bottom > r.min.y - reserve
                    && y < r.max.y
                    && right > r.min.x
                    && right - w < r.max.x
                    && r.min.x >= w + 8.0
                {
                    right = r.min.x - 8.0;
                }
            }
        }
        if !COLUMN.contains(&id) {
            for r in COLUMN.iter().filter_map(|c| self.this.get(*c).or(rects.get(*c))) {
                if r.max.x > right - w && r.min.y < y + h.max(1.0) && r.max.y > y {
                    right = right.min(r.min.x - 4.0);
                }
            }
        }
        pos2(right - w, y)
    }

    /// The rect a panel docks on: drawn this frame, else last frame, else (not shown) no height where it would sit,
    /// so what sits on it falls to what it sits on.
    fn target(&self, id: &str, depth: u8) -> Option<Rect> {
        if depth > 8 {
            return None;
        }
        if let Some(r) = self.this.get(id) {
            return Some(*r);
        }
        if let Some(r) = self.m.rects.borrow().get(id).copied() {
            return Some(r);
        }
        let place = self.place(id);
        let at = match &place.dock {
            Some(d) => {
                let t = self.target(&d.to, depth + 1)?;
                pos2(d.x(t) + d.dx, t.min.y - d.gap)
            }
            None => self.resolve(id, &Place { dock: None, ..place }, 0.0),
        };
        Some(Rect::from_min_size(at, Vec2::ZERO))
    }

    /// Whether `a` sits on `b`, directly or through others.
    fn rests_on(&self, a: &str, b: &str) -> bool {
        let mut cur = a.to_string();
        for _ in 0..8 {
            match self.place(&cur).dock {
                Some(d) if d.to == b => return true,
                Some(d) => cur = d.to,
                None => return false,
            }
        }
        false
    }

    /// A panel let go with its bottom within 5 pixels of another's top, over it, docks there and keeps the distance.
    fn dock_for(&self, id: &str, r: Rect) -> Option<Dock> {
        let tol = 5.0 / self.ctx.pixels_per_point();
        let last = self.m.rects.borrow();
        let mut best: Option<(f32, Dock)> = None;
        for (to, t) in self.this.iter().chain(last.iter().filter(|(k, _)| !self.this.contains_key(*k))) {
            let gap = t.min.y - r.max.y;
            if to == id
                || EDGE.contains(&to.as_str())
                // Timeless XI: the hotbars dock on nothing (each moves on its own; tlbar.rs snaps them instead).
                || id.starts_with("tl_hotbar")
                || id == "tl_petbar"
                || (id.starts_with("tl_") && to.starts_with("tl_"))
                || gap.abs() > tol
                || r.max.x <= t.min.x
                || r.min.x >= t.max.x
                || self.rests_on(to, id)
            {
                continue;
            }
            if best.as_ref().is_none_or(|(g, _)| gap.abs() < *g) {
                let right = self.place(to).x < 0.0;
                best = Some((
                    gap.abs(),
                    Dock { to: to.clone(), gap, dx: r.min.x - if right { t.max.x } else { t.min.x }, right },
                ));
            }
        }
        best.map(|b| b.1)
    }

    /// The panel itself: the pack's window frame behind its title row and contents, moved by a drag on its background
    /// unless placed beside another; a resizable one has the resize glyph in its corner. Returns its rect.
    fn show(&mut self, id: &str, o: Show, add: impl FnOnce(&mut Ui, Vec2)) -> Option<Rect> {
        // Hidden by the mode (modes.rs) or by a Lua mod (ui.native.hide): not drawn, so what docks on it falls to
        // what it sits on.
        // A mod's place (ui.native.place) fades it too, and its opacity (per-window opacity); faded out, it is
        // not drawn either.
        let placed = self.placed.get(id).copied();
        let vis = self.vis(id) * placed.map_or(1.0, |p| p.alpha) * self.opacity.get(id).copied().unwrap_or(1.0);
        // Timeless XI: a window docked on the chat window fades with it when chat goes quiet (Chat Idle Fade).
        let quiet = self.m.chat_quiet.get();
        let on_chat = id != "chat" && self.rests_on(id, "chat");
        let vis = if quiet > 0.0 && on_chat { vis * (1.0 - 0.75 * quiet) } else { vis };
        // The pointer over a window docked on chat wakes them all, as the pointer over chat does (Zylynor 2026-12-12:
        // only chat woke them).
        if on_chat
            && self.ctx.pointer_hover_pos().is_some_and(|q| self.m.rects.borrow().get(id).is_some_and(|r| r.contains(q)))
        {
            self.m.chat_poke.set(true);
        }
        if self.hidden.contains(&id) {
            // Where it would stand now at its last size, for a mod's replacement (ui.native.rect, HUD anchors).
            let size = self.m.sizes.borrow().get(id).copied();
            let h = o.height.or(size.map(|s| s.y)).unwrap_or(0.0);
            let at = o.at.unwrap_or_else(|| self.resolve(id, &self.place(id), h));
            self.m
                .ghosts
                .borrow_mut()
                .insert(id.to_string(), Rect::from_min_size(at, vec2(size.map_or(o.size.x, |s| s.x), h)));
            return None;
        }
        if vis <= 0.01 {
            return None;
        }
        let (m, ctx) = (self.m, self.ctx);
        let screen = ctx.content_rect();
        // Timeless XI: the main windows share the panel id "window" (one column, as retail's); each keeps its own place
        // by its title (owner 2026-12-09: Moogle, Storage, Settings ... reopened where another window had been). A
        // window not yet moved starts at the shared place, as before.
        let key = match (&o.title, id) {
            (Some(t), "window") if !t.text.is_empty() => format!("window:{}", t.text),
            _ => id.to_string(),
        };
        let mut place = match self.layout.get(&key) {
            Some(own) if key != id => {
                let mut own = own.clone();
                if own.dock.as_ref().is_some_and(|d| EDGE.contains(&d.to.as_str())) {
                    own.dock = None;
                }
                own
            }
            _ => self.place(id),
        };
        let room = if !o.resizable {
            o.size
        } else if key != id {
            vec2(if place.w > 0.0 { place.w } else { o.size.x }, if place.h > 0.0 { place.h } else { o.size.y })
        } else {
            self.room(id, o.size)
        };
        let h = o.height.or_else(|| m.rects.borrow().get(id).map(|r| r.height())).unwrap_or(0.0);
        // A mod's top left (window pixels, negative from the right or bottom edge) makes it a panel at a fixed point:
        // the player's drag no longer moves it, and its place stays saved.
        let ppp = ctx.pixels_per_point();
        let at = o.at.or_else(|| {
            let p = placed.filter(|p| p.x.is_some() || p.y.is_some())?;
            let own = self.resolve(id, &place, h);
            let side =
                |v: Option<f32>, edge: f32, own: f32| v.map_or(own, |v| if v < 0.0 { edge + v / ppp } else { v / ppp });
            Some(pos2(side(p.x, screen.max.x, own.x), side(p.y, screen.max.y, own.y)))
        });
        let mut pos = at.unwrap_or_else(|| match o.start.filter(|_| !self.layout.contains_key(&key)) {
            Some(start) => start,
            None => self.resolve(id, &place, h),
        });
        // The command window steps right of a retail window it would hide (they draw under every panel): the item
        // pickers a page opens at the top left (Set Bazaar's prices, the hand-over).
        if id == "window" && at.is_none() {
            let size = vec2(o.size.x.max(1.0), h.max(1.0));
            for _ in 0..4 {
                let r = Rect::from_min_size(pos, size).shrink(2.0);
                let Some(right) =
                    m.retail.borrow().iter().filter(|f| f.intersects(r)).map(|f| f.max.x).reduce(f32::max)
                else {
                    break;
                };
                pos.x = right + 8.0;
            }
        }
        // A panel running past the screen's bottom rises until it fits (its place stays): rows under the edge could be
        // walked to but not seen.
        if at.is_none() && o.height.is_none() && !BOTTOM.contains(&id) && h > 0.0 {
            pos.y = pos.y.min(screen.max.y - h).max(screen.min.y);
        }
        // A panel placed by its exact height is kept on screen here, by that height: egui keeps an area on screen by its
        // size last frame, and shrinking against the screen's bottom (the chat window at its default place) that
        // lifted it by the height just lost, a pixel or a few more or less every frame, so its bottom edge shook.
        let exact = at.is_none() && o.height.is_some();
        if exact {
            let w = if o.resizable { room.x } else { m.rects.borrow().get(id).map_or(o.size.x, |r| r.width()) };
            pos = on_screen(Rect::from_min_size(pos, vec2(w, h)), screen);
        }
        let margin = if o.resizable { room_margin() } else { margin() };
        let (title, frame, alpha, fold) = (o.title, o.frame, o.alpha, o.fold.clamp(0.0, 1.0));
        // The panel with the keys in the focused frame.
        let frame = if frame == "window_normal" && self.focus == Some(id) { "window_focused" } else { frame };
        // Timeless XI: a close X in its top right corner (close_x).
        let close = m.theme.timeless() && o.close.unwrap_or_else(|| closable(id));
        // Timeless XI: corner sizing for the windows the player places (not one a mod pins, the chat window has its
        // own room, nor the frameless HUD pieces).
        // Not the panels placed by an exact height (the party window), which are kept on screen by it.
        let corners = m.theme.timeless()
            && at.is_none()
            && !o.resizable
            && o.height.is_none()
            && o.frame != "none"
            && o.cap == 0.0;
        let user_s = if place.s > 0.0 { place.s } else { 1.0 };
        let owned = o.close == Some(true);
        let back = close && !o.hud_only && (owned || CLOSE_WINDOWS.contains(&id)) && id!="tl_angler"
            && !modes::PANELS.iter().any(|p| p.0 == id) && room.x >= 100.;
        // A panel at a fixed point may stand partly off screen (the Timers slid in).
        let shown = egui::Area::new(Id::unique(("modern panel", id)))
            .order(Order::Middle)
            .current_pos(pos)
            .movable(at.is_none())
            .constrain(at.is_none() && !exact)
            .show(ctx, |ui| {
                ui.multiply_opacity(vis);
                // An area offers its contents only last frame's size: room to the screen's bottom, or a page grown taller
                // (a scroll area in it) stays clipped at its first height.
                // Not for the panels placed by their exact height (the chat window folding, the party window).
                if o.height.is_none() && !o.resizable {
                    ui.set_max_height((screen.max.y - pos.y).max(ui.min_rect().height()));
                }
                if fold < 1.0 {
                    let top = pos.y + h * (1.0 - fold);
                    ui.set_clip_rect(ui.clip_rect().intersect(Rect::from_min_max(
                        pos2(f32::NEG_INFINITY, top),
                        pos2(f32::INFINITY, f32::INFINITY),
                    )));
                }
                let bg = ui.painter().add(Shape::Noop);
                if o.cap > 0.0 {
                    let keep = ui.spacing().item_spacing.y;
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.allocate_exact_size(vec2(room.x, o.cap), Sense::hover());
                    ui.spacing_mut().item_spacing.y = keep;
                }
                if close {
                    BACK_ROOM.set(back);
                    CLOSE_ROOM.set(CLOSE_W);
                    TITLE_ROW.set(None);
                }
                let inner = egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.set_width(room.x - margin.sum().x);
                    ui.visuals_mut().override_text_color = Some(m.theme.color("text"));
                    if let Some(t) = &title {
                        title_row(ui, m, t);
                        if m.theme.timeless() {
                            title_rule(ui, m, margin);
                        } else {
                            ui.add_space(6.0);
                        }
                    }
                    add(ui, room);
                });
                let r = inner.response.rect;
                let showing = Rect::from_min_max(pos2(r.min.x, r.max.y - r.height() * fold), r.max);
                ui.painter().set(bg, paint::faded(borders::window(m, frame, showing), alpha));
                BACK_ROOM.set(false);
                CLOSE_ROOM.set(0.0);
                if close {
                    // Beside the title when it has one, else in the corner; on a frameless panel (the status icons,
                    // the hotbars) only while the pointer is over it, so it never sits on a slot or an icon.
                    // Without a title, a badge on the frame's top edge, clear of what the panel shows.
                    let (at, badge) = match TITLE_ROW.take() {
                        Some(t) => (pos2(t.max.x + CLOSE_W / 2.0 + 2.0, t.center().y), false),
                        None => (pos2(showing.max.x - 16.0, showing.min.y + 1.0), true),
                    };
                    if back && frame != "none" && (owned || self.focus.is_none() || self.focus==Some(id)) {
                        let origin = if badge {pos2(showing.left()+18., showing.top()+3.)}
                            else {pos2(r.left()+margin.left as f32+12.,at.y)};
                        if back_arrow(ui,m,origin,id,badge) {
                            if owned {
                                *m.back_target.borrow_mut() = Some(id.to_owned());
                                m.closed.borrow_mut().insert(id.to_owned());
                            } else {
                                // Unlike X, cancel only one level of the active menu.
                                *m.escaping.borrow_mut() = Some((id.to_owned(),1,0));
                            }
                        }
                    }
                    let bare = frame == "none";
                    if (!bare || ui.rect_contains_pointer(showing.expand(8.0))) && close_x(ui, m, at, id, badge) {
                        if back && matches!(id, "tl_field_journal" | "tl_fullmap" | "tl_actions"
                            | "window" | "list" | "cats" | "command" | "command sub") {
                            m.dismiss_chain.set(true);
                        }
                        if owned {
                            m.closed.borrow_mut().insert(id.to_string());
                        } else {
                            m.closing.borrow_mut().push(id.to_string());
                        }
                    }
                }
                if !o.resizable {
                    // Timeless XI: any moved window sizes from its corners (owner 2026-12-10): the whole window
                    // grows or shrinks together, so nothing in it can overlap, within SIZES.
                    if !corners {
                        return None;
                    }
                    return corner_grips(ui, m, r, id).map(|(c, d)| Grip::Corner(c, d));
                }
                // The glyph sits left of the frame's corner ornament; the whole corner takes the drag.
                let g = ui.interact(
                    Rect::from_min_max(r.max - vec2(44.0, 28.0), r.max),
                    Id::unique(("modern grip", id)),
                    Sense::drag(),
                );
                let lit = g.hovered() || g.dragged();
                if let Some(s) = m.art.sprite("controls/resize") {
                    let c = if lit { Color32::WHITE } else { Color32::from_gray(170) };
                    ui.painter().add(paint::image(&s, r.max - vec2(40.0, 24.0), 16.0, c.gamma_multiply(alpha)));
                }
                if lit {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                }
                g.dragged().then(|| Grip::Room(g.drag_delta()))
            });
        // The menu's windows draw over the edge windows (they stay where they were put).
        if COLUMN.contains(&id) {
            ctx.move_to_top(shown.response.layer_id);
        }
        // A mod's scale, about the corner it names (the top left by default); the pointer is transformed with it.
        let scale = placed.map_or(1.0, |p| p.scale) * if corners { user_s } else { 1.0 };
        let (fx, fy) = placed.map_or((0.0, 0.0), |p| p.origin);
        let area = shown.response.rect;
        let pivot = area.min + vec2(area.width() * fx, area.height() * fy);
        let zoom = egui::emath::TSTransform::new(pivot.to_vec2() * (1.0 - scale), scale);
        m.sizes.borrow_mut().insert(id.to_string(), area.size());
        if (scale - 1.0).abs() > 0.001 {
            if scale > 1.001 {
                zoom_text(ctx, shown.response.layer_id, scale);
            }
            ctx.set_transform_layer(shown.response.layer_id, zoom);
            m.scaled.borrow_mut().insert(id.to_string());
        } else if m.scaled.borrow_mut().remove(id) {
            ctx.set_transform_layer(shown.response.layer_id, egui::emath::TSTransform::IDENTITY);
        }
        let mut r = shown.response.rect;
        if exact {
            // Dragged past the screen's edge, it is saved where it will show.
            r = Rect::from_min_size(on_screen(Rect::from_min_size(r.min, vec2(r.width(), h)), screen), r.size());
        }
        // A panel placed by its bottom (on another, on the screen's bottom, or risen to fit) is placed by last frame's
        // height, so the frame its contents grow or shrink (the item info moving to a longer or shorter item) it stood
        // that much too low or too high, then jumped. It moves now by the height it was drawn at.
        // (Scaled, by the height it shows at.)
        let rh = r.height() * scale;
        if at.is_none() && !exact && m.dragging.borrow().as_deref() != Some(id) && (rh - h).abs() > 0.5 {
            let top = |h: f32| {
                let y = self.resolve(id, &place, h).y;
                if o.height.is_none() && !BOTTOM.contains(&id) && h > 0.0 {
                    y.min(screen.max.y - h).max(screen.min.y)
                } else {
                    y
                }
            };
            let dy = top(rh) - top(h);
            if dy.abs() > 0.01 {
                ctx.transform_layer_shapes(
                    shown.response.layer_id,
                    egui::emath::TSTransform::from_translation(vec2(0.0, dy / scale)),
                );
                r = r.translate(vec2(0.0, dy));
            }
        }
        let showing = zoom * Rect::from_min_max(pos2(r.min.x, r.max.y - r.height() * fold), r.max);
        // Placement trace (debug), only when a panel moves.
        thread_local!(static SEEN: std::cell::RefCell<HashMap<String, Pos2>> = Default::default());
        if log::log_enabled!(log::Level::Debug)
            && SEEN.with(|s| s.borrow_mut().insert(id.to_string(), pos).is_none_or(|p| (p - pos).length() > 0.5))
        {
            log::debug!("panel {id}: pos {pos:?} h {h} rect {r:?} showing {showing:?} dock {:?}", place.dock);
        }
        self.this.insert(id.to_string(), showing);
        if let Some(fh) = o.full {
            self.rooms.insert(id.to_string(), zoom * Rect::from_min_max(pos2(r.min.x, r.max.y - fh), r.max));
        }
        if at.is_some() {
            return Some(showing);
        }
        let mut changed = false;
        let bottom = BOTTOM.contains(&id);
        let (sw, sh) = (screen.width().max(1.0), screen.height().max(1.0));
        // egui drags a movable window from the press: a click that never moves it leaves its place (and dock) alone.
        let moved = shown.response.total_drag_delta().is_some_and(|d| d.length() > 2.0);
        if shown.response.dragged() && (moved || m.dragging.borrow().as_deref() == Some(id)) {
            *m.dragging.borrow_mut() = Some(id.to_string());
            m.arranging.set(true);
            place.dock = None;
            // Timeless XI: a right-edge window (the minimap) dragged on the right half stays measured from the right
            // edge, so it still steps left of the main menu while that's open (owner 2026-12-11).
            place.x = if default_place(id).x < 0.0 && r.center().x > sw / 2.0 {
                ((r.max.x - sw) / sw).min(-0.0001)
            } else {
                r.min.x / sw
            };
            if bottom {
                // From its top and the height it is placed by: a drawn rect a pixel taller crept it down every frame.
                place.b = (r.min.y + if h > 0.0 { h } else { r.height() }) / sh;
            } else {
                place.y = r.min.y / sh;
            }
            changed = true;
        }
        if shown.response.drag_stopped() && m.dragging.borrow().as_deref() == Some(id) {
            *m.dragging.borrow_mut() = None;
            place.dock = self.dock_for(id, zoom * r);
            changed = true;
        }
        // Timeless XI: a corner drawn out or in: the size from how far the pointer went against the window's own,
        // about the opposite corner where the window stands free; a double-click puts it back.
        if let Some(Grip::Corner(c, d)) = shown.inner {
            let old = user_s;
            let new = match d {
                None => 1.0,
                Some(d) => {
                    let (sx, sy) = (if c.left { -d.x } else { d.x }, if c.top { -d.y } else { d.y });
                    let k = (sx / r.width().max(1.0) + sy / r.height().max(1.0)) / 2.0;
                    (old * (1.0 + k)).clamp(SIZES.0, SIZES.1)
                }
            };
            if (new - old).abs() > 0.0005 {
                place.s = new;
                if place.dock.is_none() && !bottom && place.x >= 0.0 {
                    let grow = vec2(r.width(), r.height()) * (new - old);
                    if c.left {
                        place.x = (r.min.x - grow.x) / sw;
                    }
                    if c.top {
                        place.y = (r.min.y - grow.y) / sh;
                    }
                }
                m.arranging.set(true);
                changed = true;
            }
        }
        // A resize moves the bottom with the pointer: a bottom-placed panel keeps its top.
        if let Some(Grip::Room(g)) = shown.inner {
            (place.w, place.h) = ((room.x + g.x).max(240.0), (room.y + g.y).max(60.0));
            if bottom && place.dock.is_none() {
                place.b = (r.min.y + if h > 0.0 { h } else { r.height() } + g.y) / sh;
            }
            m.arranging.set(true);
            changed = true;
        }
        if changed {
            self.layout.insert(key, place);
            *self.changed = true;
        }
        Some(showing)
    }
}

impl Modern {
    /// Whether keyboard list `key`'s cursor moved to `at` since last frame: the row then scrolls into view (only then,
    /// so the wheel stays free).
    pub(super) fn moved(&self, key: &'static str, at: usize) -> bool {
        self.cursors.borrow_mut().insert(key, at) != Some(at)
    }

    /// A tooltip (ours) while the pointer rests on `r` and `ui`'s layer is the one under it: `title` in gold over `body`
    /// in the pack's tooltip frame.
    pub fn tip(&self, ui: &Ui, r: Rect, title: &str, body: &str) {
        self.tip_with(ui, r, || (title.to_string(), body.to_string()));
    }

    /// `tip` with its text made only while the pointer is on `r`.
    pub fn tip_with(&self, ui: &Ui, r: Rect, text: impl FnOnce() -> (String, String)) {
        let ctx = ui.ctx();
        let Some(at) = ctx.input(|i| i.pointer.hover_pos()) else { return };
        if r.contains(at) && ctx.layer_id_at(at) == Some(ui.layer_id()) {
            let (title, body) = text();
            self.tip_at(ctx, at, &title, &body);
        }
    }

    /// The tooltip by the pointer at `at`, once it has rested a moment (none while dragging).
    pub fn tip_at(&self, ctx: &Context, at: Pos2, title: &str, body: &str) {
        const REST: f32 = 0.35;
        if title.is_empty() && body.is_empty() || ctx.dragged_id().is_some() {
            return;
        }
        let still = ctx.input(|i| i.pointer.time_since_last_movement());
        if still < REST {
            ctx.request_repaint_after(std::time::Duration::from_secs_f32(REST - still));
            return;
        }
        egui::Area::new(Id::unique("modern tip"))
            .order(Order::Tooltip)
            .fixed_pos(at + vec2(16.0, 20.0))
            .constrain(true)
            .interactable(false)
            .show(ctx, |ui| {
                let bg = ui.painter().add(Shape::Noop);
                // Clear room inside the frame's border art all the way round.
                let inset = self.art.frame("window_tooltip").map_or(6.0, |f| f.inset);
                let margin = egui::Margin::symmetric((inset + 12.0).round() as i8, (inset + 10.0).round() as i8);
                let inner = egui::Frame::NONE.inner_margin(margin).show(ui, |ui| {
                    ui.set_max_width(300.0);
                    ui.spacing_mut().item_spacing.y = 3.0;
                    if !title.is_empty() {
                        ui.label(
                            egui::RichText::new(title)
                                .size(self.theme.ui)
                                .family(FontFamily::Name(STRONG.into()))
                                .color(self.theme.color("gold")),
                        );
                    }
                    if !body.is_empty() {
                        gametext::label(ui, self, body, self.theme.small, self.theme.color("text"));
                    }
                });
                ui.painter().set(bg, borders::window(self, "window_tooltip", inner.response.rect));
            });
    }

    fn grid(&self, w: &World, gu: &GameUi) -> String {
        let mut g = self.grid.borrow_mut();
        if g.0.is_none_or(|t| t.elapsed().as_secs_f32() >= 0.5) {
            *g = (Some(std::time::Instant::now()), super::map::grid_text(w, gu.map_regions()));
        }
        g.1.clone()
    }

    /// `key`'s texture, made from `make`'s image the first time (None: there is none, remembered too); kept while it
    /// is drawn. The id is for this frame only: one not drawn for IMAGE_KEEP is freed, so ask again each frame rather
    /// than keep it.
    fn texture(
        &self,
        ctx: &Context,
        key: &str,
        make: impl FnOnce() -> Option<egui::ColorImage>,
    ) -> Option<egui::TextureId> {
        let now = ctx.input(|i| i.time);
        let mut images = self.images.borrow_mut();
        if let Some(e) = images.get_mut(key) {
            e.1 = now;
            return e.0.as_ref().map(|t| t.id());
        }
        let t = make().map(|img| ctx.load_texture(key, img, egui::TextureOptions::LINEAR));
        let id = t.as_ref().map(|t| t.id());
        images.insert(key.to_string(), (t, now));
        id
    }

    /// Textures not drawn for IMAGE_KEEP seconds go (every zone's map, every name and every version of a mod's
    /// image stayed for the session); made again if drawn again.
    fn prune_images(&self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        if now - self.images_pruned.get() < 5.0 {
            return;
        }
        self.images_pruned.set(now);
        self.images.borrow_mut().retain(|_, e| now - e.1 <= IMAGE_KEEP);
    }

    /// Timeless XI: a game icon (`make`: its width, height and RGBA from the game's files) as an egui texture. In the
    /// Timeless interface it goes through the HD upscaler (timeless::hdicon): a 4x master shrunk with care to the
    /// icon's size on screen (pixels per point); a
    /// few milliseconds of upscaling a frame at most, so a full bag opening shows the plain icons for a frame or two
    /// rather than stalling, each turning HD on a following frame.
    fn game_icon(
        &self,
        ctx: &Context,
        key: &str,
        make: impl FnOnce() -> Option<(usize, usize, Vec<u8>)>,
    ) -> Option<egui::TextureId> {
        self.game_icon_in(ctx, key, false, make)
    }

    /// `game_icon`; `crisp`: the status icons' sharper HD pass (hdicon::upscale_crisp).
    fn game_icon_in(
        &self,
        ctx: &Context,
        key: &str,
        crisp: bool,
        make: impl FnOnce() -> Option<(usize, usize, Vec<u8>)>,
    ) -> Option<egui::TextureId> {
        use super::timeless::hdicon;
        let plain = |make: Box<dyn FnOnce() -> Option<(usize, usize, Vec<u8>)> + '_>| {
            self.texture(ctx, key, || {
                let (w, h, rgba) = make()?;
                Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
            })
        };
        if !self.theme.timeless() {
            return plain(Box::new(make));
        }
        let factor = hdicon::factor_for(ctx.pixels_per_point());
        let hd_key = format!("{key} hd{factor:.2}{}", if crisp { " crisp" } else { "" });
        let now = ctx.input(|i| i.time);
        if !self.images.borrow().contains_key(&hd_key) {
            // Timeless XI: the status icons' sharper pass runs off the frame (hdicon::crisp_ready); plain until ready.
            if crisp {
                let mut src = None;
                let made = hdicon::crisp_ready(&hd_key, ctx, factor, || {
                    src = make();
                    src.clone()
                });
                return match made {
                    Some((w, h, out)) => {
                        self.texture(ctx, &hd_key, || Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &out)))
                    }
                    None => plain(Box::new(move || src)),
                };
            }
            let (frame, spent) = self.hd_budget.get();
            let spent = if frame == now { spent } else { 0.0 };
            if spent > HD_BUDGET_MS {
                self.hd_budget.set((now, spent));
                return plain(Box::new(make));
            }
            let t0 = std::time::Instant::now();
            let id = self.texture(ctx, &hd_key, || {
                let (w, h, rgba) = make()?;
                let (w, h, out) = hdicon::upscale_by(w, h, &rgba, factor)?;
                Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &out))
            });
            self.hd_budget.set((now, spent + t0.elapsed().as_secs_f32() * 1000.0));
            return id;
        }
        self.texture(ctx, &hd_key, || None)
    }

    /// A menu sprite from the game's files (a list's spell or ability icon) as an egui texture.
    fn sprite_icon(&self, ctx: &Context, gu: &GameUi, lib: &str, index: usize) -> Option<egui::TextureId> {
        self.game_icon(ctx, &format!("sprite {lib}:{index}"), || {
            let (w, h, rgba) = gu.sprite_rgba(lib, index)?;
            Some((w as usize, h as usize, rgba))
        })
    }

    /// A mod's chat icon (chaticons.rs) as an egui texture.
    pub fn chat_icon(&self, ctx: &Context, k: usize) -> Option<egui::TextureId> {
        self.texture(ctx, &super::chaticons::texture(k), || {
            let (w, h, rgba) = super::chaticons::get(k)?;
            Some(egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba))
        })
    }

    /// A name sprite's caption as text, read once.
    fn caption(&self, gu: &GameUi, lib: &str, index: usize) -> Option<String> {
        self.captions
            .borrow_mut()
            .entry((lib.to_string(), index))
            .or_insert_with(|| gu.sprite_caption(lib, index))
            .clone()
    }

    /// An item's icon from the game's files (32 x 32) as an egui texture.
    fn item_icon(&self, ctx: &Context, info: &super::items::ItemCache, id: u16) -> Option<egui::TextureId> {
        use crate::inventory::ItemInfo;
        self.game_icon(ctx, &format!("item {id}"), || Some((32, 32, info.icon(id)?)))
    }

    /// Ours: no line of the macro that names a spell or ability (/ma, /ja, /pet, /ws) can be used now; one with none
    /// never greys.
    fn macro_off(&self, w: &World, m: &super::macros::Macro) -> bool {
        let mut any = false;
        let mut acts = self.macro_acts.borrow_mut();
        for k in 0..6 {
            let line = crate::dat::font::decode_sjis(m.line(k));
            if line.is_empty() {
                continue;
            }
            let act = match acts.get(&line) {
                Some(a) => *a,
                // Not kept before the name tables load: every line would read as no action.
                None if w.names.is_none() || w.actions.is_none() => continue,
                None => *acts.entry(line.clone()).or_insert_with(|| super::textcmd::line_action(w, &line)),
            };
            let Some((kind, id)) = act else { continue };
            any = true;
            if super::magic::action_ready(w, kind, id) {
                return false;
            }
        }
        any
    }

    /// Timeless XI: whether the close X of panel `id` (shown with `Show::close` Some(true)) was clicked; taken.
    pub(crate) fn took_header_back(&self,id:&str)->bool {
        self.back_target.borrow_mut().take().as_deref()==Some(id)
    }
    pub(super) fn take_closed(&self, id: &str) -> bool {
        self.closed.borrow_mut().remove(id)
    }

    /// Timeless XI: a name in retail's font redrawn in HD (timeless::hdname): its letter cell `cell` points tall, cut
    /// with retail's ellipsis to `max` points. Its texture, its size in points, and the padding before its text (the
    /// letters' top is that far below the image's). None until the game's menus have loaded.
    pub(super) fn hd_name(&self, ctx: &Context, text: &str, cell: f32, max: f32) -> Option<(egui::TextureId, Vec2, f32)> {
        use super::timeless::hdname;
        let ppp = ctx.pixels_per_point();
        let unit = cell / hdname::CELL;
        let u = hdname::units(unit * ppp);
        let max_units = (max / unit).max(0.0);
        let (_, w, h) = hdname::size(text, u, Some(max_units))?;
        // Points a raster pixel: the cell exactly `cell` points tall.
        let k = unit / u;
        let key = format!("hd name {u} {max_units:.1} {text}");
        let tex = self.texture(ctx, &key, || {
            let n = hdname::raster(text, u, Some(max_units))?;
            Some(egui::ColorImage::from_rgba_unmultiplied([n.w as usize, n.h as usize], &n.rgba))
        })?;
        Some((tex, vec2(w as f32 * k, h as f32 * k), hdname::PAD * k))
    }

    /// A status icon and its uv: the pack's (status_map.tsv, ours), else the game's (config 0x99 bit 2: the small set),
    /// made once. Timeless XI: the Timeless interface always shows the game's (retail) icons.
    fn status_icon(&self, ctx: &Context, gu: &GameUi, small: bool, id: u16) -> Option<(egui::TextureId, Rect)> {
        if !self.theme.timeless()
            && let Some(s) = status_art().get(&id).and_then(|name| self.art.sprite(&format!("status/{name}")))
        {
            return Some((s.tex, s.uv));
        }
        // Timeless XI: the Timeless interface upscales the large set whatever the setting (more to scale from).
        let small = small && !self.theme.timeless();
        // Timeless XI: the status icons take the sharper HD pass (owner, 2026-12-09).
        let t = self.game_icon_in(ctx, &format!("status {}:{id}", small as u8), true, || {
            let (w, h, rgba) = gu.status_rgba(small, id)?;
            Some((w as usize, h as usize, rgba))
        });
        t.map(|t| (t, FULL_UV))
    }

    /// A spell's or ability's list icon and its uv: ours for its picture (magic::picture), else the game's sprite.
    fn list_icon(
        &self,
        ctx: &Context,
        gu: &GameUi,
        lib: &str,
        index: usize,
        picture: Option<u16>,
    ) -> Option<(egui::TextureId, Rect)> {
        // Timeless XI: the Timeless interface shows the game's own (classic) icons, upscaled.
        if !self.theme.timeless()
            && let Some(s) = picture.and_then(action_art).and_then(|id| self.art.sprite(id))
        {
            return Some((s.tex, s.uv));
        }
        self.sprite_icon(ctx, gu, lib, index).map(|t| (t, FULL_UV))
    }

    /// A magic or ability list row's icon (ours for spells and abilities, the game's for mounts and emotes).
    fn row_icon(
        &self,
        ctx: &Context,
        gu: &GameUi,
        w: &World,
        kind: super::magic::Kind,
        id: u16,
    ) -> Option<(egui::TextureId, Rect)> {
        // Timeless XI: the Timeless interface shows the painted Timeless View icons where the action has one.
        if self.theme.timeless() {
            use super::timeless::icons;
            let name = match kind {
                super::magic::Kind::Magic => icons::spell(id),
                super::magic::Kind::Ability => {
                    w.actions.as_ref().and_then(|a| a.abilities.get(id as usize)).and_then(|a| icons::ability(a.id))
                }
                _ => None,
            };
            if let Some(t) = name.and_then(|n| self.timeless_icon(ctx, n)) {
                return Some(t);
            }
        }
        let (lib, k) = super::magic::row_icon(w, kind, id)?;
        self.list_icon(ctx, gu, lib, k, super::magic::picture(w, kind, id))
    }

    /// Timeless XI: a painted Timeless View icon (timeless::icons) as a texture, made at about a slot's size on screen.
    pub(super) fn timeless_icon(&self, ctx: &Context, name: &str) -> Option<(egui::TextureId, Rect)> {
        let size = super::timeless::icons::size_for(ctx.pixels_per_point());
        self.texture(ctx, &format!("tlicon {name} {size}"), || {
            let (w, h, rgba) = super::timeless::icons::rgba(name, size)?;
            Some(egui::ColorImage::from_rgba_unmultiplied([w, h], &rgba))
        })
        .map(|t| (t, FULL_UV))
    }
}

/// Timeless XI: the most milliseconds a frame spends upscaling icons (game_icon).
const HD_BUDGET_MS: f32 = 6.0;

/// A whole texture's uv.
const FULL_UV: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));

/// Our art for a spell's or ability's list picture (magic::picture; assets/modern/action_map.tsv, alike pictures
/// sharing one), as a manifest id.
pub fn action_art(picture: u16) -> Option<&'static str> {
    static MAP: std::sync::OnceLock<HashMap<u16, String>> = std::sync::OnceLock::new();
    let map = MAP.get_or_init(|| {
        include_str!("../../../assets/modern/action_map.tsv")
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter_map(|(k, n)| Some((k.parse().ok()?, format!("actions/{n}"))))
            .collect()
    });
    map.get(&picture).map(String::as_str)
}

/// A numbered effect's count (Copy Image, Finishing Move, Aftermath, the Dazes), drawn as text over our art, which
/// leaves it out; none for a retail icon (its count is in the image).
fn status_count(id: u16, ours: bool) -> Option<&'static str> {
    if !ours || !status_art().contains_key(&id) {
        return None;
    }
    Some(match id {
        66 | 270 | 381 => "1",
        271 | 382 | 387 | 392 | 397 | 444 => "2",
        272 | 383 | 388 | 393 | 398 | 445 => "3",
        384 | 389 | 394 | 399 => "4",
        385 | 390 | 395 | 400 => "5",
        588 => "6",
        446 => "4+",
        _ => return None,
    })
}

/// Draws effect `id`'s count, if it has one, on the icon at `r`'s lower right corner: about half the icon's height,
/// at least 9 points. `ours`: the icon drawn is our art (not the Timeless interface's retail icons).
fn draw_status_count(painter: &egui::Painter, r: Rect, id: u16, ours: bool) {
    if let Some(n) = status_count(id, ours) {
        corner_number(painter, r, n, Color32::WHITE);
    }
}

/// A number on an icon's lower right corner (Utsusemi's shadows, a party member's level).
fn corner_number(painter: &egui::Painter, r: Rect, n: &str, colour: Color32) {
    let font = FontId::new((r.height() * 0.54).clamp(9.0, 16.0), FontFamily::Name(STRONG.into()));
    paint::outlined(painter, pos2(r.max.x + 1.0, r.max.y + 2.0), egui::Align2::RIGHT_BOTTOM, n, font, colour);
}

/// Our status icons by status id (assets/modern/status_map.tsv: ids sharing a retail image share ours).
fn status_art() -> &'static HashMap<u16, &'static str> {
    static MAP: std::sync::OnceLock<HashMap<u16, &'static str>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| {
        include_str!("../../../assets/modern/status_map.tsv")
            .lines()
            .filter_map(|l| l.split_once('\t'))
            .filter_map(|(id, n)| Some((id.parse().ok()?, n)))
            .collect()
    })
}

/// Timeless XI: the windows a close X closes as Escape closes them (focus_panel's names and the Timeless windows), the
/// rest of the closable panels being the HUD's (modes::PANELS), which close until UI Modes turns them back on.
const CLOSE_WINDOWS: [&str; 28] = [
    "window",
    "command",
    "command sub",
    "list",
    "cats",
    "check",
    "loot",
    "combat",
    "results",
    "arealist",
    "linklist",
    "blklist",
    "mogdoor",
    "friendlist",
    "msglist",
    "levelsync",
    "chatctrl",
    "uimodes",
    "map0",
    "mapv2",
    "mapv3",
    "maplist",
    "mapscan",
    "scanlist",
    "tl_layout",
    "tl_picker",
    "tl_angler",
    "tl_actions",
];

/// Timeless XI: the close X's room at the right of a panel's title row, in points.
const CLOSE_W: f32 = 22.0;

thread_local! {
    /// Timeless XI: room the panel being drawn keeps for its close X (taken by its first title row), and that row.
    static BACK_ROOM: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static CLOSE_ROOM: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
    static TITLE_ROW: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
}

/// Timeless XI: whether panel `id` has a close X (owner, 2026-12-09: "an X in the top right of every HUD element so
/// players can easily close anything they no longer want open").
fn closable(id: &str) -> bool {
    !KEEP_OPEN.contains(&id) && (modes::PANELS.iter().any(|p| p.0 == id) || CLOSE_WINDOWS.contains(&id))
}

/// Timeless XI: the core HUD keeps no close X (owner, 2026-12-09: "Remove the X from the core UI elements (Chat, party
/// list, and zone/time)"); UI Modes can still hide them.
const KEEP_OPEN: [&str; 5] = ["chat", "party", "alliance1", "alliance2", "where"];

/// Timeless XI: a close X centred on `at` (Pewter Hairline: two engraved hairlines, lit with a faint disc under the
/// pointer); true when clicked.
/// `badge`: on a frame's edge, on a small disc of the window's glass with a hairline ring.
pub(super) fn close_x(ui: &Ui, m: &Modern, at: Pos2, id: &str, badge: bool) -> bool {
    let r = Rect::from_center_size(at, vec2(18.0, 18.0));
    let resp = ui.interact(r, Id::unique(("tl close x", id)), Sense::click());
    let lit = resp.hovered();
    let p = ui.painter();
    if badge {
        p.circle_filled(at, 8.5, m.theme.color("charcoal"));
        p.circle_stroke(at, 8.5, egui::Stroke::new(1.0, m.theme.color("bronze").gamma_multiply(0.9)));
    }
    if lit {
        p.circle_filled(at, 9.5, m.theme.color("gold").gamma_multiply(0.14));
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let c = if lit { m.theme.color("gold") } else { m.theme.color("muted").gamma_multiply(0.8) };
    let d = if badge { 3.2 } else { 4.0 };
    let stroke = egui::Stroke::new(1.4, c);
    p.line_segment([at + vec2(-d, -d), at + vec2(d, d)], stroke);
    p.line_segment([at + vec2(-d, d), at + vec2(d, -d)], stroke);
    let body = if modes::PANELS.iter().any(|p| p.0 == id) { "Reopen from System → UI Modes." }
        else if id.starts_with("mod:timeless-") || matches!(id,"tl_field_journal"|"tl_fullmap"|"getting_started"|"tl_actions") {"Close this menu and its parents."}
        else {""};
    m.tip(ui, r, "Close", body);
    resp.clicked()
}

fn back_arrow(ui:&Ui,m:&Modern,at:Pos2,id:&str,badge:bool)->bool {
    let r=Rect::from_center_size(at,vec2(26.,26.));
    let resp=ui.interact(r,Id::unique(("tl back",id)),Sense::click());
    let p=ui.painter();
    if badge || resp.hovered() {p.circle_filled(at,12.,m.theme.color("charcoal"));}
    let stroke=egui::Stroke::new(1.6,m.theme.color(if resp.hovered() {"focus"} else {"gold"}));
    let tip=at-vec2(7.,0.);
    for end in [vec2(6.,-6.),vec2(6.,6.),vec2(14.,0.)] {p.line_segment([tip,tip+end],stroke);}
    m.tip(ui,r,"Back","Return to the previous menu.");
    resp.clicked()
}

fn title_row(ui: &mut Ui, m: &Modern, t: &Title) {
    title_row_in(ui, m, t, m.theme.color("gold"));
}

/// A title row in another colour (the target's name in its retail name colour).
///
/// Ours: the note keeps to the room the title leaves (a long target name over "Commands" ran under the title). A name
/// note breaks in two as retail's target window breaks a name (FUN_101c9fa0, see `name_lines`), and the row grows to
/// hold both lines; another note is cut. A title too long for the row leaves the note at least 40% of it.
fn title_row_in(ui: &mut Ui, m: &Modern, t: &Title, colour: egui::Color32) {
    const GAP: f32 = 12.0;
    // Timeless XI: a panel's first title row leaves room at its right for the panel's close X (close_x).
    let reserved = CLOSE_ROOM.replace(0.0);
    let inset = if BACK_ROOM.replace(false) {32.} else {0.};
    let width = ui.available_width() - reserved - inset;
    let icon = t.icon.and_then(|i| m.art.sprite(i));
    let lead = if icon.is_some() { 34.0 } else { 0.0 };
    // Timeless XI: Timeless View's titles are letter-spaced capitals in its serif (Pewter Hairline).
    let tl = timeless_now();
    let font = if tl {
        FontId::new(m.theme.title * 0.8, menu_family())
    } else {
        FontId::new(m.theme.title, FontFamily::Name(STRONG.into()))
    };
    let caps = if tl { t.text.to_uppercase() } else { t.text.to_string() };
    let small = FontId::proportional(m.theme.small);
    let muted = m.theme.color("muted");
    let painter = ui.painter().clone();
    let measure = |s: &str| painter.layout_no_wrap(s.to_string(), small.clone(), muted).size().x;
    // Beside a note, a title too long for its room loses the capitals' spacing, then the capitals, before it is cut.
    let spaced = |text: &str, w: f32, sp: f32| {
        let mut job = egui::text::LayoutJob::default();
        let format =
            egui::TextFormat { font_id: font.clone(), color: colour, extra_letter_spacing: sp, ..Default::default() };
        job.append(text, 0.0, format);
        job.wrap = egui::text::TextWrapping {
            max_width: w,
            max_rows: 1,
            break_anywhere: true,
            overflow_character: Some('\u{2026}'),
        };
        painter.layout_job(job)
    };
    let note_w = t.note.map(measure).unwrap_or(0.0);
    let title_room =
        (if t.note.is_some() { width - lead - GAP - note_w.min(0.4 * width) } else { width - lead }).max(0.0);
    let (full, title) = if tl {
        let (text, sp) = [(caps.as_str(), 2.4), (caps.as_str(), 1.2), (caps.as_str(), 0.0)]
            .into_iter()
            .find(|&(c, sp)| spaced(c, f32::INFINITY, sp).size().x <= title_room)
            .unwrap_or((t.text, 0.0));
        (spaced(text, f32::INFINITY, sp).size().x, spaced(text, title_room, sp))
    } else {
        let full = painter.layout_no_wrap(caps.clone(), font.clone(), colour).size().x;
        (full, one_line(&painter, &caps, font.clone(), colour, title_room))
    };
    let room = (width - lead - full.min(title_room) - GAP).max(0.0);
    let lines = match t.note {
        Some(n) if t.name => {
            let mut cache = m.name_split.borrow_mut();
            match &*cache {
                Some((s, r, l)) if s == n && *r == room.to_bits() => l.clone(),
                _ => {
                    let l = name_lines(n, room, &measure);
                    *cache = Some((n.to_string(), room.to_bits(), l.clone()));
                    l
                }
            }
        }
        Some(n) => vec![n.to_string()],
        None => Vec::new(),
    };
    let line_h = painter.layout_no_wrap("Ag".into(), small.clone(), muted).size().y;
    let h = 28.0f32.max(lines.len() as f32 * line_h + 2.0);
    let (mut r, _) = ui.allocate_exact_size(vec2(width+inset, h), egui::Sense::hover());
    r.min.x += inset;
    if reserved > 0.0 {
        TITLE_ROW.set(Some(r));
    }
    if let Some(s) = icon {
        painter.add(paint::image(&s, pos2(r.min.x, r.center().y - 13.0), 26.0, egui::Color32::WHITE));
    }
    painter.galley(pos2(r.min.x + lead, r.center().y - title.size().y / 2.0), title, colour);
    let top = r.center().y - lines.len() as f32 * line_h / 2.0;
    for (k, l) in lines.iter().enumerate() {
        let g = one_line(&painter, l, small.clone(), muted, room);
        painter.galley(pos2(r.max.x - g.size().x, top + k as f32 * line_h), g, muted);
    }
}

/// A name in at most two lines of `room`, as retail's target window breaks one (FUN_101c9fa0): one line when it fits
/// and has no ':'; else broken after the first ':' before the fit, else after the last ' ', '-', '@', ''' or ':' from
/// the fit down to a quarter of it, else at the fit; when what is left still does not fit, cut at the fit, and the
/// rest ends in an ellipsis (`one_line` when drawn). Ours: measured in chars by `measure`, not fontshp bytes, and the
/// search starts at the fit, not retail's fit + 1 (which can leave the first line one char over).
fn name_lines(s: &str, room: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let c: Vec<char> = s.chars().collect();
    let text = |a: usize, b: usize| c[a..b].iter().collect::<String>();
    let fit = (0..=c.len()).take_while(|&n| measure(&text(0, n)) <= room).last().unwrap_or(0);
    let colon = c.iter().position(|&ch| ch == ':');
    if fit >= c.len() && colon.is_none() {
        return vec![s.to_string()];
    }
    let brk = |ch: char| matches!(ch, ' ' | '-' | '@' | '\'' | ':');
    let cut = match colon {
        Some(i) if i < fit && i + 1 != fit => i + 1,
        _ => (fit / 4..=fit.min(c.len().saturating_sub(1))).rev().find(|&i| brk(c[i])).map_or(fit, |i| i + 1),
    };
    let cut = cut.clamp(1, c.len().max(1));
    let cut = if measure(text(cut, c.len()).trim_start()) <= room { cut } else { fit.max(1).min(c.len()) };
    let first = text(0, cut).trim_end().to_string();
    let rest = text(cut, c.len()).trim_start().to_string();
    if rest.is_empty() { vec![first] } else { vec![first, rest] }
}

/// `text` on one line of at most `width`, cut with an ellipsis.
pub(super) fn one_line(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    colour: egui::Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_string(), font, colour);
    job.wrap = egui::text::TextWrapping {
        max_width: width,
        max_rows: 1,
        break_anywhere: true,
        overflow_character: Some('\u{2026}'),
    };
    painter.layout_job(job)
}

#[cfg(test)]
mod layout_tests {
    use super::{display_key, layout_of, name_lines};

    #[test]
    fn long_names_break_like_the_target_window() {
        // 10 px a char.
        let w = |s: &str| 10.0 * s.chars().count() as f32;
        assert_eq!(name_lines("Goblin", 100.0, &w), vec!["Goblin"]);
        assert_eq!(name_lines("Ophiotaurus of the Western", 120.0, &w), vec!["Ophiotaurus", "of the Western"]);
        assert_eq!(name_lines("Qu'Bia: Arena", 200.0, &w), vec!["Qu'Bia:", "Arena"]);
        assert_eq!(name_lines("Abcdefghijklmnopqrstuvwxyz", 100.0, &w), vec!["Abcdefghij", "klmnopqrstuvwxyz"]);
    }

    #[test]
    fn display_layouts_belong_to_their_character() {
        let k = display_key("Naji", [2560, 1440], 60);
        assert_eq!(k, "Naji @2560x1440 60%");
        assert!(layout_of(&k, "Naji") && layout_of("Naji", "Naji"));
        assert!(!layout_of(&k, "Naj") && !layout_of("Najim @1920x1080 60%", "Naji"));
    }

    /// Every icon the picture map names is in an atlas, its SVG in the pack.
    #[test]
    fn action_art_is_packed() {
        let svg = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/modern/svg");
        for l in include_str!("../../../assets/modern/action_map.tsv").lines() {
            let (k, _) = l.split_once('\t').unwrap();
            let id = super::action_art(k.parse().unwrap()).unwrap();
            assert!(super::sprite_pixels(id).is_some_and(|(w, h, _)| (w, h) == (128, 128)), "{id}");
            assert!(svg.join(format!("{id}.svg")).exists(), "{id}");
        }
    }
}

#[cfg(test)]
mod panel_tests {
    use super::*;
    use crate::client::egui_pass;

    /// A docked panel whose contents grow or shrink keeps its bottom on the panel it sits on the same frame (the item
    /// info moving between a long and a short item stood a frame too high or too low).
    #[test]
    fn docked_panel_keeps_its_bottom_as_it_resizes() {
        let ctx = egui::Context::default();
        let side = Some(16384);
        egui_pass(&ctx, egui::RawInput { max_texture_side: side, ..Default::default() }, |_| {});
        let m = Modern::new(&ctx);
        let mut layout = Layout::new();
        let mut bottoms = Vec::new();
        for (f, n) in [12usize, 12, 12, 2, 2, 12, 12, 1, 7].into_iter().enumerate() {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))),
                time: Some(f as f64 * 0.1),
                max_texture_side: side,
                ..Default::default()
            };
            let mut info = None;
            egui_pass(&ctx, raw, |ui| {
                let ctx = ui.ctx();
                let (mut changed, mut chat_font) = (false, 14.0);
                let mut p = Panels {
                    m: &m,
                    ctx,
                    gu: None,
                    layout: &mut layout,
                    vis: Default::default(),
                    changed: &mut changed,
                    chat_font: &mut chat_font,
                    battle_in_all: &mut true,
                    condense: &mut true,
                    chat_profiles: &mut Default::default(),
            chat_hidden: &mut Vec::new(),
                    folded: &mut Default::default(),
                    scan_kinds: &mut 7,
                    this: Default::default(),
                    rooms: Default::default(),
                    retail: Default::default(),
                    focus: None,
                    hidden: Vec::new(),
                    placed: Default::default(),
                    opacity: Default::default(),
                };
                let combat = p.panel("combat", None, 200.0, |ui| {
                    ui.label("Attack");
                });
                info = p
                    .panel("iteminfo", None, 420.0, |ui| {
                        for k in 0..n {
                            ui.label(format!("line {k}"));
                        }
                    })
                    .zip(combat);
                *m.rects.borrow_mut() = std::mem::take(&mut p.this);
            });
            // Frame 0 has egui's default screen.
            if f > 0 {
                let (r, under) = info.unwrap();
                bottoms.push((r.max.y, under.min.y));
            }
        }
        let gap = default_place("iteminfo").dock.unwrap().gap;
        for (bottom, under) in bottoms {
            assert!((bottom - (under - gap)).abs() < 0.5, "bottom {bottom} on {under}");
        }
    }
    /// A mod's place (ui.native.place): the panel at its top left (window pixels; negative from the right edge),
    /// scaled about it, and back where it was once released.
    #[test]
    fn mod_placed_panel_moves_and_scales() {
        let ctx = egui::Context::default();
        let side = Some(16384);
        egui_pass(&ctx, egui::RawInput { max_texture_side: side, ..Default::default() }, |_| {});
        let m = Modern::new(&ctx);
        let mut layout = Layout::new();
        let place =
            |x, scale| super::super::lua::Placed { x: Some(x), y: Some(100.0), scale, alpha: 1.0, origin: (0.0, 0.0) };
        let mut seen = Vec::new();
        // Frame 0 has egui's default screen.
        let corner = super::super::lua::Placed { origin: (1.0, 1.0), ..place(200.0, 2.0) };
        for (f, placed) in [
            None,
            None,
            Some(place(200.0, 1.0)),
            Some(place(200.0, 2.0)),
            Some(place(200.0, 2.0)),
            Some(place(-400.0, 1.0)),
            None,
            Some(corner),
            Some(corner),
        ]
        .into_iter()
        .enumerate()
        {
            let raw = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1280.0, 720.0))),
                time: Some(f as f64 * 0.1),
                max_texture_side: side,
                ..Default::default()
            };
            egui_pass(&ctx, raw, |ui| {
                let ctx = ui.ctx();
                let (mut changed, mut chat_font) = (false, 14.0);
                let placed = placed.map(|p| HashMap::from([("focus".to_string(), p)])).unwrap_or_default();
                let mut p = Panels {
                    m: &m,
                    ctx,
                    gu: None,
                    layout: &mut layout,
                    vis: Default::default(),
                    changed: &mut changed,
                    chat_font: &mut chat_font,
                    battle_in_all: &mut true,
                    condense: &mut true,
                    chat_profiles: &mut Default::default(),
            chat_hidden: &mut Vec::new(),
                    folded: &mut Default::default(),
                    scan_kinds: &mut 7,
                    this: Default::default(),
                    rooms: Default::default(),
                    retail: Default::default(),
                    focus: None,
                    hidden: Vec::new(),
                    placed,
                    opacity: Default::default(),
                };
                seen.push(p.panel("focus", None, 200.0, |ui| {
                    ui.label("Focus");
                }));
                *m.rects.borrow_mut() = std::mem::take(&mut p.this);
            });
        }
        let r: Vec<Rect> = seen.into_iter().skip(1).map(Option::unwrap).collect();
        let ppp = ctx.pixels_per_point();
        assert!((r[1].min - pos2(200.0 / ppp, 100.0 / ppp)).length() < 0.5, "{:?}", r[1]);
        // Twice the size from the same top left.
        assert!(
            (r[3].min - r[1].min).length() < 0.5 && (r[3].width() - 2.0 * r[1].width()).abs() < 1.0,
            "{:?} {:?}",
            r[1],
            r[3]
        );
        assert!((r[4].min.x - (1280.0 - 400.0 / ppp)).abs() < 0.5, "{:?}", r[4]);
        // Released: its place again, at its size.
        assert!(
            (r[5].min - r[0].min).length() < 0.5 && (r[5].width() - r[0].width()).abs() < 0.5,
            "{:?} {:?}",
            r[0],
            r[5]
        );
        // Scaled about its bottom right: that corner stays.
        assert!(
            (r[7].max - r[1].max).length() < 0.5 && (r[7].width() - 2.0 * r[1].width()).abs() < 1.0,
            "{:?} {:?}",
            r[1],
            r[7]
        );
    }

    /// Mods' sprites keep the pack's logical size, with their pixels; frames take their colours; released, the
    /// pack's again.
    #[test]
    fn skin_replaces_and_gives_back() {
        let ctx = egui::Context::default();
        egui_pass(&ctx, egui::RawInput { max_texture_side: Some(16384), ..Default::default() }, |_| {});
        let m = Modern::new(&ctx);
        let base = m.art.sprite("gauges/hp_full").unwrap();
        let img = std::sync::Arc::new((64u32, 8u32, vec![255u8; 64 * 8 * 4]));
        let red = egui::Color32::from_rgb(200, 0, 0);
        m.art.set_skin(
            &ctx,
            &[("gauges/hp_full".into(), ("test hp".into(), img))],
            &[("window_normal".into(), None, Some(red), None)],
        );
        let s = m.art.sprite("gauges/hp_full").unwrap();
        assert_ne!(s.tex, base.tex);
        assert_eq!((s.size, s.margins), (base.size, base.margins));
        assert_eq!(s.px, 64.0 / base.size.x);
        assert_eq!(m.art.frame("window_normal").unwrap().gradient[0], red);
        m.art.set_skin(&ctx, &[], &[]);
        assert_eq!(m.art.sprite("gauges/hp_full").unwrap().tex, base.tex);
        m.theme.set_skin(HashMap::from([("gold".to_string(), red)]));
        assert_eq!(m.theme.color("gold"), red);
    }
}

#[cfg(test)]
mod slant_tests {
    use super::*;

    #[test]
    fn slanted_names_sample_the_atlas_and_lean_four_degrees() {
        let ctx = Context::default();
        let mut found = Vec::new();
        let out = ctx.run_ui(Default::default(), |ui| {
            let ctx = ui.ctx().clone();
            let p = ctx.layer_painter(LayerId::new(Order::Foreground, Id::unique("slant test")));
            let g = p.layout_no_wrap("River Crab".into(), FontId::proportional(20.0), Color32::WHITE);
            slanted(&p, pos2(10.0, 10.0), &g, Color32::WHITE);
        });
        for cs in out.shapes {
            if let Shape::Mesh(m) = cs.shape {
                found.push(m);
            }
        }
        // A shadow mesh and the text's.
        assert_eq!(found.len(), 2);
        let m = &found[1];
        assert!(!m.vertices.is_empty());
        assert!(m.vertices.iter().all(|v| (0.0..=1.0).contains(&v.uv.x) && (0.0..=1.0).contains(&v.uv.y)));
        // Each glyph quad: its top two corners right of its bottom two by about tan(4 deg) x the glyph's height.
        for q in m.vertices.chunks(4) {
            let (top, bottom) = (&q[0], &q[2]);
            let h = bottom.pos.y - top.pos.y;
            let lean = top.pos.x - bottom.pos.x;
            assert!(h > 0.0 && (lean - h * SLANT).abs() < 0.01, "h {h} lean {lean}");
        }
    }
}

/// Ours (FFXI_FILM=plates): the interface is hidden but for the minimap (set by client/mod.rs each frame).
pub static MINIMAP_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// Layer zoom normally stretches existing glyph bitmaps. Rasterize at display
// size while the font atlas can still receive this frame's texture updates.
fn zoom_text(ctx: &egui::Context, layer: egui::LayerId, scale: f32) {
    use egui::{Shape, layers::ShapeIdx};
    let mut texts = ctx.graphics(|g| {
        let mut texts = Vec::new();
        if let Some(list) = g.get(layer) {
            for (index, item) in list.all_entries().enumerate() {
                if let Shape::Text(t) = &item.shape {
                    texts.push((ShapeIdx(index), t.clone()));
                }
            }
        }
        texts
    });
    ctx.fonts_mut(|fonts| {
        for (_, t) in &mut texts {
            let mut job = (*t.galley.job).clone();
            job.wrap.max_width *= scale;
            job.first_row_min_height *= scale;
            for section in &mut job.sections {
                section.leading_space *= scale;
                let f = &mut section.format;
                f.font_id.size *= scale;
                f.extra_letter_spacing *= scale;
                f.line_height = f.line_height.map(|h| h * scale);
                f.underline.width *= scale;
                f.strikethrough.width *= scale;
                f.expand_bg *= scale;
            }
            let g = fonts.layout_job(job);
            let before = t.galley.size();
            let after = g.size();
            if g.rows.len() != t.galley.rows.len() || g.elided != t.galley.elided { continue; }
            t.galley = g;
            let pos = t.pos;
            let underline = t.underline;
            t.transform(egui::emath::TSTransform::from_scaling(scale.recip()));
            t.pos = pos;
            t.underline = underline;
            // Keep the original bounds even with different pixel hinting.
            if after.x > 0.0 && after.y > 0.0 {
                let fit = (before * scale / after).min_elem().min(1.0);
                if fit > 0.0 && fit < 1.0 {
                    t.transform(egui::emath::TSTransform::from_scaling(fit));
                    t.pos = pos;
                    t.underline = underline;
                }
            }
        }
    });
    ctx.graphics_mut(|g| {
        if let Some(list) = g.get_mut(layer) {
            for (idx, t) in texts {
                list.mutate_shape(idx, |item| item.shape = Shape::Text(t));
            }
        }
    });
}
