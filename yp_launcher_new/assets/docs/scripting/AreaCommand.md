# AreaCommand

Sends a command when the player walks into a region, and optionally another when they leave.

It is an [AreaAction](AreaAction.md) that acts on its own instead of only reporting. Saves you
an AreaAction plus a [ConditionBlock](ConditionBlock.md) plus a
[SendCommand](SendCommand.md) for the common case.

```
   ┌─ AreaCommand ───────────────────────────────┐
   │   area     a box in front of the door       │
   │   puid     the door                         │
   │   hit      ENABLE                           │
   │   hitout   DISABLE                          │
   └─────────────────────────────────────────────┘
```

## puid

Who receives the commands, picked the same way as on a [SendCommand](SendCommand.md).

## hit and hitout

`hit` goes out the moment the player enters, `hitout` the moment they leave. Command names work
exactly as they do on a [SendCommand](SendCommand.md): a plain name like `ENABLE` is sent as a
state; a name with a dot calls a method.

Both have a value even when you leave them out:

| Left out | What is sent |
|---|---|
| `hit` | `ENABLE` |
| `hitout` | `DISABLE` |

So an AreaCommand with nothing but an area and a target switches that target on when the player
walks in and off when they leave.

## The region

Described under [areas](_areas.md). The four states of the underlying
[AreaAction](AreaAction.md) still apply, so other actions can watch this one as well.

## Example

```xml
<action>
	<code str="AreaCommand">0x58534a9e</code>
	<name>example_area_command</name>
	<id>0x10000002</id>
	<attribute>0x0</attribute>
	<area>
		<size>1</size>
		<value>
			<code str="app::area::BoxArea">0x18cffd98</code>
			<position>100 0 200</position>
			<rotation>0 0 0</rotation>
			<scale>12 8 12</scale>
			<points>-1 -1 1 -1 1 1 -1 1</points>
			<height>1</height>
		</value>
	</area>
	<puid>
		<code str="app::EntityLayout">0xd8efbb45</code>
		<id>0x10000010</id>
	</puid>
	<hit>
		<command>
			<label>Behavior.setSuspend</label>
		</command>
	</hit>
</action>
```

Left out here: `hitout`. It is optional, and leaving it out keeps the default.
