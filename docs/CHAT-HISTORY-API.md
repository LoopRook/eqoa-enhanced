# Chat history for mods: the `chat.history_scroll` event

A mod that draws its own chat window (and has hidden the game's, with `eqoa.hud.hide("chat_window")`) can scroll it
with the game's own chat-history keys. While the chat-history key is held (C on the keyboard, R2 on a controller) and the
player presses Up or Down, the client tells the mods with one event per line, repeating at the game's pace
(first repeat after 0.45 s, then every 0.05 s while held):

```lua
eqoa.events.on("chat.history_scroll", function(e)
    local d = e.data              -- { active = bool, steps = int }
    if d.active and d.steps ~= 0 then
        scroll = math.max(0, scroll + (d.steps > 0 and 1 or -1))   -- positive is back (up), negative forward (down)
    end
end)
```

`active` is true only while a mod has hidden the game's chat window; with the game's own chat the event still comes, with
`active = false` and `steps = 0`, and the game scrolls its own window. The event is part of `eqoa/1` (see the spec's
event list); it is the host's, so it is the same in every build of the client.

The old `eqoa.ChatHistory()` call, a polled form of the same thing that only this build had, is retired: listen to the
event instead.

Where it lives: `crates/eqoa/src/modhost/chat_history.rs` (the key tap, the held repeat on the game's 30 Hz clock, the
event), driven from `modplay::chat_history_key` and `modplay::chat_hidden_step`.
