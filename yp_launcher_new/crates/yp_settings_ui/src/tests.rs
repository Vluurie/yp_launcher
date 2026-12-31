use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui::{
    Entity, Modifiers, TestAppContext, VisualTestContext, div, point, prelude::*, px, size,
};
use serde_json::{Value as Json, json};
use yp_config::Setting;
use yp_config::cli::NamsCli;
use yp_state::inspector::ArchivePaths;
use yp_state::prelude::*;
use yp_state::{CliFactory, NoticeSeverity, OverlayId, OverlayRequest, Registry, Stores};
use yp_ui::{ActiveStrings, Root, WindowExt};

use crate::fields::{Control, FieldRow, Marker};
use crate::inspector::model::{InspectorModel, ViewMode, mesh_groups};
use crate::nams::CheatTableNotice;
use crate::testing::Sandbox;
use crate::textures::model::{InstallOutcome, TexturesEvent, TexturesModel, pack_rel_path};
use crate::{InspectorPage, LodModTab, NaiomTab, NamsTab, TexturesTab, YorhaProtocolTab};

const SETTLE: Duration = Duration::from_millis(50);
const JUMP_ID: &str = "naiom.bindings.standard_jump";
const FIRE_ID: &str = "naiom.bindings.standard_fire";
const FORWARD_ID: &str = "naiom.bindings.standard_move_forward";
const CURSOR_ID: &str = "naiom.misc_custom_cursor_menu";
const DEBUG_KEY_ID: &str = "naiom.misc_open_debug_menu";
const PLUGIN_LOADING_ID: &str = "nams.disable_plugin_loading";
const OVERLAY_KEY_ID: &str = "plugins.yorha_protocol.keybinds.main.yorha_protocol";
const LODMOD_ENABLED_ID: &str = "lodmod.enabled";
const LOAD_ORDER_ID: &str = "texture_injection.load_order";

fn boot(sandbox: &Sandbox, cx: &mut TestAppContext) -> Stores {
    let env = sandbox.env.clone();
    let cli = sandbox.cli.clone();
    let stores = cx.update(|cx| {
        yp_ui::init_for_tests(cx);
        yp_state::init_with(env, cx);
        let factory: CliFactory = Arc::new(move |_| cli.clone() as Arc<dyn NamsCli>);
        let config = cx.stores().config.clone();
        config.update(cx, |config, cx| config.set_cli_factory(factory, cx));
        crate::init(cx);
        crate::set_cards_expanded(true, cx);
        cx.stores().clone()
    });
    let dir = sandbox.game.root().to_path_buf();
    stores
        .session
        .update(cx, |session, cx| session.set_directory(dir, cx));
    cx.run_until_parked();
    stores
}

fn settle(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
}

fn written(sandbox: &Sandbox, cx: &mut VisualTestContext, id: &str) -> Option<Json> {
    cx.executor().advance_clock(SETTLE * 4);
    cx.run_until_parked();
    sandbox.cli.value(id)
}

struct FieldHarness {
    settings: Vec<Setting>,
    seen: Rc<RefCell<Vec<(String, Json)>>>,
}

impl Render for FieldHarness {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.settings.iter().map(|setting| {
            let id = setting.id.clone();
            let selector = format!("field-{id}");
            let seen = self.seen.clone();
            div()
                .w_full()
                .debug_selector(move || selector.clone())
                .child(
                    FieldRow::new("test", setting, setting.default.clone())
                        .marker(Marker::Always)
                        .on_change(move |value, _, _| seen.borrow_mut().push((id.clone(), value))),
                )
        });
        div()
            .id("field-harness")
            .size_full()
            .overflow_y_scroll()
            .child(v_flex().w_full().children(rows))
    }
}

use gpui::{Context, IntoElement, Render, Window};
use yp_ui::v_flex;

#[gpui::test]
fn every_schema_setting_renders_and_switches_report_changes(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let settings = stores.config.read_with(cx, |store, _| store.schema().settings.clone());
    assert!(!settings.is_empty());
    let seen = Rc::new(RefCell::new(Vec::new()));
    let harness_seen = seen.clone();
    let (_, cx) = cx.add_window_view(|_, _| FieldHarness {
        settings,
        seen: harness_seen,
    });
    cx.simulate_resize(size(px(900.), px(40000.)));
    settle(cx);
    let bounds = cx
        .debug_bounds("field-nams.disable_plugin_loading")
        .expect("the switch row is laid out");
    cx.simulate_click(
        point(bounds.origin.x + px(40.), bounds.origin.y + px(16.)),
        Modifiers::none(),
    );
    settle(cx);
    assert_eq!(
        seen.borrow().as_slice(),
        &[(PLUGIN_LOADING_ID.to_owned(), json!(true))]
    );
    for selector in [
        "field-lodmod.shadow_blur_scale",
        "field-lodmod.high_grids.room_rings",
        "field-nams.graphics_backend",
        "field-texture_injection.load_order",
    ] {
        let bounds = cx.debug_bounds(selector);
        assert!(bounds.is_some_and(|bounds| bounds.size.height > px(0.)), "{selector}");
    }
}

#[gpui::test]
fn init_registers_tabs_overlay_and_flows(cx: &mut TestAppContext) {

    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    cx.update(|cx| {
        let registry = cx.registry();
        for tab in [
            TabId::Nams,
            TabId::YorhaProtocol,
            TabId::LodMod,
            TabId::Naiom,
            TabId::Textures,
        ] {
            assert!(registry.tabs.contains(tab), "{tab:?}");
        }
        assert!(registry.overlays.contains(OverlayId::Inspector));
        assert!(registry.flows.texture_pack_install().is_some());
        assert!(registry.flows.model_preview().is_some());
    });
}

#[gpui::test]
fn every_tab_draws_expanded_at_wide_and_compact_sizes(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    sandbox.add_texture_pack("Pack A", &["a.dds"]);
    let stores = boot(&sandbox, cx);
    stores.config.update(cx, |store, cx| {
        store.set_now(LODMOD_ENABLED_ID, json!(true), cx);
    });
    for tab in [
        TabId::Nams,
        TabId::YorhaProtocol,
        TabId::LodMod,
        TabId::Naiom,
        TabId::Textures,
    ] {
        let (_, cx) = cx.add_window_view(|window, cx| {
            let view = Registry::build_tab(tab, window, cx).expect("registered");
            Root::new(view, window, cx)
        });
        settle(cx);
        cx.simulate_resize(size(px(764.), px(552.)));
        settle(cx);
        cx.simulate_resize(size(px(1284.), px(742.)));
        settle(cx);
    }
}

#[gpui::test]
fn nams_switches_write_through_nams_and_the_cheat_table_converts(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NamsTab::new);
    settle(cx);
    stores.config.update(cx, |store, cx| store.set(PLUGIN_LOADING_ID, json!(true), cx));
    assert!(stores.config.read_with(cx, |store, _| store.bool(PLUGIN_LOADING_ID)));
    assert_eq!(written(&sandbox, cx, PLUGIN_LOADING_ID), Some(json!(true)));
    assert!(!stores.config.read_with(cx, |store, _| store.has_pending_writes()));

    let table = sandbox.root.path().join("table.CT");
    std::fs::write(
        &table,
        "<CheatTable><Address>NieRAutomata.exe+10</Address></CheatTable>",
    )
    .unwrap();
    tab.update(cx, |tab, cx| tab.convert_cheat_table(table, cx));
    settle(cx);
    tab.read_with(cx, |tab, _| {
        assert_eq!(
            tab.cheat_table_notice(),
            Some(&CheatTableNotice::Converted("table-NAMS.CT".into()))
        );
    });
}

#[gpui::test]
fn yorha_keybinds_are_written_as_plugin_settings(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(YorhaProtocolTab::new);
    settle(cx);
    tab.update(cx, |tab, cx| tab.set_keybind(OVERLAY_KEY_ID, "Shift+K", cx));
    assert_eq!(written(&sandbox, cx, OVERLAY_KEY_ID), Some(json!("Shift+K")));
    assert_eq!(
        stores.config.read_with(cx, |store, _| store.text(OVERLAY_KEY_ID)),
        "Shift+K"
    );
}

#[gpui::test]
fn cheats_are_locked_while_first_playthrough_mode_is_on(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let cheat = "plugins.yorha_protocol.cheatsConfig.infiniteHealth";
    let locked = |stores: &Stores, cx: &mut TestAppContext| {
        stores.config.read_with(cx, |store, _| {
            let setting = store.setting(cheat).cloned().expect("cheat setting");
            crate::extras::lock(&setting, store).is_some()
        })
    };
    assert!(locked(&stores, cx));
    stores.config.update(cx, |store, cx| {
        store.set_now("plugins.yorha_protocol.firstPlaythrough", json!(false), cx)
    });
    cx.run_until_parked();
    assert!(!locked(&stores, cx));
}

#[gpui::test]
fn fixed_values_are_dropdowns_with_translated_labels(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let options = |id: &str, cx: &mut TestAppContext| {
        cx.update(|cx| {
            let config = cx.stores().config.clone();
            let setting = config.read(cx).setting(id).cloned().expect("setting");
            match crate::schema_page::field("test", &setting, &config, Marker::None, cx).control() {
                Control::Select { options } => options,
                other => panic!("{id} is not a dropdown: {other:?}"),
            }
        })
    };
    let (auto, quality, vanilla) = cx.update(|cx| {
        let strings = cx.t();
        (
            strings.texture_auto_recommended(),
            strings.lod_multiplier_option_quality(),
            strings.lod_multiplier_option_vanilla(),
        )
    });
    let vram = options("texture_injection.vram_budget_mb", cx);
    assert_eq!(vram.len(), 8);
    assert_eq!(vram[0], (json!(0), auto.into()));
    assert_eq!(vram[1], (json!(1024), "1024".into()));
    let lod = options("lodmod.lod_multiplier", cx);
    assert_eq!(lod[0].1.as_ref(), quality);
    assert_eq!(lod[1].1.as_ref(), vanilla);
    let shadows = options("lodmod.shadow_resolution", cx);
    assert_eq!(shadows.len(), 5);
    let backend = options("nams.graphics_backend", cx);
    assert_eq!(backend[0], (json!("d3d11"), "Direct3D 11".into()));
    assert_eq!(backend[1], (json!("d3d12"), "Direct3D 12".into()));
}

#[gpui::test]
fn the_graphics_api_dropdown_shows_and_clears_the_in_game_switch(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let backend = "nams.graphics_backend";
    let switch = "lodmod.d3d12_backend";
    stores.config.update(cx, |store, cx| store.set_now(switch, json!(true), cx));
    cx.run_until_parked();
    let shown_backend = stores
        .config
        .read_with(cx, |store, _| crate::extras::shown_value(backend, store));
    assert_eq!(shown_backend, json!("d3d12"));
    let (_, cx) = cx.add_window_view(LodModTab::new);
    settle(cx);
    let sink = cx.update(|_, cx| crate::schema_page::sink(&cx.stores().config.clone(), backend));
    cx.update(|window, cx| sink(json!("d3d11"), window, cx));
    assert_eq!(written(&sandbox, cx, switch), Some(Json::Null));
    assert_eq!(written(&sandbox, cx, backend), Some(json!("d3d11")));
    let shown_backend = stores
        .config
        .read_with(cx, |store, _| crate::extras::shown_value(backend, store));
    assert_eq!(shown_backend, json!("d3d11"));
}

#[gpui::test]
fn the_nams_page_takes_only_dll_files_and_can_go_back_to_nams_exe(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NamsTab::new);
    settle(cx);
    let picked = |stores: &Stores, cx: &mut VisualTestContext| {
        stores
            .launch_options
            .read_with(cx, |options, _| options.nams_dll().map(std::path::Path::to_path_buf))
    };
    let other = sandbox.game.root().join("nams.dll");
    std::fs::write(&other, b"MZ some other dll").unwrap();
    tab.update(cx, |tab, cx| tab.use_nams_dll(other.clone(), cx));
    assert!(tab.read_with(cx, |tab, _| tab.dll_rejected()));
    assert_eq!(picked(&stores, cx), None);

    let dll = sandbox.game.root().join("renamed.dll");
    std::fs::write(&dll, [b"MZ exports ".as_slice(), yp_core::consts::NAMS_DLL_IDENTITY].concat()).unwrap();
    tab.update(cx, |tab, cx| tab.use_nams_dll(dll.clone(), cx));
    settle(cx);
    assert!(!tab.read_with(cx, |tab, _| tab.dll_rejected()));
    assert_eq!(picked(&stores, cx), Some(dll));

    tab.update(cx, |tab, cx| tab.stop_using_nams_dll(cx));
    settle(cx);
    assert_eq!(picked(&stores, cx), None);
}

#[gpui::test]
fn turning_lodmod_off_keeps_the_frame_rate_settings(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let shown = |id: &str, stores: &Stores, cx: &mut TestAppContext| {
        stores.config.read_with(cx, |store, _| {
            let setting = store.setting(id).cloned().expect("lodmod setting");
            crate::extras::is_shown(&setting, store)
        })
    };
    let uncap = "lodmod.fps_uncap_in_gameplay";
    let lod = "lodmod.lod_multiplier";
    assert!(shown(uncap, &stores, cx));
    assert!(!shown(lod, &stores, cx));
    stores.config.update(cx, |store, cx| store.set_now(LODMOD_ENABLED_ID, json!(true), cx));
    cx.run_until_parked();
    assert!(shown(uncap, &stores, cx));
    assert!(shown(lod, &stores, cx));
}

#[gpui::test]
fn direct3d_12_settings_follow_the_backend_not_lodmod(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let shown = |id: &str, stores: &Stores, cx: &mut TestAppContext| {
        stores.config.read_with(cx, |store, _| {
            let setting = store.setting(id).cloned().expect("d3d12 setting");
            crate::extras::is_shown(&setting, store)
        })
    };
    let switch = "lodmod.d3d12_backend";
    let rtao = "lodmod.d3d12.ambient_occlusion";
    let radius = "lodmod.d3d12.ao_radius";
    let upscaler = "lodmod.d3d12.upscaler";
    assert!(!shown(switch, &stores, cx), "the dropdown stands for the in-game switch");
    assert!(!shown(rtao, &stores, cx));
    assert!(!shown("lodmod.d3d12.sun_shadows", &stores, cx));
    assert!(shown(upscaler, &stores, cx), "upscaler works on D3D11 too");
    assert!(shown("lodmod.d3d12.dx11_upscaler", &stores, cx));
    assert!(!shown("lodmod.d3d12.upscale_quality", &stores, cx));
    assert!(!shown("lodmod.d3d12.dlss_preset", &stores, cx));
    assert!(!shown("lodmod.d3d12.fsr_sharpness", &stores, cx));
    stores.config.update(cx, |store, cx| store.set_now(upscaler, json!("dlss"), cx));
    cx.run_until_parked();
    assert!(shown("lodmod.d3d12.upscale_quality", &stores, cx));
    assert!(shown("lodmod.d3d12.dlss_preset", &stores, cx));
    assert!(!shown("lodmod.d3d12.fsr_sharpness", &stores, cx));
    stores.config.update(cx, |store, cx| store.set_now(upscaler, json!("fsr"), cx));
    cx.run_until_parked();
    assert!(shown("lodmod.d3d12.upscale_quality", &stores, cx));
    assert!(!shown("lodmod.d3d12.dlss_preset", &stores, cx));
    assert!(shown("lodmod.d3d12.fsr_sharpness", &stores, cx));
    stores.config.update(cx, |store, cx| store.set_now("nams.graphics_backend", json!("d3d12"), cx));
    cx.run_until_parked();
    assert!(shown(rtao, &stores, cx), "LodMod is off, D3D12 is on");
    assert!(!shown(radius, &stores, cx), "tuning waits for RTAO");
    assert!(shown("lodmod.d3d12.sun_shadows", &stores, cx));
    assert!(shown("lodmod.d3d12.cull_casters", &stores, cx));
    assert!(!shown("lodmod.d3d12.dx11_upscaler", &stores, cx), "DX11 toggle hides on D3D12");
    stores.config.update(cx, |store, cx| store.set_now(rtao, json!(true), cx));
    cx.run_until_parked();
    assert!(shown(radius, &stores, cx));
    stores.config.update(cx, |store, cx| store.set_now(switch, json!(false), cx));
    cx.run_until_parked();
    assert!(!shown(rtao, &stores, cx), "the lodmod.toml switch wins over nams.toml");
    stores.config.update(cx, |store, cx| store.set_now(switch, json!(true), cx));
    stores.config.update(cx, |store, cx| store.set_now("nams.graphics_backend", json!("d3d11"), cx));
    cx.run_until_parked();
    assert!(shown(rtao, &stores, cx));
}

#[gpui::test]
fn lodmod_index_sizes_to_its_contents_and_search_opens_a_single_setting(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    stores.config.update(cx, |store, cx| store.set_now(LODMOD_ENABLED_ID, json!(true), cx));
    for theme in [yp_ui::ThemeId::Dark, yp_ui::ThemeId::NierNew] {
        cx.update(|cx| yp_ui::theme::set_theme(theme, cx));
        let (tab, window) = cx.add_window_view(LodModTab::new);
        window.simulate_resize(size(px(1920.), px(1080.)));
        settle(window);
        let index = tab.read_with(window, |tab, _| tab.scroll_handle().clone());
        assert_eq!(index.max_offset().y, px(0.), "{theme:?}");
        let category = window.debug_bounds("lod-category-graphics/shadows").expect("shadow settings");
        assert!(category.size.width <= px(380.));
        window.simulate_click(category.center(), Modifiers::none());
        settle(window);
        assert!(window.debug_bounds("lod-section-title").is_some());
        assert!(window.debug_bounds("lod-page-content").unwrap().size.width <= px(800.));
        window.simulate_keystrokes("escape");
        window.simulate_resize(size(px(600.), px(420.)));
        settle(window);
        let body = window.debug_bounds("lod-page-content").expect("compact category index");
        assert!(index.max_offset().y <= (body.size.height - index.bounds().size.height).max(px(0.)) + px(55.));
        index.set_offset(point(px(0.), -index.max_offset().y));
        let search = window.debug_bounds("lod-search").unwrap().center();
        window.simulate_click(search, Modifiers::none());
        window.simulate_input("lodmod.shadow_resolution");
        settle(window);
        let found = window.debug_bounds("lod-result-lodmod.shadow_resolution").expect("matching setting");
        assert_eq!(index.offset().y, px(0.));
        assert_eq!(index.max_offset().y, px(0.));
        window.simulate_click(found.center(), Modifiers::none());
        settle(window);
        assert!(window.debug_bounds("lod-section-title").is_some());
        assert!(window.debug_bounds("lod-category-graphics/shadows").is_none());
        window.simulate_keystrokes("escape");
        settle(window);
        assert!(window.debug_bounds("lod-result-lodmod.shadow_resolution").is_some());
    }
}

#[gpui::test]
fn lodmod_values_save_on_their_own(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (_, cx) = cx.add_window_view(LodModTab::new);
    settle(cx);
    stores.config.update(cx, |store, cx| store.set(LODMOD_ENABLED_ID, json!(true), cx));
    assert_eq!(written(&sandbox, cx, LODMOD_ENABLED_ID), Some(json!(true)));
}

#[gpui::test]
fn naiom_capture_binds_keys_with_modifiers(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NaiomTab::new);
    settle(cx);
    tab.update_in(cx, |tab, window, cx| tab.start_capture(JUMP_ID.into(), window, cx));
    settle(cx);
    assert_eq!(
        tab.read_with(cx, |tab, _| tab.capturing().map(|id| id.to_string())),
        Some(JUMP_ID.to_owned())
    );
    cx.simulate_keystrokes("shift-e");
    settle(cx);
    assert_eq!(tab.read_with(cx, |tab, _| tab.capturing().cloned()), None);
    assert_eq!(
        stores.config.read_with(cx, |store, _| store.text(JUMP_ID)),
        "SHIFT+E"
    );
    assert_eq!(written(&sandbox, cx, JUMP_ID), Some(json!("SHIFT+E")));

    tab.update_in(cx, |tab, window, cx| tab.start_capture(JUMP_ID.into(), window, cx));
    settle(cx);
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert_eq!(stores.config.read_with(cx, |store, _| store.text(JUMP_ID)), "");
}

#[gpui::test]
fn naiom_capture_takes_mouse_buttons_only_where_the_schema_allows(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NaiomTab::new);
    cx.simulate_resize(size(px(1284.), px(6000.)));
    settle(cx);
    let capturing = |tab: &Entity<NaiomTab>, cx: &mut VisualTestContext| {
        tab.read_with(cx, |tab, _| tab.capturing().map(|id| id.to_string()))
    };

    let fire = cx
        .debug_bounds("naiom-key-naiom.bindings.standard_fire")
        .expect("fire button")
        .center();
    cx.simulate_click(fire, Modifiers::none());
    settle(cx);
    assert_eq!(capturing(&tab, cx), Some(FIRE_ID.to_owned()));
    cx.simulate_click(fire, Modifiers::none());
    settle(cx);
    assert_eq!(capturing(&tab, cx), None);
    assert_eq!(stores.config.read_with(cx, |store, _| store.text(FIRE_ID)), "MOUSE1");

    let forward = cx
        .debug_bounds("naiom-key-naiom.bindings.standard_move_forward")
        .expect("forward button")
        .center();
    cx.simulate_click(forward, Modifiers::none());
    settle(cx);
    assert_eq!(capturing(&tab, cx), Some(FORWARD_ID.to_owned()));
    cx.simulate_click(forward, Modifiers::none());
    settle(cx);
    assert_eq!(capturing(&tab, cx), Some(FORWARD_ID.to_owned()));
    cx.simulate_keystrokes("w");
    settle(cx);
    assert_eq!(stores.config.read_with(cx, |store, _| store.text(FORWARD_ID)), "W");
}

#[gpui::test]
fn naiom_reports_conflicts_and_the_debug_key_is_a_virtual_key(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NaiomTab::new);
    settle(cx);
    tab.update(cx, |tab, cx| {
        tab.set_binding(JUMP_ID, "SPACE", cx);
        tab.set_binding(FIRE_ID, "SPACE", cx);
    });
    tab.update_in(cx, |tab, window, cx| tab.start_capture(DEBUG_KEY_ID.into(), window, cx));
    tab.update(cx, |tab, cx| tab.capture_virtual_key(DEBUG_KEY_ID, 0x70, cx));
    settle(cx);
    stores.config.read_with(cx, |store, _| {
        let all = crate::naiom::binding_values(store);
        assert_eq!(
            crate::naiom::conflict_label(JUMP_ID, &all, store),
            Some("Fire".into())
        );
        assert_eq!(store.number(DEBUG_KEY_ID), Some(112.0));
    });
}

#[gpui::test]
fn naiom_cursor_files_are_validated_before_they_are_stored(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let (tab, cx) = cx.add_window_view(NaiomTab::new);
    settle(cx);
    let fake = sandbox.root.path().join("fake.cur");
    std::fs::write(&fake, b"nope").unwrap();
    tab.update(cx, |tab, cx| tab.apply_cursor(CURSOR_ID.into(), fake, cx));
    settle(cx);
    assert!(tab.read_with(cx, |tab, _| tab.is_cursor_invalid(CURSOR_ID)));
    let real = sandbox.root.path().join("real.cur");
    std::fs::write(&real, [0x00, 0x00, 0x02, 0x00, 0x01]).unwrap();
    tab.update(cx, |tab, cx| tab.apply_cursor(CURSOR_ID.into(), real.clone(), cx));
    settle(cx);
    assert!(!tab.read_with(cx, |tab, _| tab.is_cursor_invalid(CURSOR_ID)));
    assert_eq!(
        stores.config.read_with(cx, |store, _| store.text(CURSOR_ID)),
        real.to_string_lossy()
    );
}

fn textures(cx: &mut TestAppContext) -> Entity<TexturesModel> {
    let model = cx.update(crate::textures::shared_model);
    cx.run_until_parked();
    model
}

#[gpui::test]
fn texture_packs_are_listed_reordered_and_toggled(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    sandbox.add_texture_pack("Alpha", &["shared.dds", "a.dds"]);
    sandbox.add_texture_pack("Beta", &["shared.dds"]);
    sandbox.add_texture_pack("Gamma", &["g.dds"]);
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Alpha", "Beta", "Gamma"]);
    assert_eq!(
        sandbox.cli.value(LOAD_ORDER_ID),
        Some(json!(["Alpha", "Beta", "Gamma"]))
    );
    let rows = model.read_with(cx, |model, cx| model.rows(cx));
    assert_eq!(rows[0].conflicts, vec!["Beta"]);
    assert!(rows[2].conflicts.is_empty());
    assert!(rows.iter().all(|row| row.exists && !row.disabled));

    model.update(cx, |model, cx| model.reorder(0, 2, cx));
    cx.run_until_parked();
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Beta", "Gamma", "Alpha"]);
    assert_eq!(
        sandbox.cli.value(LOAD_ORDER_ID),
        Some(json!(["Beta", "Gamma", "Alpha"]))
    );

    model.update(cx, |model, cx| model.set_pack_enabled("Gamma", false, cx));
    cx.run_until_parked();
    assert!(stores
        .disabled_mods
        .read_with(cx, |store, _| store.is_disabled(&pack_rel_path("Gamma"))));
    let rows = model.read_with(cx, |model, cx| model.rows(cx));
    assert!(rows.iter().find(|row| row.name == "Gamma").unwrap().disabled);
    model.update(cx, |model, cx| model.set_pack_enabled("Gamma", true, cx));
    cx.run_until_parked();
    assert!(!stores
        .disabled_mods
        .read_with(cx, |store, _| store.is_disabled(&pack_rel_path("Gamma"))));
}

#[gpui::test]
fn dropping_a_folder_installs_it_and_reports_the_result(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = events.clone();
    cx.update(|cx| {
        cx.subscribe(&model, move |_, event: &TexturesEvent, _| {
            seen.borrow_mut().push(event.clone());
        })
        .detach();
    });
    let dropped = sandbox.write_drop_folder("Fresh Pack", &["one.dds", "two.DDS", "readme.txt"]);
    let (_, cx) = cx.add_window_view(TexturesTab::new);
    model.update_in(cx, |model, window, cx| model.install(vec![dropped], window, cx));
    assert!(model.read_with(cx, |model, _| model.is_installing()));
    assert!(stores.busy.read_with(cx, |busy, _| busy.textures()));
    settle(cx);
    assert!(!model.read_with(cx, |model, _| model.is_installing()));
    assert!(!stores.busy.read_with(cx, |busy, _| busy.textures()));
    assert!(events
        .borrow()
        .contains(&TexturesEvent::InstallFinished(InstallOutcome::Installed(2))));
    let installed = sandbox.game.inject_textures_dir().join("Fresh Pack");
    assert!(installed.join("one.dds").is_file());
    assert!(!installed.join("readme.txt").exists());
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Fresh Pack"]);
    let notices = stores.notifications.read_with(cx, |store, _| {
        store
            .items()
            .iter()
            .map(|notice| notice.severity)
            .collect::<Vec<_>>()
    });
    assert!(notices.contains(&NoticeSeverity::Success));
}

#[gpui::test]
fn a_drop_without_textures_is_refused(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    let dropped = sandbox.write_drop_folder("Docs", &["readme.txt"]);
    let (_, cx) = cx.add_window_view(TexturesTab::new);
    model.update_in(cx, |model, window, cx| model.install(vec![dropped], window, cx));
    settle(cx);
    assert!(!model.read_with(cx, |model, _| model.is_installing()));
    assert!(model.read_with(cx, |model, cx| model.order(cx)).is_empty());
    assert!(!sandbox.game.inject_textures_dir().join("Docs").exists());
    let errors = stores.notifications.read_with(cx, |store, _| {
        store
            .items()
            .iter()
            .filter(|notice| notice.severity == NoticeSeverity::Error)
            .count()
    });
    assert_eq!(errors, 1);
}

#[gpui::test]
fn deleting_a_pack_removes_the_folder_and_its_load_order_entry(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    sandbox.add_texture_pack("Keep", &["k.dds"]);
    let doomed = sandbox.add_texture_pack("Doomed", &["d.dds"]);
    boot(&sandbox, cx);
    let model = textures(cx);
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    model.update(cx, |model, cx| model.delete_confirmed("Doomed".into(), cx));
    assert!(model.read_with(cx, |model, _| model.is_deleting()));
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    assert!(!model.read_with(cx, |model, _| model.is_deleting()));
    assert!(!doomed.exists());
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Keep"]);
}

#[gpui::test]
fn delete_asks_first_and_cancel_keeps_the_pack(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let pack = sandbox.add_texture_pack("Careful", &["c.dds"]);
    boot(&sandbox, cx);
    let model = textures(cx);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = Registry::build_tab(TabId::Textures, window, cx).expect("registered");
        Root::new(view, window, cx)
    });
    settle(cx);
    model.update_in(cx, |model, window, cx| {
        model.delete("Careful".into(), window, cx)
    });
    settle(cx);
    assert!(cx.update(|window, cx| window.has_modal(cx)));
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_modal(cx)));
    assert!(pack.exists());
    assert!(!model.read_with(cx, |model, _| model.is_deleting()));
}

fn open_model(
    archives: &ArchivePaths,
    cx: &mut TestAppContext,
) -> Entity<InspectorModel> {
    let archives = archives.clone();
    let model = cx.update(|cx| {
        cx.new(|cx| InspectorModel::new(archives, ViewMode::Page, None, cx))
    });
    cx.run_until_parked();
    model
}

#[gpui::test]
fn inspector_opens_the_model_and_toggles_mesh_groups(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let archives = sandbox.write_model("prop", "wp0003", &["Blade", "Grip", "Blade"]);
    let model = open_model(&archives, cx);
    model.update(cx, |model, cx| model.set_viewport(320., 200., cx));
    cx.run_until_parked();
    let session = model
        .read_with(cx, |model, _| model.session().cloned())
        .expect("a session is open");
    session.read_with(cx, |session, _| {
        assert!(session.is_ready());
        assert!(session.latest_frame().is_some());
        assert_eq!(session.viewport(), (320, 200));
    });
    model.read_with(cx, |model, cx| {
        assert_eq!(model.candidates().len(), 1);
        assert!(model.error_text(cx).is_none());
        assert!(model.presets().is_empty());
    });
    let groups = session.read_with(cx, |session, _| {
        mesh_groups(session.meshes(), session.selected_lod())
    });
    let blade = groups.iter().find(|group| group.name == "Blade").unwrap().clone();
    assert!(blade.visible);
    model.update(cx, |model, cx| model.set_group_visibility(&blade.ids, false, cx));
    cx.run_until_parked();
    let groups = session.read_with(cx, |session, _| {
        mesh_groups(session.meshes(), session.selected_lod())
    });
    assert!(!groups.iter().find(|group| group.name == "Blade").unwrap().visible);
    assert!(groups.iter().find(|group| group.name == "Grip").unwrap().visible);
}

#[gpui::test]
fn opening_an_archive_keeps_the_model_selected_in_the_mod_preview(cx: &mut TestAppContext) {
    use crate::inspector::ModelPreview;
    use yp_formats::dat::{DatEntry, DatKind, build};
    use yp_formats::testing::cube_spec;

    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let archive = sandbox.root.path().join("models.dtt");
    let outfits = sandbox.root.path().join("outfits");
    std::fs::create_dir_all(&outfits).unwrap();
    std::fs::write(outfits.join("wardrobe.json"), r#"{
        "pl_2b_outfits": [{"outfit_id":7,"outfit_name":"Uniform","meshes":["Body"]}],
        "pl_9s_outfits": [{"outfit_id":7,"outfit_name":"Coat","meshes":["Coat"]},
                          {"outfit_id":7,"outfit_name":"Jacket","meshes":["Jacket"]}]
    }"#).unwrap();
    let bytes = build(
        &[
            DatEntry::new("pl000d.wmb", cube_spec(&["Body"]).build()),
            DatEntry::new("pl020d.wmb", cube_spec(&["Coat", "Jacket"]).build()),
        ],
        DatKind::Dtt,
    )
    .unwrap();
    std::fs::write(&archive, bytes).unwrap();
    let archives = ArchivePaths::new(None, Some(archive));

    let (preview, cx) = cx.add_window_view(|w, cx| ModelPreview::new(archives.clone(), w, cx));
    settle(cx);
    let model = preview.read_with(cx, |view, _| view.model().clone());
    let second = model.read_with(cx, |model, _| model.candidates()[1].clone());
    model.update(cx, |model, cx| model.select_candidate(second.clone(), cx));
    settle(cx);
    assert_eq!(model.read_with(cx, |m, _| m.presets().len()), 2);
    model.update(cx, |m, cx| m.select_preset(1, cx));
    settle(cx);
    cx.update(|w, cx| preview.update(cx, |preview, cx| preview.expand(w, cx)));
    let page = cx.update(|w, cx| cx.new(|cx| InspectorPage::new(archives, w, cx)));
    settle(cx);
    page.read_with(cx, |page, cx| {
        let model = page.model().read(cx);
        assert_eq!(model.candidate(), Some(&second));
        assert_eq!(model.selected().unwrap().name, "Jacket");
        let session = model.session().unwrap().read(cx);
        assert!(session.is_ready());
        assert!(session.meshes().iter().filter(|m| m.visible).all(|m| m.name == "Jacket"));
    });
    page.update(cx, |p, cx| {
        p.model().update(cx, |m, cx| m.select_preset(0, cx));
        p.close(cx);
    });
    settle(cx);
    assert_eq!(model.read_with(cx, |m, _| m.selected().unwrap().name.clone()), "Coat");
}

#[gpui::test]
fn model_preview_frames_pick_up_theme_changes_without_baking_in_the_inspector_backdrop(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let archive = sandbox.write_model("outfit", "pl000d", &["Body"]);
    let (preview, window) = cx.add_window_view(|w, cx| crate::inspector::ModelPreview::new(archive, w, cx));
    for (id, corner) in [
        (yp_ui::ThemeId::NierNew, [0, 0, 0, 0]),
        (yp_ui::ThemeId::Dark, [26, 27, 25, 255]),
        (yp_ui::ThemeId::NierNew, [0, 0, 0, 0]),
    ] {
        window.update(|_, cx| yp_ui::theme::set_theme(id, cx));
        settle(window);
        preview.read_with(window, |view, cx| {
            let frame = view.model().read(cx).session().unwrap().read(cx).latest_frame().unwrap();
            let pixels = frame.as_bytes(0).unwrap();
            assert_eq!(&pixels[..4], &corner);
            assert!(pixels.chunks_exact(4).any(|p| p[3] > 0 && p != corner));
        });
    }
}

#[gpui::test]
fn model_controls_slide_in_and_reverse_from_the_current_position(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    cx.update(|cx| {
        yp_ui::theme::set_theme(yp_ui::ThemeId::NierNew, cx);
        cx.set_global(yp_nier_ui::ReducedMotion(false));
    });
    let archive = sandbox.write_model("outfit", "pl000d", &["Body"]);
    let (_, window) = cx.add_window_view(|w, cx| InspectorPage::new(archive, w, cx));
    for width in [1120., 640.] {
        window.simulate_resize(size(px(width), px(700.)));
        settle(window);
        let trigger = window.debug_bounds("unit-controls").unwrap().center();
        let advance = |window: &mut VisualTestContext, ms| {
            window.executor().advance_clock(Duration::from_millis(ms));
            window.update(|w, _| w.refresh());
            window.run_until_parked();
        };
        window.simulate_click(trigger, Modifiers::none());
        advance(window, 120);
        let midway = window.debug_bounds("unit-controls-panel").unwrap().origin.x;
        assert!(midway > px(width * 0.45) && midway < px(width - 24.));
        window.simulate_click(trigger, Modifiers::none());
        advance(window, 50);
        assert!(window.debug_bounds("unit-controls-panel").unwrap().origin.x > midway);
        advance(window, 240);
        assert!(window.debug_bounds("unit-controls-panel").is_none());
    }
}

#[gpui::test]
fn model_controls_button_opens_and_closes_the_mesh_panel(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    cx.update(|cx| {
        yp_ui::theme::set_theme(yp_ui::ThemeId::NierNew, cx);
        cx.set_global(yp_nier_ui::ReducedMotion(true));
    });
    let archives = sandbox.write_model("outfit", "pl000d", &["Body", "Hair"]);
    let (_, window) = cx.add_window_view(|w, cx| InspectorPage::new(archives, w, cx));
    window.simulate_resize(size(px(1120.), px(700.)));
    settle(window);
    for expected in [true, false] {
        let trigger = window.debug_bounds("unit-controls").expect("model controls button");
        window.simulate_click(trigger.center(), Modifiers::none());
        settle(window);
        assert_eq!(window.debug_bounds("unit-controls-panel").is_some(), expected);
    }
}

#[gpui::test]
fn inspector_infers_player_variants_and_applies_them(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let archives = sandbox.write_model(
        "outfit",
        "pl000d",
        &["Body", "Hair", "Armor_Body", "DLC_Body", "Eyemask", "Skirt"],
    );
    let model = open_model(&archives, cx);
    let (count, selected) = model.read_with(cx, |model, _| {
        (model.presets().len(), model.selected_index())
    });
    assert!(count >= 2, "vanilla variants are inferred from the mesh names");
    assert_eq!(selected, Some(0));
    let session = model
        .read_with(cx, |model, _| model.session().cloned())
        .unwrap();
    let before: Vec<bool> =
        session.read_with(cx, |session, _| session.meshes().iter().map(|mesh| mesh.visible).collect());
    model.update(cx, |model, cx| model.select_preset(1, cx));
    cx.run_until_parked();
    let after: Vec<bool> =
        session.read_with(cx, |session, _| session.meshes().iter().map(|mesh| mesh.visible).collect());
    assert_ne!(before, after);
    assert_eq!(model.read_with(cx, |model, _| model.selected_index()), Some(1));
}

#[gpui::test]
fn inspector_reports_unreadable_archives(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let missing = ArchivePaths::new(
        Some(sandbox.root.path().join("nope.dat")),
        Some(sandbox.root.path().join("nope.dtt")),
    );
    let model = open_model(&missing, cx);
    model.read_with(cx, |model, cx| {
        assert!(!model.is_probing());
        assert!(model.session().is_none());
        assert!(model.error_text(cx).is_some_and(|text| !text.is_empty()));
    });
}

#[gpui::test]
fn escape_closes_the_inspector_overlay(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let archives = sandbox.write_model("prop", "wp0003", &["Blade"]);
    let request = OverlayRequest::Inspector {
        archives: archives.clone(),
    };
    stores
        .navigation
        .update(cx, |navigation, cx| navigation.open_overlay(request, cx));
    let (page, cx) =
        cx.add_window_view(|window, cx| InspectorPage::new(archives, window, cx));
    settle(cx);
    assert!(stores
        .navigation
        .read_with(cx, |navigation, _| navigation.is_overlay_open(OverlayId::Inspector)));
    cx.simulate_keystrokes("escape");
    settle(cx);
    assert!(!stores
        .navigation
        .read_with(cx, |navigation, _| navigation.is_overlay_open(OverlayId::Inspector)));
    page.read_with(cx, |page, cx| {
        assert!(page.model().read(cx).error_text(cx).is_none());
    });
}

#[gpui::test]
fn inspector_viewport_follows_the_window_size_without_input(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let archives = sandbox.write_model("prop", "wp0003", &["Blade", "Grip"]);
    for theme in [yp_ui::ThemeId::Dark, yp_ui::ThemeId::NierNew] {
        cx.update(|cx| {
            yp_ui::theme::set_theme(theme, cx);
            cx.set_global(yp_nier_ui::ReducedMotion(true));
        });
        let (page, cx) =
            cx.add_window_view(|window, cx| InspectorPage::new(archives.clone(), window, cx));
        let mut previous = None;
        for (width, height) in [(900., 600.), (640., 480.)] {
            cx.simulate_resize(size(px(width), px(height)));
            settle(cx);
            let rendered = page.read_with(cx, |page, cx| {
                let model = page.model().read(cx);
                let (w, h) = model.viewport().expect("the viewer measured its bounds");
                if theme == yp_ui::ThemeId::Dark {
                    assert_eq!((w, h), (width, height));
                } else {
                    assert!(w > 0. && w <= width && h > 0. && h < height);
                }
                let expected = ViewMode::Page.render_size(w, h);
                let session = model.session().expect("a session is open").read(cx);
                assert_eq!(session.viewport(), expected);
                let frame = session.latest_frame().expect("a frame was rendered").size(0);
                assert_eq!(
                    (i32::from(frame.width), i32::from(frame.height)),
                    (expected.0 as i32, expected.1 as i32)
                );
                expected
            });
            assert_ne!(previous, Some(rendered), "{theme:?} viewport did not resize");
            previous = Some(rendered);
        }
    }
}

#[gpui::test]
fn config_file_errors_reach_the_page(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    sandbox.cli.break_file("lodmod.toml", "expected a value at line 1");
    let stores = boot(&sandbox, cx);
    let (_, cx) = cx.add_window_view(LodModTab::new);
    settle(cx);
    let error = stores
        .config
        .read_with(cx, |store, _| store.file_error("lodmod.toml").map(str::to_owned));
    assert_eq!(error.as_deref(), Some("expected a value at line 1"));
}

fn pack_drop(sandbox: &Sandbox, folder: &std::path::Path, archive: &str) -> std::path::PathBuf {
    let path = sandbox.root.path().join("drops").join(archive);
    yp_core::testing::archives::write_archive_of_dir(folder, &path);
    path
}

fn locked_archive(sandbox: &Sandbox, name: &str, files: &[(&str, &[u8])]) -> std::path::PathBuf {
    let path = sandbox.root.path().join("drops").join(name);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    yp_core::testing::archives::write_encrypted_zip(&path, b"secret", files);
    path
}

fn install_texture_archive(archive: &str, cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = events.clone();
    cx.update(|cx| {
        cx.subscribe(&model, move |_, event: &TexturesEvent, _| {
            seen.borrow_mut().push(event.clone());
        })
        .detach();
    });
    let folder = sandbox.write_drop_folder("outer/Fresh Pack", &["one.dds", "two.DDS", "readme.txt"]);
    let dropped = pack_drop(&sandbox, folder.parent().unwrap(), archive);
    let (_, cx) = cx.add_window_view(TexturesTab::new);
    cx.simulate_resize(size(px(1100.), px(700.)));
    settle(cx);
    let field = cx.debug_bounds("file-drop-zone").expect("texture installation field");
    let position = field.center();
    cx.simulate_event(gpui::FileDropEvent::Entered {
        position,
        paths: gpui::ExternalPaths([dropped.clone()].into_iter().collect()),
    });
    let highlighted = cx.update(|window, _| {
        let scale = window.scale_factor();
        window.painted_quads().iter().any(|quad| {
            quad.border_color.a > 0.8
                && quad.border_widths.left.0 >= 4. * scale
                && (quad.bounds.size.width.0 / scale - f32::from(field.size.width)).abs() <= 4.
        })
    });
    assert!(highlighted, "the texture installation field must highlight for {archive}");
    cx.simulate_event(gpui::FileDropEvent::Submit { position });
    settle(cx);
    assert!(!cx.update(|window, cx| window.has_modal(cx)), "{archive}");
    assert!(!model.read_with(cx, |model, _| model.is_installing()), "{archive}");
    assert!(!stores.busy.read_with(cx, |busy, _| busy.textures()), "{archive}");
    assert!(
        events
            .borrow()
            .contains(&TexturesEvent::InstallFinished(InstallOutcome::Installed(2))),
        "{archive}: {:?}",
        events.borrow()
    );
    let installed = sandbox.game.inject_textures_dir().join("Fresh Pack");
    let mut files = yp_core::fs::files_where(&installed, &mut |_, _| true).unwrap();
    files.sort();
    let names: Vec<String> = files.iter().map(|file| yp_core::fs::file_name_lossy(file)).collect();
    assert_eq!(names, ["one.dds", "two.DDS"], "{archive}");
    for file in &files {
        assert_eq!(std::fs::read(file).unwrap(), Sandbox::dds_bytes(), "{archive}");
    }
    assert_eq!(model.read_with(cx, |model, cx| model.order(cx)), vec!["Fresh Pack"], "{archive}");
    assert!(dropped.is_file(), "{archive}");
    let leftovers = std::fs::read_dir(sandbox.env.host.temp_dir())
        .map(|entries| entries.count())
        .unwrap_or_default();
    assert_eq!(leftovers, 0, "{archive}");
}

#[gpui::test]
fn dropping_a_texture_zip_unpacks_it_and_installs_the_pack(cx: &mut TestAppContext) {
    install_texture_archive("Fresh Pack.zip", cx);
}

#[gpui::test]
fn dropping_a_texture_seven_z_unpacks_it_and_installs_the_pack(cx: &mut TestAppContext) {
    install_texture_archive("Fresh Pack.7z", cx);
}

#[gpui::test]
fn dropping_a_texture_rar_unpacks_it_and_installs_the_pack(cx: &mut TestAppContext) {
    install_texture_archive("Fresh Pack.rar", cx);
}

#[gpui::test]
fn a_locked_texture_archive_says_why_it_was_not_installed(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    let dds = Sandbox::dds_bytes();
    let locked = locked_archive(&sandbox, "Locked.zip", &[("Locked Pack/one.dds", &dds)]);
    let (_, cx) = cx.add_window_view(TexturesTab::new);
    model.update_in(cx, |model, window, cx| model.install(vec![locked], window, cx));
    settle(cx);
    assert!(!model.read_with(cx, |model, _| model.is_installing()));
    assert!(model.read_with(cx, |model, cx| model.order(cx)).is_empty());
    assert!(!sandbox.game.inject_textures_dir().join("Locked Pack").exists());
    let told = stores.notifications.read_with(cx, |store, _| {
        store
            .items()
            .iter()
            .map(|notice| (notice.msg.clone(), notice.severity))
            .collect::<Vec<_>>()
    });
    assert!(
        told.contains(&(yp_i18n::Msg::ArchivePasswordProtected, NoticeSeverity::Error)),
        "{told:?}"
    );
}

#[gpui::test]
fn a_burst_of_reload_requests_runs_the_texture_list_at_most_twice(cx: &mut TestAppContext) {
    let runner = yp_core::testing::FakeRunner::new();
    let sandbox = Sandbox::with_runner(runner.clone());
    sandbox.add_texture_pack("Alpha", &["a.dds"]);
    let _stores = boot(&sandbox, cx);
    let model = textures(cx);
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    let listings = |runner: &yp_core::testing::FakeRunner| {
        runner
            .calls()
            .iter()
            .filter(|call| call.args_lossy().iter().any(|arg| arg == "textures"))
            .count()
    };
    let before = listings(&runner);

    model.update(cx, |model, cx| {
        for _ in 0..6 {
            model.reload(cx);
        }
    });
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();

    let burst = listings(&runner) - before;
    assert!((1..=2).contains(&burst), "the texture list ran {burst} times");
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Alpha"]);
}

fn saved_texture_order(sandbox: &Sandbox) -> Vec<String> {
    sandbox
        .cli
        .value(LOAD_ORDER_ID)
        .and_then(|value| value.as_array().cloned())
        .map(|packs| {
            packs
                .iter()
                .filter_map(|pack| pack.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

#[gpui::test]
fn a_custom_texture_load_order_survives_startup_and_refreshes(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    sandbox.add_texture_pack("Alpha", &["a.dds"]);
    sandbox.add_texture_pack("Beta", &["b.dds"]);
    sandbox.add_texture_pack("Gamma", &["g.dds"]);
    sandbox.cli.put(LOAD_ORDER_ID, json!(["Gamma", "Alpha", "Beta"]));
    let stores = boot(&sandbox, cx);
    let model = textures(cx);
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    for _ in 0..3 {
        stores
            .detection
            .update(cx, |detection, cx| detection.invalidate(cx));
        model.update(cx, |model, cx| model.reload(cx));
        cx.executor().advance_clock(SETTLE);
        cx.run_until_parked();
    }
    assert_eq!(saved_texture_order(&sandbox), vec!["Gamma", "Alpha", "Beta"]);
    let order = model.read_with(cx, |model, cx| model.order(cx));
    assert_eq!(order, vec!["Gamma", "Alpha", "Beta"]);

    sandbox.add_texture_pack("Aardvark", &["z.dds"]);
    model.update(cx, |model, cx| model.reload(cx));
    cx.executor().advance_clock(SETTLE);
    cx.run_until_parked();
    assert_eq!(
        saved_texture_order(&sandbox),
        vec!["Gamma", "Alpha", "Beta", "Aardvark"]
    );
}

#[gpui::test]
fn the_embedded_preview_only_shows_for_files_that_hold_a_model(cx: &mut TestAppContext) {
    let sandbox = Sandbox::new();
    let _stores = boot(&sandbox, cx);
    let with_model = sandbox.write_model("prop", "wp0003", &["Blade"]);
    let script_dir = sandbox.root.path().join("models").join("room");
    std::fs::create_dir_all(&script_dir).expect("script dir");
    let script = script_dir.join("r110.dat");
    let archive = yp_formats::dat::build(
        &[yp_formats::dat::DatEntry::new("r110_scp.bin", vec![1, 2, 3, 4])],
        yp_formats::dat::DatKind::Dat,
    )
    .expect("script archive");
    std::fs::write(&script, archive).expect("script dat");
    let without_model = ArchivePaths::new(Some(script), None);

    let (shown, cx) =
        cx.add_window_view(|window, cx| crate::inspector::ModelPreview::new(with_model, window, cx));
    settle(cx);
    assert!(shown.read_with(cx, |preview, cx| preview.has_model(cx)));

    let hidden = cx.update(|window, cx| {
        cx.new(|cx| crate::inspector::ModelPreview::new(without_model, window, cx))
    });
    settle(cx);
    assert!(!hidden.read_with(cx, |preview, cx| preview.has_model(cx)));
}

#[gpui::test]
fn the_texture_pack_flow_reports_how_the_install_ended(cx: &mut TestAppContext) {
    use futures::FutureExt;
    use yp_state::TexturePackOutcome;

    let sandbox = Sandbox::new();
    boot(&sandbox, cx);
    let dropped = sandbox.write_drop_folder("Flow Pack", &["one.dds", "notes.txt"]);
    let (_, cx) = cx.add_window_view(TexturesTab::new);

    let nothing = cx.update(|window, cx| Registry::install_texture_pack(Vec::new(), window, cx));
    assert_eq!(
        nothing.and_then(|task| task.now_or_never()),
        Some(TexturePackOutcome::Failed)
    );

    let installing = cx
        .update(|window, cx| Registry::install_texture_pack(vec![dropped], window, cx))
        .expect("the flow is registered");
    settle(cx);
    assert_eq!(installing.now_or_never(), Some(TexturePackOutcome::Installed));
    assert!(sandbox
        .game
        .inject_textures_dir()
        .join("Flow Pack")
        .join("one.dds")
        .is_file());
}

#[gpui::test]
fn d3d12_upscaler_section_downloads_removes_and_auto_downloads_on_select(cx: &mut TestAppContext) {
    use std::io::Cursor;
    use std::sync::Arc;
    use yp_host::upscalers::{FetchResponse, UpscalerKind, download_with};

    let sandbox = Sandbox::new();
    let stores = boot(&sandbox, cx);
    stores
        .config
        .update(cx, |store, cx| store.set_now("nams.graphics_backend", json!("d3d12"), cx));
    cx.run_until_parked();

    stores.upscalers.update(cx, |store, _| {
        store.set_downloader(Arc::new(|kind, dir, cancel, mut progress| {
            download_with(
                kind,
                dir,
                cancel,
                move |p| progress(p),
                |_, _| {
                    let mut pe = vec![0u8; 2048];
                    pe[0] = b'M';
                    pe[1] = b'Z';
                    Ok(FetchResponse {
                        status: 200,
                        content_length: Some(pe.len() as u64),
                        body: Box::new(Cursor::new(pe)),
                    })
                },
            )
        }));
    });

    let (_, window) = cx.add_window_view(LodModTab::new);
    window.simulate_resize(size(px(1400.), px(900.)));
    settle(window);

    let upscaling = window
        .debug_bounds("lod-category-graphics/upscaling")
        .expect("upscaling category");
    window.simulate_click(upscaling.center(), gpui::Modifiers::none());
    settle(window);

    assert!(window.debug_bounds("d3d12-upscalers-section").is_some());
    let dlss_download = window
        .debug_bounds("upscaler-download-dlss")
        .expect("dlss download button");
    window.simulate_click(dlss_download.center(), gpui::Modifiers::none());
    settle(window);

    assert!(stores.upscalers.read_with(window, |u, _| u.is_installed(UpscalerKind::Dlss)));
    let dlss_remove = window
        .debug_bounds("upscaler-remove-dlss")
        .expect("dlss remove button");
    window.simulate_click(dlss_remove.center(), gpui::Modifiers::none());
    settle(window);

    assert!(!stores.upscalers.read_with(window, |u, _| u.is_installed(UpscalerKind::Dlss)));
    assert!(window.debug_bounds("upscaler-download-dlss").is_some());

    // Selecting "fsr" under lodmod.d3d12.upscaler triggers on-demand install automatically.
    let sink = crate::schema_page::sink(&stores.config, crate::extras::D3D12_UPSCALER_ID);
    window.update(|win, cx| sink(json!("fsr"), win, cx));
    settle(window);
    assert!(stores.upscalers.read_with(window, |u, _| u.is_installed(UpscalerKind::Fsr)));
}
