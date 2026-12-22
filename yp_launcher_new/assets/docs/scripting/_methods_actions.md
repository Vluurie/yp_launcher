# Action, group, and layout methods

Part of the [Object and command methods](_methods.md) reference (107 methods across 31 classes).

Methods on HAP actions (`Action` and concrete action subclasses), groups (`GroupImpl`), lists (`Hap`), and entity layout records (`EntityLayout`). Reach an action with `Nams.action("0x...")` or the global group with `Nams.global`.

## Classes on this page

- [ColosseumAction](#colosseumaction) (11)
- [TimeCountAction](#timecountaction) (9)
- [EnemyGenerator](#enemygenerator) (7)
- [LoopElevatorAction](#loopelevatoraction) (7)
- [PhaseEventAction](#phaseeventaction) (7)
- [UITimerAction](#uitimeraction) (7)
- [ResourceControlAction](#resourcecontrolaction) (6)
- [EntityCollectionArea](#entitycollectionarea) (5)
- [SQ090_Layout](#sq090_layout) (5)
- [Action](#action) (4)
- [RouteMove](#routemove) (4)
- [ElevatorAction](#elevatoraction) (3)
- [FadeAction](#fadeaction) (3)
- [GroupImpl](#groupimpl) (3)
- [SoundNovelAction](#soundnovelaction) (3)
- [BunkerAction](#bunkeraction) (2)
- [EntityLayout](#entitylayout) (2)
- [GAControllAction](#gacontrollaction) (2)
- [Hap](#hap) (2)
- [NoiseAction](#noiseaction) (2)
- [RouteAction](#routeaction) (2)
- [TravelPointAction](#travelpointaction) (2)
- [AreaAction](#areaaction) (1)
- [AutoRun](#autorun) (1)
- [CullingControllAction](#cullingcontrollaction) (1)
- [DelayAction](#delayaction) (1)
- [EnemySetAction](#enemysetaction) (1)
- [EntityLayoutAction](#entitylayoutaction) (1)
- [PlayerTurnOffAction](#playerturnoffaction) (1)
- [QuestBindArea](#questbindarea) (1)
- [ScriptAction](#scriptaction) (1)

## ColosseumAction

RTTI type: `hap::ColosseumAction` · Methods: 11

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `end() -> void` | direct / `send_command` | none | void | Sets the colosseum action's phase state to `8`. |
| `endBattle() -> void` | direct / `send_command` | none | void | Marks the colosseum battle as ended (`1`) and checks active scene states for EX trials: if `q090_trial/EX` or `q091_trial/EX` is active, records mode `1` or `2` along with an integer value read from the first active slot in the extra HUD manager; if `q092_trial/EX` is active, zeroes both fields. |
| `isFailed() -> bool` const | direct / `send_command` | none | bool: true if the failure flag is non-zero, false otherwise | Returns whether the colosseum action's failure flag is set. |
| `isInTheBattleGround() -> bool` const | direct / `send_command` | none | bool: true if the phase state is between 3 and 9 inclusive, false otherwise | Returns whether the colosseum action's phase state is in the inclusive range `3` through `9`. |
| `onEffAudience(int) -> void` | direct / `send_command` | int level: cumulative audience effect level (0, 1, or 2; any other value only clears existing effects) | void | Destroys all active particle effects on the colosseum action's particle socket, then cumulatively emits room-based particle effects from container `0x5a8` when their resources are loaded: level `0` emits ID `0x32`, level `1` emits `0x33` and `0x32`, level `2` emits `0x34`, `0x33`, and `0x32`, and any other value leaves the socket cleared. |
| `setControlObj(EntityPuid, int, int) -> void` | direct / `send_command` | EntityPuid entity: entity reference to resolve and bind, int param1: first integer parameter stored on the action, int param2: second integer parameter stored on the action | void | Resolves the given `EntityPuid` to an `EntityHandle` (or an empty handle if unresolved), stores it together with the two integer parameters on the colosseum action, and sets its enabled flag to `true`. |
| `setDarkBattle(int) -> void` | direct / `send_command` | `enable` (`int`): `0` to activate area `0x33` and set the filter override to `-1` (`0xffffffff`); non-zero to activate area `0x32` and set the filter override to `0x51`. | void | Switches between two effect areas in group `0x5aa` and updates the GAD manager manual filter override. When `0`, activates area `0x33`, clears flags on `0x32`, and sets the override to `-1` (`0xffffffff`); when non-zero, clears `0x33`, activates `0x32`, and sets the override to `0x51`. |
| `setMeshAudience_Forest(int) -> void` | direct / `send_command` | `level` (`int`): tier value (`-1` or `0` = both hidden, `1` = middle only, `2` = both visible; other values do nothing). | void | Toggles the `audience_middle_49` and `audience_high_50` meshes based on `level`: `-1` or `0` hides both, `1` shows only `audience_middle_49`, `2` shows both, and any other value does nothing. |
| `setMeshAudience_WaterCity(int) -> void` | direct / `send_command` | `level` (`int`): tier value (`-1` = all hidden, `0` = first two visible, `1` = first three visible, `2` = all four visible; other values do nothing). | void | Cumulatively toggles `audience_51`, `audience_low_52`, `audience_sea_middle_53`, and `audience_sea_high_54`: `-1` hides all four, `0` shows the first two, `1` shows the first three, `2` shows all four, and any other value does nothing. |
| `start() -> void` | direct / `send_command` | none | void | Sets the action's state to `WAIT` (value `0`) and sets its internal `state` field to `1`. |
| `startBattle() -> void` | direct / `send_command` | none | void | Clears the colosseum battle-ended flag to `0` and resets the EX-trial result mode field to `-1`. |

## TimeCountAction

RTTI type: `hap::TimeCountAction` · Methods: 9

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addTime(int) -> void` | direct / `send_command` | `delta` (`int`): integer added to `_timer`. | void | Adds the given integer value to `_timer`. |
| `alarm(int, hap::State) -> void` | direct / `send_command` | `time` (`int`): target time passed to `TimeCountAlarmSet`; `state` (`hap::State`): state associated with the alarm. | void | Registers an alarm entry with the given absolute time and state on `arr_std_pair_time_state` via `TimeCountAlarmSet`. |
| `alarmFromNow(int, hap::State) -> void` | direct / `send_command` | `offset` (`int`): time offset added to `_timer`; `state` (`hap::State`): state associated with the alarm. | void | Registers an alarm entry at `_timer + offset` with the given state on `arr_std_pair_time_state` via `TimeCountAlarmSet`. |
| `getAlarmCount() -> unsigned __int64` const | direct / `send_command` | none | unsigned __int64: current alarm count stored on this action | Reads and returns the 64-bit unsigned alarm count stored on this TimeCountAction instance. |
| `getMsec() -> unsigned int` const | direct / `send_command` | none | `unsigned int`: current value of `_timer`. | Returns the current value of `_timer`. |
| `isStop() -> bool` const | direct / `send_command` | none | `bool`: `true` if `Action::Is_Enabled_` returns `true` or the action state is `STOP`; `false` otherwise. | Returns `true` when `Action::Is_Enabled_` returns `true` or the action state is `STOP`, and `false` otherwise (handler shared with `UITimerAction.isStop`). |
| `setTime(int) -> void` | direct / `send_command` | `time` (`int`): value assigned to `_timer`. | void | Sets `_timer` to the given integer value. |
| `stop() -> void` | direct / `send_command` | none | void | Sets the action state to `STOP` while preserving the existing `state_value`. |
| `tick() -> void` | direct / `send_command` | none | void | Transitions this TimeCountAction to HAP state CRC 0x203a7578 via Action::SetState while preserving its current state_value. |

## EnemyGenerator

RTTI type: `hap::EnemyGenerator` · Methods: 7

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `activate() -> bool` | direct / `send_command` | none | `bool`: always `true`. | If the generator's current state is `DEACTIVATED` with value `0`, restores its state from `stateBeforeDeactivated` and clears `stateBeforeDeactivated`. Always returns `true`. |
| `deactivate() -> bool` | direct / `send_command` | none | `bool`: always `true`. | If the generator is not already in state `DEACTIVATED` with value `0`, saves its current state to `stateBeforeDeactivated` and sets its state to `DEACTIVATED` (value `0`). Always returns `true`. |
| `getDeadCount() -> unsigned int` | direct / `send_command` | none | `unsigned int`: `maxKillCount` when in state `DONE`, otherwise `enemies.enemyCount` minus the count of entries with `status <= 3`. | Returns `maxKillCount` if the generator's state is `DONE` with value `0`. Otherwise counts entries in `enemies.arr` whose `status` is `<= 3` and returns `enemies.enemyCount` minus that count. |
| `setBerserkerLoop() -> void` | direct / `send_command` | none | void | Iterates over the generator's enemy list, resolves each `EmBase` behavior from its entity handle, and sets `berserkerLoop` to `true`. |
| `setDieRtn() -> void` | direct / `send_command` | none | void | Iterates over all enemy handles tracked by the `EnemyGenerator`, resolves each to its `EmBase` behavior, and invokes a no-argument virtual method on every valid enemy. |
| `setDieRtnNoDrop() -> void` | direct / `send_command` | none | void | Iterates over the generator's enemy list, resolves each `EmBase` behavior from its entity handle, and calls `EmBase::setDieRtnNoDrop` on it. |
| `stopSpawn() -> void` | direct / `send_command` | none | void | Sets `force_disable_spawning` to `true` on the enemy generator. |

## LoopElevatorAction

RTTI type: `hap::LoopElevatorAction` · Methods: 7

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `inEvSWFloor0() -> void` | direct / `send_command` | none | void | Triggers the inside floor 0 switch on the loop elevator manager via `LoopElevatorManager::PressInsideSwitchFloor0` with argument `0`. |
| `inEvSWFloor1() -> void` | direct / `send_command` | none | void | Triggers the inside floor 1 switch on the loop elevator manager via `LoopElevatorManager::PressInsideSwitchFloor1` with argument `0`. |
| `lockEv() -> void` | direct / `send_command` | none | void | Resolves the action's `entity2` and `entity3` references to entity handles and locks the elevator via `LoopElevatorManager::Lock`. |
| `outEvSWFloor0() -> void` | direct / `send_command` | none | void | Triggers the outside floor 0 switch on the loop elevator manager via `LoopElevatorManager::PressOutsideSwitchFloor0` with argument `0`. |
| `outEvSWFloor1() -> void` | direct / `send_command` | none | void | Triggers the outside floor 1 switch on the loop elevator manager via `LoopElevatorManager::PressOutsideSwitchFloor1` with argument `0`. |
| `unlockEv() -> void` | direct / `send_command` | none | void | Resolves the action's `entity2` and `entity3` references to entity handles and unlocks the elevator via `LoopElevatorManager::Unlock`. |
| `upEvTower() -> void` | direct / `send_command` | none | void | Starts tower ascent on the loop elevator manager via `LoopElevatorManager::StartTowerAscent`. |

## PhaseEventAction

RTTI type: `hap::PhaseEventAction` · Methods: 7

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `load() -> bool` | direct / `send_command` | none | `bool`: `true` if all required phase assets began loading; `false` if already in another state or a load failed. | When the action state is unset (`0`) or `FAILURE`, loads the primary phase asset handle and any configured `readEventNo_00` through `readEventNo_02` handles. Sets the state to `LOADING` if all succeed, or `FAILURE` if any fails. |
| `pause() -> bool` | direct / `send_command` | none | `bool`: `true` if the action was `PLAYING` and transitioned to `PAUSED`; `false` otherwise. | When the action state is `PLAYING`, calls `PhaseEvent::Stop(true)` and transitions the state to `PAUSED`. |
| `play() -> bool` | direct / `send_command` | none | `bool`: `true` if playback started, advanced, or is already `WAIT_PLAY`/`PLAYING`; `false` if blocked, in an unhandled state, or starting/loading failed. | Advances phase event playback by state: loads when unset, enables leave-area override while `LOADING`, moves `LOADED` to `INNOISE` (if `startType == 4`, `blackTime > 0`, or `noizeTime > 0`) or `READY`, and plays from `READY` (unless `STA_HACKING_TRANSITION` is set) into `WAIT_PLAY` or `FAILURE` with data release. |
| `playImm() -> bool` | direct / `send_command` | none | `bool`: `true` if playback started or `play` returned `true`; `false` on playback failure or if `play` returned `false`. | Directly starts playback from `LOADED` into `WAIT_PLAY` (or `FAILURE` and releases data on error) when `startType` is not `4`, `blackTime` and `noizeTime` are `<= 0`, and `connectType` is not `1` or `2`. Otherwise delegates to `play`. |
| `releaseData() -> bool` | direct / `send_command` | none | `bool`: `true` if data was released; `false` if blocked by the current state. | Releases the phase asset handle's data via `PhaseAssetHandle::releaseData` unless the action state is `SKIP`, `DONE`, `WAIT_PLAY`, `PAUSED`, `PLAYING`, or `WAIT_DONE`. |
| `resume() -> bool` | direct / `send_command` | none | `bool`: `true` if the action was `PAUSED` and transitioned to `PLAYING`; `false` otherwise. | When the action state is `PAUSED`, calls `PhaseEvent::Stop(false)` and transitions the state to `PLAYING`. |
| `stop() -> bool` | direct / `send_command` | none | `bool`: `true` if the action was `PAUSED` or `PLAYING` and a skip was requested; `false` otherwise. | When the action state is `PAUSED` or `PLAYING`, calls `PhaseEvent::Stop(false)`, sets the state to `PLAYING`, and calls `RequestEventSkip()`. |

## UITimerAction

RTTI type: `hap::UITimerAction` · Methods: 7

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addTime(float) -> void` | direct / `send_command` | delta (float): amount subtracted from the HUD timer slot's current value | void | When HUD requests are enabled and this action's timer index is within 0-5, subtracts the given float from that slot's current timer value in the HUD timer manager and clamps the result between 0.0 and the slot's upper-bound float. |
| `getMsec() -> unsigned int` const | direct / `send_command` | none | `unsigned int`: millisecond value returned by `UITimer::getMsec`, or `0` when `index < 0`. | Returns `0` if `index` is negative; otherwise returns `UITimer::getMsec(index)`. |
| `isStop() -> bool` const | direct / `send_command` | none | `bool`: `true` if `Action::Is_Enabled_` returns `true` or the action state is `STOP`; `false` otherwise. | Returns `true` when `Action::Is_Enabled_` returns `true` or the action state is `STOP`, and `false` otherwise. |
| `kill() -> void` | direct / `send_command` | none | void | Calls `UITimer::kill` for `index` and sets the action state to `DONE` while preserving `state_value`. |
| `setTime(float) -> void` | direct / `send_command` | `time` (`float`): time value passed to `UITimer::setTime`. | void | Sets the UI timer for `index` to the given float value via `UITimer::setTime`. |
| `stop() -> void` | direct / `send_command` | none | void | Stops the UI timer for `index` via `UITimer::stop` and sets the action state to `STOP` while preserving `state_value`. |
| `tick() -> void` | direct / `send_command` | none | void | Starts the HUD timer at this action's slot index via UITimer::start and transitions the action to HAP state CRC 0x203a7578 via Action::SetState while preserving its current state_value. |

## ResourceControlAction

RTTI type: `hap::ResourceControlAction` · Methods: 6

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `activate() -> bool` | direct / `send_command` | none | bool: true if the action transitioned to ACTIVE, or false if it was already ACTIVE | Transitions the action to `ACTIVE` if it is not already active, then iterates through its resource references, resolves each non-null PUID reference by ID, and passes each resolved target to its companion mixin via a virtual call. |
| `deactivate() -> bool` | direct / `send_command` | none | bool: true if the action transitioned to INACTIVE, or false if it was already INACTIVE | Transitions the action to `INACTIVE` if it is not already inactive, resolves each PUID resource reference and passes it to its companion mixin via a virtual call, then cleans up the resource loader via `CleanUpResourceLoader`. A branch that would transition to `LOADING` when the player is inside `load_area` is unreachable due to an `AlwaysFalse` check. |
| `isActive() -> bool` const | direct / `send_command` | none | `bool`: `true` if the action state is `ACTIVE`; `false` otherwise. | Returns whether the action's current state is `ACTIVE`. |
| `isLoaded() -> bool` const | direct / `send_command` | none | `bool`: `true` if the action state is `LOADED` or `ACTIVE`; `false` otherwise. | Returns whether the action's current state is `LOADED` or `ACTIVE`. |
| `isLoading() -> bool` const | direct / `send_command` | none | `bool`: `true` if the action state is `LOADING`; `false` otherwise. | Returns whether the action's current state is `LOADING`. |
| `load() -> bool` | direct / `send_command` | none | `bool`: `true` if already `LOADED`, `ACTIVE`, or `LOADING`; otherwise the boolean result of `ResourceLoader::ObjWork::update`. | If not already `LOADED`, `ACTIVE`, or `LOADING`, sets the state to `LOADING`, resets `resource_loader`, registers each resolved entry in `resources` via its `ResourceGet` virtual call, and updates `resource_loader`. |

## EntityCollectionArea

RTTI type: `hap::EntityCollectionArea` · Methods: 5

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `offTrans() -> void` | direct / `send_command` | none | void | Iterates over all `app::EntityGet` proxy entries in the collection area, resolves each entry's object using its stored index, and invokes the entry's virtual callback with flag `1` and the resolved object. Shares its handler with `suspend`. |
| `onTrans() -> void` | direct / `send_command` | none | void | Iterates over all `app::EntityGet` proxy entries in the collection area, resolves each entry's object using its stored index, and invokes the entry's virtual callback with flag `0` and the resolved object. Shares its handler with `resume`. |
| `resume() -> void` | direct / `send_command` | none | void | Iterates over all `app::EntityGet` proxy entries in the collection area, resolves each entry's object using its stored index, and invokes the entry's virtual callback with flag `0` and the resolved object. Shares its handler with `onTrans`. |
| `suspend() -> void` | direct / `send_command` | none | void | Iterates over all `app::EntityGet` proxy entries in the collection area, resolves each entry's object using its stored index, and invokes the entry's virtual callback with flag `1` and the resolved object. Shares its handler with `offTrans`. |
| `updateItems() -> bool` | direct / `send_command` | none | bool — always returns true | Clears the area's existing `EntityGet` proxy list, traverses the global `EntityLayoutsMixin` list, and repopulates collected entries by calling `EntityCollectionArea::SelectPred::add_type` with the `app::EntityLayout` type ID. |

## SQ090_Layout

RTTI type: `hap::SQ090_Layout` · Methods: 5

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `end_control() -> bool` | direct / `send_command` | none | `bool`: `true` if the controlled player has a `Pl0000` behavior and `endControlHack` was called; `false` otherwise. | Retrieves the controlled player's `Pl0000` behavior and calls `Pl0000::endControlHack` with argument `1`. |
| `hacked(EntityPuid) -> bool` const | direct / `send_command` | actor (EntityPuid): actor reference whose object ID is checked | bool: true if the actor's object ID is recorded as hacked (or matches the debug/em0000 bypass), false otherwise | Checks whether the actor's resolved object ID appears in the loaded save data's list of hacked machine IDs (also treating em0061 as a match for em0060). Always returns true if the q090_DEBUG scene state is active or if the actor's object ID is em0000. |
| `hacked_weapon(EntityPuid, int) -> bool` const | direct / `send_command` | actor (EntityPuid): actor reference whose object ID is checked; setType (int): bit index (0-31) in the hacked-machine set-type bitmask | bool: true if the bit is set for that object ID (or matches the debug/em0000/em0060 bypasses), false otherwise | Tests whether the specified bit (0-31) is set in the loaded save data's hacked-machine set-type bitmask for the actor's resolved object ID. Returns true immediately if the q090_DEBUG scene state is active, if the object ID is em0000 with bit 0, or if the object ID is em0060 with em0061 recorded as hacked and bit 2 or 4. |
| `layoutIsDone() -> bool` const | direct / `send_command` | none | `bool`: result of `EntityLayouts::isDone`. | Returns whether the action's entity layouts are complete via `EntityLayouts::isDone`. |
| `start_control(EntityPuid) -> bool` | direct / `send_command` | `target` (`EntityPuid`): entity reference to take remote control of. | `bool`: `true` if the player's `Pl0000` behavior and target entity resolved and remote control started; `false` otherwise. | Resolves the target entity from `EntityPuid` and starts remote control via `remote_control_machines` using the controlled player's `Pl0000` behavior and arguments `(1, 1)`. |

## Action

RTTI type: `hap::Action` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isDone() -> bool` const | direct / `send_command` | none | `bool`: true when bit 23 of the action's `attribute` field is set, false otherwise. | Returns whether bit 23 of the action's `attribute` bitfield is set. |
| `isEnabled() -> bool` const | direct / `send_command` | none | `bool`: true when the action, its parent HAP, and its parent HAP's group are all enabled; false otherwise. | Checks that neither `DISABLED` nor `RUNTIME_DISABLED` is set on the parent HAP or the action itself, and that the parent HAP's group is not disabled. |
| `reset() -> void` | direct / `send_command` | none | void | If the action, its parent HAP, and its group chain are not disabled, clears its `DONE` and `ON_EXECUTE_CALLED` flags (syncing `RUNTIME_DISABLED` from attribute bit 1), resets its stored state, and invokes its virtual `onReset` callback with the previous state. Also emits an `ON_RESET` signal for this action through `SignalManager` when the signal queue is below 20% capacity. |
| `signal(hap::State) -> bool` | direct / `send_command` | State (hap::State): state signal to dispatch | bool: result of dispatching the signal | Constructs an `app::Puid` for this action and dispatches the given `hap::State` signal through the HAP `SignalManager`. |

## RouteMove

RTTI type: `hap::RouteMove` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addSpeed(float) -> void` | direct / `send_command` | delta (float): amount to add to the current speed | void | Adds the given float delta to this RouteMove action's movement speed. |
| `getSpeed() -> float` const | direct / `send_command` | none | float: current movement speed | Returns this RouteMove action's current movement speed. |
| `reverse() -> void` | direct / `send_command` | none | void | Negates this RouteMove action's movement speed by flipping its sign bit and transitions the action to HAP state CRC 0xd9abdacc with a state value of 0. |
| `setSpeed(float) -> void` | direct / `send_command` | speed (float): new movement speed | void | Sets this RouteMove action's movement speed to the specified value. |

## ElevatorAction

RTTI type: `hap::ElevatorAction` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isLocked() -> int` const | direct / `send_command` | none | int: bitwise OR of the two door behaviors' virtual get_icon_type results, or 0 if either door is unresolved | Resolves both `entity2` and `entity3` on the elevator action to door behaviors via `GetBehaviorWithChildBehaviorDoor`, calls each door's virtual `get_icon_type` method, and returns the bitwise OR of the two results (or `0` if either entity or door behavior is missing). |
| `lock(bool) -> void` | direct / `send_command` | bool — flag forwarded as the third argument to BehaviorAutoDoor::SetLocked on each door | void | Resolves both door entities referenced by the elevator action and locks their BehaviorAutoDoor components via BehaviorAutoDoor::SetLocked. Does nothing if either door entity or behavior is missing. |
| `unlock(bool) -> void` | direct / `send_command` | bool — flag forwarded as the third argument to BehaviorAutoDoor::SetLocked on each door | void | Resolves both door entities referenced by the elevator action and unlocks their BehaviorAutoDoor components via BehaviorAutoDoor::SetLocked. Does nothing if either door entity or behavior is missing. |

## FadeAction

RTTI type: `hap::FadeAction` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `fadeIn() -> void` | direct / `send_command` | none | void | Sets `STP_EM_ATK`, checks the stored fade ID, and starts a fade-in animation via `initializeFadeAnimation` using `param.speed` (duration `15` for `1`, `120` for `2`, `30` otherwise) and `param.color` (`0xffffffff` to `0x00ffffff` for `1`, `0xff000000` to `0x00000000` otherwise). Stores the new fade ID and sets the action state to `FADEIN`. |
| `fadeKill() -> void` | direct / `send_command` | none | void | When the action state is neither `FADEOUT` nor CRC `0x911b8fb2`, calls `FADE_MANAGER::killFadeAnimation` on the stored fade ID; if already in those states or if killing the fade returns non-zero, clears `STP_HAP_PL_KEY`, `STP_EM_ATK`, and `STA_HAP_FADEOUT`. Always sets the action state to `DONE` and checks the stored fade ID. |
| `fadeOut() -> void` | direct / `send_command` | none | void | Sets the leftover time field to `1.0` and `STP_EM_ATK`, checks the stored fade ID, and starts a fade-out animation using `param.speed` (`15` for `1`, `120` for `2`, `30` otherwise) and `param.color` (`0x00ffffff` to `0xffffffff` for `1`, `0x00000000` to `0xff000000` otherwise). Stores the new fade ID, sets the action state to `FADEOUT`, and plays `"core_hak_whiteout"` if `hack_whiteFade` is true. |

## GroupImpl

RTTI type: `hap::GroupImpl` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isEnabled() -> bool` const | direct / `send_command` | none | `bool`: true when neither the group nor any parent group is disabled, false otherwise. | Returns whether the group and all of its parent groups are enabled by negating `isDisabledOrParentDisabled`. |
| `reset() -> void` | direct / `send_command` | none | void | Updates the `OFF_BY_SCRIPT` flag in the group's `attribute` field to match bit 1 of `attribute` (sets `OFF_BY_SCRIPT` when bit 1 is `1`, clears it when bit 1 is `0`). |
| `signal(hap::State) -> bool` | direct / `send_command` | state: hap::State — state value to signal on this group | bool — dispatch result from SignalManager::signal | Constructs a `Puid` from the `Node` name CRC and this group's `id`, then dispatches the given `hap::State` through the HAP `SignalManager`. |

## SoundNovelAction

RTTI type: `hap::SoundNovelAction` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `close() -> void` | direct / `send_command` | none | void | Destroys the action's sound novel player via `novel::Player::Destroy`. |
| `jumpTo(HashedString) -> void` | direct / `send_command` | `label` (`HashedString`): label name looked up in the novel player's `labels` table. | void | When the novel player is `PLAYING` and `label` exists in `labels`, clears and closes the `WINTYPE_NOVEL` message window, resets `choice_targets`, `wait_frames`, and `tokens`, and seeks `stream.pos` to the label's offset if within `stream.size`. |
| `play() -> bool` | direct / `send_command` | none | bool: boolean result from the underlying play routine | Forwards directly to the underlying SoundNovelAction play routine on this action instance and returns its boolean result. |

## BunkerAction

RTTI type: `hap::BunkerAction` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `exitSp() -> bool` | direct / `send_command` | none | `bool`: true if the action was in state `ACTIVE` and exited, false otherwise. | If the action state is `ACTIVE`, sets its state to `DONE`, activates the map filter for grid `0x55000`, clears the `STA_BUNKER` status flag, resets the scroll move manager if present, and terminates the action's `questId` in the quest loader. |
| `requestExit(app::MatrixPuid) -> bool` | direct / `send_command` | `target` (`app::MatrixPuid`): transform source used to retrieve the exit position and rotation. | `bool`: true if the action was in state `ACTIVE` and transitioned, false otherwise. | If the action state is `ACTIVE`, reads position and rotation from the given `MatrixPuid` into the action's player position and rotation fields, enables the map system, copies that position to the global player position, sets the action state to CRC `0x8307ad00`, and resets the frame counter to `0`. |

## EntityLayout

RTTI type: `app::EntityLayout` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `enableCreateEntity() -> void` | direct / `send_command` | none | void | Clears bit 13 (`0x2000`) of the layout's `flags` bitfield. |
| `isCreated() -> bool` const | direct / `send_command` | none | `bool`: true when bit 12 (`0x1000`) of `flags` is set, false otherwise. | Returns whether bit 12 (`0x1000`) of the layout's `flags` bitfield is set. |

## GAControllAction

RTTI type: `hap::GAControllAction` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `resetSuspend() -> void` | direct / `send_command` | none | void | Calls `SetZoneFilter` with `false` for the action's `ZoneNo` and `GAName` (or an empty string if `GAName` is unset). |
| `setSuspend() -> void` | direct / `send_command` | none | void | Calls `SetZoneFilter` with `true` for the action's `ZoneNo` and `GAName` (or an empty string if `GAName` is unset). |

## Hap

RTTI type: `hap::Hap` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `gotoIndex(int) -> bool` | direct / `send_command` | int target_index: zero-based action index to jump to (interpreted as unsigned and clamped to the action count on forward jumps). | bool: always returns true. | Moves the HAP sequence's current action index to the target index, clamping forward jumps to the action count. Moving backward resets each action from the target index up to the previous index; moving forward sets flag bit `0x4` on each skipped action while advancing the index. |
| `isEnabled() -> bool` const | direct / `send_command` | none | `bool`: true when neither `DISABLED` nor `RUNTIME_DISABLED` is set and the group is not disabled, false otherwise. | Returns whether the HAP is enabled by checking that neither `DISABLED` nor `RUNTIME_DISABLED` is set in `attribute` and that its group (`group_slot_id`) is not disabled. |

## NoiseAction

RTTI type: `hap::NoiseAction` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `endNoise() -> void` | direct / `send_command` | none | void | If started, clears `STP_HAP_PL_KEY`, `STP_EM_ATK`, and `STA_HAP_FADEOUT`. Hides the UI loading overlay, plays `"stop_core_noise_lp"`, resets `started` to `0`, and sets the action state to `DONE`. |
| `startNoise() -> void` | direct / `send_command` | none | void | Unless `Action::TryUpdateStateDone` returns `true`, sets `STP_HAP_PL_KEY`, `STP_EM_ATK`, and `STA_HAP_FADEOUT`, sets `started` to `1`, and transitions the action state to `WAIT`. |

## RouteAction

RTTI type: `hap::RouteAction` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `countNode() -> int` const | direct / `send_command` | none | int: integer value returned by the delegated virtual call | Delegates directly via a virtual tail-call to an embedded member object of `RouteAction` and returns its `int` result. |
| `pos(int) -> Hw::cVec4` const | direct / `send_command` | index (int): point index to look up | Hw::cVec4: world-space position of the indexed point, or (0, 0, 0, 1) if not found | Looks up the route point at the given index and transforms its local position into world space using the action's parent matrix. Returns (0, 0, 0, 1) if no point exists for that index. |

## TravelPointAction

RTTI type: `hap::TravelPointAction` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `touch() -> bool` | direct / `send_command` | none | `bool`: `true` if the `codeName` scenario flag already existed or was newly set; `false` otherwise. | Returns `true` immediately if the `codeName` scenario flag already exists. Otherwise, if attribute bit 21 is set, `Action::Is_Enabled_` returns `false`, and `condition` passes `MultiConditionMixin::is_ok`, emits signal CRC `0xb0ffed54`, sets the `codeName` scenario flag to `true`, and returns `true`. |
| `travel(int) -> void` const | direct / `send_command` | disableFadeTransitionOut (int): controls disabling the fade-out transition during travel | void | Executes fast travel to this travel point: if an eligible TravelPointChanger override matches (type 1 with matching codeName, or type 2 when neither codeName has CRC 0x70ac9e29), delegates to execute_override_fast_travel instead. Otherwise sets the GAME_LOADING_LONG flag, writes this travel point's transformed position, rotation, codeName, and map visibility into savePhaseData, and triggers SceneManager::phase_jump_with_options. |

## AreaAction

RTTI type: `hap::AreaAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isHit() -> bool` const | direct / `send_command` | none | `bool`: true if the action state CRC is `INSIDE` or `HIT`, false otherwise. | Returns whether the area action's current state is `INSIDE` or `HIT`. |

## AutoRun

RTTI type: `hap::AutoRun` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `forceDone() -> void` | direct / `send_command` | none | void | No-op. |

## CullingControllAction

RTTI type: `hap::CullingControllAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `visible(bool) -> void` | direct / `send_command` | `visible` (`bool`): visibility state passed to `SetCullingGroupVisibility`. | void | Updates culling group visibility via `SetCullingGroupVisibility` using the action's `ZoneNo` and `CullingName` (or an empty string if `CullingName` is unset). |

## DelayAction

RTTI type: `hap::DelayAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `getDelay() -> int` const | direct / `send_command` | none | int: timer value converted to 60 Hz frames (truncated to int) | Returns the delay action's `timer` converted to 60 Hz frames by multiplying by `60.0` and truncating to an integer. |

## EnemySetAction

RTTI type: `hap::EnemySetAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `layoutIsDone() -> bool` const | direct / `send_command` | none | bool — true if all layout entries satisfy the completion flags (or the list is empty), false otherwise | Calls `app::EntityLayouts::isDone` on the action's layout list, checking whether every `EntityLayout` entry has either at least one flag bit in `0x2005005` set or both bits in `0x808` set. |

## EntityLayoutAction

RTTI type: `hap::EntityLayoutAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `layoutIsDone() -> bool` const | direct / `send_command` | none | `bool`: result returned by `app::EntityLayouts::isDone`. | Delegates to `app::EntityLayouts::isDone` on the action's `layouts.normal.layouts`. |

## PlayerTurnOffAction

RTTI type: `hap::PlayerTurnOffAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `startBack() -> void` | direct / `send_command` | none | void | When the action is currently in the `STOP` or `ACTIVE` state, clears an internal action field to 0 and transitions the action to state CRC `0x5b5b2c83` with state value 0. |

## QuestBindArea

RTTI type: `hap::QuestBindArea` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setDone() -> void` | direct / `send_command` | none | void | Transitions the `QuestBindArea` action to the `DONE` state, first sending state command `0x7000b34b` to its bound target if attribute bit 11 is set. When `type2` is 3 and the active scene states contain `<quest>/DONE` for the action's masked quest ID, also terminates that quest via the quest file loader. |

## ScriptAction

RTTI type: `hap::ScriptAction` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `testXXX(hap::VariantMap) -> void` | direct / `send_command` | variants (hap::VariantMap): array of key-variant pairs whose variant values are temporarily serialized | void | Iterates through the variant map, serializes each variant to text, temporarily interns the resulting string into the global hashed-string map, and immediately releases it without storing or outputting anything. Acts as a leftover test stub with no persistent side effects. |
