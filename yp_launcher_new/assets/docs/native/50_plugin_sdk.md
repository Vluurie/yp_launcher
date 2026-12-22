# How to make a Rust plugin (NAMS SDK)

A **NAMS plugin** is a compiled Rust DLL (`cdylib`) that NAMS loads at
startup alongside your mod's assets and `entities\` files. Use a plugin
when your mod needs compiled runtime code beyond data-only TOML files
and standalone Ruby scripts.

## Picking the smallest layer

| Goal | Best fit | Guide |
|---|---|---|
| Items, weapons, outfits, accessories, quests, phases, lighting, camera settings, textures, music, sound effects, UI overrides | Data-only TOML + assets (no compiler; most kinds hot-reload on save) | [Content authoring guide](README.md) |
| Frame/damage/death/item/weapon hooks, `ON_*` event signals, hotkeys, button press/hold/block, camera/time/enemy helpers, localized Mod Menu cards | Standalone mruby script (`nams\scripts\*.rb` or `[[mod_script]]`, live hot-reload, no compiler) | [How to write mod scripts in Ruby](49_mruby_scripts.md) |
| Custom D3D11/D3D12 overlays, render passes, shader hooks, custom object behaviors, custom player states, custom HAP actions/commands, persistent per-slot save records, plugin IPC, or function hooks | Rust plugin DLL (`nams_sdk` + `nierbindings`) | This page |

## How NAMS, the Launcher, and the SDK fit together

- **NAMS (`nams.dll` / `NAMS.exe`)** is the virtual filesystem (VFS)
  and mod loader. It runs either as a drop-in proxy DLL (`nams.dll`
  loaded by `NieRAutomata.exe` as `dinput8.dll`, `dxgi.dll`, or
  `d3d11.dll`) or as a standalone host (`NAMS.exe`), mounting each mod's
  files, registering `entities\`, and loading plugin DLLs without
  modifying `NieRAutomata.exe`.
- **Versioned ABI and multi-build resolution:** plugins negotiate every
  host service by `ServiceId` and version with layout-checked
  `#[derive(Abi)]` descriptors, and NAMS resolves 1,900+ `nierbindings`
  function and global addresses at load time across NieR:Automata
  builds (2021 and 2026 patches without recompiling plugins).
- **Automatic elastic heaps:** NAMS provides elastic memory heaps that grow on demand and return unused
  memory to Windows, so large model and texture mods require no manual
  memory-pool tuning.
- **YoRHa Protocol Launcher** is the Mod Organizer 2–style desktop mod
  manager that installs mods, manages load order and profiles, and
  launches NieR:Automata through `NAMS.exe`.
- **YoRHa Protocol** is an optional in-game Devkit plugin shipped with
  the YoRHa Protocol Launcher (`F1` overlay or detachable external
  editor window) for live entity, player, inventory, flag, map, file,
  audio, Script/HAP/mruby, UI, motion, particle, GAD/lighting, camera,
  texture, and render inspection, plus an MCP server.

## Requirements

- Stable Rust 1.88 or newer (edition 2024 and let chains) targeting
  `x86_64-pc-windows-msvc` (plugins are 64-bit Windows DLLs; the SDK
  crates are pure Rust with no C/C++ build dependencies).
- **On Windows:** Visual Studio Build Tools (**Desktop development with
  C++** workload) or `cargo-xwin`.
- **On Linux or macOS:** no Windows installation required. Add the
  target (`rustup target add x86_64-pc-windows-msvc`) and cross-compile
  with `cargo-xwin`
  (`cargo xwin build --release --target x86_64-pc-windows-msvc`).
- A local copy of the **NAMS SDK** repository (which contains
  `public/nams_sdk`, `public/nams_sdk_derive`, `nams/nierbindings`,
  `crates/bindings_enums`, `mods/example_plugin`, and the generated API
  index in `public/docs/reference/`).

Build against the SDK release that matches your installed NAMS (or an
older compatible release). NAMS checks the plugin's SDK version and ABI
at load time and logs a clear error if a plugin requires a newer NAMS.

## Minimal plugin setup

### 1. Create `Cargo.toml`

Place your crate next to a checkout of the NAMS SDK repository (or
point the dependencies at your pinned SDK checkout):

```toml
[package]
name = "my_plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
nams_sdk = { path = "../nams-sdk/public/nams_sdk" }
nierbindings = { path = "../nams-sdk/nams/nierbindings" }
```

`nams_sdk` provides the entry macro, callbacks, host services, and
re-exports `tracing` for logging. `nierbindings` provides both the
generated struct/function bindings and the high-level `gameext` API.

### 2. Write `src/lib.rs`

```rust
use nams_sdk::plugin_config;
use nams_sdk::tracing::info;
use nierbindings::gameext::threads::PluginLoad;

plugin_config!("my_plugin", |options| {
    options.set_on_init(on_init);
});

fn on_init(_load: &mut PluginLoad) {
    info!("my_plugin loaded");
}
```

### 3. Build the DLL

```sh
cargo build --release
```

This writes `target\release\my_plugin.dll`. The first build compiles
`nierbindings`; later builds recompile only your crate. Inside the SDK
checkout itself, `cargo build --release -p example_plugin` builds the
bundled example plugin.

### 4. Package it in a mod folder

```
nams\mods\my_mod\
├── mod.toml
└── my_plugin.dll
```

`mod.toml` (see
[How to lay out your mod folder](02_mod_folder_layout.md)):

```toml
id = "my_mod"
display_name = "My Mod"
version = "1.0.0"
author = "Your Name"
plugin = "my_plugin.dll"
# Optional: refuse loading on older NAMS releases
# nams_min_version = "0.1.0"
# Optional: skip this mod's data/entities if another plugin is absent
# requires_plugins = ["yorha_protocol"]
```

Close NieR:Automata before replacing a `.dll`, because Windows locks
loaded DLLs while running.

## SDK surface overview

### Plugin callbacks (`InitOptions`)

Register callbacks inside `plugin_config!`:

| Area | Setters |
|---|---|
| **Lifecycle** | `set_on_dll_main`, `set_on_init`, `set_on_heaps_ready`, `set_on_shutdown` |
| **Per-frame & input** | `set_pre_update`, `set_on_input`, `set_on_character_input`, `set_on_after_handle_buttons`, `set_on_before_behavior_pre_update`, `set_on_after_behavior_pre_update`, `set_on_post_behavior_update`, `set_on_after_behavior_post_update`, `set_on_post_scene_tick`, `set_on_loading_screen_tick`, `set_on_frame`, `set_on_audio` |
| **Camera** | `set_on_camera_tick`, `set_on_camera_tick_after` (for data-only camera tweaks see [camera settings](48_camera_settings.md)) |
| **Combat & entities** | `set_on_entity_spawned`, `set_on_before_terminate`, pre-hit `set_on_player_damage` / `set_on_enemy_damage` (return modified damage before HP drops), post-hit `set_on_hit_received` / `set_on_damage_dealt` (reports final `applied` HP lost, `requested`, `health_before`, `health_after`, `KILLING_BLOW`), `set_on_death`, `set_on_footstep` |
| **Player & equipment** | `set_on_vawake_before`, `set_on_vawake_after`, `set_on_post_assemble_meshes`, `set_on_controlled_character_changed`, `set_on_weapon_equipped` / `set_on_weapon_unequipped`, `set_on_accessory_equipped` / `set_on_accessory_unequipped`, `set_on_item_used`, `set_on_item_acquired`, `set_on_item_drop_gotten`, `set_on_money_changed`, `set_on_shop_transaction`, `set_on_player_exp`, `set_on_enemy_hijacked`, `set_on_control_hack_ended` |
| **Rendering & window** | `set_on_render_tick`, `set_on_after_present_draw` (D3D11 and D3D12 backbuffer access for overlays), `set_on_draw`, `set_on_swapchain_resize_pre` / `set_on_swapchain_resize_post`, `set_on_vram_exhausted`, `set_on_shader_create` (inspect or override vertex/pixel/compute bytecode), `set_on_message` (`WndprocEvent` with `prevent_default`) |
| **Scene, files, audio & saves** | `set_on_scene_state_changed`, `set_on_scene_cleanup`, `set_on_subphase_changed`, `set_on_grid_loaded`, `set_on_room_unload`, `set_on_file_read_end` / `set_on_file_release` / `set_on_file_not_found`, `set_on_background_music`, `set_on_mruby_script_loaded`, `set_on_title_menu_transition_out`, `set_on_save_write`, `set_on_save_loaded` |

### Host services (`nams_sdk::services::host_services()`)

| Service | Purpose |
|---|---|
| `text` | Register HUD log entries (`register_tmd`, `show_log`) and UI strings (`register_mcd_text`). |
| `ui` | Build custom native in-game UI widgets (`Widget` and `UidBuilder`). |
| `native_menu_settings` | Add localized settings pages (toggles, lists, sliders, subpages) to the Options menu. |
| `mod_menu` | Register live-adjustable cards in the native Mod Menu. |
| `render` | Submit custom draw commands at a `FrameStage` (`PassAt::Before` / `PassAt::After` / `PassAt::Slot`). |
| `save` | Read, write, and delete named, versioned plugin records per save slot and switch isolated save profiles (`set_profile`, stored in [the NAMS save file](43_nams_save_file.md)). |
| `script` | Register Rust functions callable from mruby scripts (`register_module_function`). |
| `hap_commands` | Register object commands declared with `hap_command!` for HAP scripts and `SendCommand`. |
| `effects` | Read TOML-declared effect flags, numbers, and saved resources. |
| `tasks` | Queue closures from background threads onto the main thread (`add_task`) or render thread (`add_render_task`). |
| `time` / `fps` | Control time scale (`time_manager()`) and frame-rate limits (`fps_manager()`). |
| `messaging` | Send synchronous typed byte messages between plugins. |
| `signals` | Subscribe to built-in typed signals, HAP signals, or custom cross-plugin topics (`on`, `on_hap_signal`, `emit_typed`). |
| `custom_fst` | Mount or swap loose folders over `data\` dynamically at runtime. |

Runtime environment helpers live in `nams_sdk::abi`: `mod_info()`
(`mod_id`, `mod_version`, `mod_dir`, `config_dir`), `nams_version()`,
`graphics_backend()`, `is_plugin_loaded(name)`, and
`is_mod_loaded(mod_id)`.

### High-level gameplay API (`nierbindings::gameext`)

`nierbindings` is more than raw bindings. Alongside 1,900+ generated
struct and function bindings under `nierbindings::bindings`,
`nierbindings::gameext` provides **8,200+ high-level Rust APIs across
37 subject modules**, covering `player`, `damagesys`, `enemy`,
`entity`, `object`, `world`, `camera`, `audio`, `input`, `inventory`,
`ui`, `effects`, `light_manager`, `animations`, `physics`, `progress`,
`quest`, `hap`, `mruby`, `runtime`, and more.

Every public item across both `nams_sdk` and `nierbindings::gameext` is
indexed by subject in `public/docs/reference/README.md` inside the SDK
repository.

### Extending behaviors, states, and HAP

- **Custom behaviors (`#[derive(CustomBehavior)]`):** extend a base
  class such as `EmBase` or `BehaviorSetItem` with custom fields and
  hooks (`BehaviorHooks`, `EmBaseHooks`, `SetItemHooks`), then bind it
  to an object id via `entities\entity_<name>.toml` (see
  [How to add a new game object](34_custom_entities.md)).
- **Custom player states (`PlayerState` + `CustomActEvent`):** publish
  new player movement states and priority-ordered act events via
  `inventory::submit!`.
- **Custom HAP actions (`#[derive(CustomAction)]`):** define new XML
  action structs and register them in `on_init` with
  `custom_action::register::<MyAction>(load)` (see the
  [HAP documentation](../scripting/README.md)).
- **HAP commands (`hap_command!`):** add callable receiver methods to
  player, enemy, NPC, and action types.
- **Function hooks (`.proxy(..)`):** last resort when no callback or
  service covers the need, because multiple hooks on the same function
  can conflict with NAMS or other plugins.

## Essential safety rules

- **Pass thread tokens:** callbacks supply zero-sized tokens such as
  `&mut PluginLoad`, `&mut Update`, `&mut Scene`, `&Frame`, `&Draw`,
  `&Audio`, `&Present`, or `&Loader`. Pass the token you receive down
  to `gameext` calls; never store or forge tokens.
- **Store handles, not references:** keep an `EntityHandle` across
  frames and resolve it each frame with `handle.get_behavior::<T>()`.
  Never cast object pointers manually; use RTTI-checked `downcast::<T>()`
  or `get_behavior::<T>()`.
- **`BOOL` is 4 bytes:** use `nierbindings::bindings::BOOL` (`.get()`,
  `BOOL::TRUE`, `BOOL::FALSE`, `BOOL::from(b)`), never Rust `bool`, in
  bound structs or signatures.
- **Enums are newtype structs:** convert with `u32::from(e)` and
  `unsafe { E::new_unchecked(raw) }`; `e as u32` does not compile.
- **Never panic:** panics inside a plugin terminate the process. Avoid
  `unwrap()`, `expect()`, and unchecked indexing on runtime data.
- **Thread safety:** callbacks such as `set_on_character_input`,
  `set_on_shader_create`, `set_on_entity_spawned`, and
  `set_on_before_terminate` can run on worker threads. Use atomics for
  shared state and queue main/render work through `host_services().tasks`.
- **File storage:** never write into the NieR:Automata folder. Save
  plugin configuration under `mod_info().config_dir()` and per-slot
  progression through `host_services().save`.

## Examples and troubleshooting

- **Bundled example plugin:** inspect `mods\example_plugin\` in the SDK
  repository, organized into `src\basic\` (starter, player/inventory,
  combat tweaks, native settings, saves), `src\world\` (non-blocking
  spawning, raycast, camera, lights, particles), and `src\advanced\`
  (custom behaviors, player states, act events, custom HAP actions, HAP
  commands, Ruby module functions, plugin messaging).
- **Logs:** NAMS writes startup, ABI version checks, and `[CustomEntity]`
  diagnostics to `<install folder>\nams\logs\nams.log` (with `nams.dll`)
  or `logs\nams.log` next to `NAMS.exe`, and each plugin's `tracing`
  output to `<plugin_name>.log` in the same folder. See
  [How to debug when something goes wrong](17_debugging.md).
