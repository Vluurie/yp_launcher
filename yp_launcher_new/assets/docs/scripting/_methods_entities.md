# Behavior, NPC, door, and world object methods

Part of the [Object and command methods](_methods.md) reference (201 methods across 56 classes).

Methods on base behaviors (`Behavior`, `BehaviorAnim`, `BehaviorAppBase`), `NPC`, doors, elevators, transporters, hacking stages, and placed props (`Ba*`, `Bg*`, `Bunker`, `Et*`). Reach a placed object through `Nams.entity("0x...")` or a `ScriptAction` variable.

## Classes on this page

- [NPC](#npc) (31)
- [BehaviorAppBase](#behaviorappbase) (22)
- [Bg4021](#bg4021) (14)
- [Behavior](#behavior) (12)
- [Bunker](#bunker) (8)
- [Ba0011](#ba0011) (6)
- [Ba3100](#ba3100) (6)
- [BehaviorDoor](#behaviordoor) (6)
- [BehaviorHackingStage](#behaviorhackingstage) (6)
- [Ba0014](#ba0014) (4)
- [Baa000](#baa000) (4)
- [BehaviorScaffolding](#behaviorscaffolding) (4)
- [BehaviorTowerControl](#behaviortowercontrol) (4)
- [Ba0210](#ba0210) (3)
- [BehaviorAnim](#behavioranim) (3)
- [BehaviorC4Bomb](#behaviorc4bomb) (3)
- [BehaviorHackingAnim](#behaviorhackinganim) (3)
- [BehaviorSetItem](#behaviorsetitem) (3)
- [Bga010](#bga010) (3)
- [Et002c](#et002c) (3)
- [Et002e](#et002e) (3)
- [Ba0106](#ba0106) (2)
- [Ba0202](#ba0202) (2)
- [Ba0420](#ba0420) (2)
- [Ba0435](#ba0435) (2)
- [Ba2003](#ba2003) (2)
- [BehaviorAutoDoor](#behaviorautodoor) (2)
- [BehaviorBeltConveyor](#behaviorbeltconveyor) (2)
- [BehaviorBh](#behaviorbh) (2)
- [BehaviorElevDoor](#behaviorelevdoor) (2)
- [BehaviorHacking](#behaviorhacking) (2)
- [BehaviorSwitchEffect](#behaviorswitcheffect) (2)
- [BehaviorTransporterBa](#behaviortransporterba) (2)
- [Bg6000](#bg6000) (2)
- [Bg6004](#bg6004) (2)
- [Bga201](#bga201) (2)
- [Ba0109](#ba0109) (1)
- [Ba0410](#ba0410) (1)
- [Ba0630](#ba0630) (1)
- [Ba2000](#ba2000) (1)
- [Ba2017](#ba2017) (1)
- [Ba2018](#ba2018) (1)
- [Ba4220](#ba4220) (1)
- [Baa010](#baa010) (1)
- [BaAnimal](#baanimal) (1)
- [Bab000](#bab000) (1)
- [BehaviorBg](#behaviorbg) (1)
- [BehaviorDrop](#behaviordrop) (1)
- [BehaviorGate](#behaviorgate) (1)
- [BehaviorLibraryAccessPoint](#behaviorlibraryaccesspoint) (1)
- [BehaviorTransporter](#behaviortransporter) (1)
- [Bg0130](#bg0130) (1)
- [Bg5032](#bg5032) (1)
- [Bg503a](#bg503a) (1)
- [Bg6001](#bg6001) (1)
- [BgAccess](#bgaccess) (1)

## NPC

RTTI type: `NPC` · Methods: 31

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `changeSetTypeFollow() -> void` | direct / `send_command` | none | void | Switches the NPC to follow mode (`current_set_type = 0`, or clears `m_bPrimaryIdleSet` for `objID` `0x11000`/`0x11001`), clears bit `0x10000` of its state flags, resets `m_followState`, zeroes X/Z rotation, resets its collision matrix to identity, and refreshes its `ExCollision` bounds. For `pl1020` and `0x11000`/`0x11001`, also stores the NPC's entity handle on the active player character. |
| `changeSetTypeIdle() -> void` | direct / `send_command` | none | void | Switches the NPC to idle mode by setting `m_bPrimaryIdleSet` to `1` for `objID` `0x11000`/`0x11001` or `current_set_type` to `1` for all other NPCs, and sets bit `0x10000` in its state flags. |
| `dieDevola() -> void` | direct / `send_command` | none | void | Plays animation `"e0fb"` at speed `1.0` and ticks root motion once immediately, clears the talk/interaction eligibility flag checked during `NPC::vUpdate`, disables wind on the NPC's `PhysicsManager` if present, and clears three secondary state flags. |
| `endPl1100Battle() -> void` | direct / `send_command` | none | void | Clears the `pl1100_battle` flag on this NPC to false. |
| `endPl2040Photograph() -> void` | direct / `send_command` | none | void | Clears the `pl2040_photograph` flag on this NPC to false. |
| `getRoute() -> app::Puid` const | direct / `send_command` | none | `app::Puid`: stored 16-byte route PUID | Returns the 16-byte route PUID stored on this NPC's base behavior (shares the same handler as `NPC.requestRoutePuid`). |
| `killPl1000Playable() -> void` | direct / `send_command` | none | void | Sets the `kill_pl1000_playable` flag on this NPC to true. |
| `offPascalBattleMode() -> void` | direct / `send_command` | none | void | Sets `pascal_battle_mode` to `false` and the paired non-battle flag to `true` on the NPC, leaving active particle effects unchanged. |
| `offPascalNoDie() -> void` | direct / `send_command` | none | void | Clears the `pascal_no_die` flag on this NPC to false. |
| `onPascalBattleMode() -> void` | direct / `send_command` | none | void | Sets `pascal_battle_mode` to `true` and clears the paired non-battle flag, destroys existing effects on the NPC's secondary particle socket (replacing spawn-time particle ID `1` on `pl1000`), and emits particle ID `2` targeting the NPC on that socket. |
| `onPascalNoDie() -> void` | direct / `send_command` | none | void | Sets the `pascal_no_die` flag on this NPC to true. |
| `requestRoutePuid() -> app::Puid` const | direct / `send_command` | none | `app::Puid`: stored 16-byte route PUID | Returns the 16-byte route PUID stored on this NPC's base behavior (shares the same handler as `NPC.getRoute`). |
| `setAutoLook(bool) -> void` | direct / `send_command` | `auto_look` (`bool`): value assigned to the NPC's `auto_look` flag | void | Sets the `auto_look` boolean flag on this NPC. |
| `setBreakPl1100() -> void` | direct / `send_command` | none | void | Clears the NPC's repaired/active flag (preventing `pl1100` from emitting HAP signal `0x2605152a` when hit outside `pl1100_battle`) and fades out effects on its primary particle socket (`fade_length = 0.0`, `fade_delay = 0.0`). |
| `setDisableHacking() -> void` | direct / `send_command` | none | void | Disables hacking on this NPC by setting its `hacking_enabled` flag to false. |
| `setEnableHacking() -> void` | direct / `send_command` | none | void | Enables hacking on this NPC by setting its `hacking_enabled` flag to true. |
| `setPl1000BuddyFromNPC() -> void` | direct / `send_command` | none | void | Calls `NPC.changeSetTypeFollow` on this NPC to switch it into follow mode. |
| `setPl1000DieDown() -> void` | direct / `send_command` | none | void | Sets the `pl1000_die_down` flag on this NPC to true. |
| `setPl1000JetComeOut() -> void` | direct / `send_command` | none | void | Sets the `pl1000_jet_come_out` flag on this NPC to true. |
| `setPl1000JetComeOutWait() -> void` | direct / `send_command` | none | void | Sets `pl1000_jet_come_out_type` to `1` and sets the `pl1000_jet_come_out` flag to true on this NPC. |
| `setPl1000JetComeOutWaitReturn() -> void` | direct / `send_command` | none | void | Resets `pl1000_jet_come_out_type` to `0` on this NPC. |
| `setPl1000StandUp() -> void` | direct / `send_command` | none | void | Sets the `pl1000_stand_up` flag on this NPC to true. |
| `setPl1000WhiteFlagEnd() -> void` | direct / `send_command` | none | void | Sets `pl1000_white_flag_end` to `1` on this NPC. |
| `setPl1001ComeOut() -> void` | direct / `send_command` | none | void | Sets the `pl1001_come_out` flag on this NPC to true. |
| `setPl1020Close9s() -> void` | direct / `send_command` | none | void | Sets the `pl1020_close_9s` flag on this NPC to true. |
| `setPl1020Down() -> void` | direct / `send_command` | none | void | Sets the `pl1020_down` flag on this NPC to true. |
| `setPl1020WakeUp() -> void` | direct / `send_command` | none | void | Sets the `pl1020_wake_up` flag on this NPC to true. |
| `setRepairPl1000() -> void` | direct / `send_command` | none | void | Sets the NPC's repaired/active flag to `1` (allowing `pl1100` to emit HAP signal `0x2605152a` when hit outside `pl1100_battle`) and emits particle ID `0` targeting the NPC on its primary particle socket. |
| `startPl1040SleepTalk() -> void` | direct / `send_command` | none | void | Sets the `pl1040_sleep_talk` flag to true on this NPC when its object ID is `pl1040`; otherwise does nothing. |
| `startPl1100Battle() -> void` | direct / `send_command` | none | void | Sets the `pl1100_battle` flag on this NPC to true. |
| `startPl2040Photograph() -> void` | direct / `send_command` | none | void | Sets the `pl2040_photograph` flag to true on this NPC when its object ID is `pl2040`; otherwise does nothing. |

## BehaviorAppBase

RTTI type: `BehaviorAppBase` · Methods: 22

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `getHp() -> int` const | direct / `send_command` | none | `int`: current health value returned by `vGetHealth` | Returns this behavior's current health via its virtual `vGetHealth` method. |
| `getHpMax() -> int` const | direct / `send_command` | none | `int`: maximum health value returned by `vGetMaxHealth` | Returns this behavior's maximum health via its virtual `vGetMaxHealth` method. |
| `getHpRate100() -> float` const | direct / `send_command` | none | `float`: health ratio scaled by 100 | Calls this behavior's virtual `vGetHpRate` method and returns the result multiplied by 100. |
| `pullout() -> bool` | direct / `send_command` | none | bool — boolean result returned by the subclass's `vPullout` implementation. | Dispatches to the behavior's virtual `vPullout` method and returns its boolean result; actual behavior depends on the concrete `BehaviorAppBase` subclass. |
| `requestAnim(int) -> void` | direct / `send_command` | `anim` (`int`): animation identifier passed to `vRequestAnim` | void | Requests an animation by calling this behavior's virtual `vRequestAnim` method. |
| `requestAnimOp(HashedString, hap::VariantMap) -> void` | direct / `send_command` | `name` (`HashedString`): animation operation name; `options` (`hap::VariantMap`): variant map of operation parameters | void | Requests an animation operation with key-value parameters by calling this behavior's virtual `vRequestAnimOp` method. |
| `requestAnimSpdRate(float) -> void` | direct / `send_command` | `anim_speed_rate` (`float`): animation speed multiplier to store | void | Sets this behavior's `anim_speed_rate` field to the given float value. |
| `requestAnimTable(HashedString) -> void` | direct / `send_command` | animTable (HashedString): hashed string forwarded to the subclass's virtual handler. | void | Dispatches directly to a virtual method on the concrete `BehaviorAppBase` subclass, forwarding the supplied `HashedString` argument. |
| `requestMove(Hw::cVec4, int) -> void` | direct / `send_command` | target (Hw::cVec4): vector forwarded to `request_move`; arg (int): integer value forwarded to `request_move`. | void | Dispatches to the behavior's virtual `request_move` method, forwarding the `Hw::cVec4` and integer arguments to the concrete `BehaviorAppBase` subclass. |
| `requestPath(int) -> void` | direct / `send_command` | arg (int): integer value forwarded to `request_path`. | void | Dispatches to the behavior's virtual `request_path` method, forwarding the integer argument to the concrete `BehaviorAppBase` subclass. |
| `requestPathBlockStop() -> void` | direct / `send_command` | none | void | Dispatches to the behavior's virtual `request_path_block_stop` method on the concrete `BehaviorAppBase` subclass. |
| `requestPathWait() -> void` | direct / `send_command` | none | void | Dispatches to the behavior's virtual `request_path_wait` method on the concrete `BehaviorAppBase` subclass. |
| `requestRoute(app::Puid, int) -> void` | direct / `send_command` | puid (app::Puid): identifier forwarded to `vRequestRoute`; arg (int): integer value forwarded to `vRequestRoute`. | void | Dispatches to the behavior's virtual `vRequestRoute` method, forwarding the `app::Puid` and integer arguments to the concrete `BehaviorAppBase` subclass. |
| `requestRouteOp(app::Puid, hap::VariantMap) -> void` | direct / `send_command` | `puid` (`app::Puid`): route PUID forwarded to `request_route_op`; `options` (`hap::VariantMap`): variant map of options forwarded to `request_route_op` | void | Dispatches a route request with variant-map options to this behavior's virtual `request_route_op` method. |
| `requestTalk(int) -> void` | direct / `send_command` | arg (int): integer value forwarded to `request_talk`. | void | Dispatches to the behavior's virtual `request_talk` method, forwarding the integer argument to the concrete `BehaviorAppBase` subclass. |
| `requestTurn(app::Puid) -> void` | direct / `send_command` | `puid` (`app::Puid`): target PUID forwarded to `request_turn` | void | Dispatches a turn request to this behavior's virtual `request_turn` method, forwarding the PUID argument. |
| `requestWait() -> void` | direct / `send_command` | none | void | Sets this behavior's `wait_flags` field to `WaitRequested`. |
| `searchOn(bool) -> bool` | direct / `send_command` | `search_on` (`bool`): boolean flag passed to `vSearchOn` | `bool`: boolean result returned by `vSearchOn` | Tail-calls this behavior's virtual `vSearchOn` method with the given boolean flag and returns its boolean result. |
| `setLevel(int) -> bool` | direct / `send_command` | `level` (`int`): level value passed to `vSetLevel` | `bool`: boolean result returned by `vSetLevel` | Sets this behavior's level by calling its virtual `vSetLevel` method and returns its boolean result. |
| `setTalkDisable() -> void` | direct / `send_command` | none | void | Disables talking on this behavior by setting its `talk_disabled` flag to true. |
| `setTalkEnable() -> void` | direct / `send_command` | none | void | Enables talking on this behavior by setting its `talk_disabled` flag to false. |
| `talkDisable() -> int` const | direct / `send_command` | none | `int`: nonzero if talking is disabled on this behavior, `0` otherwise | Returns this behavior's `talk_disabled` flag as an integer. |

## Bg4021

RTTI type: `Bg4021` · Methods: 14

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEm0030Boss() -> void` | direct / `send_command` | none | void | Writes a mode-13 entry (count 1, first float 1.0, second float 0.0, integer parameter 1) into Bg4021's 8-slot ring buffer. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Random(int, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: second slot float value; int: slot integer parameter | void | Writes a mode-12 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), first float fixed to 1.0, and the provided second float and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route00(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-0 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route01(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-1 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route02(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-2 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route03(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-3 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route04(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-4 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route05(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-5 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route06(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-6 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Route07(int, float, float, int) -> void` | direct / `send_command` | int: slot count (clamped to a maximum of 10); float: first slot float value; float: second slot float value; int: slot integer parameter | void | Writes a mode-7 entry into Bg4021's 8-slot ring buffer with the given count (clamped to 10), two float values, and integer parameter. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Type00(int) -> void` | direct / `send_command` | int: slot integer parameter | void | Writes a mode-8 entry (count 8, first float 1.0, second float 0.0, and the provided integer parameter) into Bg4021's 8-slot ring buffer. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Type01(int) -> void` | direct / `send_command` | int: slot integer parameter | void | Writes a mode-9 entry (count 10, first float 1.0, second float 0.0, and the provided integer parameter) into Bg4021's 8-slot ring buffer. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Type02(int) -> void` | direct / `send_command` | int: slot integer parameter | void | Writes a mode-10 entry (count 10, first float 1.0, second float 0.0, and the provided integer parameter) into Bg4021's 8-slot ring buffer. Destroys up to 10 live entities currently tracked in that slot, zeroes its runtime state, and advances the ring-buffer index modulo 8. |
| `setEm0030Type03(int) -> void` | direct / `send_command` | int value: integer parameter stored in the queued slot entry | void | Queues a type-11 entry (count 4, float value 1.0, and the given integer parameter) into the next slot of an 8-entry circular buffer, destroying up to 10 existing entities referenced in that slot before overwriting it and advancing the ring index. |

## Behavior

RTTI type: `Behavior` · Methods: 12

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `clearHackingStageLabel() -> void` | direct / `send_command` | none | void | Clears the `with_label` flag on this behavior to `0`, disabling its hacking stage label. |
| `eraseSave() -> bool` | direct / `send_command` | none | `bool`: true if saved HAP parameters were cleared, false otherwise | Clears saved HAP parameters associated with this behavior by calling `hapClearParamByName` with a null parameter name. |
| `isSuspend() -> int` const | direct / `send_command` | none | `int`: `1` if bit 2 of the behavior state flags is set, `0` otherwise | Tests bit 2 of this behavior's state flags and returns the result as an integer (`0` or `1`). |
| `isTrans() -> int` const | direct / `send_command` | none | `int`: `1` if bit 0 of the behavior state flags is set, `0` otherwise | Tests bit 0 of this behavior's state flags and returns the result as an integer (`0` or `1`). |
| `offCollision() -> void` | direct / `send_command` | none | void | Disables collision on this behavior by calling its virtual `set_collision_off` method. |
| `offTrans() -> void` | direct / `send_command` | none | void | Clears the `IS_ACTIVE` state flag on this behavior, and when model extension data is initialized, disables mesh `SKINNING_ENABLED` and clears the model's `VISIBLE` flag if set. |
| `onCollision() -> void` | direct / `send_command` | none | void | Enables collision on this behavior by calling its virtual `set_collision_on` method. |
| `onTrans() -> void` | direct / `send_command` | none | void | Sets `IS_ACTIVE` on this behavior's state flags and checks whether the behavior is eligible to be visible (not `IS_HIDDEN`, bit 7 clear, not `IS_SUSPEND`, and either bit 8 clear or bit 9 set). When model extension data is initialized, updates mesh `SKINNING_ENABLED` and the model's `VISIBLE` flag accordingly. |
| `setHackingStageLabelByHap(HashedString) -> void` | direct / `send_command` | `label` (`HashedString`): hashed string whose text is copied into the behavior's hacking stage label buffer | void | Sets `with_label` to `1` and copies the string from the given `HashedString` (or an empty string if unset) into this behavior's 32-byte `hacking_stage_label` buffer. |
| `setSuspend(int) -> void` | direct / `send_command` | `suspend` (`int`): suspend state value passed to the virtual `vSetSuspend` method | void | Updates this behavior's suspend state by calling its virtual `vSetSuspend` method. |
| `signal(hap::State) -> bool` | direct / `send_command` | `State` (`hap::State`): HAP state signal to dispatch | `bool`: true if any target layout, alias, scene state, or global state handled the signal, false otherwise | Dispatches a HAP state signal to this behavior's `EntityLayout` and alias when its scene state ID exceeds 127 and resolves to a layout. Otherwise signals scene state when `VISIBILITY_MANAGED` is set, or falls back to signaling global state. |
| `terminate() -> void` | direct / `send_command` | none | void | Marks the owning entity with `CLEAR`, deactivates and suspends its associated behaviors, disables mesh skinning and hides their models, and calls `vUnload` on each. Also destroys and frees the entity's `AnimationManager` if present, and sets `WAIT_ASSETS_REFERENCED` when no loaded-asset behavior remains. |

## Bunker

RTTI type: `Bunker` · Methods: 8

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `offEff_Alert() -> void` | direct / `send_command` | none | void | If the Bunker's alert effect mode is active, clears it, immediately fades out all effects on the alert particle socket, and re-enables the default per-mesh Bunker particle effects (such as IDs `0x322` and `0x323` for currently visible meshes). |
| `offEff_Outage() -> void` | direct / `send_command` | none | void | If the Bunker's outage effect mode is active, clears it, immediately fades out all effects on the outage particle socket, and re-enables the default per-mesh Bunker particle effects (such as IDs `0x322` and `0x323` for currently visible meshes). |
| `offEff_SpaceDebris() -> void` | direct / `send_command` | none | void | Immediately fades out all active particle effects (0.0 delay and duration) on the Bunker's space-debris particle socket. |
| `onEff_Alert() -> void` | direct / `send_command` | none | void | If alert effect mode is not already active, enables it, emits particle ID `3` (tagged `3`) on the Bunker and particle ID `1` (tagged `1`) on up to 16 linked entities into the alert socket, syncs per-mesh alert particles (such as IDs `0x32c`, `0x32d`, and `0x32a`) with mesh visibility, and fades out any active outage or default Bunker particle effects. |
| `onEff_Outage() -> void` | direct / `send_command` | none | void | If outage effect mode is not already active, enables it, syncs per-mesh outage particles (such as IDs `0x336` and `0x337`) on the outage socket with mesh visibility, and clears and fades out any active alert or default Bunker particle effects. |
| `onEff_SpaceDebris() -> void` | direct / `send_command` | none | void | Emits particle effect ID `1` (tagged `1`) on the Bunker object into the space-debris particle socket. |
| `onLastBunkerFilter() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on the Bunker object (initialized to `0` on spawn) to `1`. |
| `onShakeEff() -> void` | direct / `send_command` | none | void | Emits particle effect ID `11` on the Bunker object into the same particle socket used by `onEff_SpaceDebris` and faded out by `offEff_SpaceDebris`. |

## Ba0011

RTTI type: `Ba0011` · Methods: 6

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `onStopMode() -> void` | direct / `send_command` | none | void | Sets an internal `Ba0011` status flag to `1` (this flag is initialized to `0` on spawn and is also set by a separate routine that enables `"Close"` submesh collision). |
| `setColEnable(int) -> void` | direct / `send_command` | enabled (int): non-zero to enable the "off" collision submesh, 0 to disable it | void | Enables or disables the `"off"` collision submesh on this `Ba0011` object by updating that named submesh entry in its collision data object. |
| `setEnemy(EntityPuid) -> void` | direct / `send_command` | enemy (EntityPuid): PUID of the enemy entity to attach | void | Resolves the given `EntityPuid` to an `EmBase` enemy behavior and, if valid, attaches its `BoneAttachment` component to this `Ba0011` entity using index `3`. |
| `setMotApeear() -> void` | direct / `send_command` | none | void | Plays animation `"0000"` via the object's `AnimationManager` if both the entity and animation manager exist. |
| `setMotStart() -> void` | direct / `send_command` | none | void | If the object's entity and `AnimationManager` exist, plays animation `"0002"` once and triggers the `"BGM_ParkCoaster_Start"` background music cue. |
| `setStart() -> void` | direct / `send_command` | none | void | If an internal reference on the `Ba0011` roller coaster is non-null, initializes its start state fields (including setting an internal float parameter to `0.05`) and runs an immediate update tick, advancing the coaster animation and its `"ba0011_coaster_brake_start"`/`"ba0011_coaster_brake_stop"` braking sequence. Also resets cloth bones via `PhysicsManager::ResetClothBones` if present and marks a started flag as `1`. |

## Ba3100

RTTI type: `Ba3100` · Methods: 6

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `run() -> void` | direct / `send_command` | none | void | If the `Ba3100` moving floor is not already in its running animation state (`0x94cb7432`), transitions to state `0x94cb7432` (sub-states `0`). When its world position resolves to a room ID matching `(room_id & 0xf00) == 0x500`, also starts the `"r5ax_Mov_MovingFloor"` sound event. |
| `setSpeedFloor0(float) -> void` | direct / `send_command` | speed_deg (float): angular speed in degrees (converted to radians internally) | void | Converts the given angular speed from degrees to radians and stores it for floor 0 of the `Ba3100` moving floor. |
| `setSpeedFloor1(float) -> void` | direct / `send_command` | speed_deg (float): angular speed in degrees (converted to radians internally) | void | Converts the given angular speed from degrees to radians and stores it for floor 1 of the `Ba3100` moving floor. |
| `setSpeedFloor2(float) -> void` | direct / `send_command` | speed_deg (float): angular speed in degrees (converted to radians internally) | void | Converts the given angular speed from degrees to radians and stores it for floor 2 of the `Ba3100` moving floor. |
| `setSpeedFloor3(float) -> void` | direct / `send_command` | speed_deg (float): angular speed in degrees (converted to radians internally) | void | Converts the given angular speed from degrees to radians and stores it for floor 3 of the `Ba3100` moving floor. |
| `stop() -> void` | direct / `send_command` | none | void | If the `Ba3100` moving floor is currently in its running animation state (`0x94cb7432`), transitions to state `0x5b2ee532` (sub-states `0`). When its world position resolves to a room ID matching `(room_id & 0xf00) == 0x500`, also plays the `"r5ax_Mov_MovingFloorStop"` sound event. |

## BehaviorDoor

RTTI type: `BehaviorDoor` · Methods: 6

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `close() -> void` | direct / `send_command` | none | void | When the door's animation state is `0x4bd0f3f2` or `R_OPENING`, clears the `bOpen` HAP parameter and sets the animation state to `0xc1c056e4`. |
| `closed() -> void` | direct / `send_command` | none | void | When the door's animation state is `0x4bd0f3f2` or `R_OPENING`, clears the `bOpen` HAP parameter and sets the animation state to `0xe241994d`. |
| `isOpen() -> bool` const | direct / `send_command` | none | `bool`: true when the animation state is `0x4bd0f3f2` or `R_OPENING`, false otherwise | Checks whether the door's animation state is `0x4bd0f3f2` or `R_OPENING`. |
| `lock() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on the door behavior to `1`. |
| `open() -> void` | direct / `send_command` | none | void | If the door is not already in animation state `R_OPENING` or `0x4bd0f3f2`, writes `1` to the `bOpen` node in its document tree and transitions to animation state `0x9ab76993` with sub-states and variant set to `0`. |
| `opened() -> void` | direct / `send_command` | none | void | If the door is not already in animation state `R_OPENING` or `0x4bd0f3f2`, writes `1` to the `bOpen` node in its document tree and transitions directly to animation state `0x4bd0f3f2` with sub-states and variant set to `0`. |

## BehaviorHackingStage

RTTI type: `BehaviorHackingStage` · Methods: 6

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setGate12_Lock() -> void` | direct / `send_command` | none | void | If no particle effect tagged `10` is active on the object's particle socket, emits particle ID `10` with tag `10` on that socket using ESP manager type `HACKING`. |
| `setGate12_UnLock() -> void` | direct / `send_command` | none | void | If a particle effect tagged `10` is active on the object's particle socket, fades out tag `10` and emits particle ID `11` with tag `11` on that socket using ESP manager type `HACKING`. |
| `setGate17_Lock() -> void` | direct / `send_command` | none | void | If no particle effect tagged `15` is active on the object's particle socket, emits particle ID `15` with tag `15` on that socket using ESP manager type `HACKING`. |
| `setGate17_UnLock() -> void` | direct / `send_command` | none | void | If a particle effect tagged `15` is active on the object's particle socket, fades out tag `15` and emits particle ID `16` with tag `16` on that socket using ESP manager type `HACKING`. |
| `setGate44_Lock() -> void` | direct / `send_command` | none | void | If no particle effect tagged `20` is active on the object's particle socket, emits particle ID `20` with tag `20` on that socket using ESP manager type `HACKING`. |
| `setGate44_UnLock() -> void` | direct / `send_command` | none | void | If a particle effect tagged `20` is active on the object's particle socket, fades out tag `20` and emits particle ID `21` with tag `21` on that socket using ESP manager type `HACKING`. |

## Ba0014

RTTI type: `Ba0014` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `closeCurtain() -> void` | direct / `send_command` | none | void | Plays animation `"0001"` once via the object's `AnimationManager` if both the entity and animation manager exist. |
| `closeCurtainForce() -> void` | direct / `send_command` | none | void | Plays animation `"0002"` via the object's `AnimationManager` if both the entity and animation manager exist. |
| `openCurtain() -> void` | direct / `send_command` | none | void | Plays animation `"0003"` once via the object's `AnimationManager` if both the entity and animation manager exist. |
| `openCurtainForce() -> void` | direct / `send_command` | none | void | Plays animation `"0000"` via the object's `AnimationManager` if both the entity and animation manager exist. |

## Baa000

RTTI type: `Baa000` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEscapePos(Hw::cVec4) -> void` | direct / `send_command` | pos (Hw::cVec4): 4D vector stored on the behavior. | void | When an internal integer check is positive, sets an internal flag, copies the supplied `Hw::cVec4` vector onto the behavior, clears that integer to `0`, and switches to animation state `0x11` (preserving bit 0 of an internal flag as the state variant). Does nothing if the integer is zero or negative. |
| `setProwl() -> void` | direct / `send_command` | none | void | Updates two internal state flags (setting one to `0` and the adjacent one to `1`) and transitions the behavior to animation state `0` with sub-states and variant set to `0`. |
| `setTerminate() -> void` | direct / `send_command` | none | void | Marks the owning entity with `CLEAR`, deactivates and suspends its associated behaviors, disables mesh skinning and hides their models, and calls `vUnload` on each. Also destroys and frees the entity's `AnimationManager` if present, and sets `WAIT_ASSETS_REFERENCED` when no loaded-asset behavior remains. |
| `stopAttack() -> void` | direct / `send_command` | none | void | Sets an internal flag to `1`, clears another flag that is set when transitioning into states `0x0`, `0x6`, or `0xf`, and switches to animation state `0x10` (with zeroed sub-states and variant) if not already in state `0x10`. |

## BehaviorScaffolding

RTTI type: `BehaviorScaffolding` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isbeAttackRange() -> bool` const | direct / `send_command` | none | bool: true if a controlled player character exists and is within the distance threshold, otherwise false | Measures the 3D distance between this scaffolding and the currently controlled player character and checks whether it is within a fixed range threshold. |
| `isScaffoldUp() -> bool` const | direct / `send_command` | none | bool: true if the animation state is 0x2617bfac or 0x55df2ba3, otherwise false | Checks whether the scaffolding is currently in one of its raised animation states (0x2617bfac or 0x55df2ba3). |
| `scaffolddoorReset(bool) -> void` | direct / `send_command` | bool: selects the target raised animation state (0x55df2ba3 when false, 0x2617bfac when true) | void | Resets an internal integer field on the scaffolding to 500 and, if not already in a raised animation state (0x2617bfac or 0x55df2ba3), transitions via SetAnimState to 0x55df2ba3 when false or 0x2617bfac when true (with zeroed sub-states and variant). |
| `scaffoldDown(bool) -> void` | direct / `send_command` | bool: selects the target lowered animation state (0x60bc5784 when false, 0x4fd387ec when true) | void | If the scaffolding is currently in a raised animation state (0x2617bfac or 0x55df2ba3), transitions it via SetAnimState to 0x60bc5784 when false or 0x4fd387ec when true (with zeroed sub-states and variant). Does nothing in other states. |

## BehaviorTowerControl

RTTI type: `BehaviorTowerControl` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `lookEffect() -> void` | direct / `send_command` | none | void | Writes the floating-point value 300.0 to an internal field on this BehaviorTowerControl instance. |
| `onEffect() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on this BehaviorTowerControl instance to 1. |
| `onWall() -> void` | direct / `send_command` | none | void | Resolves the tower control's linked lift entity handle (verifying it is alive and matches the expected behavior type) and enables collision on its "Close" submesh while setting an internal flag on the lift behavior to 1. |
| `startLift() -> void` | direct / `send_command` | none | void | Advances the behavior's animation sub_state to 2 if it is currently less than 2. |

## Ba0210

RTTI type: `Ba0210` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `callEv(int, bool) -> void` | direct / `send_command` | target (int): target index (0 or 1; other values are ignored), immediate (bool): if true, also sets the current state to target so the update skips straight to completion | void | When no call is currently pending and `target` is `0` or `1`, queues a transition to state `target` (which sets `"bOpen"` to `1` during transitions to `1`). If `immediate` is `true`, also updates the current state to match `target` so the update loop jumps directly to the completion sub-state (`3`). |
| `lock(bool) -> void` | direct / `send_command` | option (bool): boolean value stored as 0 or 1 in a companion integer field | void | Sets an internal boolean lock flag on `Ba0210` to `true` and stores the passed boolean argument (`0` or `1`) in a companion integer field shared with `unlock`. |
| `unlock(bool) -> void` | direct / `send_command` | option (bool): boolean value stored as 0 or 1 in a companion integer field | void | Sets an internal boolean lock flag on `Ba0210` to `false` and stores the passed boolean argument (`0` or `1`) in a companion integer field shared with `lock`. |

## BehaviorAnim

RTTI type: `BehaviorAnim` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `close(bool) -> void` | direct / `send_command` | useAltState (bool): transitions to animation state `0xe241994d` when `true`, or `R_CLOSING` when `false`. | void | When currently in animation state `R_OPENING` or `0x4bd0f3f2`, clears layout user slot bit `(0, 0)` (and invokes an additional per-object helper for the three object IDs immediately following `ba2013`), then transitions to animation state `R_CLOSING` when `false` or `0xe241994d` when `true`. |
| `isOpen() -> bool` const | direct / `send_command` | none | `bool`: true when animation state is `R_OPENING` or `0x4bd0f3f2`, false otherwise | Returns true if this behavior's animation state is `R_OPENING` or `0x4bd0f3f2`, and false otherwise. |
| `open(bool) -> void` | direct / `send_command` | `start` (`bool`): transitions to animation state `0x4bd0f3f2` when true, or `R_OPENING` when false | void | When not already in animation state `R_OPENING` or `0x4bd0f3f2`, sets layout user-slot bit 0, marks the scene ID as saved for the three object IDs immediately following `ba2013`, and transitions to `R_OPENING` or state `0x4bd0f3f2`. |

## BehaviorC4Bomb

RTTI type: `BehaviorC4Bomb` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `doit(bool) -> void` | direct / `send_command` | altState (bool): transitions to animation state `0xdd4517a9` when `true`, or `0x33556836` when `false`. | void | When the C4 bomb is in its ready animation state (`0xf5b3f23c`), switches via `Behavior::SetAnimState` to animation state `0x33556836` when `altState` is `false` or `0xdd4517a9` when `true` (with sub-states and variant set to `0`). Does nothing in any other state. |
| `isReady() -> bool` const | direct / `send_command` | none | bool — `true` if the bomb's animation state is `0xf5b3f23c`, `false` otherwise. | Returns whether the C4 bomb's current animation state is `0xf5b3f23c`, the ready state required by `doit` and restored by `resetBomb`. |
| `resetBomb() -> void` | direct / `send_command` | none | void | Switches the C4 bomb back to its ready animation state (`0xf5b3f23c`, with sub-states and variant set to `0`) via `Behavior::SetAnimState` if it is not already in that state. |

## BehaviorHackingAnim

RTTI type: `BehaviorHackingAnim` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `close(bool) -> void` | direct / `send_command` | bool: selects the target closed animation state (0xc1c056e4 when false, 0xe241994d when true) | void | If currently in animation state R_OPENING (0x9ab76993) or 0x4bd0f3f2, transitions via SetAnimState to 0xc1c056e4 when false or 0xe241994d when true (with zeroed sub-states and variant). Before switching state, invokes the openSceneState meta parameter handler with 0 if present, or otherwise records the entity layout's scene ID in the saved-ID array (when its save bit is set) and clears layout user slot bit 0. |
| `isOpen() -> bool` const | direct / `send_command` | none | `bool`: true when the animation state is `0x4bd0f3f2` or `R_OPENING`, false otherwise | Checks whether the behavior's animation state is `0x4bd0f3f2` or `R_OPENING`. |
| `open(bool) -> void` | direct / `send_command` | bool: selects the target open animation state (R_OPENING when false, 0x4bd0f3f2 when true) | void | If not already in animation state R_OPENING (0x9ab76993) or 0x4bd0f3f2, transitions via SetAnimState to R_OPENING when false or 0x4bd0f3f2 when true (with zeroed sub-states and variant). Before switching state, invokes the openSceneState meta parameter handler with 1 if present, or otherwise marks the entity layout's scene ID as saved and sets layout user slot bit 0. |

## BehaviorSetItem

RTTI type: `BehaviorSetItem` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `lock() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on this BehaviorSetItem instance to 1 (cleared to 0 by unlock). |
| `pick() -> void` | direct / `send_command` | none | void | If a played character exists, calls `HandlePickupAnimsOnPl` on the player with this item's `entity_info` and increments this behavior's `sub_state` by `1`. |
| `unlock() -> void` | direct / `send_command` | none | void | Clears the internal 32-bit flag on this BehaviorSetItem instance to 0 (set to 1 by lock). |

## Bga010

RTTI type: `Bga010` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `fadeTrain() -> void` | direct / `send_command` | none | void | If the active player's `handleEmHackLoop` resolves to a live `Em0010`, assigns it a grid-transformed world position raised by 0.5 on Y along with parameters `90.0` and `3`, switches that `Em0010` to behavior state `1000`, clears all log messages, and increments an internal counter. Unconditionally resets this object's own behavior state to `0`. |
| `resetTrain() -> void` | direct / `send_command` | none | void | Resets the object's stage index to `0`, kills its active `UITimer` and clears adjacent timer state, resets a global drop-resource flag, and empties a global tracked-entity list after updating matching live behaviors (including switching matching behaviors to the `Run` state). |
| `startTrain() -> void` | direct / `send_command` | none | void | Sets this object's behavior state to `2` (contrasting with `fadeTrain`, which resets the same state to `0`). |

## Et002c

RTTI type: `Et002c` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `complete() -> void` | direct / `send_command` | none | void | Fades out existing particles on the object's particle socket and emits particle ID `207` (tag `207`) on that socket targeting this object. |
| `repair() -> void` | direct / `send_command` | none | void | Fades out existing particles on the object's particle socket and emits particle ID `206` (tag `206`) on that socket targeting this object. |
| `repairCancel() -> void` | direct / `send_command` | none | void | Fades out existing particles on the object's particle socket, and if `enabled_type` is `1`, emits particle ID `205` (tag `205`) on that socket targeting this object. |

## Et002e

RTTI type: `Et002e` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `complete() -> void` | direct / `send_command` | none | void | Fades out the object's particle socket, stops `"stop_core_hack_release_lp"` via `vEmitSoundGlobal` if the active sound field is non-zero (clearing it), plays `"core_hack_release_compleat"`, emits particle ID `3` (tag `3`) targeting this object, and sets `state` to `Walk`. |
| `repair() -> void` | direct / `send_command` | none | void | Restarts the global looping sound `"core_hack_release_lp"` via `Behavior::vEmitSoundGlobal`: if a sound handle is already stored on the entity, emits `"stop_core_hack_release_lp"` and clears it first, then emits `"core_hack_release_lp"` and saves the returned handle. |
| `repairCancel() -> void` | direct / `send_command` | none | void | If the entity holds an active sound handle for `"core_hack_release_lp"`, stops it by emitting `"stop_core_hack_release_lp"` via `Behavior::vEmitSoundGlobal` and clears the stored handle. |

## Ba0106

RTTI type: `Ba0106` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `down(bool) -> void` | direct / `send_command` | alt_state (bool): selects state 0x39b79c76 when true or 0x701049c5 when false | void | If the `Ba0106` object is currently in its up animation state (`0x2617bfac`), transitions it via `Behavior::SetAnimState` to state `0x39b79c76` when `true` or `0x701049c5` when `false` (resetting sub-states to `0`); otherwise does nothing. |
| `isUp() -> bool` const | direct / `send_command` | none | bool: true if the current animation state equals 0x2617bfac | Returns `true` if the `Ba0106` object's current animation state is the up state (`0x2617bfac`), or `false` otherwise. |

## Ba0202

RTTI type: `Ba0202` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `callLockSe() -> void` | direct / `send_command` | none | void | Plays the `"ba0202_door_light_red"` sound effect attached to this `Ba0202` door at bone `0` via `Behavior::EmitSoundAttached` (skipped while subscreen model drawing is active). |
| `callUnLockSe() -> void` | direct / `send_command` | none | void | Plays the `"ba0202_door_light_green"` sound effect attached to this `Ba0202` door at bone `0` via `Behavior::EmitSoundAttached` (skipped while subscreen model drawing is active). |

## Ba0420

RTTI type: `Ba0420` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `down(bool) -> void` | direct / `send_command` | alt_state (bool): selects state 0x39b79c76 when true or 0x701049c5 when false | void | If the `Ba0420` object is currently in its up animation state (`0x2617bfac`), transitions it via `Behavior::SetAnimState` to state `0x39b79c76` when `true` or `0x701049c5` when `false` (resetting sub-states to `0`); otherwise does nothing. |
| `isUp() -> bool` const | direct / `send_command` | none | bool: true if the current animation state equals 0x2617bfac | Returns `true` if the `Ba0420` object's current animation state is the up state (`0x2617bfac`), or `false` otherwise. |

## Ba0435

RTTI type: `Ba0435` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEnemy(EntityPuid) -> void` | direct / `send_command` | `entity` (`EntityPuid`): unused | void | No-op. |
| `setShake() -> void` | direct / `send_command` | none | void | Sets a one-shot trigger flag on `Ba0435` so its next idle update clears the flag, transitions to animation state `1`, and plays animation `"0001"` once. |

## Ba2003

RTTI type: `Ba2003` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `down(bool) -> void` | direct / `send_command` | alt_state (bool): selects state 0x39b79c76 when true or 0x701049c5 when false | void | If the `Ba2003` object is currently in its up animation state (`0x2617bfac`), transitions it via `Behavior::SetAnimState` to state `0x39b79c76` when `true` or `0x701049c5` when `false` (resetting sub-states to `0`); otherwise does nothing. |
| `isUp() -> bool` const | direct / `send_command` | none | bool: true if the current animation state equals 0x2617bfac | Returns `true` if the `Ba2003` object's current animation state is the up state (`0x2617bfac`), or `false` otherwise. |

## BehaviorAutoDoor

RTTI type: `BehaviorAutoDoor` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `doorLock(bool, bool) -> void` | direct / `send_command` | locked (bool): whether the door is locked; silent (bool): sets `skip_lock_sound` to suppress the lock sound when `true`. | void | Sets the automatic door's `locked` and `skip_lock_sound` flags, and serializes `locked` as an integer (`0` or `1`) into the `bLock` node of the door's document tree when present. |
| `doorOpenLock(bool) -> void` | direct / `send_command` | held_open (bool): whether the door is held open. | void | Sets the automatic door's `held_open` flag and serializes it as an integer (`0` or `1`) into the `bOpenLock` node of the door's document tree when present. |

## BehaviorBeltConveyor

RTTI type: `BehaviorBeltConveyor` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `isRun() -> bool` const | direct / `send_command` | none | bool — `true` if the conveyor's animation state equals `0x94cb7432`, `false` otherwise. | Returns whether the belt conveyor's current animation state is `0x94cb7432`. |
| `run(float) -> void` | direct / `send_command` | speed (float): belt speed along the conveyor's local +Z axis. | void | Updates the conveyor's speed and recomputes its world-space velocity vector by transforming its local +Z direction through its model transform matrix and scaling by `speed`. Carried objects add this velocity multiplied by scaled frametime to their world position each update; does nothing if `speed` already matches the stored value. |

## BehaviorBh

RTTI type: `BehaviorBh` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `callBreak(int) -> void` | direct / `send_command` | count (int): must be greater than `0` for the break effect to run. | void | Does nothing if `count <= 0`; otherwise increments an internal counter to pick effect ID `10`, `11` (when the prior count is `1`), or `12` (when `2`), updates a particle socket vector by scaling an object vector by `3.0` and rotating it by an object angle, and emits the particle via `cObj::EmitParticle` when that effect resource exists. |
| `isBreakBh() -> int` const | direct / `send_command` | none | int — `1` if the internal signed 32-bit field is negative (`< 0`), otherwise `0`. | Returns `1` when an internal signed 32-bit status field on the behavior is less than `0`, and `0` otherwise. |

## BehaviorElevDoor

RTTI type: `BehaviorElevDoor` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `callEv(int, float, bool) -> void` | direct / `send_command` | `floor` (`int`): target floor index; `arriveTime` (`float`): arrival time; `isRide` (`bool`): ride flag passed to `RequestFloor` | void | Calls `ElevatorAction::RequestFloor` on `elevatorAction` when `elevatorAction` is non-null and unsigned `floorIndex` is less than `2`. |
| `resetArriveTime(float) -> void` | direct / `send_command` | `arriveTime` (`float`): new value assigned to `arriveTime` | void | Assigns the given float value to the elevator door's `arriveTime` field. |

## BehaviorHacking

RTTI type: `BehaviorHacking` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `endLock() -> void` | direct / `send_command` | none | void | If the extended action state is currently LOCK (value 0), switches it to WAIT (value 0) and enables hacking (can_hack = 1). For object bg4010, also fades out its active particle socket and emits particle ID 0xb attached to that socket on this object. |
| `startLock() -> void` | direct / `send_command` | none | void | When `ex_action_state` is `WAIT` (`0`), switches it to `LOCK` (`0`) and sets `can_hack` to `0`. |

## BehaviorSwitchEffect

RTTI type: `BehaviorSwitchEffect` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `turnOFF() -> void` | direct / `send_command` | none | void | If the switch effect is currently in animation state 0xc1254ee5, transitions it to animation state 0x55c5b299 via SetAnimState (with zeroed sub-states and variant). Does nothing in other states. |
| `turnON() -> void` | direct / `send_command` | none | void | If the switch effect is not already in animation state 0xc1254ee5, transitions it to animation state 0xc1254ee5 via SetAnimState (with zeroed sub-states and variant). |

## BehaviorTransporterBa

RTTI type: `BehaviorTransporterBa` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `lock() -> void` | direct / `send_command` | none | void | Dispatches to a virtual method that sets an internal 32-bit flag on this BehaviorTransporterBa instance to 1 (cleared to 0 by unlock). |
| `unlock() -> void` | direct / `send_command` | none | void | Dispatches to a virtual method that clears the internal 32-bit flag on this BehaviorTransporterBa instance to 0 (set to 1 by lock). |

## Bg6000

RTTI type: `Bg6000` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `rock() -> void` | direct / `send_command` | none | void | Clears an internal 32-bit state flag on the object to 0 (the opposite of `unrock`, which sets the same flag to 1). |
| `unrock() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit state flag on the object to 1 (the opposite of `rock`, which clears the same flag to 0). |

## Bg6004

RTTI type: `Bg6004` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `lock() -> void` | direct / `send_command` | none | void | Transitions the behavior to animation state `0xda99f9e3` (with sub-states and variant reset to 0) via `Behavior::SetAnimState` if it is not already in that state. |
| `unlock() -> void` | direct / `send_command` | none | void | Transitions the behavior to animation state `0x8c626446` (with sub-states and variant reset to 0) via `Behavior::SetAnimState` if it is not already in that state. |

## Bga201

RTTI type: `Bga201` · Methods: 2

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setBrinkPowerOff(unsigned int) -> void` | direct / `send_command` | unsigned int value: unsigned integer parameter stored alongside the power-off state | void | Clears the object's power state flag to `0` (opposite of `setPowerOn`) and stores the provided unsigned integer parameter on the object. |
| `setPowerOn() -> void` | direct / `send_command` | none | void | Sets the object's power state flag to `1` (opposite of `setBrinkPowerOff`, which clears it to `0`). |

## Ba0109

RTTI type: `Ba0109` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `resetObj(int) -> void` | direct / `send_command` | mode (int): reset state selector (0, 1, or 2; other values leave animation state unchanged) | void | Clears an internal `Ba0109` state field to `0`, then transitions the object via `Behavior::SetAnimState` (with sub-states set to `0`) to animation state `0x802dd7af` for `0`, `0xf72ae739` for `1`, or `0x6e23b683` for `2`. Values outside `0..=2` only clear the internal field without changing animation state. |

## Ba0410

RTTI type: `Ba0410` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setUndead() -> void` | direct / `send_command` | none | void | Transitions the `Ba0410` object to animation state `1` with all sub-states set to `0` via `Behavior::SetAnimState`. |

## Ba0630

RTTI type: `Ba0630` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setStart() -> void` | direct / `send_command` | none | void | Advances the `Ba0630` object's animation `sub_state` to `2` if it is currently less than `2`; otherwise does nothing. |

## Ba2000

RTTI type: `Ba2000` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `showEffect() -> void` | direct / `send_command` | none | void | Clears and immediately fades out any active particle on `Ba2000`'s particle socket, then emits particle effect ID `1` attached to this object on that socket via `cObj::EmitParticle`. |

## Ba2017

RTTI type: `Ba2017` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `reset() -> void` | direct / `send_command` | none | void | Resets the `Ba2017` hacking object to animation state `Neutral` (sub-states `0`), restores its model alpha to `1.0`, sets its `IS_ACTIVE` flag, refreshes model visibility and mesh skinning, and re-enables collision. Also clears an internal field and sets its `BehaviorHacking` extended action state to `WAIT`. |

## Ba2018

RTTI type: `Ba2018` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `canHack(bool) -> void` | direct / `send_command` | enabled (bool): true to allow hacking, false to disallow | void | Sets `Ba2018`'s internal hackable flag to `1` (`true`) or `0` (`false`) and serializes that value to its `"bCanHack"` document node property. When set to `true`, also flips a secondary status flag from `0` to `1` if an internal object field equals `0xf0305`. |

## Ba4220

RTTI type: `Ba4220` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `open() -> void` | direct / `send_command` | none | void | Sets the `Ba4220` object's animation `sub_state` to `1`. |

## Baa010

RTTI type: `Baa010` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setTerminate() -> void` | direct / `send_command` | none | void | Marks the owning entity with `CLEAR`, deactivates and suspends its associated behaviors, disables mesh skinning and hides their models, and calls `vUnload` on each. Also destroys and frees the entity's `AnimationManager` if present, and sets `WAIT_ASSETS_REFERENCED` when no loaded-asset behavior remains. |

## BaAnimal

RTTI type: `BaAnimal` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `clearUndead() -> void` | direct / `send_command` | none | void | Clears the `BaAnimal`'s minimum-health ratio floor to `0.0`, removing the damage clamp that prevents health from falling below a configured fraction of `max_health` so the animal can be killed. |

## Bab000

RTTI type: `Bab000` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `switchMeshRand() -> void` | direct / `send_command` | none | void | If the object's behavior is loaded, advances the LCG RNG to select a random index in `0..mesh_count - 1`, then iterates over all meshes except the last, showing only the matching mesh and hiding the rest. |

## BehaviorBg

RTTI type: `BehaviorBg` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `callSEformObj(HashedString, int) -> void` | direct / `send_command` | soundName (HashedString): sound event name to play; boneIndex (int): bone index on this object passed to the sound source info. | void | Registers and plays a sound event via `CreateSoundEvent` using this object as the source at `boneIndex`, with sound flags set to `0` (not attached to follow the source). Falls back to an empty sound name if `soundName` is empty. |

## BehaviorDrop

RTTI type: `BehaviorDrop` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `init() -> void` | direct / `send_command` | none | void | Dispatches directly to an overridable virtual method on the `BehaviorDrop` instance with no additional work in the wrapper. |

## BehaviorGate

RTTI type: `BehaviorGate` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `startClose(float) -> void` | direct / `send_command` | animSpeed (float): custom gate animation speed used in place of the default `gate_anim_speed`. | void | When the gate is in state `1`, transitions it to state `0`, overrides its animation speed with `animSpeed` (replacing the default `gate_anim_speed`), and runs the gate animation update, which plays animation `0000` on the entity's `AnimationManager` for object ID `0xf0501`. |

## BehaviorLibraryAccessPoint

RTTI type: `BehaviorLibraryAccessPoint` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setHackingEnable() -> void` | direct / `send_command` | none | void | Sets the access point's internal enable flag to 1 and, if its current behavior state is 0, changes the behavior state to 2. |

## BehaviorTransporter

RTTI type: `BehaviorTransporter` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `access() -> void` | direct / `send_command` | none | void | Dispatches to a virtual method whose BehaviorTransporter implementation is a no-op (returns immediately with no effect unless overridden by a subclass). |

## Bg0130

RTTI type: `Bg0130` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `offLight() -> void` | direct / `send_command` | none | void | Calls `ParticleSocket::FadeOut` with `(0.0, 0.0, 0)` on an embedded `ParticleSocket` member of the object. |

## Bg5032

RTTI type: `Bg5032` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEndMovieEff() -> void` | direct / `send_command` | none | void | Immediately fades out active particle effects on the object's particle socket and emits particle effect ID 6 (tagged 6) onto that socket. |

## Bg503a

RTTI type: `Bg503a` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setMenuUI() -> void` | direct / `send_command` | none | void | Sets flag bit 0x40000000 in the flags field of every non-null entry across the object's 26 tracked sub-object pointers. |

## Bg6001

RTTI type: `Bg6001` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `startCountDown() -> void` | direct / `send_command` | none | void | Dispatches through the vtable to `Bg6001::EnableNotHackingTimer`, setting the object's countdown timer flag to 1. |

## BgAccess

RTTI type: `BgAccess` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `forceAccess() -> void` | direct / `send_command` | none | void | Pushes action event ID `0x29` (41) into `ACT_EVENT_MANAGER` via `ActEventManager::PushEventAt` using this object's entity info, current position (`cModel::GetPosition`), current rotation (`Behavior::GetRotation`), and an integer parameter queried from the object's vtable. |
