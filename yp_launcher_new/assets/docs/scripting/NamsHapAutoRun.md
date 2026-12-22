# NamsHapAutoRun

Scriptable NAMS custom HAP action (`code = 0x721aba8d`) that drives movement, fast travel, dialogue, inputs, interactions, combat, hacking, inventory, scene states, and waits through an ordered list of waypoints.

Registered automatically by NAMS at startup, so any HAP list, quest package, or Script Editor graph can place it.

> **Save isolation:** While any `NamsHapAutoRun` action is running, NAMS redirects save-file paths (`GameData.dat`, `SystemData.dat`, `SlotData_*.dat`) to an isolated directory so automated sequences never overwrite player saves.

## States

| State | State value | Meaning |
| --- | --- | --- |
| `RUN` | `0`-based waypoint index | Actively running the waypoint at this index. |
| `DONE` | `0` | All waypoints finished, or `condition` evaluated true. |
| `TIMEOUT` | `0`-based waypoint index | Overall `timeOut` or per-step `stepTimeout` expired on this waypoint. |
| `FAILURE` | `0` | A waypoint received invalid arguments or failed to resolve a required target (such as an unknown travel point or subphase). |

On `DONE`, `TIMEOUT`, `FAILURE`, reset, clear, disable, or suspend, `NamsHapAutoRun` releases its virtual pad lease and restores any `gameSpeed`, `fpsUncap`, or `targetFps` overrides.

Mark the action blocking ([attribute](02_action.md) `0x8`) if later actions in the list should wait until it finishes.

## Action fields

| XML field | Type | Default | Description |
| --- | --- | --- | --- |
| `waypoints` | list of `AutoRunWaypoint` | empty | Ordered sequence of steps (`<size>` followed by `<value>` records). |
| `timeOut` | `f32` | `30.0` | Total wall-clock timeout in seconds for the whole run (`<= 0` disables). |
| `autoDismissPopups` | `bool` | `false` | Automatically dismisses popup dialogs while running. |
| `gameSpeed` | `f32` | `0.0` | Temporary timescale override while running (`> 0.0` enables). |
| `fpsUncap` | `bool` | `false` | Temporarily uncaps frame rate while running. |
| `targetFps` | `f32` | `0.0` | Temporary FPS cap override (`> 0.0`; takes precedence over `fpsUncap`). |
| `condition` | `MultiConditionMixin` | empty | Optional stop condition (`Stop Condition`). When met during `RUN`, finishes immediately with `DONE`. |

## Target kinds (`targetKind`)

| Value | Name | Meaning |
| ---: | --- | --- |
| `0` | `Point` | World coordinate in `point`. |
| `1` | `Layout` | Layout record ID in `targetId`. |
| `2` | `Area` | Action area center for action ID `targetId`. |
| `3` | `Action` | Live entities owned by action ID `targetId`. |
| `4` | `Entity` | Raw live `EntityHandle` in `targetId`. |
| `5` | `Group` | HAP group ID in `targetId`. |

## Waypoint fields (`AutoRunWaypoint`)

| XML field | Type | Default | Used by |
| --- | --- | --- | --- |
| `type` | `u32` (`AutoRunWaypointType`) | `0` (`Move`) | All steps. |
| `point` | `vec3` (`x y z`) | `0 0 0` | `Move`, `Jump`, `DoubleJump`, `Teleport`, `Input` (`x, y` = left stick). |
| `speed` | `f32` | `1000.0` | `Move`, `Jump`, `DoubleJump` stick magnitude. |
| `dist` | `f32` | `0.5` | Arrival radius (`Move`/`Jump`/`DoubleJump`), teleport threshold (`Follow`), or search radius (`Defeat`, `Pick`, `Access`; `Pick`/`Access` default to `30.0` when `<= 0`). |
| `press1` | `i32` | `30` | First jump hold frames (`Jump`/`DoubleJump`), or pulse hold frames (`Input`). |
| `press2` | `i32` | `30` | Second jump hold frames (`DoubleJump`), or post-press wait frames (`Input`). |
| `offset` | `vec3` (`x y z`) | `0 0 0` | Position offset (`Teleport`, `Follow`), or right stick `[x, y]` (`Input`). |
| `rotation` | `vec3` (`x y z`) | `0 0 0` | Target Euler rotation for `Teleport` when `useRotation` is `true`. |
| `useRotation` | `bool` | `false` | Apply `rotation` during `Teleport`. |
| `targetKind` | `u32` (`AutoRunTargetKind`) | `0` (`Point`) | Target resolution for `Teleport`, `Defeat`, `Pick`, `SetHealth`, `Access`, `Hack`, `Wait`. |
| `targetId` | `u32` (hex/int) | `0` | Layout, action, entity, group, room, or item ID. |
| `name` | `string` | `""` | Travel codename (`FastTravel`), alias/object filter (`Talk`), dialog symbol (`Dialog`), subphase name (`PhaseJump`), scene state (`SceneState`, `Wait`, `Follow`, dynamic stop), or phase name (`Wait` with `text = "phase"`). |
| `text` | `string` | `""` | Signal name (`Talk`), dialog skip mode (`Dialog`), comma-separated key list (`Input`), target state name (`SignalAction`, `Wait`, `Follow`, dynamic stop), wait mode (`Wait`), inventory subcommand (`Inventory`), or save subcommand (`SaveData`). |
| `filter` | `string` | `""` | Dynamic entity matcher for `Defeat`, `Pick`, and `Access` when `targetId == 0`: `"class:<ClassName>"`, `"object:<objName>"`, or `""` (drops only, for `Pick`). |
| `value` | `i32` | `0` | Health (`SetHealth`), state value (`SignalAction`), phase-jump mode (`PhaseJump`), gold/item quantity (`Inventory`), mail number (`ReadMail`), kill count (`SaveData`), or stop-condition action ID (`Follow`, dynamic stop). |
| `choice` | `i32` | `-1` | 0-based dialog selection index (`Dialog`, `>= 0`), or elevator floor index (`Wait` with `text = "elevator_open"`). |
| `buttons` | `u32` | `0` | Gamepad button bitmask for `Input`. |
| `set` | `bool` | `true` | Desired boolean state (`SceneState`, `Wait`, `Follow`, dynamic stop, `SaveData` `unlock_enemy_list`). |
| `dismissPopup` | `bool` | `false` | Dismiss popups and wait 15 quiet frames (`Dialog`). |
| `toggle` | `bool` | `false` | Toggle after wait (`Input`), or keep maximum kill count (`SaveData` `set_kill_count`). |
| `waitSelection` | `bool` | `false` | Wait until a dialog selection prompt opens (`Wait`). |
| `delaySeconds` | `f32` | `0.0` | Fixed step wait in seconds (`Wait`, fallback when no other wait condition is set). |
| `stepTimeout` | `f32` | `0.0` | Per-waypoint wall-clock timeout in seconds (`<= 0` uses only `timeOut`). |

## Waypoint types (`type`)

### Movement and travel

| `type` | Name | Behavior and fields |
| ---: | --- | --- |
| `0` | `Move` | Steers the controlled character toward `point` with stick magnitude `speed` until horizontal XZ distance `<= dist`. |
| `1` | `Jump` | Steers toward `point` while holding jump (`PAD_A_CROSS`) for `press1` frames (scaled by timescale). Finishes at horizontal distance `<= dist`. |
| `2` | `DoubleJump` | Steers toward `point` with jump held for `press1` frames, a 10-frame gap, then a second jump held for `press2` frames. Finishes at horizontal distance `<= dist`. |
| `3` | `Teleport` | Teleports the controlled actor to `point + offset` when `targetKind == Point` or `targetId == 0`; otherwise resolves `Layout` (`targetId`) or `Area` (`targetId`) world position plus `offset`. Applies `rotation` when `useRotation` is `true`. |
| `4` | `FastTravel` | Starts fast travel to codename `name`, waits for the transition to settle, and waits until post-travel input lockout clears (capped at 1.0 s). Fails on empty or unknown codename. |
| `15` | `PhaseJump` | Jumps to subphase `name` (optionally disambiguated by phase group `targetId`). `value`: `0` = loading screen, `1` = no loading screen, `2` = in-place. Fails if subphase is missing or ambiguous. |
| `21` | `Follow` | Polls every 0.1 s and teleports the player to layout `targetId + offset` whenever farther than `dist` (or every poll if `dist <= 0`), until the stop condition holds: scene state `name == set`, action `value` in state `text`, or layout `targetId` in state `text`. |

### Dialogue, input, and interaction

| `type` | Name | Behavior and fields |
| ---: | --- | --- |
| `5` | `Talk` | Waits until dialogue/menus are idle, finds layout `targetId` (or nearest spawned layout matching alias/object name `name`), and sends signal `text` (defaults to `"ON_TALK"`). |
| `6` | `Dialog` | Optionally sets dialog skip mode via `text` (`""` = unchanged, `"off"`, `"all"`, or `"until"` with symbol `name`), answers selection `choice` when `>= 0`, and when `dismissPopup` is `true` auto-dismisses popups and waits 15 quiet frames. |
| `7` | `Input` | Runs a virtual input pulse: gamepad bitmask `buttons`, comma-separated keys in `text`, left stick `[point.x, point.y]`, right stick `[offset.x, offset.y]`, held for `press1` frames, followed by `press2` wait frames (optional `toggle` after wait). Supported key names: `w`, `a`, `s`, `d`, `q`, `e`, `r`, `f`, `m`, `i`, `c`, `1`, `2`, `3`, `4`, `space`, `shift`, `ctrl`, `alt`, `escape`, `enter`, `tab`, `backspace`, `up`, `down`, `left`, `right`, `pageup`, `pagedown`. |
| `9` | `Pick` | With `targetId != 0`, picks `BehaviorSetItem` or accesses `BehaviorDropItem` targets from `targetKind`/`targetId`. With `targetId == 0`, scans live entities matching `filter` (default: all `BehaviorDropItem`) within `dist` (default `30.0`) once or in a loop until a dynamic stop condition is met. |
| `17` | `Access` | With `targetId != 0`, calls `on_access()` (or elevator `access_door` for `Ba0202`) on targets from `targetKind`/`targetId`. With `targetId == 0`, scans live entities matching `filter` (`class:...` or `object:...`) within `dist` (default `30.0`) once or until a dynamic stop condition is met. |
| `18` | `ReadMail` | Marks mail index `value` (`>= 0`) as read once the mail system is ready. |

### Combat and hacking

| `type` | Name | Behavior and fields |
| ---: | --- | --- |
| `8` | `Defeat` | With `targetId != 0`, defeats `EmBase`, `HackingEnemy`, or `Em4000Core` targets from `targetKind`/`targetId` (for `Action` targets, continues until all pending/queued enemies in that action or `EnemyGenerator` are cleared). With `targetId == 0`, dynamically defeats live entities matching `filter` (`class:...` or `object:...`), optionally within `dist`, once or until a dynamic stop condition is met. |
| `10` | `SetHealth` | Sets HP to `value` on all `BehaviorAppBase` targets from `targetKind`/`targetId`. |
| `19` | `Hack` | Starts hacking on the first valid non-player target from `targetKind`/`targetId`. |
| `20` | `ClearHacking` | Defeats active hacking enemies while a hacking session is running and finishes once the hacking session exits. |

### World, scripting, inventory, and waits

| `type` | Name | Behavior and fields |
| ---: | --- | --- |
| `11` | `SignalAction` | Sets state `text` with state value `value` on action `targetId`. |
| `12` | `StopCutscene` | Stops the cutscene on action `targetId`, or skips active cutscenes globally when `targetId == 0`. |
| `13` | `SceneState` | Sets (`set = true`) or clears (`set = false`) scene state `name`. |
| `14` | `Wait` | Waits for the first configured condition (checked in order): `text = "phase"` matching `name`; scene state `name == set`; `waitSelection = true` (dialog choice prompt open); `targetKind = Layout` with `targetId` in state `text` (`CREATED`, `EMPTY`, `LOADING`, `LOADED`, `STAY`, `ON_HOLD`, `DEAD`, `TERMINATED`, `ERR`); `targetKind = Group` with `targetId` active `== set`; `text = "map_ready"`; `text = "room"` with `targetId` matching room ID and map ready; `text = "elevator_open"` for floor `choice`; action `targetId` in state `text`; `text = "dialog_idle"`; or `delaySeconds` elapsed. |
| `16` | `Inventory` | Gold commands (`text`): `"get_gold"` (waits until gold `>= value`), `"add_gold"` (adds `value`), `"set_gold"` (sets gold to `value`). Item commands (`targetId` = item ID, `value` = quantity): `"add"`, `"remove"`, `"require"` / `"get"` (waits until count `>= value`). |
| `22` | `SaveData` | `"set_kill_count"`: sets total enemy kill count to `value` (or `max(current, value)` when `toggle = true`). `"unlock_enemy_list"`: sets all Unit Data enemy unlock flags (`set = true`) or clears them (`set = false`). |

### Dynamic stop conditions (`Defeat`, `Pick`, `Access` with `targetId == 0`)

When `targetId == 0`, these steps stop as soon as one matching entity is handled unless a stop condition is provided:

- `text = "phase"` with `name` non-empty: loops until the active phase name matches `name`.
- `value != 0` with `text` non-empty: loops until action ID `value` enters state `text`.
- `name` non-empty: loops until scene state `name` matches `set`.

## Example XML

```xml
<action>
	<code str="NamsHapAutoRun">0x721aba8d</code>
	<name>auto_run_sequence</name>
	<id>0x7a510001</id>
	<attribute>0x8</attribute>
	<timeOut>45</timeOut>
	<autoDismissPopups>1</autoDismissPopups>
	<waypoints>
		<size>3</size>
		<value>
			<type>0</type>
			<point>120.0 10.0 340.0</point>
			<speed>1000</speed>
			<dist>1.0</dist>
		</value>
		<value>
			<type>5</type>
			<targetKind>1</targetKind>
			<targetId>0x12345678</targetId>
			<text>ON_TALK</text>
		</value>
		<value>
			<type>14</type>
			<name>my_quest/STEP_1</name>
			<set>1</set>
			<stepTimeout>15</stepTimeout>
		</value>
	</waypoints>
</action>
```
