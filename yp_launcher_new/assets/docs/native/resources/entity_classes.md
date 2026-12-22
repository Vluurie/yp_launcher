# Entity and Class Map

How everyday names (2B, 9S, A2, Pod, Emil, Pascal, bosses, machines, animals, pickups, doors, ladders, hacking objects, camera, and extensions) map to `eObj` IDs, `nierbindings` classes, `nams_sdk::entities` aliases, and `nierbindings::gameext` modules.

Import the plain-English aliases from `nams_sdk::entities` instead of memorizing deep `nierbindings::bindings::...` paths. Each alias is a zero-cost `pub type`, so every `nierbindings::gameext` method works directly on it.

## Playable characters and companions

| Concept | `eObj` ID(s) | `nams_sdk::entities` alias | Underlying class | How to reach it | Key `gameext` modules and notes |
| --- | --- | --- | --- | --- | --- |
| Active player (2B, 9S, A2) | `pl0000` (2B), `pl0100` (A2), `pl0200` (9S) | `Player` | `Pl0000` | `get_player()` or `ControlledBehaviorRef::get(scene)` / `ControlledBehaviorMut::get(scene)` | `player::playerext`, `player_movement`, `player_combat`, `player_status`, `player_chips`, `player_pod_programs` |
| AI buddy (9S / 2B / A2 partner) | `pl0200`, `pl0000`, `pl0100` | `Player` | `Pl0000` | `player.buddy()` / `player.buddy_mut()` | Shares the `Pl0000` class with the player |
| Player face mask / accessory | accessory objects | `FaceAccessory` | `PlFaceMask` | `get_all_behaviors_mut::<FaceAccessory>()` | `player::plfacemask_ext` |
| Companion Pod (Pod 042 / 153 / C) | `wp3000` (042), `wp3001` (153), `wp3002` (C) | `Pod` | `BehaviorFunnel` | `player.get_pod()` / `player.get_pod_mut()` | `player::pod`, `player::pod_fire`. Call `pod.move_to(pos)` inside `set_on_after_behavior_post_update` so follow movement in `vPostUpdate` does not overwrite it |
| Pod laser beam | laser spawn | `PodLaser` | `BehaviorPodLaser` | `get_all_behaviors_mut::<PodLaser>()` | Spawned during Pod laser program |
| Ho229 Flight Unit | `pl0010` | `FlightUnit` | `BehaviorFlightUnit` | `get_all_behaviors_mut::<FlightUnit>()` | `player::flight_unit`, `player::flight_unit_manager` |
| Equipped / world weapons | `wp0000`.. (see [weapon_obj_ids.md](weapon_obj_ids.md)) | `Weapon` | `BehaviorWeapon` | `get_all_behaviors_mut::<Weapon>()` | `player::weapon` |
| Projectiles / orbs / beams | bullet spawns | `Bullet` | `BehaviorBullet` | `get_all_behaviors_mut::<Bullet>()` | `object::bulletext` |

## Named NPCs and Emil

| Character | `eObj` ID(s) | `nams_sdk::entities` alias | Underlying class | Notes |
| --- | --- | --- | --- | --- |
| Emil (roaming shop vehicle) | `pl1010` | `EmilShop` | `Pl1010` (`BehaviorAppBase`) | Distinct from Emil's boss forms (`em1010`, `em8802`) |
| Emil (superboss, Emil's Cave) | `em1010` | `Enemy` | `EmBase` | Combat enemy |
| Emil Clones (giant head boss) | `em8802` | `SphereBoss` / `Enemy` | `Em8800` (`EmBase`) | Combat enemy |
| Pascal | `pl1000`, `pl1001` (flying) | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Commander | `pl1020` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Anemone | `pl1030` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Devola | `pl0500`, `pl1040` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Popola | `pl0600`, `pl1050` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Operators (21O / 6O) | `pl2020` (+ hair `pl2021` / `pl2022`) | `Npc` | `NPC` (`BehaviorAppBase`) | Armored 21O boss uses `em1074` (`EmBase`) |
| Jackass | `pl2030` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |
| Resistance androids | `pl2040`, `pl2050` | `Npc` | `NPC` (`BehaviorAppBase`) | `object::NPC` |

## Major bosses (`Enemy` / `EmBase`)

Every boss below inherits from `EmBase` (`nams_sdk::entities::Enemy`), so `get_all_behaviors_mut::<Enemy>()` and `handle.with_behavior_mut::<Enemy, _>(scene, ..)` match all of them. Use the specific alias when downcasting to a boss subclass, or filter by `enemy.objID`.

| Boss | `eObj` ID(s) | `nams_sdk::entities` alias | Underlying class |
| --- | --- | --- | --- |
| Marx (Factory arm) | `em1000` | `Marx` | `Em1000` |
| Engels (Goliath) | `em1100`, `em1101` | `Engels` | `Em1100` |
| 2B (enemy form) | `em1020` | `Enemy` | `EmBase` |
| A2 (Forest Castle / enemy form) | `em1030` (long hair), `em1031` (short hair) | `Enemy` | `EmBase` |
| 9S (enemy form) | `em1040` | `Enemy` | `EmBase` |
| YoRHa units (enemy) | `em1050`, `em1060`, `em1070`, `em1074` | `YorhaEnemy` / `Enemy` | `Em1050` / `EmBase` |
| Enemy Flight Unit | `em1090` | `EnemyFlightUnit` | `Em1090` |
| Auguste | `em2100` | `Enemy` | `EmBase` |
| Beauvoir / Simone (Opera Boss) | `em3000`, `eme000` | `Beauvoir` | `Em3000` |
| Grun (Flooded City Goliath) | `em4000`, `em4010` | `Grun` (+ `GrunCore`) | `Em4000` / `Em4000Core` (`enemy::em4000`) |
| Eve | `em5000`, `em5200`, `em5400` | `Eve` | `Em5000` |
| Adam | `em5100`, `em6000`, `em6200`, `em6300` | `Enemy` | `EmBase` |
| Red Girl | `em7000` | `RedGirl` | `Em7000` |
| So-Shi / Ro-Shi / Ko-Shi | `em8000`, `em8010`, `em8020` | `KoshiRoshi` / `Enemy` | `Em8000` / `EmBase` |
| Boku-Shi / Emil Clones | `em8801`, `em8802` | `SphereBoss` | `Em8800` |

## Common machine enemies (`Enemy` / `EmBase`)

| Machine type | Base `eObj` ID(s) | `nams_sdk::entities` alias | Underlying class |
| --- | --- | --- | --- |
| Small Stubby | `em0000` (+ regional variants `em0002`..`em0007`) | `Stubby` | `Em0000` |
| Medium Biped | `em0010` (+ variants `em0012`..`em0019`) | `MediumBiped` | `Em0010` |
| Multi-Leg Medium Model | `em0020`, `em0026` | `MultiLegMachine` | `Em0020` |
| Small Flyer | `em0030`..`em0036` | `SmallFlyer` | `Em0030` |
| Small Flyer (with attachments) | `em2000`..`em2008` | `EquippedFlyer` | `Em2000` |
| Goliath Biped | `em0040`..`em0047`, `em0090`..`em0096` | `Enemy` | `EmBase` |
| Small Biped | `em0050`..`em0057` | `Enemy` | `EmBase` |
| Medium Quadruped | `em0060`..`em0069` | `Enemy` | `EmBase` |
| Reverse-Joint Goliath | `em0080`, `em0086` | `Enemy` | `EmBase` |
| Multi-Tier | `em0100`, `em0106` | `Enemy` | `EmBase` |
| Goliath Tank | `em0110`, `em0111`, `em0115` | `GoliathTank` | `Em0110` |
| Goliath Flyer | `em0120` | `GoliathFlyer` | `Em0120` |

## Hacking and Ending E credits

| Concept | `nams_sdk::entities` alias | Underlying class | Key `gameext` modules and notes |
| --- | --- | --- | --- |
| Hackable world targets (shields, terminals, doors/chests) | `HackableTarget` | `BehaviorHacking` | `hacking::behavior_hacking` (`Bg6000`/`Bg6001`, `Ba2017`, `Ba2018`) |
| Animated hackable doors and chests | `HackableAnimTarget` | `BehaviorHackingAnim` | `hacking::behavior_hacking` (`Ba2018`) |
| Sub-tower hackable barrier | `SubTowerShield` | `Bg6001` | `hacking::behavior_hacking` (`is_hacking_blocked`, `has_any_access_key`) |
| Hostile hacking minigame enemy | `HackingEnemy` | `HackingEnemy` | `hacking::hacking_enemy` (`HackingEnemyRef`, `HackingEnemyManagerRef`) |
| Hacking stage controller | `HackingStage` | `BehaviorHackingStage` | `object::behaviorext` |
| Hacking arena ground | `HackingGround` | `BehaviorHackingGround` | `object::behaviorext` |
| Ending E credits targets | `CreditsEnemy` | `EndRollEnemy` | `hacking::hacking_enemy::HackingEnemyManagerRef::endroll_enemy_handles` |

## Animals, items, world props, and camera

| Concept | `eObj` ID(s) | `nams_sdk::entities` alias | Underlying class | Key `gameext` modules |
| --- | --- | --- | --- | --- |
| Wildlife (all) | `ema000`..`ema020` | `Animal` | `BaAnimal` | `world::animals` |
| Rideable Boar | `ema000`, `ema001` | `Boar` | `Baa000` | `world::animals` |
| Rideable Moose | `ema010`, `ema011` | `Moose` | `Baa010` | `world::animals` |
| Bird (non-rideable) | `ema020` | `Bird` | `Baa020` | `world::animals` |
| Base world pickup / drop | item spawns | `ItemActor` | `BehaviorItem` | `world::world_items` |
| Placed world pickups & corpses | set items | `WorldItem` | `BehaviorSetItem` | `world::set_item`, `world::world_items` |
| Animal bait / feed | feed items | `AnimalBait` | `BehaviorSetItemFeed` | `world::world_items` |
| Timed drop base | drop spawns | `DropPickup` | `BehaviorDrop` | `world::world_items` (`vanish_time_left`) |
| Enemy / crate item drop | drop spawns | `DroppedItem` | `BehaviorDropItem` | `world::world_items` (`drop_item_id`) |
| Interactive props / gimmicks / level BG | `ba*`, `bg*` | `WorldProp`, `WorldGimmick`, `BackgroundProp`, `TerrainChunk` | `BehaviorBa`, `BehaviorGuimmick`, `BehaviorBg`, `BehaviorScr` | `object::behaviorext`, `world::high_map_controller` |
| Treasure chests | `ba2014`, `ba2015`, `ba2016` | `Chest` | `Ba2014` | `object::behaviorext` |
| Access point terminals | access points | `AccessPoint` | `BaAccess` | `object::behaviorext` |
| Manual / automatic / elevator doors | door objects | `Door`, `AutoDoor`, `ElevatorDoor` | `BehaviorDoor`, `BehaviorAutoDoor`, `BehaviorElevDoor` | `world::doors` |
| Gates / ladders / pushable blocks / transporters | level interactables | `Gate`, `Ladder`, `MovableBlock`, `Transporter` | `BehaviorGate`, `BehaviorLadder`, `BehaviorMovableBlock`, `BehaviorTransporter` | `world::ladders`, `world::movable_block` |
| Breakables / scaffolding / conveyors / C4 | level hazards & props | `BreakableProp`, `Scaffolding`, `BeltConveyor`, `C4Bomb` | `BaBreakable`, `BehaviorScaffolding`, `BehaviorBeltConveyor`, `BehaviorC4Bomb` | `object::behaviorext` |
| Sky dome / fish / fishing spot | environment | `SkyDome`, `Fish`, `FishingArea` | `BehaviorCelestialSphere`, `BehaviorFish`, `BehaviorFishingArea` | `object::behaviorext` |
| Elevators | `LoopElevator` HAP action | - | `LoopElevator` | `world::elevator` |
| Gameplay camera | global singleton | `Camera` | `cCameraGame` | `camera::ccameragameext`, `camera::camera_instance`, `set_on_camera_tick` |

## Behavior extensions (`behavior.behav_ext_info.get_mut::<T>()`)

Abilities such as lock-on targets, attacks, collision shapes, and damage reception live on attached `BehaviorExtension` components rather than inheritance.

| Concept | `nams_sdk::entities` alias | Underlying class | Key `gameext` modules |
| --- | --- | --- | --- |
| Base extension | `Extension` | `BehaviorExtension` | `extension` (`ExtensionClass`) |
| Attack / hitboxes | `AttackExt` | `ExAttack` | `extension::ex_attack` |
| Damage reception | `DamageExt` | `ExDamage` | `extension::ex_damage` |
| Collision shapes | `CollisionExt` | `ExCollision` | `physics::collision` |
| Lock-on target point | `LockOnExt` | `ExLockOn` | `extension::lock_on` |
| Grab / ride attachment | `CatchExt` | `ExCatch` | `extension::ex_catch` |
| Script command receiver | `CommandExt` | `ExSendCommand` | `extension::ex_send_command` |

## Class hierarchy and casting

All live world objects inherit from `cModel -> cObj -> Behavior` (`Model -> SceneObject -> Actor`):

```text
cModel (Model) -> cObj (SceneObject) -> Behavior (Actor)
  |- BehaviorAppBase (Character)
  |    |- Pl0000 (Player)
  |    |- BehaviorFunnel (Pod)
  |    |- BehaviorPodLaser (PodLaser)
  |    |- EmBase (Enemy) -> Stubby, MediumBiped, Marx, Engels, Beauvoir, Grun, Eve, ...
  |    |- NPC (Npc)
  |    |- Pl1010 (EmilShop)
  |    |- BaAnimal (Animal) -> Boar, Moose, Bird
  |    |- BehaviorWeapon (Weapon)
  |    |- BehaviorFlightUnit (FlightUnit)
  |    |- BehaviorBullet (Bullet)
  |    |- HackingEnemy (HackingEnemy)
  |    '- EndRollEnemy (CreditsEnemy)
  |- PlFaceMask (FaceAccessory)
  |- BehaviorHacking (HackableTarget) -> SubTowerShield, HackableAnimTarget
  |- BehaviorItem (ItemActor)
  |    |- BehaviorSetItem (WorldItem) -> AnimalBait
  |    '- BehaviorDrop (DropPickup) -> DroppedItem
  |- BehaviorBa (WorldProp)
  |    |- BehaviorGuimmick (WorldGimmick) -> AccessPoint, Chest, AutoDoor, ElevatorDoor
  |    |- BehaviorDoor (Door)
  |    |- BaBreakable (BreakableProp) -> Scaffolding
  |    '- BehaviorBeltConveyor (BeltConveyor)
  |- BehaviorBg (BackgroundProp) -> Gate, Ladder, MovableBlock, Transporter, SkyDome
  '- BehaviorScr (TerrainChunk), BehaviorC4Bomb (C4Bomb), BehaviorFish (Fish), BehaviorFishingArea (FishingArea)
```

Use RTTI-checked casts and handles:

- From an `EntityHandle` on the scene thread: `handle.with_behavior_mut::<Pod, _>(scene, |pod| { ... })` or `handle.get_behavior::<Enemy>()`.
- From an `Actor` (`Behavior`) reference: `behavior.downcast::<Player>()` or `behavior.downcast::<Beauvoir>()`.
- For attached extensions: `behavior.behav_ext_info.get_mut::<LockOnExt>()` or `behavior.behav_ext_info.get_mut::<CatchExt>()`.
- Never cast raw pointers between classes with `as *mut T`.
