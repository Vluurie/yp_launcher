# How to write mod scripts in Ruby

A `[[mod_script]]` or drop-in `nams\scripts\*.rb` file loads a
standalone mruby script directly with no compiler. Scripts can hook
frame updates, damage, deaths, item and weapon events, hotkeys,
gameplay button presses/holds/blocks, and built-in event signals
(`ON_*`), and add localized cards (switches, sliders, steppers,
choices, buttons) to the native in-game Mod Menu, reloading live on
save.

If you want to patch an existing quest/event script (`ScriptAction`)
instead of adding a standalone script, see
[Ruby script patches](24_ruby_patches.md).

## Why Ruby (mruby)?

Mod scripting in NAMS works just like Lua mod scripting in other
titles: drop a plain text script in your mod folder, hook events, and
save to reload live with no compiler. NieR:Automata already embeds an
**mruby** VM by default for all of its built-in quest, dialogue, and
cutscene scripts, so NAMS builds directly on it instead of bolting on a
separate runtime:

- **Zero extra runtime overhead:** scripts run inside NieR:Automata's
  existing mruby VM rather than spawning a second scripting runtime or
  extra FFI layer.
- **Direct access to live scene objects, quest actions, and signals:**
  `Nams.entity`, `Nams.action`, `EntityPuid` (`tint`, `effect`,
  `light`), and `Nams.on_signal` / `Nams.send_signal` talk directly to
  NieR:Automata's quest/event system (internally called HAP) in the
  same VM.
- **One language everywhere:** everything you learn carries straight
  across standalone `[[mod_script]]` mods, `[[ruby_patch]]` edits, and
  built-in quest/event scripts (`ScriptAction`s).
- **Easy to pick up:** Ruby syntax is concise and reads like plain
  English (`do ... end` blocks, no semicolons or type boilerplate,
  built-in hashes, arrays, and `"#{var}"` string interpolation), backed
  by automatic syntax checks and live hot-reload on save.

## Quick start

### Option 1: Drop in a single `.rb` file (zero setup)

Drop any `.rb` file straight into `nams\scripts\` inside your
NieR:Automata folder, with no `mod.toml` or `.toml` wrapper required.
Saving the file reloads it live, and deleting it unloads it:

```
nams\scripts\
└── regen.rb
```

`nams\scripts\regen.rb`:

```ruby
ticks = 0

Nams.on_update do
  ticks += 1
  next unless ticks % 60 == 0

  p = Nams.player
  next unless p

  p.heal(10) if p.hp < p.max_hp
end

Nams.on_death do |ev|
  next unless ev[:killed_by_player]
  p = Nams.player
  next unless p

  p.heal(50)
  Nams.show_log("Recovered 50 HP", 180)
end

Nams.on_key(0x75) do # F6
  Nams.show_log("Scripts: #{Nams.loaded_scripts.join(', ')}")
end
```

Drop-in files register as `scripts/<relative_name>` (for example
`scripts/regen`).

### Option 2: Inside a mod folder (`entities/scripting/*.toml`)

When shipping a script inside a packaged mod (alongside `mod.toml`,
assets, or other entities), put a TOML file under `entities/scripting/`
and your `.rb` source under `scripts/` (see
[how to lay out your mod folder](02_mod_folder_layout.md)):

```
nams\mods\my_mod\
├── mod.toml
├── entities\
│   └── scripting\
│       └── regen.toml
└── scripts\
    └── regen.rb
```

`entities/scripting/regen.toml`:

```toml
[[mod_script]]
name = "regen"
file = "scripts/regen.rb"
```

You can put several `[[mod_script]]` blocks in one TOML file, or use a
single `[mod_script]` table for one script. Do not name the TOML file
with a bundle prefix such as `item_` or `quest_`, because NAMS treats
those prefixes as bundle files.

## Inline script example

For short scripts, write the Ruby source directly in `code` instead of
a separate `.rb` file:

```toml
[mod_script]
name = "hardmode"
code = """
Nams.set_player_damage_scale(2.0)
Nams.set_enemy_damage_scale(0.75)

Nams.on_signal("ON_PLAYER_DEATH") do |_val|
  Nams.log("Player defeated in hardmode")
end
"""
```

## TOML fields

| Field     | Required               | Notes                                                                                                                           |
| --------- | ---------------------- | ------------------------------------------------------------------------------------------------------------------------------- |
| `name`    | yes                    | Unique script name within the mod. Registered as `<mod_id>/<name>`.                                                             |
| `file`    | one of `file` / `code` | Relative path inside the mod folder to a `.rb` file, e.g. `"scripts/regen.rb"`. No `..` or absolute paths; must end with `.rb`. |
| `code`    | one of `file` / `code` | Inline Ruby source string. Mutually exclusive with `file`.                                                                      |
| `enabled` | no                     | Defaults to `true`. Set to `false` to disable the script without deleting it.                                                   |

## Live hot-reload and runtime rules

- **Save to reload:** Saving either the `.toml` file or the referenced
  `.rb` file syntax-checks the Ruby source, clears old hooks registered
  by that script, resets script damage modifiers, and reloads the script
  live on the scene thread. No restart is required.
- **Error isolation:** Syntax errors are reported in `logs\nams.log`
  with the file and line number without breaking other loaded scripts.
- **Thread safety:** Every callback registered through `Nams.on_*` runs
  on the scene thread.
- **When scripts are disabled:** Mod scripts are turned off
  automatically when
  `disable_content_features = true` or `ruby_patches = false` (under
  `[content]`) is set in `nams.toml` (see [nams.toml](13_nams_toml.md)).

## Hooks and callbacks

All callbacks below run on the scene thread and are cleared
automatically when the script reloads or unloads.

| Method                                          | When it runs                                                                          | Block arguments         |
| ----------------------------------------------- | ------------------------------------------------------------------------------------- | ----------------------- |
| `Nams.on_update { ... }`                        | Every frame while a playable phase is active.                                         | none                    |
| `Nams.on_scene_cleanup { ... }`                 | When leaving a scene (phase change, title screen).                                    | none                    |
| `Nams.on_damage_dealt { \|ev\| ... }`           | After damage is applied.                                                              | `Hash` (keys below)     |
| `Nams.on_death { \|ev\| ... }`                  | When an actor dies.                                                                   | `Hash` (keys below)     |
| `Nams.on_item_used { \|item_id\| ... }`         | When the player uses an item.                                                         | `item_id` (`Integer`)   |
| `Nams.on_weapon_equipped { \|weapon_id\| ... }` | When the player equips a weapon.                                                      | `weapon_id` (`Integer`) |
| `Nams.on_key(vk) { ... }`                       | Once on key-down (rising edge) for Windows virtual-key code `vk`, e.g. `0x75` for F6. | none                    |
| `Nams.on_signal(name) { \|value\| ... }`        | When event signal `name` fires (global, entity, or custom).                           | `value` (`Integer`)     |

### `on_damage_dealt` event hash keys

| Key                 | Meaning                                       |
| ------------------- | --------------------------------------------- |
| `:applied`          | Final HP removed.                             |
| `:requested`        | Damage requested before clamping/reduction.   |
| `:health_before`    | Target HP before damage.                      |
| `:health_after`     | Target HP after damage.                       |
| `:damage_scale`     | Damage scale applied to the hit.              |
| `:target_obj`       | Target object id.                             |
| `:cause_obj`        | Attacker/cause object id.                     |
| `:target_is_player` | `true` if the target is a player character.   |
| `:cause_is_player`  | `true` if the attacker is a player character. |
| `:killing_blow`     | `true` if the hit reduced the target to 0 HP. |

### `on_death` event hash keys

| Key                 | Meaning                                       |
| ------------------- | --------------------------------------------- |
| `:dying_obj`        | Object id of the actor that died.             |
| `:killer_obj`       | Object id of the killer.                      |
| `:killed_by_player` | `true` if a player character caused the kill. |
| `:player_died`      | `true` if a player character died.            |

## Event signals

NieR:Automata's quest and event system (internally called HAP) emits
named event signals whenever interactions, hacking, item pickups,
deaths, cutscenes, or scripted triggers happen. Listen to any signal
with `Nams.on_signal("NAME") { |value| ... }`, and emit your own
signals with `Nams.send_signal("NAME", value)` (`value` defaults to
`0`). Custom signals reach both quest/event conditions
(`ConditionBlock`s) and other Ruby scripts.

```ruby
Nams.on_signal("ON_GET_ITEM") do |item_id|
  Nams.log("Item acquired: #{item_id}")
  Nams.send_signal("MY_MOD_ITEM_EVENT", item_id)
end

Nams.on_signal("MY_MOD_ITEM_EVENT") do |item_id|
  Nams.show_log("Custom signal fired (#{item_id})")
end
```

### Built-in event signals

`Nams.on_signal` matches any active signal by name: global, entity,
or quest/scene signals. See the
[built-in signals reference](../scripting/_signals.md),
the [scripting API](../scripting/scripting.md),
and the [object and command methods catalog](../scripting/_methods.md)
(all 875 methods across 118 classes), or inspect live signals in the
YoRHa Protocol Script Editor.

### NAMS event signals

| Signal               | Fires when                                                                                   |
| -------------------- | -------------------------------------------------------------------------------------------- |
| `ON_ITEM_USED`       | The player uses an item.                                                                     |
| `ON_WEAPON_EQUIPPED` | The player equips a weapon.                                                                  |
| `ON_ENEMY_DEATH`     | An enemy dies.                                                                               |
| `ON_PLAYER_DEATH`    | A player character dies.                                                                     |
| `ON_FEAR_BEAT`       | Sent to the global group on each heartbeat while `Pl0000.setFearLv1`–`setFearLv4` is active. |

## Native Mod Menu (`Nams.mod_menu`)

Any script can add a card directly to NieR:Automata's native in-game
Mod Menu, supporting switches, sliders, steppers, choice lists, and
buttons with controller, mouse, and keyboard input. Saving your script
updates the menu live even while it is open.

```ruby
Nams.mod_menu("Combat Tweaks", "Live script controls") do |m|
  m.switch("Invulnerable", false, "Take zero damage.") do |on|
    Nams.set_player_invulnerable(on)
  end

  m.slider("Player Damage", 0.0, 5.0, 0.25, -> { Nams.player_damage_scale }, "x", "Incoming damage multiplier.") do |v|
    Nams.set_player_damage_scale(v)
  end

  m.stepper("Enemy Damage", [0.25, 0.5, 1.0, 2.0, 4.0], 1.0, "x") do |v|
    Nams.set_enemy_damage_scale(v)
  end

  m.choice("Difficulty Preset", ["Normal", "Hard", "Glass Cannon"], 0) do |idx|
    scales = [1.0, 2.0, 4.0]
    Nams.set_player_damage_scale(scales[idx])
  end

  m.button("Heal Full", "Restore HP to maximum.") do
    p = Nams.player
    p.hp = p.max_hp if p
  end
end
```

For every control except `button`, the `initial_or_get` argument accepts
either a plain starting value (the menu stores and updates it for you)
or a live `Proc` (`-> { ... }`) polled each frame while the menu is
open.

### Multi-language menu text

Every text field (`title`, `subtitle`, `label`, `info`, and each option
in `choice`) accepts either a plain `String` or a language `Hash` keyed
by `en`/`us`, `jp`, `fr`, `it`, `de`, `es`, `kr`, `cn`, `tw` (symbol or
string keys). Missing languages fall back to `en`:

```ruby
Nams.mod_menu(
  { en: "Combat Tweaks", de: "Kampf-Einstellungen", jp: "戦闘設定" },
  { en: "Live controls", de: "Live-Steuerung" }
) do |m|
  m.switch(
    { en: "Invulnerable", de: "Unverwundbar", jp: "無敵" },
    false,
    { en: "Take zero damage.", de: "Keinen Schaden nehmen." }
  ) { |on| Nams.set_player_invulnerable(on) }

  m.choice({ en: "Preset", de: "Stufe" }, [
    { en: "Normal", de: "Normal" },
    { en: "Hard", de: "Schwer" }
  ], 0) { |idx| Nams.set_player_damage_scale(idx == 1 ? 2.0 : 1.0) }
end
```

| Method                                                                                      | Description                                                                    |
| ------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| `Nams.mod_menu(title, subtitle = "") { \|m\| ... }`                                         | Registers or replaces this script's card in the native Mod Menu.               |
| `m.switch(label, initial_or_get = false, info = "") { \|on\| ... }`                         | On/Off toggle.                                                                 |
| `m.slider(label, min, max, step, initial_or_get = min, unit = "", info = "") { \|v\| ... }` | Continuous or stepped slider from `min` to `max`.                              |
| `m.stepper(label, steps, initial_or_get = steps[0], unit = "", info = "") { \|v\| ... }`    | Cycles through an array of numeric `steps`.                                    |
| `m.choice(label, options, initial_or_get = 0, info = "") { \|idx\| ... }`                   | Cycles through an array of string `options` (callback receives 0-based index). |
| `m.button(label, info = "") { ... }`                                                        | Action button that runs the block when confirmed.                              |
| `Nams.toggle_mod_menu`                                                                      | Opens or closes the native Mod Menu.                                           |
| `Nams.mod_menu_open?`                                                                       | Returns `true` while the Mod Menu is open.                                     |
| `Nams.mod_menu_cards`                                                                       | Returns an `Array` of active Mod Menu card titles.                             |

## Damage modifiers

These modifiers are thread-safe and reset automatically whenever scripts
reload or unload.

| Method                                | Description                                                                  |
| ------------------------------------- | ---------------------------------------------------------------------------- |
| `Nams.set_player_damage_scale(scale)` | Scales incoming damage taken by the player (`1.0` = normal, `2.0` = double). |
| `Nams.player_damage_scale`            | Returns the current player incoming damage scale.                            |
| `Nams.set_enemy_damage_scale(scale)`  | Scales incoming damage taken by enemies.                                     |
| `Nams.enemy_damage_scale`             | Returns the current enemy incoming damage scale.                             |
| `Nams.set_player_invulnerable(bool)`  | Enables or disables player invulnerability.                                  |
| `Nams.player_invulnerable?`           | Returns `true` if player invulnerability is active.                          |

## `Nams` Ruby API reference

### Player (`Nams.player`)

`Nams.player` returns a `Nams::Player` wrapper, or `nil` when no player
exists (such as on the title screen or during a load). Always check for
`nil` before calling methods on it. Any unknown method called on
`Nams.player` forwards automatically to `Nams.player_entity`, giving
direct access to all `Pl0000`, `BehaviorAppBase`, `Behavior`, and
`EntityPuid` methods (see
[Player and flight unit methods](../scripting/_methods_player.md)).

| Method                     | Description                                                 |
| -------------------------- | ----------------------------------------------------------- |
| `player.hp`                | Current HP (`Integer`).                                     |
| `player.max_hp`            | Maximum HP (`Integer`).                                     |
| `player.hp = val`          | Sets current HP.                                            |
| `player.heal(amount)`      | Adds HP up to `max_hp`.                                     |
| `player.pos`               | Returns `[x, y, z]` world coordinates.                      |
| `player.teleport(x, y, z)` | Moves the player to `(x, y, z)`.                            |
| `player.level`             | Current player level (`Integer`).                           |
| `player.puid`              | Returns the live player's `Puid` (or `nil`).                |
| `player.<Pl0000_method>`   | Calls any registered `Pl0000` / `Behavior` method directly. |

### Inventory and currency

| Method                          | Description                                       |
| ------------------------------- | ------------------------------------------------- |
| `Nams.add_item(name, count)`    | Adds `count` of item `name` to inventory.         |
| `Nams.remove_item(name, count)` | Removes `count` of item `name` from inventory.    |
| `Nams.item_count(name)`         | Returns how many of item `name` are in inventory. |
| `Nams.add_gold(amount)`         | Adds `amount` G (negative values subtract).       |
| `Nams.add_exp(amount)`          | Grants `amount` EXP.                              |

### World, camera, time scale, enemies and scene objects

| Method                                           | Description                                                                                                                                                                                                                     |
| ------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Nams.spawn(obj_name, x, y, z)`                  | Non-blocking asset load and spawn of `obj_name` (e.g. `"em0000"`) at `(x, y, z)`.                                                                                                                                               |
| `Nams.spawn_at_look(obj_name)`                   | Non-blocking spawn of `obj_name` where the camera is aiming.                                                                                                                                                                    |
| `Nams.slow_motion(scale, frames)`                | Slows time to `scale` for `frames` frames.                                                                                                                                                                                      |
| `Nams.time_scale(group = "scene")`               | Current own time scale for `"scene"`, `"player"`, `"enemy"`, or `"etc"`.                                                                                                                                                        |
| `Nams.set_time_scale(scale, group = "scene")`    | Sets own time scale (`1.0` = normal, `0.5` = half, `2.0` = double) for `"scene"`, `"player"`, `"enemy"`, or `"etc"`.                                                                                                            |
| `Nams.camera_pos`                                | Current camera eye position `[x, y, z]`.                                                                                                                                                                                        |
| `Nams.camera_target`                             | Current camera look-at target `[x, y, z]`.                                                                                                                                                                                      |
| `Nams.camera_fov`                                | Current vertical camera field of view in degrees (`Float`, or `nil`).                                                                                                                                                           |
| `Nams.set_camera_fov(deg, seconds = 1.0)`        | Overrides vertical FOV in degrees for `seconds` seconds (call inside `on_update` for a persistent slider).                                                                                                                      |
| `Nams.set_camera_distance(dist, seconds = 1.0)`  | Overrides follow camera orbit distance for `seconds` seconds.                                                                                                                                                                   |
| `Nams.set_camera_pos(x, y, z, seconds = 1.0)`    | Overrides camera eye position for `seconds` seconds.                                                                                                                                                                            |
| `Nams.set_camera_target(x, y, z, seconds = 1.0)` | Overrides camera look-at point for `seconds` seconds.                                                                                                                                                                           |
| `Nams.reset_camera`                              | Resets the camera behind the followed character.                                                                                                                                                                                |
| `Nams.enemy_count`                               | Number of living enemies currently in the scene (`Integer`).                                                                                                                                                                    |
| `Nams.enemies`                                   | Array of living enemies sorted by distance: `{ :name, :hp, :max_hp, :x, :y, :z, :dist }`.                                                                                                                                       |
| `Nams.phase`                                     | Returns the active phase group number (`Integer`).                                                                                                                                                                              |
| `Nams.subphase_id`                               | Returns the active subphase id (`Integer`).                                                                                                                                                                                     |
| `Nams.load_jump(phase, subphase_id)`             | Jumps to the matching `(phase, subphase_id)`.                                                                                                                                                                                   |
| `Nams.entity(hex_id)`                            | Looks up a placed scene entity by hex scene id and returns an `EntityPuid` (or `nil`).                                                                                                                                          |
| `Nams.action(hex_id)`                            | Looks up a quest/event action by hex id and returns an `Action` (or `nil`).                                                                                                                                                     |
| `Nams.player_entity`                             | Returns the live player's `EntityPuid` (or `nil`), supporting all `Pl0000` / `Behavior` methods directly.                                                                                                                       |
| `Nams.scene_entity(alias)`                       | Resolves a named scene entity alias (`"player"`, `"buddy"`, `"partner"`, `"buddy_9S"`, etc.) to an `EntityPuid` or `nil`.                                                                                                       |
| `Nams.state_object(name)`                        | Resolves a singleton state object (`"@MISC"`, `"@SCENE"`, `"@SceneState"`, `"@FastTravel"`, `"@Quest"`, `"@SAVE"`, `"@INPUT"`, `"@TalkMan"`, `"@EnemySet"`, `"@Continue"`, `"@pf30"`, `"@ScenePos"`) to a `Puid` or `nil`.        |
| `Nams.global`                                    | Returns the global group `Puid`.                                                                                                                                                                                                |
| `target.send_command(cmd, *args)`                | Invokes any registered `Class.method` command, short method name, or state label (`"ENABLE"`, `"DISABLE"`, `"RESET"`) on an `EntityPuid`, `Action`, `Puid`, or `Nams.player`. Returns `Integer` on success or `nil` on failure. |
| `Nams.call_command(target, cmd, *args)`          | Module-level equivalent of `target.send_command(cmd, *args)`.                                                                                                                                                                   |

All **875** registered methods (869 built-in + 6 NAMS custom) across **118** classes are documented with signatures, argument formats, and verified behavior in [Object and command methods](../scripting/_methods.md).

### HUD, logging, audio and input

| Method                                        | Description                                                                                          |
| --------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `Nams.log(msg)`                               | Writes `msg` to `logs\nams.log`.                                                                     |
| `Nams.show_log(text, frames = 240, icon = 0)` | Shows a HUD log notification for `frames` frames with optional `icon` id.                            |
| `Nams.play_se(name)`                          | Plays sound effect `name`.                                                                           |
| `Nams.key_down?(vk)`                          | Returns `true` while Windows virtual-key code `vk` is held down.                                     |
| `Nams.button_down?(name)`                     | Returns `true` while gameplay button `name` is held (keyboard, mouse, or controller).                |
| `Nams.press_button(name)`                     | Triggers a 1-frame gameplay button press (works for both keyboard/mouse and controller play).        |
| `Nams.hold_button(name, on = true)`           | Continuously holds (`true`) or releases (`false`) gameplay button `name` until released or reloaded. |
| `Nams.block_button(name, on = true)`          | Blocks (`true`) or unblocks (`false`) gameplay button `name` until unblocked or reloaded.            |
| `Nams.clear_buttons`                          | Clears all active script button holds and blocks.                                                    |
| `Nams.loaded_scripts`                         | Returns an `Array` of active `<mod_id>/<name>` script identifiers.                                   |

Supported gameplay button names (case-insensitive): `"light"` (`"light_attack"`),
`"heavy"` (`"heavy_attack"`), `"jump"`, `"interact"` (`"use"`), `"pod"` (`"pod_program"`),
`"lock_on"` (`"lockon"`), `"shoot"` (`"pod_fire"`), `"dash"` (`"dodge"`, `"evade"`),
`"switch_weapon"` (`"switch_ws"`), `"next_pod"`, `"prev_pod"`. All script holds and blocks
reset automatically when scripts reload or unload.

### Outfits and visuals (`Nams` and `EntityPuid`)

| Method                                                                          | Description                                                                                                      |
| ------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `Nams.equip_outfit_mod(folder)`                                                 | Equips the outfit mod from `folder`.                                                                             |
| `Nams.unequip_outfit_mod`                                                       | Removes the equipped outfit mod.                                                                                 |
| `entity.tint(argb_hex)`                                                         | Tints an `EntityPuid` returned by `Nams.entity(hex_id)` using an ARGB hex color string (e.g. `"#ffff4444"`).     |
| `entity.effect(effect_id)`                                                      | Attaches looping core effect `effect_id` to an `EntityPuid` (`effect_off(effect_id)` / `effects_off` to remove). |
| `entity.light(rgb_hex, intensity = 15.0, inner = 1.0, outer = 0.5, bone = nil)` | Attaches a point light to an `EntityPuid` (`light_off` to remove).                                               |

## Troubleshooting and log lines

All loader and script messages go to `<install folder>\nams\logs\nams.log`
(with `nams.dll`) or `logs\nams.log` next to `NAMS.exe` (see
[How to debug when something goes wrong](17_debugging.md)).

- **Check that the script loaded:** Inspect `logs\nams.log` for the hot
  register line after saving:
  ```
  [NAMS] hot register <file>: <n> registered, <n> failed, <n> purged
  ```
  You can also check `Nams.loaded_scripts` from a hotkey or log line to
  confirm `<mod_id>/<name>` is active.
- **TOML or field rejected (`[Native] <file> [mod_script]: ...`):**
  - `name` is missing or duplicated within the same mod.
  - Both `file` and `code` are set, or neither is set.
  - `file` uses `..`, an absolute path, does not end in `.rb`, or points
    to a missing file.
- **Ruby syntax error:** Logged with the file path and line number when
  the script loads or reloads. Fix the syntax error and save; other
  scripts keep running in the meantime.
- **Script does nothing at all:**
  - Verify `enabled` is not `false`.
  - Check `nams\nams.toml`: both `disable_content_features = true` and
    `ruby_patches = false` under `[content]` disable mod scripts
    (changing either requires a restart; see
    [nams.toml](13_nams_toml.md)).
  - Ensure the TOML filename does not start with an entity bundle prefix
    like `item_` or `quest_`.
  - Guard `Nams.player` against `nil` (`p = Nams.player; next unless p`)
    so callbacks do not fail on title or loading screens.
