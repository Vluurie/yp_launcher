# Signals the game sends by itself

Besides the signals your own actions send, the game sends a handful on its own. You can hang a
handler on any of them, from a script or from a [ConditionBlock](ConditionBlock.md).

Each one is sent to a particular target, and that target is the second argument of
`event_trigger`. Get it wrong and the handler never runs. There is no error either way.

## ON_TALK

Sent to the entity the player is talking to. Every conversation in the game is built on it.

It does not appear on its own the moment the player walks up to somebody. A conversation is
started by `startTalk`, and starting one is what looks for a handler waiting on `ON_TALK` for
that entity and runs it.

```ruby
def buddy_9S_ON_TALK_ev0()
    self.mess_ex(:GREETING)
end

def update()
    self.event_trigger("buddy_9S_ON_TALK/ev0", "buddy_9S", "ON_TALK")
end
```

A fourth argument narrows it to a scene state, so the same entity says different things as the
story moves on. For example, an NPC can have one handler tied to a quest state and a second
with no state as a fallback:

```ruby
self.event_trigger("merchant_ON_TALK/ev0", "merchant", "ON_TALK", "q990/DONE")
self.event_trigger("merchant_ON_TALK_2/ev0", "merchant", "ON_TALK")
```

## ON_CHECK

Sent to the entity the player uses. Terminals, chests and switches all announce themselves this
way, so it is the signal to reach for whenever a quest turns on operating an object.

When the same interaction needs to mean different things as a quest advances, the handler can
inspect the current scene state and dispatch from there:

```ruby
def terminal_ON_CHECK_s0()
    case
    when "q990/RUN_1".on?()
        self.call("run_1")
    when "q990/RUN_2".on?()
        self.call("run_2")
    when "q990/CLR".on?()
        self.call("clr")
    else
        self.call("req")
    end
end

def update()
    self.event_trigger("terminal_ON_CHECK/s0", "terminal", "ON_CHECK")
end
```

## ON_ROUTE_END

Sent by an entity to itself when it reaches the end of a route it was sent along with
[move](scripting.md#move):

```ruby
def npc_escort_ON_ROUTE_END_a0()
    turn(loc(), npc_escort())
end

def update()
    event_trigger("npc_escort_ON_ROUTE_END/a0", "npc_escort", "ON_ROUTE_END")
end
```

The escorted NPC walks its route, and at the end this handler turns it to face its target spot.

## ON_HACKING_CLEAR and ON_HACKING_FAILED

Sent to the hacked object when hacking it succeeds or fails. Name the object and give the two
outcomes one handler each:

```ruby
def hack_target_ON_HACKING_CLEAR_ev1()
    self.call(:hack_win)
    self.getReWard("990")
    self.set_scene_state("q990/DONE")
end

def hack_target_ON_HACKING_FAILED_ev2()
    self.call(:hack_fail)
end

def update()
    self.event_trigger("hack_target_ON_HACKING_CLEAR/ev1", "hack_target", "ON_HACKING_CLEAR", "q990/RUN_1")
    self.event_trigger("hack_target_ON_HACKING_FAILED/ev2", "hack_target", "ON_HACKING_FAILED", "q990/RUN_1")
end
```

`ON_HACKING_CLEAR` is also sent to the global group when the hacking minigame is left after
winning it. A list waits for that with a [ConditionBlock](ConditionBlock.md) pointing at the
global group, which is a `hap::GroupImpl` with id `0x0`:

```xml
<condition>
	<type>1</type>
	<puid>
		<code str="hap::GroupImpl">0x6a69c84d</code>
		<id>0x0</id>
	</puid>
	<condition>
		<state>
			<label>ON_HACKING_CLEAR</label>
		</state>
		<pred>0</pred>
	</condition>
</condition>
```

Losing the minigame sends `ON_HACKING_FAILD` there instead. Watch the spelling: the one that
goes to the group has no `E` before the `D`, the one that goes to the object does.

## NEAR_EMILE

Sent to the global group by Emil, once the player is close enough to him across the ground and
within a range of heights. He sends it once and then goes quiet, so it does not repeat while
the player stands next to him. It is also held back entirely while a script event is running.

The fourth argument can dispatch a different greeting per playable character:

```ruby
def global_NEAR_EMILE_a0()
    case
    when "my_mod/emil_muted".on?()
        self.call("nop")
    else
        self.call_fiber("auto_2_greet_2b")
    end
    self.set_trigger_state("done")
end

def update()
    self.event_trigger("global_NEAR_EMILE/a0", "global", "NEAR_EMILE", "PL/2B")
    self.event_trigger("global_NEAR_EMILE_2/a0", "global", "NEAR_EMILE", "PL/9S")
    self.event_trigger("global_NEAR_EMILE_3/a0", "global", "NEAR_EMILE", "PL/A2")
end
```

## ON_GET_ITEM

Sent to the global group when an item is added to the inventory. Every kind counts: consumables,
weapons, pod programs, plugin chips, archives and gallery entries all send the same signal.

It only fires when the item really arrived. Adding one that is already at its maximum, or that
does not fit, stops before the signal, so a handler on it never sees a refused pickup.

```ruby
self.wait_signal("ON_GET_ITEM", "global")
```

`wait_signal` stops the script until the signal arrives, so it belongs inside a handler that is
already running, not in `update`.

## EM_LIST_UNLOCK

Sent to the global group when an enemy is added to the enemy database, and only the first time
for that entry. Meeting the same enemy again changes nothing and sends nothing, so a handler on
it runs once per kind of enemy rather than once per fight.

No built-in script listens for it by default.

## ON_UNIT_GETON

Sent to the global group at the end of getting into a flight unit. It is not limited to the
character being played: the buddy getting into one sends it too.

If the unit cannot be created nothing is sent, so a handler on it only ever runs when somebody
really got in.

No built-in script listens for it by default.

## SUBPHASE_START

Sent to the global group when a new subphase starts.

Every group watching that subphase is switched over first, and the signal goes out
afterwards. So by the time a handler on it runs, the groups belonging to the new
subphase are already on.

No built-in script listens for it by default.

## ON_OBJ_HACKING_CLEAR

Sent to the global group when a hackable object has been hacked open. Using one trigger with
`set_trigger_state` lets the same signal advance through successive hacking stages in a scene:

```ruby
def global_ON_OBJ_HACKING_CLEAR_s0()
    self.disable(self.stage_cam_1())
    self.enable(self.stage_cam_2())
    self.wait(60)
    self.enable(self.wave_1())
    self.enable(self.hack_node_2())
    self.set_trigger_state("s1")
end

def global_ON_OBJ_HACKING_CLEAR_s1()
    self.reset(self.stage_cam_2())
    self.enable(self.stage_cam_2())
    self.wait(60)
    self.enable(self.wave_2())
end

def update()
    self.event_trigger("global_ON_OBJ_HACKING_CLEAR/s0", "global", "ON_OBJ_HACKING_CLEAR")
end
```

## ON_ITEM_USED

Sent to the global group by NAMS when the player uses an item from the inventory. The signal value is the item ID.

Listen from a `ScriptAction` via `event_trigger(..., "global", "ON_ITEM_USED")`, a [ConditionBlock](ConditionBlock.md) watching the global group, or a mod script via `Nams.on_signal("ON_ITEM_USED") { |item_id| ... }` (or `Nams.on_item_used`).

## ON_WEAPON_EQUIPPED

Sent to the global group by NAMS when a weapon in the player's active weapon set is equipped or changes level. The signal value is the weapon ID.

Listen from a `ScriptAction` via `event_trigger(..., "global", "ON_WEAPON_EQUIPPED")`, a [ConditionBlock](ConditionBlock.md) watching the global group, or a mod script via `Nams.on_signal("ON_WEAPON_EQUIPPED") { |weapon_id| ... }` (or `Nams.on_weapon_equipped`).

## ON_ENEMY_DEATH

Sent to the global group by NAMS when an enemy dies. The signal value is the dying enemy's object ID.

Listen from a `ScriptAction` via `event_trigger(..., "global", "ON_ENEMY_DEATH")`, a [ConditionBlock](ConditionBlock.md) watching the global group, or a mod script via `Nams.on_signal("ON_ENEMY_DEATH") { |obj_id| ... }` (or `Nams.on_death`).

## ON_PLAYER_DEATH

Sent to the global group by NAMS when a player character dies. The signal value is the dying character's object ID.

Listen from a `ScriptAction` via `event_trigger(..., "global", "ON_PLAYER_DEATH")`, a [ConditionBlock](ConditionBlock.md) watching the global group, or a mod script via `Nams.on_signal("ON_PLAYER_DEATH") { |obj_id| ... }` (or `Nams.on_death`).

## ON_FEAR_BEAT

Sent to the global group by NAMS on every heartbeat while fear level 1–4 is active (`Pl0000.setFearLv1` through `Pl0000.setFearLv4`: 70, 85, 100, or 120 BPM). Stops when `Pl0000.clearFear` is called.

Listen from a `ScriptAction` via `event_trigger(..., "global", "ON_FEAR_BEAT")`, a [ConditionBlock](ConditionBlock.md) watching the global group, or a mod script via `Nams.on_signal("ON_FEAR_BEAT") { ... }`.

---

Back to [Scripts](04_scripts.md).
