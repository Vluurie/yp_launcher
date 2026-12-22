# AreaAction

Reports whether the player is inside a region, and nothing else.

It places nothing and sends nothing. Other actions watch its state, which makes it the
standard way to ask "is the player here yet".

```
   ┌─ AreaAction ────────────────────────────────┐
   │                                             │
   │   area   a box around the bridge            │
   │                                             │
   └─────────────────────────────────────────────┘
```

The region itself is described under [areas](_areas.md), the same way it is for every action
that carries one.

## The cycle

```
   HIT  ─────────►  INSIDE          the player is in the region
    ▲                  │
    │                  │
    │                  ▼
   HITOUT ◄─────────  OUTSIDE       the player is not
```

Four states, in two pairs. `HIT` and `HITOUT` are the moments of crossing; `INSIDE` and
`OUTSIDE` are the situations that follow.

Crossing in reports `HIT` for one frame and `INSIDE` from then on. Crossing out reports
`HITOUT` once and `OUTSIDE` after that.

Which one you watch for depends on what you want:

| You want | Watch for |
|---|---|
| something to happen the moment the player arrives | `HIT` |
| something to be true the whole time they are there | `INSIDE` |
| something to happen when they leave | `HITOUT` |
| something to be true while they are away | `OUTSIDE` |

A [ConditionBlock](ConditionBlock.md) or a
[ConditionCommands](ConditionCommands.md) does the watching. On its own an AreaAction changes
nothing in the game.

## Watching it from a script

A [script](04_scripts.md) usually watches areas by registering a handler on one of the four
states, the same way it listens for any other signal:

```ruby
self.event_trigger("area_1_HIT/a0", "area_1", "HIT")
```

The name `area_1` is the variable pointing at the AreaAction, and `HIT` is the state to react
to. Add a scene state as a fourth argument and the trigger only counts during that part of
the story:

```ruby
self.event_trigger("area0_INSIDE/h0", "area0", "INSIDE", "q990/REQ")
```

A script can also ask directly, without waiting for the state:

```ruby
if @area_1.hit?
	# player is inside the region
end
```

`hit?` answers whether the player is in the region at this moment, and it works on any action
that carries an area, not just this one. Registering an `event_trigger` as above is the usual
way to watch an area.

## Blocking

Marked as blocking, the action holds the list until the player walks in. `HIT` releases
it. This is a common way to make a quest wait for the player to reach a place before
continuing.

## Several regions

`area` is a list, so one action can cover several regions at once and report `INSIDE` when
the player is in any of them. See [areas](_areas.md).

## Attribute 0x400

If the group is off, the action still checks the region and reports `INSIDE` or `OUTSIDE`:
once when the group goes off, and again after every reset.

## Example

```xml
<action>
	<code str="AreaAction">0x8cf2e32</code>
	<name>example_area</name>
	<id>0x10000001</id>
	<attribute>0x1b</attribute>
	<area>
		<size>2</size>
		<value>
			<code str="app::area::BoxArea">0x18cffd98</code>
			<position>100 0 200</position>
			<rotation>0 0 0</rotation>
			<scale>10 5 10</scale>
			<points>-1 -1 1 -1 1 1 -1 1</points>
			<height>1</height>
		</value>
		<value>
			<code str="app::area::BoxArea">0x18cffd98</code>
			<position>120 0 200</position>
			<rotation>0 0 0</rotation>
			<scale>8 5 12</scale>
			<points>-1 -1 1 -1 1 1 -1 1</points>
			<height>1</height>
		</value>
	</area>
</action>
```

That is every field this action has.
