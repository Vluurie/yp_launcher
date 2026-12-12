# Enemy and boss methods

Part of the [Object and command methods](_methods.md) reference (211 methods across 14 classes).

Methods on base enemies (`EmBase`), hacking enemies (`HackingEnemy`), and boss/enemy subclasses (`Em*`). Reach a placed enemy through `Nams.entity("0x...")` or a `ScriptAction` entity variable.

## Classes on this page

- [EmBase](#embase) (88)
- [HackingEnemy](#hackingenemy) (45)
- [Em1100](#em1100) (22)
- [Em4000](#em4000) (18)
- [Em8000](#em8000) (10)
- [Em5000](#em5000) (8)
- [Em1050](#em1050) (5)
- [Em1090](#em1090) (4)
- [Em8800](#em8800) (4)
- [Em7000](#em7000) (3)
- [Em0010](#em0010) (1)
- [Em0110](#em0110) (1)
- [Em1000](#em1000) (1)
- [Em3000](#em3000) (1)

## EmBase

RTTI type: `EmBase` · Methods: 88

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `addExpDirect() -> void` | direct / `send_command` | none | void | Grants the player experience based on the enemy's level, scaled by any equipped `ExpGainUp` passive bonus on the active player (clamped to at least 1), and triggers item drops. |
| `callEnemy() -> void` | direct / `send_command` | none | void | Tail-calls a subclass-overridable virtual method on this enemy instance with no additional arguments. |
| `callSeM1040Guide1() -> void` | direct / `send_command` | none | void | Emits the sound effect `M1040_Park_Guide_1st` from this enemy via virtual sound emission. |
| `callSeM1040Guide2() -> void` | direct / `send_command` | none | void | Emits the sound effect `M1040_Park_Guide_2nd` from this enemy via virtual sound emission. |
| `changeEnemy() -> void` | direct / `send_command` | none | void | Switches the unit to enemy mode by clearing the `NPC` object flag and setting its lock-on mode to `Enemy`. Also clears hit flag `0x10000` across all 30 collision hitboxes and sets the damage-type field to `1` on all attached damage entries. |
| `changeNPC() -> void` | direct / `send_command` | none | void | Switches the unit to NPC mode by setting the `NPC` object flag, disabling lock-on, and clearing its aggro state to `0`. Also sets hit flag `0x10000` across all 30 collision hitboxes and sets the damage-type field to `2` on all attached damage entries. |
| `clearDispHpBar() -> void` | direct / `send_command` | none | void | Hides the enemy's HP bar by clearing its active HP gauge timer, disabling its HP-bar display flags, and resetting its related HP-bar state field to `0`. |
| `clearHackingStageLabel() -> void` | direct / `send_command` | none | void | Clears the behavior's `with_label` field by setting it to `0`. |
| `clearSetFlagNoAttackDie() -> void` | direct / `send_command` | none | void | Clears the `NoAttack` bit in the enemy's object flags (`obj_flags`). |
| `clearUndead() -> void` | direct / `send_command` | none | void | Resets the enemy's minimum health (`health_min`) to `0.0`. |
| `enableLoockCtrlPL() -> void` | direct / `send_command` | none | void | Enables the enemy's `look` flag (`true`) and resets `ignore_player_timer` to `0.0`. |
| `endCoverBoar() -> void` | direct / `send_command` | none | void | Resets the stored target entity handle (set by `setCoverBoar`), returns the enemy to its neutral animation state via `vGoToNeutralState`, and clears an internal state field to `0`. |
| `endDefChase() -> void` | direct / `send_command` | none | void | Returns the enemy to its neutral animation state by tail-calling `vGoToNeutralState`, which selects the idle state appropriate for the enemy's type and flags. |
| `endHackingSpStun() -> void` | direct / `send_command` | none | void | Calls `BehaviorHacking::SetExActionState` with ID `0xdc1bfec5` and value `0`, transitions the enemy to its neutral state via `vGoToNeutralState`, and clears bit `0x10000` on `hit_flags` of the first hit-array entry. |
| `endNotExplode() -> void` | direct / `send_command` | none | void | Clears bit `0x2000` in the enemy's `obj_flags` bitmask. |
| `endSleep() -> void` | direct / `send_command` | none | void | Sets the enemy's `end_sleep` field to `1`. |
| `endSQParade() -> void` | direct / `send_command` | none | void | Sets the enemy's `sq_parade` field to `-2`. |
| `endTraining() -> void` | direct / `send_command` | none | void | Sets the `NPC` object flag, disables lock-on, sets hit flag `0x10000` on all 30 collision hitboxes, clears an internal state flag and `stun_state_timer`, and restores HP to `max_health`. If currently in state `DieMove`, transitions to animation state `Parry_thing`; otherwise calls `vGoToNeutralState`. |
| `endTrainingB() -> void` | direct / `send_command` | none | void | Clears an internal state flag to `0` and transitions the enemy into animation state `DieMove` (substate `0`). |
| `forceSandApeear() -> void` | direct / `send_command` | none | void | If the enemy's current behavior state equals `Pod_Fire_Rocket`, sets its animation state to `Pod_Swing` (with arguments `0, 0, 0`). |
| `goRomeoJuliet() -> void` | direct / `send_command` | none | void | Switches the unit to hostile enemy mode (clearing the `NPC` flag, setting lock-on mode to `Enemy`, clearing hit flag `0x10000` on all 30 hitboxes, and setting damage-type to `1` on all damage entries). Also clears an internal attack-suppression flag to `0`, unblocking attacks and allowing enemies with `enabled_type` `0x61` or `0x62` to aggro onto the nearest buddy target. |
| `hapClearParam() -> void` | direct / `send_command` | none | void | Clears the HAP parameters named `Hp` and `Hacked` on this enemy. |
| `hapSaveParam() -> void` | direct / `send_command` | none | void | Looks up the enemy's HAP document node and synchronizes its `"Hp"` and `"Hacked"` attributes with the enemy's health and hacked fields (no-op if the node is null). |
| `offAlwaysSuerArmor() -> void` | direct / `send_command` | none | void | Sets the enemy's `always_super_armor` flag to `false`. |
| `offCheckerEff() -> void` | direct / `send_command` | none | void | Immediately fades out particle effects tagged `215` (`0xD7`) on the enemy's particle socket, then emits `em001f` particle effect `216` (`0xD8`) (tagged `0xD8`) attached to this enemy. |
| `offDefChase() -> void` | direct / `send_command` | none | void | Sets the enemy's `def_chase` flag to `false`. |
| `offDefScared() -> void` | direct / `send_command` | none | void | When the enemy is in behavior state `State_0x58`, resets `state_variant` to `0` if its object ID is `emb007`, or otherwise sets animation state `State_0x58` with variant `6` and flags `0, 0`. |
| `offDmgScared() -> void` | direct / `send_command` | none | void | Sets the enemy's `dmg_scared` flag to `false`. |
| `offEffDojoField() -> void` | direct / `send_command` | none | void | If an effect tagged `10` is active on the enemy's particle socket, fades out the socket's effects and plays the global sound `"M5100_S0010_GM_barrier_out"`. |
| `offEm001dStopEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's `em001d_stop_enabled` flag to `false`. |
| `offHackingEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's `hacking_enabled` flag to `false`. |
| `offNoDieSuperArmor() -> void` | direct / `send_command` | none | void | Sets the enemy's `no_die_super_armor` flag to `false`. |
| `onAlwaysSuerArmor() -> void` | direct / `send_command` | none | void | Sets the enemy's `always_super_armor` flag to `true`. |
| `onBreakArmEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's `break_arm_enable` flag to `true`. |
| `onDefChase() -> void` | direct / `send_command` | none | void | Sets the enemy's `def_chase` flag to `true`. |
| `onDefScared() -> void` | direct / `send_command` | none | void | Sets the enemy's animation state to `State_0x58` with variant `2` and flags `0, 1`. |
| `onDmgScared() -> void` | direct / `send_command` | none | void | Sets the enemy's `dmg_scared` flag to `true`. |
| `onEffDojoField() -> void` | direct / `send_command` | none | void | If no effect tagged `10` is active on the enemy's particle socket, emits `emb00f` particle effect `10` (tagged `10`) onto that socket and plays the global sound `"M5100_S0010_GM_barrier_in"`. |
| `onEm001dStopAction() -> void` | direct / `send_command` | none | void | Sets an internal state flag on the enemy instance to `1`. |
| `onEm001dStopEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's `em001d_stop_enabled` flag to `true`. |
| `onHackingEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's `hacking_enabled` flag to `true`. |
| `onHackingNoReaction() -> void` | direct / `send_command` | none | void | Sets the enemy's `hacking_no_reaction` flag to `true`. |
| `onNoDieSuperArmor() -> void` | direct / `send_command` | none | void | Sets the enemy's `no_die_super_armor` flag to `true`. |
| `resetEm001dStopTimer() -> void` | direct / `send_command` | none | void | Sets a pair of internal float fields on the enemy (also initialized on hijack, with the second used to reload the first) to `3600.0`. |
| `resetSlide() -> void` | direct / `send_command` | none | void | If the enemy is not currently active (`IS_ACTIVE` clear), copies `home_pos` into its world position, sets its Y rotation to `stateWorkFloat0`, and calls virtual `vActivate` (activating the enemy and updating visibility and skinning on it, its weapons, and attached equipment). |
| `setBrandHap() -> void` | direct / `send_command` | none | void | Looks up the currently controlled player and, if present, triggers `OnAccBoostHijacked` on this enemy targeting the player's entity. |
| `setCoverBoar() -> void` | direct / `send_command` | none | void | Searches the auto-lock-on list for the first valid `ema000` entity whose `set_type_2` is `2` or `3`. If found, stores its entity handle on this enemy, copies its world position into the enemy's target location, and sets `go_point` to `2`. |
| `setDefChaseType(float) -> void` | direct / `send_command` | `value` (`float`): value stored in `def_chase_type` | void | Stores the given floating-point value in `def_chase_type` and sets `def_chase` to `true`. |
| `setDefenseMoveRtn(float) -> void` | direct / `send_command` | value: float — parameter stored on the enemy before entering animation state 0x58 | void | Sets flag bit `0x80000` on an object flags field, disables lock-on, sets an internal state field to `1`, sets hit flag `0x10000` across all 30 collision hitboxes, and sets the damage-type field to `0` on all attached damage entries. Stores the float parameter, clears an adjacent internal field to `0`, and transitions the enemy into animation state `0x58` (substate `0`). |
| `setDelayedVirus() -> void` | direct / `send_command` | none | void | If the enemy is currently flagged as `hacked`, clears the `hacked` flag, sets health to `0`, and invokes the enemy's death and drop processing routine (no-op if not hacked). |
| `setDieRtn() -> void` | direct / `send_command` | none | void | Calls the enemy's virtual `vSetDieRtn` method, which transitions the action state to `0xac` (`DieMove`) or `0xa9` (substate `0`) depending on the current state, `objID`, and `obj_flags` bit `0x2000`. |
| `setDieRtnNoDrop() -> void` | direct / `send_command` | none | void | Sets internal flags that suppress item drops (including `HealDropsUp` rolls) and EXP rewards on death, then tail-calls a virtual method on the enemy. |
| `setDisappearDie() -> void` | direct / `send_command` | none | void | Sets the `disappear_die` field to `1`. |
| `setDownLoop() -> void` | direct / `send_command` | none | void | Transitions the enemy into animation state `Pick_Up_Item` (substate `0`) and immediately fades out all active particle effects on two of its particle sockets. |
| `setEffMosaic(int) -> void` | direct / `send_command` | `eff_mosaic` (`int`): value assigned to `eff_mosaic` | void | Sets the `eff_mosaic` integer field to the given value. |
| `setEm0030Spin() -> void` | direct / `send_command` | none | void | Transitions the enemy to action state `0x68` (`Em0030Spin`), substate `2`. |
| `setEm1050DieMove() -> void` | direct / `send_command` | none | void | Sets the `Target` object flag, sets `muteki_timer` to `2.0` seconds, disables lock-on targeting, and sets health to `1`. Also invokes an internal helper on the enemy's entity handle and transitions the enemy into animation state `DieMove` with substate `4`. |
| `setEmb000PowerUp() -> void` | direct / `send_command` | none | void | If the enemy's object ID is `emb000`, emits `emb000` particle effect `200` attached to this enemy and plays the sound `"em0000_unique_rage"`. Also sets an internal state flag to `1` and sets bit `0x8` in an `exEmInfo` flags field (no-op for other object IDs). |
| `setFlagWave() -> void` | direct / `send_command` | none | void | If the enemy is alive (`vIsAlive`), transitions it into animation state `Use_Corpse_3` with substate `12` (`0xC`). |
| `setForceWalk(float) -> void` | direct / `send_command` | value: float — parameter stored in stateWorkFloat0 | void | Transitions the enemy into animation state `Fall` (substate `0`) and stores the provided float argument in `stateWorkFloat0`. |
| `setGoPoint(Hw::cVec4) -> void` | direct / `send_command` | `location` (`Hw::cVec4`): 4D vector copied into `location` | void | Sets `go_point` to `1` and copies the given `Hw::cVec4` into `location`. |
| `setHackingStageLabelByHap(HashedString) -> void` | direct / `send_command` | `label` (`HashedString`): label string copied into `hacking_stage_label` | void | Sets `with_label` to `1` and copies the string from the `HashedString` argument (or an empty string if null) into `hacking_stage_label` (32-byte buffer). |
| `setHapAttackTarget(EntityPuid) -> void` | direct / `send_command` | `target` (`EntityPuid`): entity identifier resolved to a behavior and passed to `SetHateTarget` | void | Resolves the given `EntityPuid` to an entity and its behavior (passing null if unresolved) and assigns it as this enemy's hate target via `SetHateTarget`. |
| `setHpFromRate(float) -> void` | direct / `send_command` | `rate` (`float`): multiplier applied to `max_health` | void | Computes `max_health * rate + 0.5`, truncates the result to a 32-bit signed integer, and stores it in `health`. |
| `setMutekiTimer(float) -> void` | direct / `send_command` | `duration` (`float`): duration assigned to `muteki_timer` | void | Sets the invincibility timer (`muteki_timer`) to the given duration. |
| `setNoDashTimer(float) -> void` | direct / `send_command` | value: float — float value written to both fields | void | Stores the given float value into a pair of consecutive float fields on the enemy (both zero-initialized on construction). |
| `setNpcScare() -> void` | direct / `send_command` | none | void | Checks whether the enemy is alive (`vIsAlive`); if so, transitions its animation state to `Flying_Mech_Mode` with substate `10`. |
| `setRoarRtn() -> void` | direct / `send_command` | none | void | Queries the enemy's attack-selection routine against its current `target_handle` entity using selector value `0x32`. If a match is found, sets the enemy's animation state (substate `0`) to the selected state, falling back to animation state `0x83` if the returned state is negative. |
| `setRoboOil() -> void` | direct / `send_command` | none | void | Calls `BehaviorHacking::SetExActionState` with state ID `0xee286643` and argument `0`, and sets `has_oil` to `true`. |
| `setRtnDmageElectricEscape() -> void` | direct / `send_command` | none | void | Sets the enemy's `enabled_type` to `0x2e`, enables `obj_flags` bit `0x2000`, sets `death_immunity_timer` to `1000.0` with `death_immunity_min_health` of `2`, sets a second float field to `1000.0`, and zeroes another float field. Also assigns this enemy's entity handle to `cCameraGame` with a `3.0` timer (or resets that camera handle if entity info is null). |
| `setSandAppearWaitClear() -> void` | direct / `send_command` | none | void | Clears the enemy's wait flag—allowing the `Pod_Fire_Rocket` branch in `EmBase::vUpdateStateLogic` to proceed past its early return to check horizontal XZ distance to the player—and calls `EmBase::vSetAnimationState` to enter animation state `0x25` with substate `0`. |
| `setSandDiveEscape() -> void` | direct / `send_command` | none | void | Sets `sand_dive_escape` to `1`. |
| `setSlideEndPos(Hw::cVec4) -> void` | direct / `send_command` | pos: Hw::cVec4 — 4D vector copied into the enemy | void | Copies all four components (`x`, `y`, `z`, `w`) of the given `Hw::cVec4` into a stored vector field on the enemy. |
| `setSuicideDrop() -> void` | direct / `send_command` | none | void | Sets the enemy's `unique_id` to `0x21`, sets `muteki_timer` (invulnerability timer) to `2.0`, and transitions its animation state to `ShootNPC2BArtillery` with substate `0`. |
| `setSurpriseA() -> void` | direct / `send_command` | none | void | Transitions the enemy to action state `0x57` (`SupriseA`), substate `0`, with trailing arguments `(0, 0)`. |
| `setSurpriseB() -> void` | direct / `send_command` | none | void | Transitions the enemy to action state `0x57` (`SupriseA`), substate `0`, with trailing arguments `(0, 1)`. |
| `setSurpriseC() -> void` | direct / `send_command` | none | void | Transitions the enemy to action state `0x57` (`SupriseA`), substate `0`, with trailing arguments `(0, 2)`. |
| `setTargetIcon() -> void` | direct / `send_command` | none | void | Dispatches a no-argument virtual method call on the enemy instance via its vtable. |
| `startDispHpBar() -> void` | direct / `send_command` | none | void | Enables HP bar display by setting `display_hp_bar` to `true` and `display_hp_bar_off` to `false`. |
| `startDispHpBarNoWarning() -> void` | direct / `send_command` | none | void | Enables HP bar display without warning by setting `display_hp_bar` to `true`, `display_hp_bar_off` to `false`, and `display_hp_bar_no_warning` to `true`. |
| `startRace() -> void` | direct / `send_command` | none | void | If `puid.mixin` is non-null, transitions the enemy to action state `0x63` (`Race`), substate `2`. |
| `startSlide() -> void` | direct / `send_command` | none | void | If the enemy is currently in action state `0x6b`, substate `1`, transitions it to action state `0x6b`, substate `2`. |
| `startSQParade() -> void` | direct / `send_command` | none | void | Sets `sq_parade` to `0`. |
| `startSQParade2nd() -> void` | direct / `send_command` | none | void | Sets `sq_parade` to `2`. |
| `startTraining() -> void` | direct / `send_command` | none | void | Clears the `NPC` bit from `obj_flags`, restores `health` to `max_health`, sets an internal mode field to `1`, switches `ExLockOn` mode to `Enemy`, and clears hit flag bit `0x10000` across all 30 hitbox slots. If the enemy is currently in the `Training` animation state, transitions it to `Training` substate `2`. |
| `startTrainingB() -> void` | direct / `send_command` | none | void | Clears the `NPC` bit from `obj_flags`, sets an internal mode field to `2`, switches `ExLockOn` mode to `Enemy`, and clears hit flag bit `0x10000` across all 30 hitbox slots. Leaves current health and animation state unchanged. |
| `stopRomeoJuliet() -> void` | direct / `send_command` | none | void | Sets the `NPC` bit in `obj_flags`, switches `ExLockOn` mode to `DisabledMaybe`, resets `aggro_state` to `0`, sets hit flag bit `0x10000` across all 30 hitbox slots, and sets the damage-type field on every `ExDamage` entry to `2`. Also sets a combat-suppression flag to `1`, causing `vTryAttack` to return `0` and blocking buddy-target aggro acquisition in `UpdateAggroTarget`. |
| `unlockEmList() -> void` | direct / `send_command` | none | void | Unlocks this enemy's entry in `PlayerDataManager` via `EmUnlockToPlayerData`, passing `objID`, `eObjId`, `set_type_2`, `obj_flags`, `-1`, and `0`. |

## HackingEnemy

RTTI type: `HackingEnemy` · Methods: 45

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `changeBulletType_BigLaser() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `2` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeGunType_Cross`. |
| `changeBulletType_Laser() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `1` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeGunType_3Way`. |
| `changeBulletType_LongLaser() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `3` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeGunType_180`. |
| `changeBulletType_Missile() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `6` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. |
| `changeBulletType_Shot() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `0` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeGunType_OneShot`. |
| `changeBulletType_ShotRandom() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `5` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. |
| `changeGunType_180() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `3` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeBulletType_LongLaser`. |
| `changeGunType_360() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `4` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. |
| `changeGunType_3Way() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `1` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeBulletType_Laser`. |
| `changeGunType_Cross() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `2` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeBulletType_BigLaser`. |
| `changeGunType_OneShot() -> void` | direct / `send_command` | none | void | Sets the enemy's firing pattern mode to `0` in both its `hackingInfo` attack config (copied on `vInitAttackParams`) and its active attack-dispatch mode field. Shares its handler with `changeBulletType_Shot`. |
| `changeMoveType_AngleChase() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `AngleChase` (mode ID 12), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_BezierCurve() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `BezierCurve` (mode ID 4), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Circle() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Circle` (mode ID 15), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Eight() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Eight` (mode ID 14), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_HecticChase() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `HecticChase` (mode ID 7). During hit reactions, mode 7 also reloads a per-enemy hacking configuration value before continuing standard hit handling. |
| `changeMoveType_Path() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Path` (mode ID 2), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Random() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Random` (mode ID 5), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Reflect() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Reflect` (mode ID 10), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Repeat() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Repeat` (mode ID 13), then casts a geometry ray (flag `2`) from the enemy's position along an X-axis probe vector rotated by its orientation angle. If geometry is hit, it stores the scaled 3D distance to the impact point on the enemy. |
| `changeMoveType_RightAngle() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `RightAngle` (mode ID 11), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_RoundPath() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `RoundPath` (mode ID 3), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Stalk() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Stalk` (mode ID 8), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Stop() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Stop` (mode ID 0), updating the active mode checked by its hit-reaction switch tables. |
| `changeMoveType_Straight() -> void` | direct / `send_command` | none | void | Sets both the configured and active movement type of this hacking enemy to `Straight` (mode ID 9), updating the active mode checked by its hit-reaction switch tables. |
| `changeTargetType_ClockWise() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `ClockWise` (mode ID 5), taking effect immediately and persisting across attack-parameter initialization. |
| `changeTargetType_Fix() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `Fix` (mode ID 0), taking effect immediately and persisting across attack-parameter initialization. |
| `changeTargetType_Player() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `Player` (mode ID 1), taking effect immediately and persisting across attack-parameter initialization. |
| `changeTargetType_Random() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `Random` (mode ID 2), taking effect immediately and persisting across attack-parameter initialization. |
| `changeTargetType_Rolling() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `Rolling` (mode ID 4), taking effect immediately and persisting across attack-parameter initialization. |
| `changeTargetType_ShakeSide() -> void` | direct / `send_command` | none | void | Sets both the stored attack configuration and active runtime targeting mode of this hacking enemy to `ShakeSide` (mode ID 3), taking effect immediately and persisting across attack-parameter initialization. |
| `disableDamage() -> void` | direct / `send_command` | none | void | Sets `damage_disabled` to `true` and attaches particle effect `0x46` (from object `0x4002a`) to the hacking enemy's particle socket if not already active. When the entity is valid, it also reconfigures the enemy's `cObjHit` hit volume using the larger of its X/Z scale factors and its entity `hit_group_id` (with dedicated size and offset handling for object IDs `0x40013` and `0x4002a`) and sets an associated hit-volume float parameter to `1000000.0`. |
| `enableDamage() -> void` | direct / `send_command` | none | void | Starts the hacking enemy's shield fade-out timer by setting both `shield_fade_duration` and `shield_fade_timer` to `0.3`. |
| `onEscape() -> void` | direct / `send_command` | none | void | Transitions the hacking enemy to animation/behavior state `3` (with sub-arguments `0, 0, 0`) via its virtual `SetAnimationState` method. |
| `setBulletBlackShot(int, int, int) -> void` | direct / `send_command` | rangeStart (int): first bound of the randomized integer range; rangeEnd (int): second bound of the randomized integer range; activeValue (int): stored in active state when non-zero (0 leaves active state cleared) | void | Stores three black-shot configuration integers on the hacking enemy and resets its runtime black-shot state to zero. When the third argument is non-zero, it copies that value into the active state and rolls a random integer linearly interpolated between the first and second arguments via the LCG RNG. |
| `setBulletMaxNum(int) -> void` | direct / `send_command` | maxNum (int): maximum number of active spawned bullet entities allowed | void | Sets the maximum number of simultaneously active projectiles this hacking enemy may spawn, checked against its tracked bullet handle array before spawning `HackingEnemy` bullet entities (`0x40003` or `0x40026`). |
| `setBulletTypeInfo(int) -> void` | direct / `send_command` | setType (int): spawn `set_type` ID assigned to spawned projectile entities | void | Sets the `set_type` field populated in `SpawnData` whenever this hacking enemy spawns `HackingEnemy` bullet entities (`0x40003` or `0x40026`). |
| `setGunCWInter(float) -> void` | direct / `send_command` | interval (float): float stored as both the configured and active gun CW-interval parameter | void | Stores the float parameter directly in both the hacking enemy's attack configuration and its active runtime gun CW-interval field, taking effect immediately and persisting across attack-parameter initialization. |
| `setGunDirTurn(float, float) -> void` | direct / `send_command` | param1 (float): first gun direction-turn float; param2 (float): second gun direction-turn float | void | Stores two float gun direction-turn parameters in the hacking enemy's attack configuration. |
| `setGunDur(float, float) -> void` | direct / `send_command` | minDuration (float): lower bound of the randomized gun duration; maxDuration (float): upper bound of the randomized gun duration | void | Stores the minimum and maximum gun-duration floats in the hacking enemy's attack configuration, then rolls a random value between them via the LCG RNG, multiplies it by the frame-time constant, and writes it to both active gun-duration fields (one of which is passed when initializing fired bullets). |
| `setGunEnable(int) -> void` | direct / `send_command` | enable (int): integer flag stored in both the configured and active gun-enable fields | void | Sets both the configured and active runtime gun-enable integer flag on the hacking enemy, updating its live attack state immediately and persisting across attack-parameter initialization. |
| `setGunInter(float, float) -> void` | direct / `send_command` | minInterval (float): lower bound of the randomized gun interval; maxInterval (float): upper bound of the randomized gun interval | void | Stores the minimum and maximum gun-interval floats in the hacking enemy's attack configuration, then rolls a random value between them via the LCG RNG, multiplies it by the frame-time constant, and writes it to both the active gun-interval field and its countdown timer. |
| `setGunRot(float, float) -> void` | direct / `send_command` | param1 (float): first gun-rotation float; param2 (float): second gun-rotation float | void | Stores two float gun-rotation parameters in the hacking enemy's attack configuration. |
| `setGunSpeed(float) -> void` | direct / `send_command` | float speed: projectile speed multiplier. | void | Sets the hacking enemy's projectile speed multiplier in both its configuration block and active state. The active multiplier scales the velocity vector of fired projectiles and is further scaled when enemy attack intervals are adjusted. |
| `setMoveSpeedRate(float) -> void` | direct / `send_command` | float rate: floating-point value stored on the hacking enemy. | void | Stores the provided float value directly into the hacking enemy's internal parameter block with no immediate side effects. |

## Em1100

RTTI type: `Em1100` · Methods: 22

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `enableBridgeBreak() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1100 to 1. |
| `enableSTG() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1100 to 1. |
| `isEm1100AtkEnd() -> bool` const | direct / `send_command` | none | bool — current value of an internal 1-byte status flag on Em1100 | Returns the current value of an internal 1-byte boolean flag on Em1100. |
| `offAlphaArmTrans_L() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1100 to 1 (paired with onAlphaArmTrans_L, which clears the same flag to 0). |
| `offAlphaArmTrans_R() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1100 to 1 (paired with onAlphaArmTrans_R, which clears the same flag to 0). |
| `offArmTrans_L() -> void` | direct / `send_command` | none | void | Hides the `"arm_L"` and `"Crane_L"` meshes on the instance via `cMesh2Info::SetMeshShow`. |
| `offArmTrans_R() -> void` | direct / `send_command` | none | void | Hides the `"Crane_R"` mesh and a second mesh identified by an unlabeled static string on the instance via `cMesh2Info::SetMeshShow`. |
| `offAttackGun() -> void` | direct / `send_command` | none | void | Clears bit 0 of an internal 32-bit bitfield on Em1100 (paired with onAttackGun, which sets the same bit). |
| `offBrigdeTrans() -> void` | direct / `send_command` | none | void | Suspends and hides up to 6 linked entities stored on Em1100. For each valid entity behavior, sets IS_SUSPEND, clears SKINNING_ENABLED on its mesh flags, and sets model visibility to hidden via ModelInfoExt::SetVisibility. |
| `offWarEff() -> void` | direct / `send_command` | none | void | Ignores the Em1100 instance and invokes a virtual callback on the active cPhaseAbstract with integer argument 5 if a phase is active (paired with onWarEff, which invokes the same phase callback with 4). |
| `onAlphaArmTrans_L() -> void` | direct / `send_command` | none | void | Clears an internal 32-bit flag on Em1100 to 0 (paired with offAlphaArmTrans_L, which sets the same flag to 1). |
| `onAlphaArmTrans_R() -> void` | direct / `send_command` | none | void | Clears an internal 32-bit flag on Em1100 to 0 (paired with offAlphaArmTrans_R, which sets the same flag to 1). |
| `onArmTrans_L() -> void` | direct / `send_command` | none | void | Shows the `"arm_L"` and `"Crane_L"` meshes on the instance via `cMesh2Info::SetMeshShow`. |
| `onArmTrans_R() -> void` | direct / `send_command` | none | void | Shows the `"Crane_R"` mesh and a second mesh identified by an unlabeled static string on the instance via `cMesh2Info::SetMeshShow`. |
| `onAttackGun() -> void` | direct / `send_command` | none | void | Sets bit 0 of an internal 32-bit bitfield on Em1100 (paired with offAttackGun, which clears the same bit). |
| `onBrigdeTrans() -> void` | direct / `send_command` | none | void | Unsuspends up to 6 linked entities stored on Em1100 by clearing IS_SUSPEND on each valid behavior. Then recomputes visibility from each behavior's state flags (IS_ACTIVE, IS_HIDDEN, and visibility bits) and updates SKINNING_ENABLED and ModelInfoExt::SetVisibility accordingly. |
| `onWarEff() -> void` | direct / `send_command` | none | void | Ignores the Em1100 instance and invokes a virtual callback on the active cPhaseAbstract with integer argument 4 if a phase is active (paired with offWarEff, which invokes the same phase callback with 5). |
| `resetPlayerPos(int) -> void` | direct / `send_command` | int — 0 to arm the deferred faded reset sequence, or non-zero to immediately reposition the player | void | Resets the player relative to Em1100's currently indexed linked entity. Passing a non-zero value immediately places the player at local offset (0.0, 0.2, -10.0) transformed by that entity's matrix with matching rotation via Pl0000::ResetPlayerAtPosRot; passing 0 arms a deferred sequence (when idle) that runs a 60-frame fade animation during Em1100's update. |
| `setBuildBreak() -> void` | direct / `send_command` | none | void | Sets an internal pending-request state field on Em1100 (normally -1 when idle and also set to 3 on an automated health-threshold transition in Em1100's update) to 2. |
| `setP3MoveStart() -> void` | direct / `send_command` | none | void | Plays animation 3010 on Em1100, ticks root motion, resets the model, and transitions to animation state 1006 (0x3ee, substate 0). Also destroys up to 50 tracked child entities via EntityHandle::Destroy and sets an internal 32-bit flag on Em1100 to 1. |
| `setP4After() -> void` | direct / `send_command` | none | void | When a player character is active, resets Em1100's level to 0, spawns weapon wp0800 (with parent wpe000) for pl0000 if not already present, caps Em1100's health at 80% of max HP, and hides the arm_L and Crane_L meshes. Also transitions matching behaviors in two global drop-data entity lists (including states Run and Jump) and empties both lists. |
| `setPlBossLaser() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1100 to 1. |

## Em4000

RTTI type: `Em4000` · Methods: 18

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `openMouth() -> void` | direct / `send_command` | none | void | Sets an internal state value to 3 and transitions the enemy to animation state 0xc4 (196) with zeroed sub-parameters. |
| `setActionA() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 199 (0xc7) with sub-parameter 0. |
| `setActionB() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 199 (0xc7) with sub-parameter 1. |
| `setActionC() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 199 (0xc7) with sub-parameter 2. |
| `setEm0030Boss() -> void` | direct / `send_command` | none | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with mode ID 13, count 1, float parameters 1.0 and 0.0, and integer parameter 1. Destroys any existing entities stored in the overwritten slot (up to 10), resets the slot's progress state, and advances the ring index. |
| `setEm0030Random(int, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with mode ID 12, a count clamped to 10, a fixed first float parameter of 1.0, and the provided second float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route00(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 0, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route01(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 1, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route02(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 2, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route03(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 3, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route04(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 4, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route05(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 5, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route06(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 6, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Route07(int, float, float, int) -> void` | direct / `send_command` | count: int (clamped to max 10), float_param1: float, float_param2: float, int_param: int | void | Enqueues an Em0030 entry into the next slot of an 8-slot ring buffer with route ID 7, a count clamped to 10, and the provided float and integer parameters. Destroys any existing entities stored in the overwritten slot, resets its progress state, and advances the ring index. |
| `setEm0030Type00(int) -> void` | direct / `send_command` | int_param: int | void | Invokes the 8-slot Em0030 ring-buffer queue helper with mode ID 8, count 8, float parameters 1.0 and 0.0, and the provided integer parameter. Passes a null (0) instance pointer to the helper, which dereferences it without a null check. |
| `setEm0030Type01(int) -> void` | direct / `send_command` | int_param: int | void | Invokes the 8-slot Em0030 ring-buffer queue helper with mode ID 9, count 10, float parameters 1.0 and 0.0, and the provided integer parameter. Passes a null (0) instance pointer to the helper, which dereferences it without a null check. |
| `setEm0030Type02(int) -> void` | direct / `send_command` | int_param: int | void | Invokes the 8-slot Em0030 ring-buffer queue helper with mode ID 10, count 10, float parameters 1.0 and 0.0, and the provided integer parameter. Passes a null (0) instance pointer to the helper, which dereferences it without a null check. |
| `setEm0030Type03(int) -> void` | direct / `send_command` | int_param: int | void | Invokes the 8-slot Em0030 ring-buffer queue helper with mode ID 11, count 4, float parameters 1.0 and 0.0, and the provided integer parameter. Passes a null (0) instance pointer to the helper, which dereferences it without a null check. |

## Em8000

RTTI type: `Em8000` · Methods: 10

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `endLiftBattle() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 0x3ec (1004) with zeroed sub-parameters. |
| `offEm8000Barrier() -> void` | direct / `send_command` | none | void | If the enemy's barrier is active, clears its barrier state flags, fades out the active barrier particle socket, emits particle effect 0xd4 from em800f, and plays the "em8000_barrier_end" sound on bone 3. It also triggers an animation state transition and emits a HAP signal (state CRC 0x519b24ae, value 0). |
| `onEm8000Barrier() -> void` | direct / `send_command` | none | void | If the enemy's barrier is inactive, sets its barrier state flags to 1, fades out the barrier particle socket, and emits particle effect 0xd3 from em800f attached to the enemy. It also plays the "em8000_barrier_start" sound on bone 3 and starts the "BGM_RobotBoss_Start" background music cue. |
| `setEm80000WallJumpAppear() -> void` | direct / `send_command` | none | void | Transitions the enemy into animation state `0x3EA` with substate `2` via `vSetAnimationState`, unless the instance is a viewer model. |
| `setSTGHpLimit(float) -> void` | direct / `send_command` | ratio: float — minimum HP fraction of max health, clamped to [0.0, 1.0] | void | Enables a minimum-HP floor at `ratio` of max health (clamped to `[0.0, 1.0]`), immediately setting the 0.2s death-immunity timer and minimum health threshold to `int(max_health * ratio + 0.5)`. While enabled, pre-update maintains this health floor and emits a behavior signal (CRC `0x8ca73a7c`) once health drops to or below the threshold. |
| `startSTGBattle1() -> void` | direct / `send_command` | none | void | No-op. |
| `startSTGBattle2() -> void` | direct / `send_command` | none | void | No-op. |
| `startSTGBattle3() -> void` | direct / `send_command` | none | void | No-op. |
| `startSTGBattle4() -> void` | direct / `send_command` | none | void | No-op. |
| `startSTGBattle5() -> void` | direct / `send_command` | none | void | No-op. |

## Em5000

RTTI type: `Em5000` · Methods: 8

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `clearEm5000PresidentAtkWait() -> void` | direct / `send_command` | none | void | Clears the enemy's attack-wait flag to 0, allowing attack evaluation (vTryAttack) and combat update logic to resume. |
| `em5000AtkEnable() -> void` | direct / `send_command` | none | void | Sets the enemy's combat-enabled flag to 1, unlocking attack and combat-reaction routines that otherwise return early. Also switches idle animations from "e040" to "0000" or "0002" (depending on model and set type), stops idle yaw turning for set type 2, and disables the pre-combat 10-second invulnerability override on hit so normal dodge and hit handling runs. |
| `em5000SideViewWarpA() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 0x3f7 (1015) with sub-parameter 0. |
| `em5000SideViewWarpB() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 0x3f7 (1015) with sub-parameter 1. |
| `em5000TalkEnd() -> void` | direct / `send_command` | none | void | Sets the enemy's talk-ended flag to 1. For set type 3 when health is below 2, this disables the hit override that otherwise resets hit count, grants a 10-second invulnerability timer, and forces animation state 0x3f4, allowing normal hit resolution to proceed. |
| `em5000Vanish() -> void` | direct / `send_command` | none | void | Transitions the enemy to the vanish animation state 0x3f8 (1016) with zeroed sub-parameters. |
| `setEm5000NewPresident() -> void` | direct / `send_command` | none | void | Writes 4.0 to an internal float field and transitions the enemy to animation state 0x3fc (1020) with zeroed sub-parameters. |
| `setEm5000PresidentAtkWait() -> void` | direct / `send_command` | none | void | Sets the enemy's attack-wait flag to 1, causing attack evaluation (vTryAttack) and combat update logic to return early without initiating attacks. |

## Em1050

RTTI type: `Em1050` · Methods: 5

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEm1050BattleWait() -> void` | direct / `send_command` | none | void | Transitions Em1050 to animation state 1000 (0x3e8) with substate 0 via EmBase::vSetAnimationState. |
| `setEm1050NormalWait() -> void` | direct / `send_command` | none | void | Transitions Em1050 to animation state 1000 (0x3e8) with substate 200 via EmBase::vSetAnimationState. |
| `startEm1050Attack() -> void` | direct / `send_command` | none | void | Transitions Em1050 to animation state 1010 (0x3f2) with substate 0 and final flag 1 via EmBase::vSetAnimationState. |
| `startEm1050Escape() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1050 (initialized to 0 on spawn) to 1. |
| `startEm1050Fall() -> void` | direct / `send_command` | none | void | Checks whether the behavior's current state equals `1012` (`0x3f4`) via `Behavior::StateEquals`. If so and `sub_state` is less than `2`, sets `sub_state` to `2`. |

## Em1090

RTTI type: `Em1090` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `offStopMoveEm1090() -> void` | direct / `send_command` | none | void | Clears an internal 32-bit flag on Em1090 to 0 (paired with onStopMoveEm1090, which sets the same flag to 1). |
| `onStopMoveEm1090() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em1090 to 1 (paired with offStopMoveEm1090, which clears the same flag to 0). |
| `setEm1090EmpEff() -> void` | direct / `send_command` | none | void | Emits particle effect 0x131 (305) from object container 0x1001f attached to Em1090's entity and particle socket, and plays sound core_stg_em_emp_shot on the enemy. |
| `startFreeBattleEm1090() -> void` | direct / `send_command` | none | void | Clears an internal 32-bit flag on Em1090 to 0. |

## Em8800

RTTI type: `Em8800` · Methods: 4

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `onShakeEff() -> void` | direct / `send_command` | none | void | Emits particle effect `220` (`0xDC`) from object effect container `0x28802`, targeting this enemy and attached to its internal particle socket. |
| `start2ndBattle() -> void` | direct / `send_command` | none | void | Sets an internal state flag on this `Em8800` instance to `1`. |
| `start3rdBattle() -> void` | direct / `send_command` | none | void | Sets an internal state flag on this `Em8800` instance to `1`, then iterates over its 9 stored entity handles and sets an internal flag to `1` on each live entity whose behavior matches the expected RTTI type. |
| `startFinalBattle() -> void` | direct / `send_command` | none | void | Sets an internal state flag on this `Em8800` instance to `1` and looks up the controlled player. If a player is active, scans the instance's 9 stored entity handles (filtered by RTTI type) to find the one closest to the player on the horizontal XZ plane, then runs a second pass over those 9 entities. |

## Em7000

RTTI type: `Em7000` · Methods: 3

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `lostEm7000() -> void` | direct / `send_command` | none | void | Transitions the enemy to animation state 0x3f1 (1009) with sub-parameter 1. |
| `onEm7000Battle() -> void` | direct / `send_command` | none | void | Sets an internal Em7000 state flag to 1 (paired with stopEm7000Battle, which resets the same flag to 0). |
| `stopEm7000Battle() -> void` | direct / `send_command` | none | void | Clears an internal Em7000 state flag to 0 (paired with onEm7000Battle, which sets the same flag to 1). |

## Em0010

RTTI type: `Em0010` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEm001d_Restart(Hw::cVec4, float, int) -> void` | direct / `send_command` | Hw::cVec4 — vector stored on the Em0010 instance; float — scalar value stored on the Em0010 instance; int — non-zero sets an internal state field to 3, 0 leaves it unchanged | void | Stores the supplied vector and float into internal fields on Em0010 and sets a third state field to 3 if the integer argument is non-zero. Then transitions Em0010 to animation state 1000 (substate 0) via EmBase::vSetAnimationState and clears all log messages via ClearAllLogMessages. |

## Em0110

RTTI type: `Em0110` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `startParade() -> void` | direct / `send_command` | none | void | Sets an internal 32-bit flag on Em0110 to 1. |

## Em1000

RTTI type: `Em1000` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setEm1000DieEnable() -> void` | direct / `send_command` | none | void | Enables a low-health trigger flag on Em1000. During pre-update, once health drops below 2 while active and ready, this allows a one-shot sequence to emit particle effect 0xd3 (211) on Em1000 and play sound M0010_S0200_HD_tele_Bom on bone 9. |

## Em3000

RTTI type: `Em3000` · Methods: 1

| Method | Call | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `setFinale() -> void` | direct / `send_command` | none | void | Transitions Em3000 to animation state 1005 (0x3ed, substate 0) via EmBase::vSetAnimationState and sets an internal animation-phase flag to 1. In Em3000's animation state machine, this flag advances the sub-phase from 1 to 2 (playing animation 0003 once) and holds sub-phase 5 instead of advancing to 6 (animation 0001). |
