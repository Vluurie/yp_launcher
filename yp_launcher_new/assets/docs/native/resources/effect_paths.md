# Effect registry paths

The `path` of an `[effect.<name>]` rule has to be one of the 28 rule
paths below (or the kept resource path for used-up items). If you typo a
path, NAMS rejects the rule with `unknown path '...'` at boot.

Registry version: `(0, 1)`.

For full usage rules (ops, `value` vs `levels`, conditional `when`
predicates, and item/flag rules) see
[11_special_effects.md](../11_special_effects.md).

## Stat multipliers (`op = "mul"`)

Multiply the base value. Use values like `1.5` for +50%, `0.8` for -20%.

| Path | Description | Default op |
|---|---|---|
| `player.gold_gain` | Money from kills / quests | `mul` |
| `player.exp_gain` | Experience gained (read by plugins via `host_services().effects`) | `mul` |
| `player.move_speed` | Walk / run speed | `mul` |
| `player.melee_out` | Melee damage you deal | `mul` |
| `player.ranged_out` | Ranged damage you deal | `mul` |

## Additions (`op = "add"`)

Values added onto a base stat.

| Path | Description | Default op |
|---|---|---|
| `player.melee_in_reduction` | Reduce incoming melee damage (additive 0.0-1.0) | `add` |
| `player.ranged_in_reduction` | Reduce incoming ranged damage (additive 0.0-1.0) | `add` |
| `player.pod_cooldown_reduction` | Reduce pod ability cooldown (additive 0.0-1.0) | `add` |
| `player.hacking_level_add` | 9S hacking level bonus (additive integer, clamped to 0-99) | `add` |

## Switches (`op = "set"`, `value = 1` for on, `0` for off)

Boolean player and HUD state flags. Any `set` or `add` rule with a
non-zero value switches the flag on.

| Path | Description | Default op |
|---|---|---|
| `player.stagger_immune` | Cannot be staggered | `set` |
| `player.electric_immune` | Immune to electric damage | `set` |
| `player.eyemask_hidden` | Hide eye mask | `set` |
| `player.a2_wig_show` | Show A2 wig | `set` |
| `player.block_exp` | Block experience gain | `set` |
| `player.taunt_active` | Taunt enemies within 400 units | `set` |
| `player.berserk_mode` | Enable A2's Berserk mode on 2B via L3+R3 instead of Self-Destruct | `set` |
| `hud.minimap_hidden` | Sets the mini-map HUD chip of the player and buddy to level `0` while on | `set` |
| `hud.menu_disabled` | Activates the `PauseMask` scene state while no phase change is pending | `set` |
| `player.dodge.perfect_evade_disabled` | Disables Perfect Evade slow motion | `set` |
| `player.shortcut.vanilla_hidden` | Quick item menu shows only custom healing items | `set` |

## Dodge tuning

Values that tune forward-dodge propulsion and particles for the
controlled character.

| Path | Description | Default op |
|---|---|---|
| `player.dodge.propulsion_9s.forward` | 9S forward-dash speed | `mul` |
| `player.dodge.propulsion_default.forward` | 2B / A2 forward-dash speed | `mul` |
| `player.dodge.propulsion_flight_suit.forward` | Flight-suit dash speed | `mul` |
| `player.dodge.particles.forward` | Particle id shown during forward dash | `set` |

## Flashlight rule paths (plugin-read)

Registered in the effect registry for mods and plugins querying
`host_services().effects`.

| Path | Description | Default op |
|---|---|---|
| `player.flashlight.needs_charge` | Switch: flashlight requires charge | `set` |
| `player.flashlight.low_charge` | Low-charge threshold | `set` |
| `player.flashlight.min_brightness` | Minimum brightness multiplier at low charge | `set` |
| `player.flashlight.blink_chance` | Low-charge flicker/blink probability | `set` |

## Kept resource path (used-up items and `[[scenario_variable]]`)

| Path | Description |
|---|---|
| `player.flashlight.charge` | Kept number bound via `[[scenario_variable]]` (`path = "player.flashlight.charge"`), modified by used-up consumable items or `host_services().effects` |
