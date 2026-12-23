# Keys

Every key the board knows, with what it does now. Board keys work everywhere, pane keys
in the panes that use them, entry keys on the selected entry.

{keys-table}

On a button reached with `Tab`, `Enter` and `Space` press that button. While a screen is
open (Settings, Sessions, Export, Help, Search) the keys are that screen's: only `Escape`
and the keys that open a screen still act on the board.

In a one-line field letters type. `Escape` always leaves the field and then does what
`Escape` does; Alt+arrows and the board's Ctrl chords ({key:pane_menu}, {key:close_pane},
{key:copy_board}, resize) act from a one-line field too, except `Ctrl+a`, `c`, `v`, `x`
and `z`. In the notes editor only `Escape` leaves; every other key is the editor's, and
its new-entry key ({key:new_entry}, set in Settings) still adds an entry. With CapsLock
on, a letter key is read as if CapsLock were off; hold Shift for the capital's action
({key:follow_newest} follows the newest session), on macOS, Windows and Linux alike.
While an input method is composing (Japanese, Chinese, Korean), every key is the input
method's, Escape and Enter included: the board acts on the next key after the
composition ends.

On a keyboard where a character needs Option (a Spanish Mac types `[` as Option+`),
press it the way you type it: the board reads the character, not an Option chord. The
same goes for a character typed with AltGr on Windows and Linux.

## Keyboard and screen readers

When a screen or the pane menu opens, the keyboard's focus goes into it, Tab stays
inside it, and the focus returns where it was when it closes. The delete question in
Sessions opens with the focus on Cancel, and Escape closes the question only. For a
screen reader, the board says which pane the keys now go to ("Turns pane") and the line
now selected, after a key or a click of yours; it says each notice, and says
"disconnected" once when the connection is lost and "connected again" once when it is
back. New entries arriving are not read out. Settings' controls, the key buttons, the
tests trend and the plot have names. None of this was heard in a screen reader yet.

## Change a key

Settings ({key:settings}) → Keys: click the key next to an action and press the new one.
A key already used where it would clash is refused, with the reason. "default" next to
a key puts that action back on its own key; if another action had taken that key, it
goes back to its default too, and a line names it. Saved or imported keys that clash
are not used: a line says which action is not on its saved key and why, until you
change a key or press "all to defaults". Arrows, `Escape`,
`Tab`, `Home`, `End`, `PageUp`, `PageDown`, `Ctrl+c`, `Ctrl+q`, `Cmd+q` and `Cmd+w` stay
the board's.
