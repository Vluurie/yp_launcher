# State object methods

Part of the [Object and command methods](_methods.md) reference (91 methods across 12 classes).

Methods on singleton state objects (`@MISC`, `@SCENE`, `@SceneState`, `@FastTravel`, `@Quest`, `@SAVE`, `@INPUT`, `@TalkMan`, `@EnemySet`, `@Continue`, `@pf30`). Reach any state object in Ruby with `Nams.state_object("@NAME")`. Entries marked `send_command` are not in the direct `method_missing` table and are called with `target.send_command(...)` or `Nams.call_command(target, ...)`.

## Classes on this page

- [MiscState](#miscstate) (34) — `Nams.state_object("@MISC")`
- [ScrollMap](#scrollmap) (31) — `Nams.state_object("@SCENE")`
- [SceneStateSystem](#scenestatesystem) (5) — `Nams.state_object("@SceneState")`
- [FastTravel](#fasttravel) (4) — `Nams.state_object("@FastTravel")`
- [QuestState](#queststate) (4) — `Nams.state_object("@Quest")`
- [SaveState](#savestate) (3) — `Nams.state_object("@SAVE")`
- [cPf30](#cpf30) (2) — `Nams.state_object("@pf30")`
- [EnemySetState](#enemysetstate) (2) — `Nams.state_object("@EnemySet")`
- [InputState](#inputstate) (2) — `Nams.state_object("@INPUT")`
- [TalkMan](#talkman) (2) — `Nams.state_object("@TalkMan")`
- [ContinueState](#continuestate) (1) — `Nams.state_object("@Continue")`
- [StateObject](#stateobject) (1) — Any `@StateObject` receiver

## MiscState

RTTI type: `hap::MiscState` · Methods: 34 · Receiver: `Nams.state_object("@MISC")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addItem(int, int) -> void` | direct / `send_command` | `item_id` (`int`): item ID to add; `amount` (`int`): quantity to add | void | Adds the specified quantity of an item to the player item manager via `SceneInit_PlayerRelStruct::AddItem`. |
| `callBgm(HashedString) -> void` | direct / `send_command` | `name` (`HashedString`): background music name string | void | Calls `call_background_music` with the hashed string's text (or an empty string if unset) and a zero second argument. |
| `callSe(HashedString) -> void` | direct / `send_command` | `name` (`HashedString`): sound effect name string | void | Calls `PlaySound` with the hashed string's text (or an empty string if unset) and a zero second argument. |
| `canSellArchive() -> bool` const | direct / `send_command` | none | `bool`: true when `ArchiveItemsManager::can_sell` returns non-zero | Checks whether archive items can be sold by querying `ArchiveItemsManager::can_sell` on the archive items manager. |
| `DISP_CK(DISP_FLAG) -> int` const | `send_command` only | `flag` (`DISP_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `DISP_OFF(DISP_FLAG) -> void` | `send_command` only | `flag` (`DISP_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `DISP_ON(DISP_FLAG) -> void` | `send_command` only | `flag` (`DISP_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `GAME_CK(GAME_FLAG) -> int` const | direct / `send_command` | `flag` (`GAME_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `GAME_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `GAME_OFF(GAME_FLAG) -> void` | direct / `send_command` | `flag` (`GAME_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `GAME_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `GAME_ON(GAME_FLAG) -> void` | direct / `send_command` | `flag` (`GAME_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `GAME_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `getQuestClearRate(unsigned int) -> unsigned int` const | direct / `send_command` | unsigned int state: quest state or category identifier passed to QuestManager::getQuestClearRateRounded. | unsigned int: rounded quest completion rate. | Delegates to `QuestManager::getQuestClearRateRounded` for the given quest state or category and returns the rounded completion rate. |
| `getSaveData(HashedString) -> int` const | direct / `send_command` | `key` (`HashedString`): key string hashed with CRC32 to look up the entry | `int`: 32-bit integer value read from the matching entry, or `0` if not found | Computes the CRC32 of the key string (or an empty string if unset) and binary-searches a global sorted table for a matching entry. If found, invokes the entry's getter callback to fetch a temporary object, reads a 32-bit integer from it, and releases the temporary object; otherwise returns `0`. |
| `isAllMaxLvWp() -> bool` const | direct / `send_command` | none | bool: true if every weapon in WEAPON_INFO_TABLE is owned and all non-category-5 weapons are at level 4; false otherwise. | Scans all 80 weapon slots in the player inventory against `WEAPON_INFO_TABLE` to check whether every registered weapon is owned and upgraded to level 4. Weapons with category `5` are exempt from the level 4 requirement. |
| `isAnyLvWeapon(int) -> bool` const | direct / `send_command` | int level: exact weapon level to search for in the player inventory. | bool: true if the 0x655 check returns false and at least one weapon slot matches level; false otherwise. | First checks `PlayerInventory::is_all_max_level` with argument `0x655`, returning `false` if that check succeeds. Otherwise scans all 80 weapon slots in the player inventory and returns `true` if any weapon's level equals the requested level. |
| `isTool() -> bool` const | direct / `send_command` | none | `bool`: always `false` | Always returns `false`. |
| `notice(HashedString, float) -> void` | direct / `send_command` | `arg1` (`HashedString`): unused; `arg2` (`float`): unused | void | No-op; ignores both arguments and returns immediately. |
| `resetSuspendGA(unsigned int, HashedString) -> void` | direct / `send_command` | unsigned int zoneNo: room or zone ID to match in the map filter table; HashedString filterName: graphic adjustment filter name to resume (treated as an empty string if null). | void | Finds the active map filter entry matching the specified room/zone ID and clears `suspend` (`false`) on every `GraphicAdjustInfo` filter whose name matches, resuming those graphic adjustments. |
| `save() -> void` | direct / `send_command` | none | void | Retrieves the current save slot ID with `GetCurSlotId` and saves state to that slot via `SaveGameState`. |
| `seamless_off() -> void` | direct / `send_command` | none | void | Sets the scripted grid load manager's requested grids to `GRIDS_NONE` and calls `Begin` on it. |
| `seamless_on() -> void` | direct / `send_command` | none | void | Calls `End` on the scripted grid load manager. |
| `setOnJetCoaseter(int) -> void` | direct / `send_command` | `arg1` (`int`): unused | void | No-op; ignores its argument and returns immediately. |
| `setOnJetCorsterIgnore() -> void` | direct / `send_command` | none | void | Writes the float constant `0.2` into two adjacent 32-bit global variables with no other side effects. |
| `setSaveData(HashedString, int) -> void` | direct / `send_command` | `key` (`HashedString`): key string hashed with CRC32 to look up the entry; `value` (`int`): integer value wrapped into an `Int` variant for the setter | void | Wraps the integer argument in an `Int` variant, computes the CRC32 of the key string (or an empty string if unset), and binary-searches a global sorted table for a matching entry. If found, invokes the entry's setter callback with the variant, then releases the variant. |
| `setSuspendGA(unsigned int, HashedString) -> void` | direct / `send_command` | unsigned int zoneNo: room or zone ID to match in the map filter table; HashedString filterName: graphic adjustment filter name to suspend (treated as an empty string if null). | void | Finds the active map filter entry matching the specified room/zone ID and sets `suspend` (`true`) on every `GraphicAdjustInfo` filter whose name matches, suspending those graphic adjustments. |
| `setvar(HashedString, HashedString) -> bool` | direct / `send_command` | HashedString name: hashed name of the scenario flag or HAP variant; HashedString value: hashed string value to assign. | bool: true if the variable was found and updated; false if not found or the value could not be applied. | Looks up a variable by hashed name in the scenario boolean flags table first, and falls back to the HAP variant map if not found. Scenario flags are set to `true` or `false` when the value string matches one of four recognized boolean CRCs; HAP variants are updated from the value string. |
| `STA_CK(STA_FLAG) -> int` const | `send_command` only | `flag` (`STA_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `STA_OFF(STA_FLAG) -> void` | `send_command` only | `flag` (`STA_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `STA_ON(STA_FLAG) -> void` | `send_command` only | `flag` (`STA_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `STP_CK(STP_FLAG) -> int` const | direct / `send_command` | `flag` (`STP_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `STP_FLAG` bitset using MSB-first 32-bit word indexing. |
| `STP_OFF(STP_FLAG) -> void` | direct / `send_command` | `flag` (`STP_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `STP_FLAG` bitset using MSB-first 32-bit word indexing. |
| `STP_ON(STP_FLAG) -> void` | direct / `send_command` | `flag` (`STP_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `STP_FLAG` bitset using MSB-first 32-bit word indexing. |
| `suspendLayout(HashedString, bool) -> void` | direct / `send_command` | `name` (`HashedString`): layout name string; `suspend` (`bool`): boolean flag forwarded to `suspendLayout` | void | Calls global `suspendLayout` with the hashed string's text (or an empty string if unset) and the boolean flag. |
| `transportByEvent(bool, Hw::cVec4) -> void` | direct / `send_command` | bool flag: boolean option stored on g_LoopElevatorManager; Hw::cVec4 vec: vector copied into g_LoopElevatorManager. | void | Queues an event transport request on `g_LoopElevatorManager` by enabling its pending flag, storing the boolean parameter, resetting its state field to `0`, and copying the provided `Hw::cVec4` vector. |
| `unlockAchievement(unsigned int) -> void` | direct / `send_command` | `achievement_id` (`unsigned int`): non-zero achievement identifier formatted in hex and parsed as base 10; `0` does nothing | void | If `achievement_id` is non-zero, formats it as hexadecimal, interns it, parses it back in base 10, and subtracts `Vestiges of Prosperity`. If the adjusted ID is below `Treacherous Blade` and non-negative, calls `Achievement::set` for each ID from `Resuscitated Body` through that ID in steps of `Vestiges of Prosperity`; otherwise calls `Achievement::set` once for that ID. |

## ScrollMap

RTTI type: `hap::ScrollMap` · Methods: 31 · Receiver: `Nams.state_object("@SCENE")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `changeNextMap() -> void` | direct / `send_command` | none | void | Calls changeNextMap on the global ScrollMapManager. |
| `getScrollNo() -> int` const | direct / `send_command` | none | `int`: current `scroll_no` field from the scroll map manager | Returns the current `scroll_no` integer stored in the scroll map manager. |
| `offLoop() -> void` | direct / `send_command` | none | void | Ignores the action instance and calls offLoopInner on a global scroll-map state object. |
| `setCam_Behind() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamBehind` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_BehindBack() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamBehindBack` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_BehindBoost() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamBehindBoost` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_Change() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamChange` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_Quater() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamQuater` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_QuaterBack() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamQuaterBack` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_Side() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamSide` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_Top() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamTop` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_TopBack() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamTopBack` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setCam_TopFall() -> void` | direct / `send_command` | none | void | Sets the active player character's camera state to `CamTopFall` (with third argument `0`) via `Pl0000::setCam_State`. Does nothing if no player character is active. |
| `setEnd() -> void` | direct / `send_command` | none | void | Sets the global `SCROLL_MAP_ACTIVE` flag to `false`. |
| `setFlightMode_Fighter() -> void` | direct / `send_command` | none | void | Calls `Pl0000::SetFlightModeFighter` with `false` on the active player character. Does nothing if no player character is active. |
| `setFlightMode_FighterReset() -> void` | direct / `send_command` | none | void | Calls `Pl0000::SetFlightModeFighter` with `true` on the active player character. Does nothing if no player character is active. |
| `setFlightMode_Robot() -> void` | direct / `send_command` | none | void | Calls `Pl0000::SetFlightModeRobot` with `false` on the active player character. Does nothing if no player character is active. |
| `setFlightMode_RobotReset() -> void` | direct / `send_command` | none | void | Calls `Pl0000::SetFlightModeRobot` with `true` on the active player character. Does nothing if no player character is active. |
| `setGateAnimSpd(float) -> void` | direct / `send_command` | `gate_anim_speed` (`float`): gate animation speed written to the scroll map manager | void | Stores the provided float value into the scroll map manager's `gate_anim_speed` field. |
| `setObjYInter_Ess(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_obj_interpolation | void | Configures object Y-axis interpolation on the global ScrollMapManager in ESS mode via set_obj_interpolation. |
| `setObjYInter_Minus(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_obj_interpolation | void | Configures object Y-axis interpolation on the global ScrollMapManager in MINUS mode via set_obj_interpolation. |
| `setObjYInter_Norm(float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float): interpolation parameters forwarded to set_obj_interpolation | void | Configures object Y-axis interpolation on the global ScrollMapManager in NORM mode via set_obj_interpolation, passing 0.0 for the third float parameter. |
| `setObjYInter_Plus(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_obj_interpolation | void | Configures object Y-axis interpolation on the global ScrollMapManager in PLUS mode via set_obj_interpolation. |
| `setPause(int) -> void` | direct / `send_command` | pause (int): integer argument forwarded to the scroll-map manager's setPause | void | Calls setPause on the global ScrollMapManager, forwarding the given integer argument along with a fixed third argument of 1. |
| `setStart() -> void` | direct / `send_command` | none | void | Sets the global `SCROLL_MAP_ACTIVE` flag to `true`. |
| `setWorldSpd(float, float) -> void` | direct / `send_command` | `abs_speed` (`float`): float stored into `scroll_speed_interp_factor` in the decompiled C (exact register mapping with `target_scroll_speed` is obscured); `speed_` (`float`): second float argument (exact register mapping is obscured in the decompiled C) | void | Writes the negative absolute value (`-\|x\|`) of a float input to the scroll map manager's `target_scroll_speed` field and writes `abs_speed` to `scroll_speed_interp_factor`. Exact argument-to-register mapping of the two floats is obscured in the decompiled C. |
| `setWorldYInter_Ess(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_interpolation | void | Configures world Y-axis interpolation on the global ScrollMapManager in ESS mode via set_interpolation. |
| `setWorldYInter_Minus(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_interpolation | void | Configures world Y-axis interpolation on the global ScrollMapManager in MINUS mode via set_interpolation. |
| `setWorldYInter_Norm(float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float): interpolation parameters forwarded to set_interpolation | void | Configures world Y-axis interpolation on the global ScrollMapManager in NORM mode via set_interpolation, passing 0.0 for the third float parameter. |
| `setWorldYInter_Plus(float, float, float) -> void` | direct / `send_command` | arg1 (float), arg2 (float), arg3 (float): interpolation parameters forwarded to set_interpolation | void | Configures world Y-axis interpolation on the global ScrollMapManager in PLUS mode via set_interpolation. |
| `skipScroll(int, int) -> void` | direct / `send_command` | arg1 (int), arg2 (int): section parameters forwarded to SetSection | void | Calls SetSection on the global ScrollMapManager, forwarding both integer arguments. |

## SceneStateSystem

RTTI type: `hap::scene_state::SceneStateSystem` · Methods: 5 · Receiver: `Nams.state_object("@SceneState")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `clear() -> void` | direct / `send_command` | none | void | Clears all entries in `active_scene_states` via `clear_states` and refreshes HAP state via `update_hap_state`. |
| `clearGroup(HashedString) -> void` | direct / `send_command` | groupName (HashedString): hashed scene-state group name to remove | void | Removes every entry in the active scene-state list whose group name CRC matches the given hashed string and releases their string references. Always refreshes HAP state afterward via update_hap_state. |
| `has(hap::SceneStateName) -> bool` const | direct / `send_command` | `state_name` (`hap::SceneStateName`): state name (`ステート名`) to look up by CRC | `bool`: true if a matching scene state is active, false otherwise | Checks whether the given scene state name is currently present in `active_scene_states` by looking up its CRC. |
| `reset(hap::SceneStateName) -> bool` | direct / `send_command` | sceneStateName (hap::SceneStateName): full scene-state name to remove | bool: true if the scene state was active and removed, false if it was not found | Binary-searches the active scene-state list for the specified scene-state name; if present, removes it, refreshes HAP state via update_hap_state, and returns true. Returns false without refreshing HAP state if the scene state is not active. |
| `set(hap::SceneStateName) -> bool` | direct / `send_command` | `scene_state` (`hap::SceneStateName`): scene state name to activate | `bool`: true if the scene state was already active or was enabled successfully, false if enabling failed | Activates the specified scene state via `enable` if it is not already in `active_scene_states`, then updates HAP state and quest state. Returns `true` immediately if already active, or `false` if `enable` fails. |

## FastTravel

RTTI type: `hap::FastTravel` · Methods: 4 · Receiver: `Nams.state_object("@FastTravel")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `enableTransporter(HashedString, bool) -> bool` | direct / `send_command` | `name` (`HashedString`): transporter/scenario flag name; `flag` (`bool`): boolean state to write | `bool`: boolean result returned by `ScenarioFlags::set` | Sets the scenario flag matching `name` to `flag` via `ScenarioFlags::set` while managing a temporary reference to the hashed string. |
| `transporterIsEnabled(HashedString) -> bool` const | direct / `send_command` | `code_name` (`HashedString`): transporter code name to check in scenario flags | `bool`: true if `ScenarioFlag::isExists` returns true, false otherwise | Checks whether a scenario flag exists for the given transporter code name via `ScenarioFlag::isExists`. |
| `transporterIsReadyToUnlock(HashedString) -> bool` const | direct / `send_command` | `code_name` (`HashedString`): travel point code name to check | `bool`: true if the travel point exists and either its scenario flag is set or its attribute bit 21, disabled state, and condition check all pass; otherwise false | Looks up the travel point action by `code_name`; returns `true` if its scenario flag already exists, or if bit 21 of its action `attribute` is set, `Action::Is_Enabled_` returns false, and `MultiConditionMixin::is_ok` returns true. |
| `travel(HashedString) -> bool` | direct / `send_command` | `code_name` (`HashedString`): destination travel point code name | `bool`: true if fast travel was initiated, false if the current state was neither `WAIT` nor `0x2b17fe28` | When the current state is `WAIT` or state CRC `0x2b17fe28` (transitioning the latter to `WAIT`), assigns `code_name` to `key`, sets `state` to `5`, and clears `disableFadeTransitionOut`. If scene state `picEventPlay` is active and `code_name` matches `ft_BK`, overrides `state` to `0`. |

## QuestState

RTTI type: `hap::QuestState` · Methods: 4 · Receiver: `Nams.state_object("@Quest")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `mount(app::QuestId) -> void` | `send_command` only | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to request | void | Calls `app::quest::Loader::request` on the quest file loader for the specified quest ID. |
| `mounted(app::QuestId) -> bool` const | `send_command` only | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to check | `bool`: boolean result returned by `app::quest::Loader::mounted` | Checks whether the specified quest is mounted via `app::quest::Loader::mounted` on the quest file loader. |
| `request_state(app::QuestId) -> void` | `send_command` only | `quest_id` (`app::QuestId`): quest ID (`クエストID`) passed to `request_quest_state` | void | Calls `request_quest_state` with a pointer to the specified quest ID. |
| `unmount(app::QuestId) -> void` | `send_command` only | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to terminate | void | Calls `app::quest::Loader::terminate` on the quest file loader for the specified quest ID. |

## SaveState

RTTI type: `hap::SaveState` · Methods: 3 · Receiver: `Nams.state_object("@SAVE")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `loadFromMemory() -> bool` | direct / `send_command` | none | bool: boolean result returned by loadFromMemory | Forwards directly to the global loadFromMemory function and returns its boolean result. |
| `saveToMemory(bool) -> bool` | direct / `send_command` | `should_save` (`bool`): boolean flag forwarded to `SaveData::Save` | `bool`: `true` if `SaveData::Save` returned non-zero and the `MEMORY_SAVE` signal was emitted, `false` otherwise | Calls `SaveData::Save` with the boolean argument; if that succeeds, creates this object's PUID, emits a `MEMORY_SAVE` state signal (with value `0`) through the HAP signal manager, and returns `true`. |
| `saveToMemoryPoint(HashedString) -> bool` | direct / `send_command` | `hash` (`HashedString`): save point identifier passed to `ContinueState::set_save_point` | `bool`: result returned by `saveToMemory(true)` | Sets the save point on the global continue state object via `ContinueState::set_save_point`, then invokes `saveToMemory` with `true` and returns its result. |

## cPf30

RTTI type: `cPf30` · Methods: 2 · Receiver: `Nams.state_object("@pf30")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setState(hap::State) -> bool` | direct / `send_command` | `state` (`hap::State`): new state to store and signal | `bool`: `true` if the state changed and was signaled, `false` if both CRC and value already matched | Updates the state object's CRC, hashed key, and integer value, then builds its PUID and emits the state via the HAP signal manager. Does nothing and returns `false` if both the CRC and value already match. |
| `startStaffroll() -> void` | direct / `send_command` | none | void | Sets the `cPf30` object's `state` field to `3` if it is currently `0`; otherwise does nothing. |

## EnemySetState

RTTI type: `hap::EnemySetState` · Methods: 2 · Receiver: `Nams.state_object("@EnemySet")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `resume() -> void` | direct / `send_command` | none | void | If currently `SUSPENDED` with a positive state value, decrements the suspend counter and keeps the `SUSPENDED` state. Otherwise calls `vSetSuspend(0)` on every valid entity behavior in the set and transitions the state to `WAIT` (value `0`). |
| `suspend() -> void` | direct / `send_command` | none | void | Calls `vSetSuspend(1)` on every valid entity behavior in the set and transitions the state to `SUSPENDED`. Increments the state value by `1` if already `SUSPENDED`, or sets it to `0` otherwise. |

## InputState

RTTI type: `hap::InputState` · Methods: 2 · Receiver: `Nams.state_object("@INPUT")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isOnAction() -> int` const | direct / `send_command` | none | int: result returned by isOnAction for the controlled player, or 0 if none is active. | Looks up the currently controlled player (`Pl0000`) and delegates to the global `isOnAction` input query. Returns `0` if no controlled player is active. |
| `isTrigAction() -> int` const | direct / `send_command` | none | int: non-zero (true) if isTrigAction succeeds for the controlled player, or 0 (false) otherwise. | Looks up the currently controlled player (`Pl0000`) and delegates to the global `isTrigAction` input query. Returns `0` (`false`) if no controlled player is active. |

## TalkMan

RTTI type: `hap::TalkMan` · Methods: 2 · Receiver: `Nams.state_object("@TalkMan")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addTalkMark(EntityPuid) -> bool` | direct / `send_command` | `entity` (`EntityPuid`): entity reference whose handle is added to the talk mark handle array | `bool`: `true` if the entity was resolved and its handle is present in the array after insertion, `false` otherwise | Resolves the target `EntityPuid` to an entity handle and inserts it into `TalkMan`'s sorted entity handle array if not already present. Returns `false` if resolution fails or the resulting position is at the array end. |
| `removeTalkMark(EntityPuid) -> void` | direct / `send_command` | `entity` (`EntityPuid`): entity reference whose handle is removed from the talk mark handle array | void | Resolves the target `EntityPuid` to an entity handle and removes it from `TalkMan`'s sorted entity handle array by shifting subsequent entries left and decrementing the count. Does nothing if the entity cannot be resolved or is not present. |

## ContinueState

RTTI type: `hap::ContinueState` · Methods: 1 · Receiver: `Nams.state_object("@Continue")`

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setBadEnd(int) -> void` | direct / `send_command` | int value: integer parameter forwarded to hap::setBadEnd | void | Forwards the given integer argument directly to `hap::setBadEnd`, ignoring the `ContinueState` receiver instance. |

## StateObject

RTTI type: `hap::StateObject` · Methods: 1 · Receiver: Any `@StateObject` receiver

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `signal(hap::State) -> bool` | direct / `send_command` | `State` (`hap::State`): state payload to emit as a signal | `bool`: result returned by `SignalManager::signal` | Builds this state object's PUID via its virtual `create_puid` method and emits the given state through the HAP signal manager. |
