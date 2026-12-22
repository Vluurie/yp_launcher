# Object and command methods

> **Unofficial reference:** This catalog is derived from independent community reverse engineering for modding interoperability and is not affiliated with or endorsed by Square Enix Co., Ltd. or PlatinumGames Inc.

Complete catalog of all **875 registered object and command methods** (869 built-in + 6 NAMS custom) across **118 classes**.
Of these, **865** are directly callable from Ruby via `method_missing` on `EntityPuid`, `Action`, and `Puid` receivers, and all **875** are callable via `send_command`, `Nams.call_command`, [SendCommand](SendCommand.md), and [ConditionBlock](ConditionBlock.md).

## Category pages

| Category | Classes | Methods | Receivers |
| --- | ---: | ---: | --- |
| [Player and flight unit methods](_methods_player.md) | 5 | 265 | `Nams.player`, `Nams.player_entity`, `Nams.scene_entity("buddy")` |
| [Enemy and boss methods](_methods_enemies.md) | 14 | 211 | `Nams.entity("0x...")`, `ScriptAction` entity variables |
| [Behavior, NPC, door, and world object methods](_methods_entities.md) | 56 | 201 | `Nams.entity("0x...")`, `ScriptAction` entity variables |
| [State object methods](_methods_state_objects.md) | 12 | 91 | `Nams.state_object("@NAME")` |
| [Action, group, and layout methods](_methods_actions.md) | 31 | 107 | `Nams.action("0x...")`, `Nams.global` |

## Calling methods from Ruby

### Direct Ruby calls (865 methods)

Every method marked **direct / `send_command`** is dispatched natively through `EntityPuid#method_missing`, `Action#method_missing`, or `Puid#method_missing`.
`Nams.player` also forwards unknown methods straight to `Nams.player_entity`.

```ruby
# Player (Pl0000 / BehaviorAppBase / Behavior)
Nams.player.onFlashLight
has_partner = Nams.player_entity.hasBuddy

# Buddy / named scene entities
buddy = Nams.scene_entity("buddy")
buddy.onFlashLight if buddy

# Singleton state objects
misc = Nams.state_object("@MISC")
misc.addItem(100, 1) if misc

ft = Nams.state_object("@FastTravel")
ft.enableTransporter("c_camp", true) if ft

# Placed layout entities, actions, and the global group
door = Nams.entity("0x12345678")
door.lock if door

act = Nams.action("0x87654321")
act.reset if act

Nams.global
```

### Command dispatch via `send_command` and `Nams.call_command` (all 875 methods + state commands)

Use `target.send_command(command, *args)` (or `Nams.call_command(target, command, *args)`) to invoke:

- Any of the 10 command-only methods (`QuestState.*`, `MiscState.STA_*`, `MiscState.DISP_*`).
- Any of the 865 direct methods by full name (`"Pl0000.onFlashLight"`) or short name (`"onFlashLight"`, resolved against the receiver's class chain).
- Action, entity, or group state labels such as `"ENABLE"`, `"DISABLE"`, `"RESET"`, or `"RESET_ENABLE"`.

`send_command` returns an `Integer` on success (`0`/`1` for `bool`, the integer result for `int`, or `1` for `void`/state commands) and `nil` when the command or target fails.
Arguments are serialized as whitespace-separated text: integers accept decimal or `0x...` hex, floats accept decimal, and booleans map to `1` / `0`.

```ruby
misc = Nams.state_object("@MISC")
paused = misc.send_command("MiscState.STA_CK", 0)   # short form: misc.send_command("STA_CK", 0)

quest = Nams.state_object("@Quest")
is_loaded = quest.send_command("mounted", "0x5000")
Nams.call_command(quest, "QuestState.mounted", 0x5000)
```

## Singleton state objects (`Nams.state_object`)

| Name | Class | Methods |
| --- | --- | ---: |
| `@MISC` | [MiscState](_methods_state_objects.md#miscstate) | 34 |
| `@SCENE` | [ScrollMap](_methods_state_objects.md#scrollmap) | 31 |
| `@SceneState` | [SceneStateSystem](_methods_state_objects.md#scenestatesystem) | 5 |
| `@FastTravel` | [FastTravel](_methods_state_objects.md#fasttravel) | 4 |
| `@Quest` | [QuestState](_methods_state_objects.md#queststate) | 4 |
| `@SAVE` | [SaveState](_methods_state_objects.md#savestate) | 3 |
| `@INPUT` | [InputState](_methods_state_objects.md#inputstate) | 2 |
| `@TalkMan` | [TalkMan](_methods_state_objects.md#talkman) | 2 |
| `@EnemySet` | [EnemySetState](_methods_state_objects.md#enemysetstate) | 2 |
| `@Continue` | [ContinueState](_methods_state_objects.md#continuestate) | 1 |
| `@pf30` | [cPf30](_methods_state_objects.md#cpf30) | 2 |
| `@ScenePos` | [StateObject](_methods_state_objects.md#stateobject) | 1 |

## Named scene entity aliases (`Nams.scene_entity`)

Common aliases registered in `hap::SceneEntities`: `"player"`, `"PLAYER"`, `"buddy"`, `"partner"`, `"buddy_9S"`, `"buddy_2B"`, `"buddy_A2"`, `"buddy_pascal"`.
`Nams.player_entity` is shorthand for `Nams.scene_entity("player")`.

## NAMS custom methods (6 methods)

Registered by NAMS at startup on `Pl0000`. Callable directly from Ruby (`Nams.player.setFearLv1`, `player().setFearLv1`), via `send_command`, or from [SendCommand](SendCommand.md). Full details are in [NAMS custom Pl0000 methods](_methods_player.md#nams-custom-pl0000-methods).

| Method | Receiver | Effect |
| --- | --- | --- |
| `Pl0000.setFearLv1` – `setFearLv4` | `Nams.player` / `Pl0000` | Sets NAMS fear level 1–4 (70 / 85 / 100 / 120 BPM `ON_FEAR_BEAT` global signal, progressive vignette and luminance drop; level 4 adds controller rumble). |
| `Pl0000.clearFear` | `Nams.player` / `Pl0000` | Resets NAMS fear level back to `0` and stops `ON_FEAR_BEAT`. |
| `Pl0000.drinkLiquor` | `Nams.player` / `Pl0000` | Triggers `drink_liquor()` on the player and clears music distortion. |

## Command-only methods (10 methods)

These 10 methods exist in `ALL_PARAM_CALLER_METHODS` only and must be called via `send_command`, `Nams.call_command`, [SendCommand](SendCommand.md), or [ConditionBlock](ConditionBlock.md):

| Command | Receiver | Arguments | Returns | Behavior |
| --- | --- | --- | --- | --- |
| `MiscState.DISP_CK` | `Nams.state_object("@MISC")` | `flag` (`DISP_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `MiscState.DISP_OFF` | `Nams.state_object("@MISC")` | `flag` (`DISP_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `MiscState.DISP_ON` | `Nams.state_object("@MISC")` | `flag` (`DISP_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `DISP_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `MiscState.STA_CK` | `Nams.state_object("@MISC")` | `flag` (`STA_FLAG`): bit index of the flag to test | `int`: `1` if the flag bit is set, `0` otherwise | Tests whether the specified bit is set in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `MiscState.STA_OFF` | `Nams.state_object("@MISC")` | `flag` (`STA_FLAG`): bit index of the flag to clear | void | Clears the specified bit in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `MiscState.STA_ON` | `Nams.state_object("@MISC")` | `flag` (`STA_FLAG`): bit index of the flag to set | void | Sets the specified bit in the global `STA_FLAGS` bitset using MSB-first 32-bit word indexing. |
| `QuestState.mount` | `Nams.state_object("@Quest")` | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to request | void | Calls `app::quest::Loader::request` on the quest file loader for the specified quest ID. |
| `QuestState.mounted` | `Nams.state_object("@Quest")` | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to check | `bool`: boolean result returned by `app::quest::Loader::mounted` | Checks whether the specified quest is mounted via `app::quest::Loader::mounted` on the quest file loader. |
| `QuestState.request_state` | `Nams.state_object("@Quest")` | `quest_id` (`app::QuestId`): quest ID (`クエストID`) passed to `request_quest_state` | void | Calls `request_quest_state` with a pointer to the specified quest ID. |
| `QuestState.unmount` | `Nams.state_object("@Quest")` | `quest_id` (`app::QuestId`): quest ID (`クエストID`) to terminate | void | Calls `app::quest::Loader::terminate` on the quest file loader for the specified quest ID. |

## All 118 classes (A–Z)

| Class | Page | Methods |
| --- | --- | ---: |
| [Action](_methods_actions.md#action) | [Action, group, and layout methods](_methods_actions.md) | 4 |
| [AreaAction](_methods_actions.md#areaaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [AutoRun](_methods_actions.md#autorun) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [Ba0011](_methods_entities.md#ba0011) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 6 |
| [Ba0014](_methods_entities.md#ba0014) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 4 |
| [Ba0106](_methods_entities.md#ba0106) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Ba0109](_methods_entities.md#ba0109) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba0202](_methods_entities.md#ba0202) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Ba0210](_methods_entities.md#ba0210) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [Ba0410](_methods_entities.md#ba0410) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba0420](_methods_entities.md#ba0420) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Ba0435](_methods_entities.md#ba0435) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Ba0630](_methods_entities.md#ba0630) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba2000](_methods_entities.md#ba2000) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba2003](_methods_entities.md#ba2003) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Ba2017](_methods_entities.md#ba2017) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba2018](_methods_entities.md#ba2018) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Ba3100](_methods_entities.md#ba3100) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 6 |
| [Ba4220](_methods_entities.md#ba4220) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Baa000](_methods_entities.md#baa000) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 4 |
| [Baa010](_methods_entities.md#baa010) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BaAnimal](_methods_entities.md#baanimal) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bab000](_methods_entities.md#bab000) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Behavior](_methods_entities.md#behavior) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 12 |
| [BehaviorAnim](_methods_entities.md#behavioranim) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [BehaviorAppBase](_methods_entities.md#behaviorappbase) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 22 |
| [BehaviorAutoDoor](_methods_entities.md#behaviorautodoor) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorBeltConveyor](_methods_entities.md#behaviorbeltconveyor) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorBg](_methods_entities.md#behaviorbg) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BehaviorBh](_methods_entities.md#behaviorbh) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorC4Bomb](_methods_entities.md#behaviorc4bomb) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [BehaviorDoor](_methods_entities.md#behaviordoor) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 6 |
| [BehaviorDrop](_methods_entities.md#behaviordrop) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BehaviorElevDoor](_methods_entities.md#behaviorelevdoor) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorFlightUnit](_methods_player.md#behaviorflightunit) | [Player and flight unit methods](_methods_player.md) | 4 |
| [BehaviorGate](_methods_entities.md#behaviorgate) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BehaviorHacking](_methods_entities.md#behaviorhacking) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorHackingAnim](_methods_entities.md#behaviorhackinganim) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [BehaviorHackingStage](_methods_entities.md#behaviorhackingstage) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 6 |
| [BehaviorLibraryAccessPoint](_methods_entities.md#behaviorlibraryaccesspoint) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BehaviorScaffolding](_methods_entities.md#behaviorscaffolding) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 4 |
| [BehaviorSetItem](_methods_entities.md#behaviorsetitem) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [BehaviorSwitchEffect](_methods_entities.md#behaviorswitcheffect) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BehaviorTowerControl](_methods_entities.md#behaviortowercontrol) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 4 |
| [BehaviorTransporter](_methods_entities.md#behaviortransporter) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [BehaviorTransporterBa](_methods_entities.md#behaviortransporterba) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Bg0130](_methods_entities.md#bg0130) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bg4021](_methods_entities.md#bg4021) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 14 |
| [Bg5032](_methods_entities.md#bg5032) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bg503a](_methods_entities.md#bg503a) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bg6000](_methods_entities.md#bg6000) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Bg6001](_methods_entities.md#bg6001) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bg6004](_methods_entities.md#bg6004) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [Bga010](_methods_entities.md#bga010) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [Bga201](_methods_entities.md#bga201) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 2 |
| [BgAccess](_methods_entities.md#bgaccess) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 1 |
| [Bunker](_methods_entities.md#bunker) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 8 |
| [BunkerAction](_methods_actions.md#bunkeraction) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [ColosseumAction](_methods_actions.md#colosseumaction) | [Action, group, and layout methods](_methods_actions.md) | 11 |
| [ContinueState](_methods_state_objects.md#continuestate) | [State object methods](_methods_state_objects.md) | 1 |
| [cPf30](_methods_state_objects.md#cpf30) | [State object methods](_methods_state_objects.md) | 2 |
| [CullingControllAction](_methods_actions.md#cullingcontrollaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [DelayAction](_methods_actions.md#delayaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [ElevatorAction](_methods_actions.md#elevatoraction) | [Action, group, and layout methods](_methods_actions.md) | 3 |
| [Em0010](_methods_enemies.md#em0010) | [Enemy and boss methods](_methods_enemies.md) | 1 |
| [Em0110](_methods_enemies.md#em0110) | [Enemy and boss methods](_methods_enemies.md) | 1 |
| [Em1000](_methods_enemies.md#em1000) | [Enemy and boss methods](_methods_enemies.md) | 1 |
| [Em1050](_methods_enemies.md#em1050) | [Enemy and boss methods](_methods_enemies.md) | 5 |
| [Em1090](_methods_enemies.md#em1090) | [Enemy and boss methods](_methods_enemies.md) | 4 |
| [Em1100](_methods_enemies.md#em1100) | [Enemy and boss methods](_methods_enemies.md) | 22 |
| [Em3000](_methods_enemies.md#em3000) | [Enemy and boss methods](_methods_enemies.md) | 1 |
| [Em4000](_methods_enemies.md#em4000) | [Enemy and boss methods](_methods_enemies.md) | 18 |
| [Em5000](_methods_enemies.md#em5000) | [Enemy and boss methods](_methods_enemies.md) | 8 |
| [Em7000](_methods_enemies.md#em7000) | [Enemy and boss methods](_methods_enemies.md) | 3 |
| [Em8000](_methods_enemies.md#em8000) | [Enemy and boss methods](_methods_enemies.md) | 10 |
| [Em8800](_methods_enemies.md#em8800) | [Enemy and boss methods](_methods_enemies.md) | 4 |
| [EmBase](_methods_enemies.md#embase) | [Enemy and boss methods](_methods_enemies.md) | 88 |
| [EnemyGenerator](_methods_actions.md#enemygenerator) | [Action, group, and layout methods](_methods_actions.md) | 7 |
| [EnemySetAction](_methods_actions.md#enemysetaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [EnemySetState](_methods_state_objects.md#enemysetstate) | [State object methods](_methods_state_objects.md) | 2 |
| [EntityCollectionArea](_methods_actions.md#entitycollectionarea) | [Action, group, and layout methods](_methods_actions.md) | 5 |
| [EntityLayout](_methods_actions.md#entitylayout) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [EntityLayoutAction](_methods_actions.md#entitylayoutaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [Et002c](_methods_entities.md#et002c) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [Et002e](_methods_entities.md#et002e) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 3 |
| [FadeAction](_methods_actions.md#fadeaction) | [Action, group, and layout methods](_methods_actions.md) | 3 |
| [FastTravel](_methods_state_objects.md#fasttravel) | [State object methods](_methods_state_objects.md) | 4 |
| [GAControllAction](_methods_actions.md#gacontrollaction) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [GroupImpl](_methods_actions.md#groupimpl) | [Action, group, and layout methods](_methods_actions.md) | 3 |
| [HackingEnemy](_methods_enemies.md#hackingenemy) | [Enemy and boss methods](_methods_enemies.md) | 45 |
| [Hap](_methods_actions.md#hap) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [InputState](_methods_state_objects.md#inputstate) | [State object methods](_methods_state_objects.md) | 2 |
| [LoopElevatorAction](_methods_actions.md#loopelevatoraction) | [Action, group, and layout methods](_methods_actions.md) | 7 |
| [MiscState](_methods_state_objects.md#miscstate) | [State object methods](_methods_state_objects.md) | 34 |
| [NoiseAction](_methods_actions.md#noiseaction) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [NPC](_methods_entities.md#npc) | [Behavior, NPC, door, and world object methods](_methods_entities.md) | 31 |
| [PhaseEventAction](_methods_actions.md#phaseeventaction) | [Action, group, and layout methods](_methods_actions.md) | 7 |
| [Pl0000](_methods_player.md#pl0000) | [Player and flight unit methods](_methods_player.md) | 254 |
| [Pl0013](_methods_player.md#pl0013) | [Player and flight unit methods](_methods_player.md) | 1 |
| [Pl1010](_methods_player.md#pl1010) | [Player and flight unit methods](_methods_player.md) | 2 |
| [PlayerTurnOffAction](_methods_actions.md#playerturnoffaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [PlParts](_methods_player.md#plparts) | [Player and flight unit methods](_methods_player.md) | 4 |
| [QuestBindArea](_methods_actions.md#questbindarea) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [QuestState](_methods_state_objects.md#queststate) | [State object methods](_methods_state_objects.md) | 4 |
| [ResourceControlAction](_methods_actions.md#resourcecontrolaction) | [Action, group, and layout methods](_methods_actions.md) | 6 |
| [RouteAction](_methods_actions.md#routeaction) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [RouteMove](_methods_actions.md#routemove) | [Action, group, and layout methods](_methods_actions.md) | 4 |
| [SaveState](_methods_state_objects.md#savestate) | [State object methods](_methods_state_objects.md) | 3 |
| [SceneStateSystem](_methods_state_objects.md#scenestatesystem) | [State object methods](_methods_state_objects.md) | 5 |
| [ScriptAction](_methods_actions.md#scriptaction) | [Action, group, and layout methods](_methods_actions.md) | 1 |
| [ScrollMap](_methods_state_objects.md#scrollmap) | [State object methods](_methods_state_objects.md) | 31 |
| [SoundNovelAction](_methods_actions.md#soundnovelaction) | [Action, group, and layout methods](_methods_actions.md) | 3 |
| [SQ090_Layout](_methods_actions.md#sq090_layout) | [Action, group, and layout methods](_methods_actions.md) | 5 |
| [StateObject](_methods_state_objects.md#stateobject) | [State object methods](_methods_state_objects.md) | 1 |
| [TalkMan](_methods_state_objects.md#talkman) | [State object methods](_methods_state_objects.md) | 2 |
| [TimeCountAction](_methods_actions.md#timecountaction) | [Action, group, and layout methods](_methods_actions.md) | 9 |
| [TravelPointAction](_methods_actions.md#travelpointaction) | [Action, group, and layout methods](_methods_actions.md) | 2 |
| [UITimerAction](_methods_actions.md#uitimeraction) | [Action, group, and layout methods](_methods_actions.md) | 7 |
